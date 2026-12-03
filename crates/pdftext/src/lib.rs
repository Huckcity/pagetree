//! Text extraction: content-stream order, positions, font size and Unicode.

use pagetree_core::Error;
use pagetree_core::ir::{ImageBlock, Point, Rect, TextRun};
use pagetree_pdfobj::content::{self, Op};
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::fonts::cmap::CMap;
use pagetree_pdfobj::fonts::encoding;
use pagetree_pdfobj::{Dict, Object, filters};
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
struct FontWidths {
    /// Simple font: character code of the first entry in `/Widths`.
    first_char: u32,
    /// Simple font: `/Widths`, in 1/1000 em.
    widths: Vec<f64>,
    /// Simple font: `/FontDescriptor /MissingWidth`, then 500, in 1/1000 em.
    missing: f64,
    /// Type0: `/DescendantFonts[0] /DW`, in 1/1000 em.
    default: f64,
    /// Type0: CID -> width from `/DescendantFonts[0] /W`, in 1/1000 em.
    cids: HashMap<u32, f64>,
}

#[derive(Clone, Debug)]
struct FontInfo {
    two_byte: bool,
    to_unicode: Option<CMap>,
    encoding: Option<&'static [&'static str; 256]>,
    /// `/Encoding /Differences` overrides mapped to Unicode strings.
    differences: HashMap<u8, String>,
    /// Type0 `/Encoding` CMap when embedded (character code -> CID).
    cid_map: Option<CMap>,
    widths: FontWidths,
    bold: bool,
    italic: bool,
}

impl FontInfo {
    /// Width of one character code in 1/1000 em.
    fn width(&self, code: u32, nbytes: usize) -> f64 {
        if self.two_byte {
            let cid = self
                .cid_map
                .as_ref()
                .and_then(|c| c.cid(code, nbytes))
                .unwrap_or(code);
            self.widths
                .cids
                .get(&cid)
                .copied()
                .unwrap_or(self.widths.default)
        } else {
            let index = i64::from(code) - i64::from(self.widths.first_char);
            if index >= 0
                && let Some(w) = self.widths.widths.get(index as usize)
            {
                *w
            } else {
                self.widths.missing
            }
        }
    }

    /// Split a shown string into character codes.
    fn codes(&self, bytes: &[u8]) -> Vec<(u32, usize)> {
        if !self.two_byte {
            return bytes.iter().map(|&b| (u32::from(b), 1)).collect();
        }
        if let Some(c) = &self.to_unicode {
            return c.codes(bytes);
        }
        if let Some(c) = &self.cid_map {
            return c.codes(bytes);
        }
        bytes
            .chunks(2)
            .map(|c| {
                let v = if c.len() == 2 {
                    u32::from(c[0]) << 8 | u32::from(c[1])
                } else {
                    u32::from(c[0])
                };
                (v, c.len())
            })
            .collect()
    }
}

fn simple_widths(doc: &Document, fd: &Dict) -> FontWidths {
    let first_char = fd
        .get("FirstChar")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_i64())
        .unwrap_or(0)
        .max(0) as u32;
    let widths = fd
        .get("Widths")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
        .map(|a| {
            a.iter()
                .map(|o| doc.resolve(o).as_f64().unwrap_or(0.0))
                .collect()
        })
        .unwrap_or_default();
    let missing = fd
        .get("FontDescriptor")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("MissingWidth"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_f64())
        .unwrap_or(500.0);
    FontWidths {
        first_char,
        widths,
        missing,
        ..Default::default()
    }
}

fn type0_widths(doc: &Document, fd: &Dict) -> FontWidths {
    let mut out = FontWidths {
        default: 1000.0,
        ..Default::default()
    };
    let Some(cid_font) = fd
        .get("DescendantFonts")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
        .and_then(|a| a.first())
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    else {
        return out;
    };
    if let Some(dw) = cid_font
        .get("DW")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_f64())
    {
        out.default = dw;
    }
    let Some(w) = cid_font
        .get("W")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
    else {
        return out;
    };
    let mut i = 0;
    while i < w.len() {
        let Some(first) = doc.resolve(&w[i]).as_i64().filter(|v| *v >= 0) else {
            i += 1;
            continue;
        };
        let first = first as u32;
        let next = w.get(i + 1).map(|o| doc.resolve(o));
        if let Some(widths) = next.and_then(|o| o.as_array()) {
            for (k, value) in widths.iter().enumerate() {
                if let Some(width) = doc.resolve(value).as_f64() {
                    out.cids.insert(first.saturating_add(k as u32), width);
                }
            }
            i += 2;
            continue;
        }
        let Some(last) = next.and_then(|o| o.as_i64()) else {
            i += 1;
            continue;
        };
        if last < i64::from(first) || last - i64::from(first) > 0xFFFF {
            i += 3;
            continue;
        }
        let Some(width) = w
            .get(i + 2)
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_f64())
        else {
            i += 1;
            continue;
        };
        for code in first..=last as u32 {
            out.cids.insert(code, width);
        }
        i += 3;
    }
    out
}

/// Resolve `/Resources` on a page, walking `/Parent` `/Pages` nodes when inherited.
fn page_resources<'a>(doc: &'a Document, page: &'a Dict) -> Option<&'a Dict> {
    let mut cur = page;
    for _ in 0..32 {
        if let Some(res) = cur
            .get("Resources")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_dict())
        {
            return Some(res);
        }
        let Some(parent) = cur
            .get("Parent")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_dict())
        else {
            break;
        };
        cur = parent;
    }
    None
}

/// Resolve a page box entry (such as `/CropBox` or `/MediaBox`), walking `/Parent` `/Pages`
/// nodes when inherited, and normalizing coordinates so `x0 <= x1` and `y0 <= y1`.
fn inherited_page_box(doc: &Document, page: &Dict, key: &str) -> Option<Rect> {
    let mut cur = page;
    for _ in 0..32 {
        if let Some(a) = cur
            .get(key)
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_array())
        {
            let v: Vec<f64> = a
                .iter()
                .filter_map(|o| match doc.resolve(o) {
                    Object::Int(i) => Some(*i as f64),
                    Object::Real(r) => Some(*r),
                    _ => None,
                })
                .collect();
            if v.len() == 4 {
                return Some(Rect::new(
                    v[0].min(v[2]),
                    v[1].min(v[3]),
                    v[0].max(v[2]),
                    v[1].max(v[3]),
                ));
            }
        }
        let Some(parent) = cur
            .get("Parent")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_dict())
        else {
            break;
        };
        cur = parent;
    }
    None
}

/// Resolve `/MediaBox` on a page, walking `/Parent` `/Pages` nodes when inherited.
fn page_media_box(doc: &Document, page: &Dict) -> Rect {
    inherited_page_box(doc, page, "MediaBox").unwrap_or_else(|| Rect::new(0.0, 0.0, 612.0, 792.0))
}

/// Resolve the visible crop box of a page (inheriting `/CropBox`, falling back to `/MediaBox`,
/// and intersecting `/CropBox` with `/MediaBox` when both are present per ISO 32000-1 §14.11.2.1).
pub fn page_crop_box(doc: &Document, page_index: u32) -> Option<Rect> {
    let page_num = doc.pages().get(page_index as usize).copied()?;
    let page = doc.get(page_num)?.as_dict()?;
    let crop = inherited_page_box(doc, page, "CropBox");
    let media = inherited_page_box(doc, page, "MediaBox");
    match (crop, media) {
        (Some(c), Some(m)) => c.intersection(&m).or(Some(c)),
        (Some(c), None) => Some(c),
        (None, Some(m)) => Some(m),
        (None, None) => Some(Rect::new(0.0, 0.0, 612.0, 792.0)),
    }
}

fn glyph_to_string(glyph: &str) -> Option<String> {
    if glyph.is_empty() || glyph == ".notdef" {
        return None;
    }
    if let Some(u) = encoding::glyph_unicode(glyph)
        && let Some(ch) = char::from_u32(u)
    {
        return Some(ch.to_string());
    }
    None
}

fn parse_differences(doc: &Document, enc_dict: &Dict) -> HashMap<u8, String> {
    let mut diffs = HashMap::new();
    let Some(arr) = enc_dict
        .get("Differences")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
    else {
        return diffs;
    };
    let mut code: i64 = 0;
    for item in arr {
        match doc.resolve(item) {
            Object::Int(i) => code = *i,
            Object::Real(r) => code = *r as i64,
            Object::Name(n) => {
                if (0..256).contains(&code) {
                    let gname = String::from_utf8_lossy(n);
                    if let Some(s) = glyph_to_string(&gname) {
                        diffs.insert(code as u8, s);
                    }
                }
                code += 1;
            }
            _ => {}
        }
    }
    diffs
}

fn detect_font_style(doc: &Document, fd: &Dict, two_byte: bool) -> (bool, bool) {
    let descriptor = if two_byte {
        fd.get("DescendantFonts")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_array())
            .and_then(|a| a.first())
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_dict())
            .and_then(|cid| cid.get("FontDescriptor"))
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_dict())
            .or_else(|| {
                fd.get("FontDescriptor")
                    .map(|o| doc.resolve(o))
                    .and_then(|o| o.as_dict())
            })
    } else {
        fd.get("FontDescriptor")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_dict())
    };
    let mut names = String::new();
    if let Some(bf) = fd.name("BaseFont") {
        let s = String::from_utf8_lossy(bf);
        names.push_str(encoding::strip_subset(&s));
        names.push(' ');
    }
    let mut flags: i64 = 0;
    let mut weight: f64 = 0.0;
    let mut italic_angle: f64 = 0.0;
    if let Some(desc) = descriptor {
        if let Some(fnm) = desc.name("FontName") {
            let s = String::from_utf8_lossy(fnm);
            names.push_str(encoding::strip_subset(&s));
            names.push(' ');
        }
        flags = desc
            .get("Flags")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_i64())
            .unwrap_or(0);
        weight = desc
            .get("FontWeight")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_f64())
            .unwrap_or(0.0);
        italic_angle = desc
            .get("ItalicAngle")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_f64())
            .unwrap_or(0.0);
    }
    let lower = names.to_ascii_lowercase();
    let bold_name = lower.contains("bold")
        || lower.contains("black")
        || lower.contains("heavy")
        || lower.contains("demi")
        || lower.contains("semibold")
        || lower.contains("semi-bold")
        || lower.contains("extrabold")
        || lower.contains("ultrabold")
        || lower.contains("-bd")
        || lower.contains(",bd");
    let italic_name = lower.contains("italic")
        || lower.contains("oblique")
        || lower.contains("slant")
        || lower.contains("ital");
    let bold = bold_name || weight >= 600.0 || (flags & (1 << 18)) != 0;
    let italic = italic_name || (flags & (1 << 6)) != 0 || italic_angle.abs() >= 1.0;
    (bold, italic)
}

fn font_map(doc: &Document, page: &Dict) -> HashMap<Vec<u8>, FontInfo> {
    let mut out = HashMap::new();
    let Some(res) = page_resources(doc, page) else {
        return out;
    };
    let Some(fonts) = res
        .get("Font")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    else {
        return out;
    };
    for (name, value) in fonts.iter() {
        let Some(fd) = doc.resolve(value).as_dict() else {
            continue;
        };
        let two_byte = fd.name("Subtype") == Some(b"Type0");
        let to_unicode = fd
            .get("ToUnicode")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_stream())
            .and_then(filters::decode_full)
            .map(|b| CMap::parse(&b));
        let mut differences = HashMap::new();
        let encoding = if two_byte {
            None
        } else {
            let base = fd
                .get("Encoding")
                .map(|o| doc.resolve(o))
                .and_then(|e| match e {
                    Object::Name(n) => encoding::base_encoding(n),
                    Object::Dict(d) => {
                        differences = parse_differences(doc, d);
                        d.name("BaseEncoding").and_then(encoding::base_encoding)
                    }
                    _ => None,
                });
            base.or_else(|| {
                let bf = fd.name("BaseFont")?;
                match encoding::std14_name(&String::from_utf8_lossy(bf)) {
                    Some("Symbol") => encoding::base_encoding(b"SymbolSetEncoding"),
                    Some("ZapfDingbats") => encoding::base_encoding(b"ZapfDingbatsEncoding"),
                    _ => None,
                }
            })
        };
        let cid_map = if two_byte {
            fd.get("Encoding")
                .map(|o| doc.resolve(o))
                .and_then(|o| o.as_stream())
                .and_then(filters::decode_full)
                .map(|b| CMap::parse(&b))
        } else {
            None
        };
        let widths = if two_byte {
            type0_widths(doc, fd)
        } else {
            simple_widths(doc, fd)
        };
        let (bold, italic) = detect_font_style(doc, fd, two_byte);
        out.insert(
            name.clone(),
            FontInfo {
                two_byte,
                to_unicode,
                encoding,
                differences,
                cid_map,
                widths,
                bold,
                italic,
            },
        );
    }
    out
}

/// Decode one shown string and return `(text, em_advance, char_count, space_count)`.
fn decode_measured(font: Option<&FontInfo>, bytes: &[u8]) -> (String, f64, usize, usize) {
    let Some(font) = font else {
        let text: String = bytes.iter().map(|&b| b as char).collect();
        let spaces = bytes.iter().filter(|&&b| b == 0x20).count();
        return (text, bytes.len() as f64 * 0.5, bytes.len(), spaces);
    };
    let mut s = String::new();
    let mut em = 0.0f64;
    let mut chars = 0usize;
    let mut spaces = 0usize;
    if font.two_byte {
        for (code, nbytes) in font.codes(bytes) {
            em += font.width(code, nbytes) / 1000.0;
            chars += 1;
            if nbytes == 1 && code == 0x20 {
                spaces += 1;
            }
            if let Some(t) = font.to_unicode.as_ref().and_then(|c| c.bf.get(&code)) {
                s.push_str(t);
            } else {
                s.push('\u{fffd}');
            }
        }
    } else {
        for &b in bytes {
            em += font.width(u32::from(b), 1) / 1000.0;
            chars += 1;
            if b == 0x20 {
                spaces += 1;
            }
            if let Some(t) = font
                .to_unicode
                .as_ref()
                .and_then(|c| c.bf.get(&u32::from(b)))
            {
                s.push_str(t);
                continue;
            }
            if let Some(t) = font.differences.get(&b) {
                s.push_str(t);
                continue;
            }
            if let Some(enc) = font.encoding {
                let glyph = enc[b as usize];
                if glyph != ".notdef"
                    && let Some(u) = encoding::glyph_unicode(glyph)
                    && let Some(ch) = char::from_u32(u)
                {
                    s.push(ch);
                    continue;
                }
            }
            s.push(b as char);
        }
    }
    (s, em, chars, spaces)
}

/// Negative TJ kerning adjustment (in ems) above which we insert a word space.
const TJ_SPACE_THRESHOLD_EM: f64 = 0.16;

/// Decode a `TJ` array, returning `(text, em_advance, char_count, space_count)`.
fn decode_tj_measured(font: Option<&FontInfo>, items: &[Object]) -> (String, f64, usize, usize) {
    let mut text = String::new();
    let mut em_advance = 0.0f64;
    let mut char_count = 0usize;
    let mut space_count = 0usize;
    let mut pending_gap_em = 0.0f64;
    for it in items {
        match it {
            Object::String(b) => {
                let (t, em, ch, sp) = decode_measured(font, b);
                if !t.is_empty() {
                    if pending_gap_em >= TJ_SPACE_THRESHOLD_EM
                        && !text.is_empty()
                        && !text.ends_with(char::is_whitespace)
                        && !t.starts_with(char::is_whitespace)
                    {
                        text.push(' ');
                    }
                    text.push_str(&t);
                    pending_gap_em = 0.0;
                }
                em_advance += em;
                char_count += ch;
                space_count += sp;
            }
            Object::Int(_) | Object::Real(_) => {
                let adj = it.as_f64().unwrap_or(0.0);
                em_advance -= adj / 1000.0;
                pending_gap_em += -adj / 1000.0;
            }
            _ => {}
        }
    }
    (text, em_advance, char_count, space_count)
}

fn decode(font: Option<&FontInfo>, bytes: &[u8]) -> String {
    decode_measured(font, bytes).0
}

fn nums(op: &Op) -> Vec<f64> {
    op.args
        .iter()
        .filter_map(|o| match o {
            Object::Int(i) => Some(*i as f64),
            Object::Real(r) => Some(*r),
            _ => None,
        })
        .collect()
}

fn text_of(op: &Op) -> Option<&[u8]> {
    // TJ takes an array; Tj and ' take a string; " takes (aw ac string).
    if op.is("TJ") {
        return None;
    }
    op.args.last().and_then(|o| o.as_string())
}

fn mat_mul(m1: [f64; 6], m2: [f64; 6]) -> [f64; 6] {
    [
        m1[0] * m2[0] + m1[1] * m2[2],
        m1[0] * m2[1] + m1[1] * m2[3],
        m1[2] * m2[0] + m1[3] * m2[2],
        m1[2] * m2[1] + m1[3] * m2[3],
        m1[4] * m2[0] + m1[5] * m2[2] + m2[4],
        m1[4] * m2[1] + m1[5] * m2[3] + m2[5],
    ]
}

fn translate(m: [f64; 6], tx: f64, ty: f64) -> [f64; 6] {
    [
        m[0],
        m[1],
        m[2],
        m[3],
        tx * m[0] + ty * m[2] + m[4],
        tx * m[1] + ty * m[3] + m[5],
    ]
}

fn is_numbered_marker(t: &str) -> bool {
    let Some(body) = t.strip_suffix('.').or_else(|| t.strip_suffix(')')) else {
        return false;
    };
    if body.is_empty() || body.len() > 11 {
        return false;
    }
    let mut parts = 0usize;
    for part in body.split('.') {
        if part.is_empty() || part.len() > 3 || !part.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
        parts += 1;
    }
    (1..=4).contains(&parts)
}

fn is_bare_marker_text(text: &str) -> bool {
    let t = text.trim();
    if t.is_empty() {
        return false;
    }
    if t.chars().count() == 1 {
        let c = t.chars().next().unwrap();
        return matches!(
            c,
            '•' | '-'
                | '*'
                | '·'
                | '–'
                | '—'
                | '▪'
                | '▫'
                | '▸'
                | '▹'
                | '►'
                | '◦'
                | '○'
                | '●'
                | '■'
                | '□'
                | '◆'
                | '◇'
                | '❖'
                | '➢'
                | '➤'
                | '✓'
                | '✔'
                | '\u{f0b7}'
                | '\u{f0a7}'
                | '\u{f096}'
                | '\u{f0b4}'
                | '\u{f071}'
                | '\u{f0d8}'
                | '\u{f0fc}'
                | '\u{f0a8}'
        );
    }
    is_numbered_marker(t)
}

fn breaks_run(op: &Op) -> bool {
    matches!(
        op.op.as_slice(),
        b"BDC"
            | b"BMC"
            | b"EMC"
            | b"S"
            | b"s"
            | b"f"
            | b"F"
            | b"f*"
            | b"B"
            | b"B*"
            | b"b"
            | b"b*"
            | b"Do"
            | b"sh"
            | b"BI"
    )
}

#[derive(Clone)]
struct GState {
    ctm: [f64; 6],
    font_name: Vec<u8>,
    font_size: f64,
    leading: f64,
    char_space: f64,
    word_space: f64,
    horiz_scale: f64,
}

impl Default for GState {
    fn default() -> Self {
        Self {
            ctm: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            font_name: Vec::new(),
            font_size: 12.0,
            leading: 0.0,
            char_space: 0.0,
            word_space: 0.0,
            horiz_scale: 100.0,
        }
    }
}

/// All text runs on a page, in content-stream order. Consecutive text-showing operations that
/// continue the same styled text at the same baseline are coalesced into one run; `source_index`
/// is the run's ordinal, which is also the MCID Pagetree writes for the whole run, and
/// `source_count` is the number of operations it covers.
pub fn extract(doc: &Document, page_index: u32) -> Result<Vec<TextRun>, Error> {
    let pages = doc.pages();
    let Some(page_num) = pages.get(page_index as usize).copied() else {
        return Err(Error::State(format!("no page {page_index}")));
    };
    let Some(page) = doc.get(page_num).and_then(|o| o.as_dict()) else {
        return Err(Error::State(format!("page {page_index} is not a dict")));
    };
    let fonts = font_map(doc, page);
    let links = link_areas(doc, page);
    let raw = pagetree_pdfobj::edit::page_content(doc, page_index).map_err(|e| Error::Parse {
        offset: 0,
        message: e.to_string(),
    })?;
    let ops = content::parse(&raw);
    let mut runs: Vec<TextRun> = Vec::new();
    let mut gs = GState::default();
    let mut gstack: Vec<GState> = Vec::new();
    let mut tm = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut tlm = tm;
    // State of the run a further text operation could extend.
    let mut run_open = false;
    let mut run_font: Vec<u8> = Vec::new();
    let mut run_size = 0.0f64;
    let mut run_baseline = 0.0f64;
    let mut last_end_x = 0.0f64;
    let mut run_link: Option<u32> = None;
    for op in &ops {
        match op.op.as_slice() {
            b"q" => {
                if gstack.len() < 256 {
                    gstack.push(gs.clone());
                }
            }
            b"Q" => {
                if let Some(prev) = gstack.pop() {
                    gs = prev;
                }
            }
            b"cm" => {
                let n = nums(op);
                if n.len() == 6 {
                    gs.ctm = mat_mul([n[0], n[1], n[2], n[3], n[4], n[5]], gs.ctm);
                }
            }
            b"Tf" => {
                if let Some(Object::Name(n)) = op.args.first() {
                    gs.font_name = n.clone();
                }
                if let Some(v) = nums(op).first() {
                    gs.font_size = *v;
                }
            }
            b"Tc" => {
                if let Some(v) = nums(op).first() {
                    gs.char_space = *v;
                }
            }
            b"Tw" => {
                if let Some(v) = nums(op).first() {
                    gs.word_space = *v;
                }
            }
            b"Tz" => {
                if let Some(v) = nums(op).first() {
                    gs.horiz_scale = *v;
                }
            }
            b"Tm" => {
                let n = nums(op);
                if n.len() == 6 {
                    tm = [n[0], n[1], n[2], n[3], n[4], n[5]];
                    tlm = tm;
                }
            }
            b"Td" | b"TD" => {
                let n = nums(op);
                if n.len() == 2 {
                    tlm = translate(tlm, n[0], n[1]);
                    tm = tlm;
                    if op.is("TD") {
                        gs.leading = -n[1];
                    }
                }
            }
            b"T*" => {
                tlm = translate(tlm, 0.0, -gs.leading);
                tm = tlm;
            }
            b"TL" => {
                if let Some(v) = nums(op).first() {
                    gs.leading = *v;
                }
            }
            b"BT" => {
                tm = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
                tlm = tm;
            }
            b"'" => {
                tlm = translate(tlm, 0.0, -gs.leading);
                tm = tlm;
            }
            b"\"" => {
                let n = nums(op);
                if n.len() >= 2 {
                    gs.word_space = n[0];
                    gs.char_space = n[1];
                }
                tlm = translate(tlm, 0.0, -gs.leading);
                tm = tlm;
            }
            _ => {}
        }
        let is_text = op.is("Tj") || op.is("TJ") || op.is("'") || op.is("\"");
        if !is_text {
            // A run is one marked-content sequence: marked-content and painting operators
            // inside it would nest or mis-tag non-text graphics, so they end it.
            if breaks_run(op) {
                run_open = false;
            }
            continue;
        }
        let font_info = fonts.get(&gs.font_name);
        let (text, em_advance, char_count, space_count) = if op.is("TJ") {
            if let Some(Object::Array(items)) = op.args.first() {
                decode_tj_measured(font_info, items)
            } else {
                (String::new(), 0.0, 0, 0)
            }
        } else if let Some(b) = text_of(op) {
            decode_measured(font_info, b)
        } else {
            (String::new(), 0.0, 0, 0)
        };
        let trm = mat_mul(tm, gs.ctm);
        let scale_y = (trm[2] * trm[2] + trm[3] * trm[3]).sqrt().max(0.0001);
        let size = (gs.font_size.abs() * scale_y).max(0.1);
        let hscale = gs.horiz_scale / 100.0;
        let tx_advance = (em_advance * gs.font_size
            + char_count as f64 * gs.char_space
            + space_count as f64 * gs.word_space)
            * hscale;
        let tm_next = translate(tm, tx_advance, 0.0);
        let trm_next = mat_mul(tm_next, gs.ctm);
        let x = trm[4];
        let y = trm[5];
        let end_x = trm_next[4];
        let end_y = trm_next[5];
        let advance = (end_x - x).hypot(end_y - y).max(0.0);
        // Trim invisible trailing ASCII spaces from the visible bounding box (while keeping full
        // `tm_next` / `last_end_x` for cursor tracking) so justified trailing spaces with large
        // `Tw` do not bleed across tight multi-column gutters.
        let trailing_spaces = if text.trim().is_empty() {
            0
        } else {
            text.bytes().rev().take_while(|&b| b == b' ').count()
        };
        let (vis_end_x, vis_end_y) = if trailing_spaces > 0 {
            let space_em = font_info.map_or(0.25, |f| f.width(0x20, 1) / 1000.0);
            let trim_tx = trailing_spaces as f64
                * (space_em * gs.font_size + gs.char_space + gs.word_space)
                * hscale;
            let vis_tx = (tx_advance - trim_tx).max(0.0);
            let vis_trm = mat_mul(translate(tm, vis_tx, 0.0), gs.ctm);
            (vis_trm[4], vis_trm[5])
        } else {
            (end_x, end_y)
        };
        let horizontal = trm[0] > 0.0 && trm[1].abs() <= trm[0].abs() * 0.25;
        let bbox = if horizontal {
            Rect::new(
                x.min(vis_end_x),
                y - size * 0.2,
                x.max(vis_end_x),
                y + size * 0.8,
            )
        } else {
            Rect::new(
                x.min(vis_end_x) - size * 0.2,
                y.min(vis_end_y) - size * 0.2,
                x.max(vis_end_x) + size * 0.8,
                y.max(vis_end_y) + size * 0.8,
            )
        };
        // Whitespace-only text never decides a link: it joins whatever run it extends.
        let blank = text.trim().is_empty();
        let link = if blank { None } else { link_at(&links, &bbox) };
        let dx = x - last_end_x;
        let prev_bare_marker = runs.last().is_some_and(|r| is_bare_marker_text(&r.text));
        let continues = run_open
            && horizontal
            && gs.font_name == run_font
            && (size - run_size).abs() <= 0.05
            && (y - run_baseline).abs() <= 0.2 * size
            && dx >= -0.25 * size
            && dx <= 0.45 * size
            && !(prev_bare_marker && dx > 0.12 * size && !text.trim().is_empty())
            && (blank || link == run_link);
        if continues && let Some(run) = runs.last_mut() {
            if dx > 0.15 * size
                && !run.text.is_empty()
                && !run.text.ends_with(char::is_whitespace)
                && !text.starts_with(char::is_whitespace)
            {
                run.text.push(' ');
            }
            run.text.push_str(&text);
            run.advance += advance + dx.max(0.0);
            run.bbox = run.bbox.union(&bbox);
            run.source_count += 1;
        } else {
            let ordinal = runs.len() as u32;
            let (bold, italic) = font_info.map_or((false, false), |f| (f.bold, f.italic));
            runs.push(TextRun {
                text,
                bbox,
                origin: Point { x, y },
                font_name: String::from_utf8_lossy(&gs.font_name).into_owned(),
                font_size: size,
                bold,
                italic,
                color: [0.0, 0.0, 0.0],
                mcid: Some(ordinal),
                advance,
                source_index: ordinal,
                source_count: 1,
                link,
            });
            run_link = link;
            run_font = gs.font_name.clone();
            run_size = size;
            run_baseline = y;
            run_open = horizontal;
        }
        last_end_x = end_x;
        tm = tm_next;
    }
    Ok(runs)
}

/// One clickable area of a `/Link` annotation in page user space.
struct LinkArea {
    annot: u32,
    rect: Rect,
}

/// The clickable areas of the page's visible, indirect `/Link` annotations: one per
/// `/QuadPoints` quadrilateral when present (a link that wraps across lines), else its `/Rect`.
fn link_areas(doc: &Document, page: &Dict) -> Vec<LinkArea> {
    let Some(annots) = page.get("Annots").and_then(|o| doc.resolve(o).as_array()) else {
        return Vec::new();
    };
    let nums = |o: Option<&Object>| -> Vec<f64> {
        o.and_then(|o| doc.resolve(o).as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| doc.resolve(v).as_f64())
                    .filter(|v| v.is_finite())
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut out = Vec::new();
    for item in annots.iter().take(4096) {
        let Some(num) = item.as_ref() else { continue };
        let Some(a) = doc.get(num).and_then(|o| o.as_dict()) else {
            continue;
        };
        if a.name("Subtype") != Some(b"Link") {
            continue;
        }
        let flags = a
            .get("F")
            .and_then(|o| doc.resolve(o).as_i64())
            .unwrap_or(0);
        if flags & 2 != 0 {
            continue;
        }
        let quads = nums(a.get("QuadPoints"));
        let before = out.len();
        if quads.len() >= 8 && quads.len() % 8 == 0 {
            for q in quads.as_chunks::<8>().0.iter().take(256) {
                let xs = [q[0], q[2], q[4], q[6]];
                let ys = [q[1], q[3], q[5], q[7]];
                let rect = Rect::new(
                    xs.iter().copied().fold(f64::INFINITY, f64::min),
                    ys.iter().copied().fold(f64::INFINITY, f64::min),
                    xs.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                    ys.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                );
                if rect.area() > 0.0 {
                    out.push(LinkArea { annot: num, rect });
                }
            }
        }
        if out.len() == before {
            let r = nums(a.get("Rect"));
            if r.len() == 4 {
                let rect = Rect::new(
                    r[0].min(r[2]),
                    r[1].min(r[3]),
                    r[0].max(r[2]),
                    r[1].max(r[3]),
                );
                if rect.area() > 0.0 {
                    out.push(LinkArea { annot: num, rect });
                }
            }
        }
    }
    out
}

/// The link whose area holds the centre of `bbox`; the smallest area wins when links overlap.
fn link_at(links: &[LinkArea], bbox: &Rect) -> Option<u32> {
    if links.is_empty() {
        return None;
    }
    let cx = (bbox.x0 + bbox.x1) / 2.0;
    let cy = (bbox.y0 + bbox.y1) / 2.0;
    const SLACK: f64 = 1.0;
    links
        .iter()
        .filter(|l| {
            cx >= l.rect.x0 - SLACK
                && cx <= l.rect.x1 + SLACK
                && cy >= l.rect.y0 - SLACK
                && cy <= l.rect.y1 + SLACK
        })
        .min_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
        .map(|l| l.annot)
}

/// Transform the image unit square `[0,0]..[1,1]` through `ctm` to user space.
fn image_bbox_from_ctm(ctm: [f64; 6]) -> Option<Rect> {
    let corners = [
        (ctm[4], ctm[5]),
        (ctm[0] + ctm[4], ctm[1] + ctm[5]),
        (ctm[2] + ctm[4], ctm[3] + ctm[5]),
        (ctm[0] + ctm[2] + ctm[4], ctm[1] + ctm[3] + ctm[5]),
    ];
    let mut x0 = f64::INFINITY;
    let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY;
    let mut y1 = f64::NEG_INFINITY;
    for (x, y) in corners {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    Some(Rect::new(x0, y0, x1, y1))
}

/// Images drawn with `Do` on a page, in content order, with user-space bounding boxes computed
/// by transforming the unit square `[0,0]..[1,1]` through the active graphics-state CTM.
pub fn extract_images(doc: &Document, page_index: u32) -> Result<Vec<ImageBlock>, Error> {
    let pages = doc.pages();
    let Some(page_num) = pages.get(page_index as usize).copied() else {
        return Err(Error::State(format!("no page {page_index}")));
    };
    let Some(page) = doc.get(page_num).and_then(|o| o.as_dict()) else {
        return Ok(Vec::new());
    };
    let page_box = page_media_box(doc, page);
    let Some(xobjects) = page_resources(doc, page)
        .and_then(|r| r.get("XObject"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    else {
        return Ok(Vec::new());
    };
    let raw = pagetree_pdfobj::edit::page_content(doc, page_index).map_err(|e| Error::Parse {
        offset: 0,
        message: e.to_string(),
    })?;
    let mut ctm = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut ctm_stack: Vec<[f64; 6]> = Vec::new();
    let mut out = Vec::new();
    for op in content::parse(&raw) {
        match op.op.as_slice() {
            b"q" => {
                if ctm_stack.len() < 256 {
                    ctm_stack.push(ctm);
                }
            }
            b"Q" => {
                if let Some(prev) = ctm_stack.pop() {
                    ctm = prev;
                }
            }
            b"cm" => {
                let n = nums(&op);
                if n.len() == 6 {
                    ctm = mat_mul([n[0], n[1], n[2], n[3], n[4], n[5]], ctm);
                }
            }
            b"Do" => {
                let Some(Object::Name(n)) = op.args.first() else {
                    continue;
                };
                let Some(entry) = xobjects.get(std::str::from_utf8(n).unwrap_or("")) else {
                    continue;
                };
                let object = entry.as_ref();
                let is_image = doc
                    .resolve(entry)
                    .as_stream()
                    .is_some_and(|s| s.dict.name("Subtype") == Some(b"Image"));
                if is_image {
                    let bbox = image_bbox_from_ctm(ctm).unwrap_or(page_box);
                    out.push(ImageBlock {
                        bbox,
                        object,
                        mcid: None,
                    });
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Form fields from the catalog's AcroForm, flattened.
pub fn form_fields(doc: &Document) -> Vec<pagetree_core::ir::FormField> {
    use pagetree_core::ir::{FieldType, FormField};
    let mut out = Vec::new();
    let Some(form) = doc
        .catalog()
        .get("AcroForm")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    else {
        return out;
    };
    let Some(fields) = form
        .get("Fields")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
    else {
        return out;
    };
    fn walk(doc: &Document, arr: &[Object], prefix: &str, out: &mut Vec<FormField>, depth: usize) {
        if depth > 16 {
            return;
        }
        for item in arr {
            let Some(num) = item.as_ref() else { continue };
            let Some(d) = doc.get(num).and_then(|o| o.as_dict()) else {
                continue;
            };
            let name = d
                .get("T")
                .and_then(|o| o.as_string())
                .map(|s| String::from_utf8_lossy(s).into_owned())
                .unwrap_or_default();
            let full = if prefix.is_empty() {
                name.clone()
            } else if name.is_empty() {
                prefix.to_string()
            } else {
                format!("{prefix}.{name}")
            };
            if let Some(kids) = d
                .get("Kids")
                .map(|o| doc.resolve(o))
                .and_then(|o| o.as_array())
                && d.get("FT").is_none()
            {
                walk(doc, kids, &full, out, depth + 1);
                continue;
            }
            let ft = d.name("FT").unwrap_or(b"");
            let field_type = match ft {
                b"Tx" => FieldType::Text,
                b"Btn" => FieldType::CheckBox,
                b"Ch" => FieldType::Choice,
                b"Sig" => FieldType::Signature,
                _ => FieldType::Unknown,
            };
            let rect = d
                .get("Rect")
                .map(|o| doc.resolve(o))
                .and_then(|o| o.as_array())
                .and_then(|a| {
                    let v: Vec<f64> = a
                        .iter()
                        .filter_map(|o| match o {
                            Object::Int(i) => Some(*i as f64),
                            Object::Real(r) => Some(*r),
                            _ => None,
                        })
                        .collect();
                    (v.len() == 4).then(|| Rect::new(v[0], v[1], v[2], v[3]))
                });
            let flags = d
                .get("Ff")
                .map(|o| doc.resolve(o))
                .and_then(|o| o.as_i64())
                .unwrap_or(0);
            out.push(FormField {
                object: num,
                name: full,
                field_type,
                tooltip: d
                    .get("TU")
                    .and_then(|o| o.as_string())
                    .map(|s| String::from_utf8_lossy(s).into_owned()),
                label: None,
                required: flags & (1 << 1) != 0,
                read_only: flags & 1 != 0,
                tab_index: d
                    .get("Tab")
                    .map(|o| doc.resolve(o))
                    .and_then(|o| o.as_i64())
                    .map(|v| v as u32),
                page: None,
                bbox: rect,
            });
        }
    }
    walk(doc, fields, "", &mut out, 0);
    out
}

/// Text per marked-content sequence on a page: the ground truth for a tagged original.
pub fn mcid_texts(doc: &Document, page_index: u32) -> Result<Vec<(u32, String)>, Error> {
    let pages = doc.pages();
    let Some(page_num) = pages.get(page_index as usize).copied() else {
        return Err(Error::State(format!("no page {page_index}")));
    };
    let Some(page) = doc.get(page_num).and_then(|o| o.as_dict()) else {
        return Err(Error::State(format!("page {page_index} is not a dict")));
    };
    let fonts = font_map(doc, page);
    let raw = pagetree_pdfobj::edit::page_content(doc, page_index).map_err(|e| Error::Parse {
        offset: 0,
        message: e.to_string(),
    })?;
    let ops = content::parse(&raw);
    let mut out: Vec<(u32, String)> = Vec::new();
    let mut frames: Vec<(Option<u32>, String)> = Vec::new();
    let mut font_name: Vec<u8> = Vec::new();
    let mut font_stack: Vec<Vec<u8>> = Vec::new();
    for op in &ops {
        if op.is("q") {
            if font_stack.len() < 256 {
                font_stack.push(font_name.clone());
            }
            continue;
        }
        if op.is("Q") {
            if let Some(prev) = font_stack.pop() {
                font_name = prev;
            }
            continue;
        }
        if op.is("BDC") || op.is("BMC") {
            let mcid = op
                .args
                .get(1)
                .and_then(|o| o.as_dict())
                .and_then(|d| d.get("MCID"))
                .and_then(|o| o.as_i64())
                .map(|v| v as u32);
            frames.push((mcid, String::new()));
            continue;
        }
        if op.is("EMC") {
            if let Some((Some(m), s)) = frames.pop()
                && !s.is_empty()
            {
                out.push((m, s));
            }
            continue;
        }
        if op.is("Tf") {
            if let Some(Object::Name(n)) = op.args.first() {
                font_name = n.clone();
            }
            continue;
        }
        let is_text = op.is("Tj") || op.is("TJ") || op.is("'") || op.is("\"");
        if !is_text {
            continue;
        }
        let Some((Some(_), buf)) = frames.last_mut() else {
            continue;
        };
        if op.is("TJ") {
            if let Some(Object::Array(items)) = op.args.first() {
                let (t, _, _, _) = decode_tj_measured(fonts.get(&font_name), items);
                buf.push_str(&t);
            }
        } else if let Some(b) = text_of(op) {
            buf.push_str(&decode(fonts.get(&font_name), b));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pagetree_pdfobj::Stream;
    use std::collections::BTreeMap;

    fn doc_with_font(font: Dict, content: &[u8]) -> Document {
        let mut doc = Document {
            version: "1.7".into(),
            ..Default::default()
        };
        let mut objects = BTreeMap::new();
        let mut catalog = Dict::new();
        catalog.set("Type", Object::Name(b"Catalog".to_vec()));
        catalog.set("Pages", Object::Ref(2));
        objects.insert(1, Object::Dict(catalog));
        let mut pages = Dict::new();
        pages.set("Type", Object::Name(b"Pages".to_vec()));
        pages.set("Kids", Object::Array(vec![Object::Ref(3)]));
        pages.set("Count", Object::Int(1));
        objects.insert(2, Object::Dict(pages));
        let mut page = Dict::new();
        page.set("Type", Object::Name(b"Page".to_vec()));
        page.set("Parent", Object::Ref(2));
        page.set(
            "MediaBox",
            Object::Array(vec![0.into(), 0.into(), 612.into(), 792.into()]),
        );
        page.set("Contents", Object::Ref(4));
        let mut fonts = Dict::new();
        fonts.set("F1", Object::Ref(5));
        let mut resources = Dict::new();
        resources.set("Font", Object::Dict(fonts));
        page.set("Resources", Object::Dict(resources));
        objects.insert(3, Object::Dict(page));
        let mut content_dict = Dict::new();
        content_dict.set("Length", Object::Int(content.len() as i64));
        objects.insert(
            4,
            Object::Stream(Stream {
                dict: content_dict,
                data: content.to_vec(),
            }),
        );
        objects.insert(5, Object::Dict(font));
        doc.objects = objects;
        doc.next_num = 6;
        doc.trailer.set("Root", Object::Ref(1));
        doc
    }

    fn fixed_width_font() -> Dict {
        let mut font = Dict::new();
        font.set("Type", Object::Name(b"Font".to_vec()));
        font.set("Subtype", Object::Name(b"Type1".to_vec()));
        font.set("BaseFont", Object::Name(b"Helvetica".to_vec()));
        font.set("FirstChar", Object::Int(65));
        font.set("Widths", Object::Array(vec![Object::Int(500); 26]));
        font
    }

    #[test]
    fn glyph_level_ops_coalesce_into_one_run() {
        let doc = doc_with_font(
            fixed_width_font(),
            b"BT /F1 10 Tf 100 700 Td (A) Tj (B) Tj (C) Tj ET",
        );
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].text, "ABC");
        assert_eq!(runs[0].source_count, 3);
        assert_eq!(runs[0].source_index, 0);
        assert_eq!(runs[0].mcid, Some(0));
        // 500 em-units per glyph at 10pt: 5, 5, 5.
        assert!((runs[0].advance - 15.0).abs() < 1e-9, "{}", runs[0].advance);
        assert!((runs[0].bbox.x0 - 100.0).abs() < 1e-9);
        assert!((runs[0].bbox.x1 - 115.0).abs() < 1e-9);
    }

    #[test]
    fn small_td_moves_do_not_break_a_run() {
        let doc = doc_with_font(
            fixed_width_font(),
            b"BT /F1 10 Tf 100 700 Td (A) Tj 5 0 Td (B) Tj 5 0 Td (C) Tj ET",
        );
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].text, "ABC");
        assert_eq!(runs[0].source_count, 3);
        assert!((runs[0].advance - 15.0).abs() < 1e-9, "{}", runs[0].advance);
    }

    #[test]
    fn small_tm_moves_do_not_break_a_run() {
        let doc = doc_with_font(
            fixed_width_font(),
            b"BT /F1 10 Tf 1 0 0 1 100 700 Tm (A) Tj 1 0 0 1 105 699.5 Tm (B) Tj 1 0 0 1 110 699 Tm (C) Tj ET",
        );
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].text, "ABC");
        assert_eq!(runs[0].source_count, 3);
        assert!((runs[0].origin.y - 700.0).abs() < 1e-9);
    }

    #[test]
    fn a_baseline_shift_beyond_tolerance_breaks_a_run() {
        let doc = doc_with_font(
            fixed_width_font(),
            b"BT /F1 10 Tf 1 0 0 1 100 700 Tm (A) Tj 1 0 0 1 105 697 Tm (B) Tj ET",
        );
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].text, "A");
        assert_eq!(runs[1].text, "B");
        assert_eq!(runs[1].source_count, 1);
    }

    #[test]
    fn new_baseline_starts_a_new_run() {
        let doc = doc_with_font(
            fixed_width_font(),
            b"BT /F1 10 Tf 100 700 Td (A) Tj 0 -20 Td (B) Tj ET",
        );
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].text, "A");
        assert_eq!(runs[0].source_count, 1);
        assert_eq!(runs[0].mcid, Some(0));
        assert_eq!(runs[1].text, "B");
        assert_eq!(runs[1].source_count, 1);
        assert_eq!(runs[1].source_index, 1);
        assert_eq!(runs[1].mcid, Some(1));
        assert!((runs[1].origin.y - 680.0).abs() < 1e-9);
    }

    #[test]
    fn a_far_origin_starts_a_new_run() {
        let doc = doc_with_font(
            fixed_width_font(),
            b"BT /F1 10 Tf 100 700 Td (A) Tj 50 0 Td (B) Tj ET",
        );
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].text, "A");
        assert_eq!(runs[1].text, "B");
        assert_eq!(runs[1].source_count, 1);
    }

    #[test]
    fn simple_font_widths_drive_advance() {
        let mut font = Dict::new();
        font.set("Type", Object::Name(b"Font".to_vec()));
        font.set("Subtype", Object::Name(b"Type1".to_vec()));
        font.set("BaseFont", Object::Name(b"Helvetica".to_vec()));
        font.set("FirstChar", Object::Int(65));
        font.set(
            "Widths",
            Object::Array(vec![Object::Int(600), Object::Int(700)]),
        );
        let mut descriptor = Dict::new();
        descriptor.set("Type", Object::Name(b"FontDescriptor".to_vec()));
        descriptor.set("MissingWidth", Object::Int(250));
        font.set("FontDescriptor", Object::Dict(descriptor));
        let doc = doc_with_font(font, b"BT /F1 10 Tf 100 700 Td (ABC) Tj ET");
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].text, "ABC");
        // A=600, B=700, C=MissingWidth 250, at 10pt: 15.5 user-space units.
        assert!((runs[0].advance - 15.5).abs() < 1e-9, "{}", runs[0].advance);
        assert!((runs[0].bbox.x1 - 115.5).abs() < 1e-9);
    }

    #[test]
    fn type0_widths_drive_advance() {
        let mut cid_font = Dict::new();
        cid_font.set("Type", Object::Name(b"Font".to_vec()));
        cid_font.set("Subtype", Object::Name(b"CIDFontType2".to_vec()));
        cid_font.set("DW", Object::Int(1000));
        cid_font.set(
            "W",
            Object::Array(vec![
                Object::Int(65),
                Object::Array(vec![Object::Int(500), Object::Int(600)]),
                Object::Int(67),
                Object::Int(68),
                Object::Int(700),
            ]),
        );
        let mut font = Dict::new();
        font.set("Type", Object::Name(b"Font".to_vec()));
        font.set("Subtype", Object::Name(b"Type0".to_vec()));
        font.set("BaseFont", Object::Name(b"Test".to_vec()));
        font.set("Encoding", Object::Name(b"Identity-H".to_vec()));
        font.set(
            "DescendantFonts",
            Object::Array(vec![Object::Dict(cid_font)]),
        );
        let doc = doc_with_font(font, b"BT /F1 10 Tf 200 700 Td <0041004200430044> Tj ET");
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 1);
        // CIDs 65,66 = 500,600; 67,68 = 700; at 10pt: 5 + 6 + 7 + 7 = 25 units.
        assert!((runs[0].advance - 25.0).abs() < 1e-9, "{}", runs[0].advance);
        assert!((runs[0].bbox.x1 - 225.0).abs() < 1e-9);
    }

    #[test]
    fn ctm_stack_transforms_coordinates_and_scale() {
        let doc = doc_with_font(
            fixed_width_font(),
            b"q 1 0 0 -1 0 1008 cm q 1 0 0 1 100 50 cm BT /F1 10 Tf 1 0 0 -1 0 8 Tm (AB) Tj ET Q BT /F1 10 Tf 1 0 0 -1 10 20 Tm (CD) Tj ET Q",
        );
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].text, "AB");
        assert!((runs[0].origin.x - 100.0).abs() < 1e-6);
        assert!((runs[0].origin.y - 950.0).abs() < 1e-6);
        assert!((runs[0].font_size - 10.0).abs() < 1e-6);
        assert_eq!(runs[1].text, "CD");
        assert!((runs[1].origin.x - 10.0).abs() < 1e-6);
        assert!((runs[1].origin.y - 988.0).abs() < 1e-6);
    }

    #[test]
    fn tj_large_negative_kerning_inserts_word_space() {
        let doc = doc_with_font(
            fixed_width_font(),
            b"BT /F1 10 Tf 100 700 Td [(Hello) -250 (World) -20 (s)] TJ ET",
        );
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].text, "Hello Worlds");
        assert_eq!(runs[0].source_count, 1);
    }

    #[test]
    fn coalesced_word_gap_inserts_space_and_keeps_source_count() {
        let doc = doc_with_font(
            fixed_width_font(),
            b"BT /F1 10 Tf 100 700 Td (A) Tj 7.5 0 Td (B) Tj ET",
        );
        // A advance = 5.0; next x = 107.5 -> dx = 2.5 = 0.25 * size -> space inserted.
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].text, "A B");
        assert_eq!(runs[0].source_count, 2);
    }

    #[test]
    fn encoding_differences_and_font_style() {
        let mut font = fixed_width_font();
        font.set(
            "BaseFont",
            Object::Name(b"ABCDEF+Helvetica-BoldOblique".to_vec()),
        );
        let mut enc = Dict::new();
        enc.set("BaseEncoding", Object::Name(b"WinAnsiEncoding".to_vec()));
        enc.set(
            "Differences",
            Object::Array(vec![
                Object::Int(1),
                Object::Name(b"bullet".to_vec()),
                Object::Name(b"endash".to_vec()),
            ]),
        );
        font.set("Encoding", Object::Dict(enc));
        let doc = doc_with_font(font, b"BT /F1 12 Tf 72 700 Td <0102> Tj ET");
        let runs = extract(&doc, 0).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].text, "•–");
        assert!(runs[0].bold);
        assert!(runs[0].italic);
    }

    #[test]
    fn page_crop_box_inherits_and_falls_back_to_media_box() {
        let mut doc = doc_with_font(fixed_width_font(), b"");
        // No CropBox -> falls back to MediaBox [0, 0, 612, 792].
        assert_eq!(
            page_crop_box(&doc, 0),
            Some(Rect::new(0.0, 0.0, 612.0, 792.0))
        );
        assert_eq!(page_crop_box(&doc, 1), None);

        // Inherited CropBox on /Pages (obj 2).
        if let Some(Object::Dict(pages)) = doc.objects.get_mut(&2) {
            pages.set(
                "CropBox",
                Object::Array(vec![10.into(), 20.into(), 600.into(), 780.into()]),
            );
        }
        assert_eq!(
            page_crop_box(&doc, 0),
            Some(Rect::new(10.0, 20.0, 600.0, 780.0))
        );

        // Page-level CropBox overrides inherited CropBox and intersects MediaBox.
        if let Some(Object::Dict(page)) = doc.objects.get_mut(&3) {
            page.set(
                "CropBox",
                Object::Array(vec![0.into(), 0.into(), 612.into(), 792.into()]),
            );
            page.set(
                "MediaBox",
                Object::Array(vec![0.into(), 0.into(), 612.into(), 950.into()]),
            );
        }
        assert_eq!(
            page_crop_box(&doc, 0),
            Some(Rect::new(0.0, 0.0, 612.0, 792.0))
        );
    }

    #[test]
    fn extract_images_computes_real_ctm_bboxes_in_do_order() {
        let mut doc = doc_with_font(
            fixed_width_font(),
            b"q 200 0 0 100 50 600 cm /Im1 Do Q q 0 120 -80 0 300 400 cm /Im2 Do Q",
        );
        // Attach two Image XObjects to page resources.
        let mut im_dict = Dict::new();
        im_dict.set("Type", Object::Name(b"XObject".to_vec()));
        im_dict.set("Subtype", Object::Name(b"Image".to_vec()));
        im_dict.set("Width", Object::Int(10));
        im_dict.set("Height", Object::Int(10));
        doc.objects.insert(
            6,
            Object::Stream(Stream {
                dict: im_dict.clone(),
                data: vec![0; 10],
            }),
        );
        doc.objects.insert(
            7,
            Object::Stream(Stream {
                dict: im_dict,
                data: vec![0; 10],
            }),
        );
        doc.next_num = 8;
        let mut xobjs = Dict::new();
        xobjs.set("Im1", Object::Ref(6));
        xobjs.set("Im2", Object::Ref(7));
        if let Some(Object::Dict(page)) = doc.objects.get_mut(&3)
            && let Some(Object::Dict(res)) = page.get_mut("Resources")
        {
            res.set("XObject", Object::Dict(xobjs));
        }

        let imgs = extract_images(&doc, 0).unwrap();
        assert_eq!(imgs.len(), 2);
        assert_eq!(imgs[0].object, Some(6));
        assert!((imgs[0].bbox.x0 - 50.0).abs() < 1e-6);
        assert!((imgs[0].bbox.y0 - 600.0).abs() < 1e-6);
        assert!((imgs[0].bbox.x1 - 250.0).abs() < 1e-6);
        assert!((imgs[0].bbox.y1 - 700.0).abs() < 1e-6);

        // Rotated 90 deg: (0,0)->(300,400), (1,0)->(300,520), (0,1)->(220,400), (1,1)->(220,520)
        assert_eq!(imgs[1].object, Some(7));
        assert!((imgs[1].bbox.x0 - 220.0).abs() < 1e-6);
        assert!((imgs[1].bbox.y0 - 400.0).abs() < 1e-6);
        assert!((imgs[1].bbox.x1 - 300.0).abs() < 1e-6);
        assert!((imgs[1].bbox.y1 - 520.0).abs() < 1e-6);
    }
}

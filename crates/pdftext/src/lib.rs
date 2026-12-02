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
    /// Type0 `/Encoding` CMap when embedded (character code -> CID).
    cid_map: Option<CMap>,
    widths: FontWidths,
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

fn font_map(doc: &Document, page: &Dict) -> HashMap<Vec<u8>, FontInfo> {
    let mut out = HashMap::new();
    let Some(res) = page
        .get("Resources")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    else {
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
        let encoding = if two_byte {
            None
        } else {
            fd.get("Encoding")
                .map(|o| doc.resolve(o))
                .and_then(|e| match e {
                    Object::Name(n) => encoding::base_encoding(n),
                    Object::Dict(d) => d.name("BaseEncoding").and_then(encoding::base_encoding),
                    _ => None,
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
        out.insert(
            name.clone(),
            FontInfo {
                two_byte,
                to_unicode,
                encoding,
                cid_map,
                widths,
            },
        );
    }
    out
}

/// Decode one shown string and return its text and glyph advance in em units
/// (sum of character widths / 1000).
fn decode_measured(font: Option<&FontInfo>, bytes: &[u8]) -> (String, f64) {
    let Some(font) = font else {
        let text = bytes.iter().map(|&b| b as char).collect();
        return (text, bytes.len() as f64 * 0.5);
    };
    let mut s = String::new();
    let mut em = 0.0f64;
    if font.two_byte {
        for (code, nbytes) in font.codes(bytes) {
            em += font.width(code, nbytes) / 1000.0;
            if let Some(t) = font.to_unicode.as_ref().and_then(|c| c.bf.get(&code)) {
                s.push_str(t);
            } else {
                s.push('\u{fffd}');
            }
        }
    } else {
        for &b in bytes {
            em += font.width(u32::from(b), 1) / 1000.0;
            if let Some(t) = font
                .to_unicode
                .as_ref()
                .and_then(|c| c.bf.get(&u32::from(b)))
            {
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
    (s, em)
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
    let raw = pagetree_pdfobj::edit::page_content(doc, page_index).map_err(|e| Error::Parse {
        offset: 0,
        message: e.to_string(),
    })?;
    let ops = content::parse(&raw);
    let mut runs: Vec<TextRun> = Vec::new();
    let mut font_name: Vec<u8> = Vec::new();
    let mut font_size = 12.0f64;
    let mut tm = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut tlm = tm;
    let mut leading = 0.0f64;
    // State of the run a further text operation could extend.
    let mut run_open = false;
    let mut run_font: Vec<u8> = Vec::new();
    let mut run_size = 0.0f64;
    let mut run_baseline = 0.0f64;
    let mut last_end_x = 0.0f64;
    for op in &ops {
        match op.op.as_slice() {
            b"Tf" => {
                if let Some(Object::Name(n)) = op.args.first() {
                    font_name = n.clone();
                }
                if let Some(v) = nums(op).first() {
                    font_size = *v;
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
                        leading = -n[1];
                    }
                }
            }
            b"T*" => {
                tlm = translate(tlm, 0.0, -leading);
                tm = tlm;
            }
            b"TL" => {
                if let Some(v) = nums(op).first() {
                    leading = *v;
                }
            }
            b"BT" => {
                tm = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
                tlm = tm;
            }
            b"'" => {
                tlm = translate(tlm, 0.0, -leading);
                tm = tlm;
            }
            b"\"" => {
                tlm = translate(tlm, 0.0, -leading);
                tm = tlm;
            }
            _ => {}
        }
        let is_text = op.is("Tj") || op.is("TJ") || op.is("'") || op.is("\"");
        if !is_text {
            // A run is one marked-content sequence: marked-content operators inside it would
            // have to be nested, so they end it.
            if op.is("BDC") || op.is("BMC") || op.is("EMC") {
                run_open = false;
            }
            continue;
        }
        let mut text = String::new();
        let mut em_advance = 0.0f64;
        if op.is("TJ") {
            if let Some(Object::Array(items)) = op.args.first() {
                for it in items {
                    match it {
                        Object::String(b) => {
                            let (t, em) = decode_measured(fonts.get(&font_name), b);
                            text.push_str(&t);
                            em_advance += em;
                        }
                        Object::Int(_) | Object::Real(_) => {
                            em_advance -= it.as_f64().unwrap_or(0.0) / 1000.0;
                        }
                        _ => {}
                    }
                }
            }
        } else if let Some(b) = text_of(op) {
            let (t, em) = decode_measured(fonts.get(&font_name), b);
            text = t;
            em_advance = em;
        }
        let scale = (tm[0] * tm[0] + tm[1] * tm[1]).sqrt().max(0.0001);
        let size = (font_size * scale).max(0.1);
        let advance = (em_advance * font_size * scale).max(0.0);
        let x = tm[4];
        let y = tm[5];
        let bbox = Rect::new(x, y - size * 0.2, x + advance, y + size * 0.8);
        let continues = run_open
            && font_name == run_font
            && (size - run_size).abs() <= 0.01
            && (y - run_baseline).abs() <= 0.2 * size
            && (x - last_end_x).abs() <= 0.25 * size;
        if continues && let Some(run) = runs.last_mut() {
            run.text.push_str(&text);
            run.advance += advance;
            run.bbox = run.bbox.union(&bbox);
            run.source_count += 1;
        } else {
            let ordinal = runs.len() as u32;
            runs.push(TextRun {
                text,
                bbox,
                origin: Point { x, y },
                font_name: String::from_utf8_lossy(&font_name).into_owned(),
                font_size: size,
                bold: false,
                italic: false,
                color: [0.0, 0.0, 0.0],
                mcid: Some(ordinal),
                advance,
                source_index: ordinal,
                source_count: 1,
            });
            run_font = font_name.clone();
            run_size = size;
            run_baseline = y;
            run_open = true;
        }
        last_end_x = x + advance * tm[0] / scale;
        // Advance along the text x-axis.
        tm[4] = last_end_x;
        tm[5] = y + advance * tm[1] / scale;
    }
    Ok(runs)
}

/// Images drawn with `Do` on a page, in content order. The bbox is the page box until the
/// layout engine refines it (M2).
pub fn extract_images(doc: &Document, page_index: u32) -> Result<Vec<ImageBlock>, Error> {
    let pages = doc.pages();
    let Some(page_num) = pages.get(page_index as usize).copied() else {
        return Err(Error::State(format!("no page {page_index}")));
    };
    let Some(page) = doc.get(page_num).and_then(|o| o.as_dict()) else {
        return Ok(Vec::new());
    };
    let page_box = page
        .get("MediaBox")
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
        })
        .unwrap_or(Rect::new(0.0, 0.0, 612.0, 792.0));
    let Some(xobjects) = page
        .get("Resources")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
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
    let mut out = Vec::new();
    for op in content::parse(&raw) {
        if !op.is("Do") {
            continue;
        }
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
            out.push(ImageBlock {
                bbox: page_box,
                object,
                mcid: None,
            });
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
    for op in &ops {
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
                for it in items {
                    if let Object::String(b) = it {
                        buf.push_str(&decode(fonts.get(&font_name), b));
                    }
                }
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
}

//! Text extraction: content-stream order, positions, font size and Unicode.

use pagetree_core::Error;
use pagetree_core::ir::{ImageBlock, Point, Rect, TextRun};
use pagetree_pdfobj::content::{self, Op};
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::fonts::cmap::CMap;
use pagetree_pdfobj::fonts::encoding;
use pagetree_pdfobj::{Dict, Object, filters};
use std::collections::HashMap;

#[derive(Clone, Debug)]
struct FontInfo {
    two_byte: bool,
    to_unicode: Option<CMap>,
    encoding: Option<&'static [&'static str; 256]>,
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
        out.insert(
            name.clone(),
            FontInfo {
                two_byte,
                to_unicode,
                encoding,
            },
        );
    }
    out
}

fn decode(font: Option<&FontInfo>, bytes: &[u8]) -> String {
    let Some(font) = font else {
        return bytes.iter().map(|&b| b as char).collect();
    };
    let mut s = String::new();
    if font.two_byte {
        let codes = match &font.to_unicode {
            Some(c) => c.codes(bytes),
            None => bytes
                .chunks(2)
                .map(|c| {
                    let v = if c.len() == 2 {
                        u32::from(c[0]) << 8 | u32::from(c[1])
                    } else {
                        u32::from(c[0])
                    };
                    (v, c.len())
                })
                .collect(),
        };
        for (code, _) in codes {
            if let Some(t) = font.to_unicode.as_ref().and_then(|c| c.bf.get(&code)) {
                s.push_str(t);
            } else {
                s.push('\u{fffd}');
            }
        }
    } else {
        for &b in bytes {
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
    s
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

/// All text runs on a page, in content-stream order. `source_index` equals the index of the
/// text-showing operation, which is also the MCID Pagetree writes for it.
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
    let mut runs = Vec::new();
    let mut font_name: Vec<u8> = Vec::new();
    let mut font_size = 12.0f64;
    let mut tm = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut tlm = tm;
    let mut leading = 0.0f64;
    let mut source_index = 0u32;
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
            continue;
        }
        let mut text = String::new();
        if op.is("TJ") {
            if let Some(Object::Array(items)) = op.args.first() {
                for it in items {
                    if let Object::String(b) = it {
                        text.push_str(&decode(fonts.get(&font_name), b));
                    }
                }
            }
        } else if let Some(b) = text_of(op) {
            text = decode(fonts.get(&font_name), b);
        }
        if text.is_empty() {
            source_index += 1;
            continue;
        }
        let scale = (tm[0] * tm[0] + tm[1] * tm[1]).sqrt().max(0.0001);
        let size = (font_size * scale).max(0.1);
        let width = text.chars().count() as f64 * size * 0.5;
        let x = tm[4];
        let y = tm[5];
        runs.push(TextRun {
            text,
            bbox: Rect::new(x, y - size * 0.2, x + width, y + size * 0.8),
            origin: Point { x, y },
            font_name: String::from_utf8_lossy(&font_name).into_owned(),
            font_size: size,
            bold: false,
            italic: false,
            color: [0.0, 0.0, 0.0],
            mcid: Some(source_index),
            advance: width,
            source_index,
        });
        source_index += 1;
        // Advance along the text x-axis.
        tm[4] += width * tm[0] / scale;
        tm[5] += width * tm[1] / scale;
    }
    Ok(runs)
}

/// Number of text-showing operations on a page. This is the MCID space Pagetree writes.
pub fn text_op_count(doc: &Document, page_index: u32) -> Result<u32, Error> {
    let raw = pagetree_pdfobj::edit::page_content(doc, page_index).map_err(|e| Error::Parse {
        offset: 0,
        message: e.to_string(),
    })?;
    let n = content::parse(&raw)
        .iter()
        .filter(|op| op.is("Tj") || op.is("TJ") || op.is("'") || op.is("\""))
        .count();
    Ok(n as u32)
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

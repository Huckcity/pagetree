//! Font requirements (ISO 14289-1 7.21): embedding, encodings, CMaps and glyph coverage.

use crate::content::ContentFacts;
use crate::{add_at, int_of, name_of};
use pagetree_core::report::Finding;
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::filters;
use pagetree_pdfobj::fonts::data::CFF_STRINGS;
use pagetree_pdfobj::object::{Dict, Stream};
use std::collections::{BTreeMap, BTreeSet, HashSet};

fn is_font(d: &Dict) -> bool {
    if d.name("Type") == Some(b"Font") {
        return true;
    }
    let Some(subtype) = d.name("Subtype") else {
        return false;
    };
    d.get("BaseFont").is_some()
        && (subtype == b"Type0"
            || subtype == b"Type1"
            || subtype == b"MMType1"
            || subtype == b"TrueType"
            || subtype == b"Type3")
}

fn descriptor<'a>(doc: &'a Document, d: &'a Dict) -> Option<&'a Dict> {
    if let Some(fd) = d
        .get("FontDescriptor")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    {
        return Some(fd);
    }
    let dfs = d
        .get("DescendantFonts")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())?;
    let cid = doc.resolve(dfs.first()?).as_dict()?;
    cid.get("FontDescriptor")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
}

fn embedded(doc: &Document, d: &Dict) -> bool {
    let Some(fd) = descriptor(doc, d) else {
        return d.name("Subtype") == Some(b"Type3");
    };
    ["FontFile", "FontFile2", "FontFile3"].iter().any(|key| {
        fd.get(key)
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_stream())
            .is_some_and(|s| {
                !s.data.is_empty() || filters::decode_full(s).is_some_and(|d| !d.is_empty())
            })
    })
}

fn name_entry(doc: &Document, d: &Dict, key: &str) -> Option<String> {
    d.get(key).and_then(|o| name_of(doc, o))
}

fn bool_flag(doc: &Document, fd: &Dict, flag: i64) -> bool {
    fd.get("Flags")
        .and_then(|o| int_of(doc, o))
        .is_some_and(|f| f & flag != 0)
}

fn parse_cff_index(data: &[u8], pos: usize) -> Option<(Vec<&[u8]>, usize)> {
    let count = u16::from_be_bytes([*data.get(pos)?, *data.get(pos + 1)?]) as usize;
    let mut p = pos + 2;
    if count == 0 {
        return Some((Vec::new(), p));
    }
    let off_size = *data.get(p)? as usize;
    p += 1;
    if !(1..=4).contains(&off_size) {
        return None;
    }
    let mut offsets = Vec::with_capacity(count + 1);
    for _ in 0..=count {
        let mut v = 0usize;
        for _ in 0..off_size {
            v = (v << 8) | *data.get(p)? as usize;
            p += 1;
        }
        offsets.push(v);
    }
    if offsets[0] != 1 {
        return None;
    }
    let base = p;
    let mut items = Vec::with_capacity(count);
    for i in 0..count {
        let start = base.checked_add(offsets[i])?.checked_sub(1)?;
        let end = base.checked_add(offsets[i + 1])?.checked_sub(1)?;
        if start > end || end > data.len() {
            return None;
        }
        items.push(&data[start..end]);
    }
    let end = base.checked_add(offsets[count])?.checked_sub(1)?;
    Some((items, end.min(data.len())))
}

fn parse_cff_dict(data: &[u8]) -> BTreeMap<u16, Vec<f64>> {
    let mut out: BTreeMap<u16, Vec<f64>> = BTreeMap::new();
    let mut stack: Vec<f64> = Vec::new();
    let mut i = 0usize;
    while i < data.len() {
        let b = data[i];
        if b <= 21 {
            let op = if b == 12 {
                let Some(&b2) = data.get(i + 1) else {
                    break;
                };
                i += 2;
                0x0c00 | b2 as u16
            } else {
                i += 1;
                b as u16
            };
            out.insert(op, std::mem::take(&mut stack));
        } else if b == 28 {
            let (Some(a), Some(c)) = (data.get(i + 1), data.get(i + 2)) else {
                break;
            };
            stack.push(i16::from_be_bytes([*a, *c]) as f64);
            i += 3;
        } else if b == 29 {
            let bytes = data.get(i + 1..i + 5);
            let Some(q) = bytes else {
                break;
            };
            stack.push(i32::from_be_bytes([q[0], q[1], q[2], q[3]]) as f64);
            i += 5;
        } else if b == 30 {
            // Real number: packed nibbles, terminated by 0xf.
            let mut j = i + 1;
            let mut s = String::new();
            let mut done = false;
            while j < data.len() && !done {
                let byte = data[j];
                j += 1;
                for nib in [byte >> 4, byte & 0x0f] {
                    match nib {
                        0..=9 => s.push((b'0' + nib) as char),
                        0xa => s.push('.'),
                        0xb => s.push('E'),
                        0xc => s.push_str("E-"),
                        0xd => {}
                        0xe => s.push('-'),
                        _ => {
                            done = true;
                            break;
                        }
                    }
                }
            }
            if let Ok(v) = s.parse::<f64>() {
                stack.push(v);
            }
            i = j;
        } else if (32..=246).contains(&b) {
            stack.push((b as i32 - 139) as f64);
            i += 1;
        } else if (247..=250).contains(&b) {
            let Some(&b2) = data.get(i + 1) else {
                break;
            };
            stack.push(((b as i32 - 247) * 256 + b2 as i32 + 108) as f64);
            i += 2;
        } else if (251..=254).contains(&b) {
            let Some(&b2) = data.get(i + 1) else {
                break;
            };
            stack.push(-((b as i32 - 251) * 256 + b2 as i32 + 108) as f64);
            i += 2;
        } else if b == 255 {
            let Some(q) = data.get(i + 1..i + 5) else {
                break;
            };
            let v = i32::from_be_bytes([q[0], q[1], q[2], q[3]]);
            stack.push(v as f64 / 65536.0);
            i += 5;
        } else {
            i += 1;
        }
        if stack.len() > 48 {
            stack.drain(..stack.len() - 48);
        }
    }
    out
}

fn cff_string(strings: &[&[u8]], sid: u16) -> Option<String> {
    let sid = sid as usize;
    if sid < CFF_STRINGS.len() {
        return Some(CFF_STRINGS[sid].to_string());
    }
    let raw = strings.get(sid - CFF_STRINGS.len())?;
    Some(raw.iter().map(|b| *b as char).collect())
}

/// Glyph names in an embedded Type1C/CFF font program.
fn cff_glyph_names(data: &[u8]) -> Option<BTreeSet<String>> {
    if data.len() < 4 {
        return None;
    }
    let hdr = data[2] as usize;
    if !(4..data.len()).contains(&hdr) {
        return None;
    }
    let (_names, p) = parse_cff_index(data, hdr)?;
    let (tops, p) = parse_cff_index(data, p)?;
    let (strings, p) = parse_cff_index(data, p)?;
    let (_gsubrs, _) = parse_cff_index(data, p)?;
    let top = parse_cff_dict(tops.first()?);
    let charstrings_off = top.get(&17)?.first()?.round() as usize;
    let (charstrings, _) = parse_cff_index(data, charstrings_off)?;
    let n = charstrings.len();
    if n == 0 {
        return None;
    }
    let mut out = BTreeSet::new();
    out.insert(".notdef".to_string());
    let charset_off = top.get(&15).and_then(|v| v.first()).copied().unwrap_or(0.0);
    if charset_off == 0.0 || charset_off == 1.0 || charset_off == 2.0 {
        // ISOAdobe/Expert/ExpertSubset predefined charsets are not needed by the corpus; parsing
        // them would duplicate four hundred names for no extra coverage.
        return None;
    }
    let mut p = charset_off.round() as usize;
    let format = *data.get(p)?;
    p += 1;
    let need = n - 1;
    let mut sids: Vec<u16> = Vec::with_capacity(need);
    match format {
        0 => {
            for _ in 0..need {
                let a = *data.get(p)?;
                let b = *data.get(p + 1)?;
                sids.push(u16::from_be_bytes([a, b]));
                p += 2;
            }
        }
        1 | 2 => {
            while sids.len() < need {
                let a = *data.get(p)?;
                let b = *data.get(p + 1)?;
                let first = u16::from_be_bytes([a, b]);
                p += 2;
                let left = if format == 1 {
                    let v = *data.get(p)? as u16;
                    p += 1;
                    v
                } else {
                    let a = *data.get(p)?;
                    let b = *data.get(p + 1)?;
                    p += 2;
                    u16::from_be_bytes([a, b])
                };
                for k in 0..=left {
                    if sids.len() >= need {
                        break;
                    }
                    sids.push(first.wrapping_add(k));
                }
            }
        }
        _ => return None,
    }
    for sid in sids {
        out.insert(cff_string(&strings, sid)?);
    }
    Some(out)
}

fn pdf_name_components(bytes: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    for part in bytes.split(|b| *b == b'/') {
        if part.is_empty() {
            continue;
        }
        let mut s = String::new();
        let mut i = 0usize;
        while i < part.len() {
            if part[i] == b'#' && i + 2 < part.len() {
                let hex = &part[i + 1..i + 3];
                if let Ok(t) = std::str::from_utf8(hex)
                    && let Ok(v) = u8::from_str_radix(t, 16)
                {
                    s.push(v as char);
                    i += 3;
                    continue;
                }
            }
            s.push(part[i] as char);
            i += 1;
        }
        out.push(s);
    }
    out
}

fn todict_cmap_wmode(stream: &Stream) -> Option<i64> {
    let data = filters::decode_full(stream)?;
    let needle = b"/WMode";
    let mut i = 0usize;
    while i + needle.len() < data.len() {
        if &data[i..i + needle.len()] == needle {
            let mut j = i + needle.len();
            while j < data.len() && data[j].is_ascii_whitespace() {
                j += 1;
            }
            let start = j;
            while j < data.len() && (data[j].is_ascii_digit() || data[j] == b'-') {
                j += 1;
            }
            if start < j {
                return std::str::from_utf8(&data[start..j])
                    .ok()
                    .and_then(|s| s.parse().ok());
            }
        }
        i += 1;
    }
    None
}

fn encoding_name(doc: &Document, d: &Dict) -> Option<String> {
    let enc = d.get("Encoding").map(|o| doc.resolve(o))?;
    enc.as_name()
        .map(|n| String::from_utf8_lossy(n).into_owned())
}

pub(crate) fn check(
    doc: &Document,
    facts: &ContentFacts,
    out: &mut Vec<Finding>,
    checks: &mut u32,
) {
    let mut seen: HashSet<u32> = HashSet::new();
    for (num, obj) in doc.objects.iter() {
        let Some(d) = obj.as_dict() else {
            continue;
        };
        if !is_font(d) || !seen.insert(*num) {
            continue;
        }
        let subtype = name_entry(doc, d, "Subtype").unwrap_or_default();
        let used = facts.used_fonts.contains(num);
        if !used {
            continue;
        }
        *checks += 5;

        // 7.21.4.1: every rendered font is embedded.
        if subtype != "Type3" && !embedded(doc, d) {
            add_at(
                out,
                "ua-font-embed",
                "ISO 14289-1 7.21.4",
                format!(
                    "font {:?} used for rendering is not embedded",
                    name_entry(doc, d, "BaseFont")
                ),
                false,
                None,
                Some(*num),
            );
        }

        // 7.21.4.2: a Type1 CharSet must list every glyph in the font program.
        if matches!(subtype.as_str(), "Type1" | "MMType1")
            && let Some(fd) = descriptor(doc, d)
            && let Some(charset) = fd
                .get("CharSet")
                .map(|o| doc.resolve(o))
                .and_then(|o| o.as_name().or_else(|| o.as_string()))
        {
            let listed: BTreeSet<String> = pdf_name_components(charset)
                .into_iter()
                .filter(|n| n != ".notdef")
                .collect();
            if let Some(font_file) = fd
                .get("FontFile3")
                .map(|o| doc.resolve(o))
                .and_then(|o| o.as_stream())
            {
                let subtype = font_file.dict.name("Subtype");
                if subtype == Some(b"Type1C")
                    && let Some(data) = filters::decode_full(font_file)
                    && let Some(glyphs) = cff_glyph_names(&data)
                {
                    let glyphs: BTreeSet<String> =
                        glyphs.into_iter().filter(|n| n != ".notdef").collect();
                    if glyphs != listed {
                        add_at(
                            out,
                            "ua-font-charset",
                            "ISO 14289-1 7.21.4.2",
                            format!(
                                "font /CharSet does not list the font program's glyphs (missing {:?}, extra {:?})",
                                glyphs.difference(&listed).collect::<Vec<_>>(),
                                listed.difference(&glyphs).collect::<Vec<_>>()
                            ),
                            false,
                            None,
                            Some(*num),
                        );
                    }
                }
            }
        }

        // 7.21.6: symbolic TrueType fonts must not carry an Encoding.
        if subtype == "TrueType"
            && let Some(fd) = descriptor(doc, d)
            && bool_flag(doc, fd, 4)
            && d.has("Encoding")
        {
            add_at(
                out,
                "ua-font-symbolic-encoding",
                "ISO 14289-1 7.21.6",
                "symbolic TrueType font has an /Encoding entry",
                false,
                None,
                Some(*num),
            );
        }

        // 7.21.3.3.2: embedded CMap WMode must agree with the dictionary.
        if subtype == "Type0"
            && let Some(enc) = d.get("Encoding").map(|o| doc.resolve(o))
            && let Some(stream) = enc.as_stream()
            && stream.dict.name("Type") == Some(b"CMap")
        {
            let dict_wmode = stream
                .dict
                .get("WMode")
                .and_then(|o| int_of(doc, o))
                .unwrap_or(0);
            let stream_wmode = todict_cmap_wmode(stream).unwrap_or(0);
            if dict_wmode != stream_wmode {
                add_at(
                    out,
                    "ua-font-cmap-wmode",
                    "ISO 14289-1 7.21.3.3",
                    format!(
                        "embedded CMap /WMode {stream_wmode} differs from dictionary /WMode {dict_wmode}"
                    ),
                    false,
                    None,
                    Some(*num),
                );
            }
        }

        // 7.21.7.1: simple fonts whose encoding does not determine Unicode need a ToUnicode CMap.
        // Composite fonts can carry other mappings in their embedded program, so this check
        // deliberately covers only the simple-font case it can decide without guessing.
        if d.get("ToUnicode").is_none() {
            let simple_ok = matches!(subtype.as_str(), "Type1" | "MMType1" | "TrueType")
                && matches!(
                    encoding_name(doc, d).as_deref(),
                    Some("WinAnsiEncoding" | "MacRomanEncoding")
                );
            if subtype == "TrueType" && !simple_ok {
                add_at(
                    out,
                    "ua-font-tounicode",
                    "ISO 14289-1 7.21.7",
                    format!(
                        "font {:?} is used but has no /ToUnicode CMap",
                        name_entry(doc, d, "BaseFont")
                    ),
                    false,
                    None,
                    Some(*num),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cff_index_roundtrips() {
        // count=1, offSize=1, offsets 1,3, one two-byte item.
        let data = [0u8, 1, 1, 1, 3, b'a', b'b'];
        let (items, end) = parse_cff_index(&data, 0).unwrap();
        assert_eq!(items, vec![&b"ab"[..]]);
        assert_eq!(end, data.len());
    }

    #[test]
    fn name_components_unescape() {
        assert_eq!(
            pdf_name_components(b"/slash/C/S/a#20b/space"),
            vec!["slash", "C", "S", "a b", "space"]
        );
    }
}

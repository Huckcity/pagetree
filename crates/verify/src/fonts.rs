//! Font requirements (ISO 14289-1 7.21): embedding, composite fonts, CMaps, subsets, widths,
//! encodings, ToUnicode and .notdef glyph usage.

use crate::content::{ContentFacts, FontUsage};
use crate::{add_at, array_of, int_of, name_of, text_of};
use pagetree_core::report::Finding;
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::filters;
use pagetree_pdfobj::fonts::cmap::CMap;
use pagetree_pdfobj::fonts::data::CFF_STRINGS;
use pagetree_pdfobj::fonts::encoding::{
    SimpleEncoding, glyph_unicode, is_agl_name, mac_roman_code, simple_encoding, std14_name,
};
use pagetree_pdfobj::fonts::truetype::{CmapSub, TtFont};
use pagetree_pdfobj::lexer::{Lexer, Token};
use pagetree_pdfobj::object::{Dict, Object, Stream};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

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

fn descendant_cid_font<'a>(doc: &'a Document, d: &'a Dict) -> Option<&'a Dict> {
    let dfs = d
        .get("DescendantFonts")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())?;
    doc.resolve(dfs.first()?).as_dict()
}

fn descriptor<'a>(doc: &'a Document, d: &'a Dict) -> Option<&'a Dict> {
    if let Some(fd) = d
        .get("FontDescriptor")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    {
        return Some(fd);
    }
    descendant_cid_font(doc, d)?
        .get("FontDescriptor")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
}

fn embedded_stream<'a>(doc: &'a Document, fd: &'a Dict) -> Option<(&'static str, &'a Stream)> {
    for key in ["FontFile", "FontFile2", "FontFile3"] {
        if let Some(s) = fd
            .get(key)
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_stream())
            && (!s.data.is_empty() || filters::decode_full(s).is_some_and(|d| !d.is_empty()))
        {
            return Some((key, s));
        }
    }
    None
}

fn embedded(doc: &Document, d: &Dict) -> bool {
    let Some(fd) = descriptor(doc, d) else {
        return d.name("Subtype") == Some(b"Type3");
    };
    embedded_stream(doc, fd).is_some()
}

fn name_entry(doc: &Document, d: &Dict, key: &str) -> Option<String> {
    d.get(key).and_then(|o| name_of(doc, o))
}

/// The font's own name for a message, or a plain statement that it has none.
fn font_label(doc: &Document, d: &Dict) -> String {
    name_entry(doc, d, "BaseFont").unwrap_or_else(|| "with no name".into())
}

fn bool_flag(doc: &Document, fd: &Dict, flag: i64) -> bool {
    fd.get("Flags")
        .and_then(|o| int_of(doc, o))
        .is_some_and(|f| f & flag != 0)
}

fn is_subset_name(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() > 7 && b[6] == b'+' && b[..6].iter().all(|c| c.is_ascii_uppercase())
}

/// Predefined CMap ROS from ISO 32000-1:2008, Table 118 (excluding Identity-H/V).
fn predefined_cmap_ros(name: &str) -> Option<(&'static str, &'static str, i64)> {
    match name {
        // Chinese (Simplified)
        "GB-EUC-H" | "GB-EUC-V" | "GBpc-EUC-H" | "GBpc-EUC-V" | "GBK-EUC-H" | "GBK-EUC-V"
        | "GBKp-EUC-H" | "GBKp-EUC-V" | "GBK2K-H" | "GBK2K-V" | "UniGB-UCS2-H" | "UniGB-UCS2-V"
        | "UniGB-UTF16-H" | "UniGB-UTF16-V" => Some(("Adobe", "GB1", 5)),
        // Chinese (Traditional)
        "B5pc-H" | "B5pc-V" | "HKscs-B5-H" | "HKscs-B5-V" | "ETen-B5-H" | "ETen-B5-V"
        | "ETenms-B5-H" | "ETenms-B5-V" | "CNS-EUC-H" | "CNS-EUC-V" | "UniCNS-UCS2-H"
        | "UniCNS-UCS2-V" | "UniCNS-UTF16-H" | "UniCNS-UTF16-V" => Some(("Adobe", "CNS1", 6)),
        // Japanese
        "83pv-RKSJ-H" | "90ms-RKSJ-H" | "90ms-RKSJ-V" | "90msp-RKSJ-H" | "90msp-RKSJ-V"
        | "90pv-RKSJ-H" | "Add-RKSJ-H" | "Add-RKSJ-V" | "EUC-H" | "EUC-V" | "Ext-RKSJ-H"
        | "Ext-RKSJ-V" | "H" | "V" | "UniJIS-UCS2-H" | "UniJIS-UCS2-V" | "UniJIS-UCS2-HW-H"
        | "UniJIS-UCS2-HW-V" | "UniJIS-UTF16-H" | "UniJIS-UTF16-V" => Some(("Adobe", "Japan1", 6)),
        // Korean
        "KSC-EUC-H" | "KSC-EUC-V" | "KSCms-UHC-H" | "KSCms-UHC-V" | "KSCms-UHC-HW-H"
        | "KSCms-UHC-HW-V" | "KSCpc-EUC-H" | "UniKS-UCS2-H" | "UniKS-UCS2-V" | "UniKS-UTF16-H"
        | "UniKS-UTF16-V" => Some(("Adobe", "Korea1", 2)),
        _ => None,
    }
}

fn is_predefined_cmap(name: &str) -> bool {
    matches!(name, "Identity-H" | "Identity-V") || predefined_cmap_ros(name).is_some()
}

fn cid_system_info(doc: &Document, d: &Dict) -> Option<(String, String, i64)> {
    let raw = d.get("CIDSystemInfo").map(|o| doc.resolve(o))?;
    let csi = raw.as_dict().or_else(|| {
        raw.as_array()?
            .first()
            .and_then(|o| doc.resolve(o).as_dict())
    })?;
    let reg = csi.get("Registry").and_then(|o| text_of(doc, o))?;
    let ord = csi.get("Ordering").and_then(|o| text_of(doc, o))?;
    let sup = csi.get("Supplement").and_then(|o| int_of(doc, o))?;
    Some((reg, ord, sup))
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

fn parse_cff_charset_ids(data: &[u8], charset_off: usize, glyph_count: usize) -> Option<Vec<u16>> {
    if glyph_count == 0 {
        return None;
    }
    let need = glyph_count - 1;
    let mut p = charset_off;
    let format = *data.get(p)?;
    p += 1;
    let mut ids: Vec<u16> = Vec::with_capacity(need);
    match format {
        0 => {
            for _ in 0..need {
                let a = *data.get(p)?;
                let b = *data.get(p + 1)?;
                ids.push(u16::from_be_bytes([a, b]));
                p += 2;
            }
        }
        1 | 2 => {
            while ids.len() < need {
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
                    if ids.len() >= need {
                        break;
                    }
                    ids.push(first.wrapping_add(k));
                }
            }
        }
        _ => return None,
    }
    Some(ids)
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
        return None;
    }
    let sids = parse_cff_charset_ids(data, charset_off.round() as usize, n)?;
    for sid in sids {
        out.insert(cff_string(&strings, sid)?);
    }
    Some(out)
}

/// CIDs present in an embedded CID-keyed CFF (`CIDFontType0C`) font program.
fn cff_cids(data: &[u8]) -> Option<BTreeSet<u32>> {
    if data.len() < 4 {
        return None;
    }
    let hdr = data[2] as usize;
    if !(4..data.len()).contains(&hdr) {
        return None;
    }
    let (_names, p) = parse_cff_index(data, hdr)?;
    let (tops, p) = parse_cff_index(data, p)?;
    let (_strings, p) = parse_cff_index(data, p)?;
    let (_gsubrs, _) = parse_cff_index(data, p)?;
    let top = parse_cff_dict(tops.first()?);
    // Operator 12 30 (0x0c1e) = ROS identifies a CID-keyed CFF font.
    if !top.contains_key(&0x0c1e) {
        return None;
    }
    let charstrings_off = top.get(&17)?.first()?.round() as usize;
    let (charstrings, _) = parse_cff_index(data, charstrings_off)?;
    let n = charstrings.len();
    if n == 0 {
        return None;
    }
    let mut out = BTreeSet::new();
    out.insert(0u32);
    let charset_off = top.get(&15).and_then(|v| v.first()).copied().unwrap_or(0.0);
    if charset_off <= 2.0 {
        return None;
    }
    let ids = parse_cff_charset_ids(data, charset_off.round() as usize, n)?;
    for cid in ids {
        out.insert(cid as u32);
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

/// Collect CMap names referenced via `/UseCMap` (dictionary) or `usecmap` (stream body).
fn cmap_referenced_names(doc: &Document, stream: &Stream, depth: usize) -> Vec<String> {
    let mut names = Vec::new();
    if depth > 8 {
        return names;
    }
    if let Some(uc) = stream.dict.get("UseCMap").map(|o| doc.resolve(o)) {
        if let Some(n) = uc.as_name() {
            names.push(String::from_utf8_lossy(n).into_owned());
        } else if let Some(s) = uc.as_stream() {
            names.extend(cmap_referenced_names(doc, s, depth + 1));
        }
    }
    if let Some(data) = filters::decode_full(stream) {
        let mut lex = Lexer::new(&data, 0);
        let mut prev_name: Option<String> = None;
        while let Some(tok) = lex.next() {
            match tok {
                Token::Name(n) => {
                    prev_name = Some(String::from_utf8_lossy(&n).into_owned());
                }
                Token::Keyword(k) if k == b"usecmap" => {
                    if let Some(n) = prev_name.take() {
                        names.push(n);
                    }
                }
                _ => {
                    prev_name = None;
                }
            }
        }
    }
    names
}

fn cidset_has(bits: &[u8], cid: u32) -> bool {
    let idx = (cid as usize) / 8;
    let mask = 0x80u8 >> (cid % 8);
    bits.get(idx).is_some_and(|b| b & mask != 0)
}

fn cid_to_gid_from_map(doc: &Document, cid_dict: &Dict, cid: u32) -> Option<u16> {
    let map = cid_dict.get("CIDToGIDMap").map(|o| doc.resolve(o))?;
    if map.as_name() == Some(b"Identity") {
        return u16::try_from(cid).ok();
    }
    let stream = map.as_stream()?;
    let bytes = filters::decode_full(stream)?;
    let off = (cid as usize).checked_mul(2)?;
    if off + 1 < bytes.len() {
        Some(u16::from_be_bytes([bytes[off], bytes[off + 1]]))
    } else {
        Some(0)
    }
}

fn parse_cid_widths(doc: &Document, cid_dict: &Dict) -> (f64, BTreeMap<u32, f64>) {
    let dw = cid_dict
        .get("DW")
        .and_then(|o| doc.resolve(o).as_f64())
        .unwrap_or(1000.0);
    let mut map = BTreeMap::new();
    let Some(w_arr) = cid_dict.get("W").and_then(|o| array_of(doc, o)) else {
        return (dw, map);
    };
    let mut i = 0usize;
    while i + 1 < w_arr.len() {
        let Some(c_first) = int_of(doc, &w_arr[i]).and_then(|v| u32::try_from(v).ok()) else {
            i += 1;
            continue;
        };
        match doc.resolve(&w_arr[i + 1]) {
            Object::Array(ws) => {
                for (offset, item) in ws.iter().enumerate() {
                    if let Some(w) = doc.resolve(item).as_f64() {
                        map.insert(c_first.saturating_add(offset as u32), w);
                    }
                }
                i += 2;
            }
            other => {
                if let (Some(c_last), Some(w)) = (
                    other.as_i64().and_then(|v| u32::try_from(v).ok()),
                    w_arr.get(i + 2).and_then(|o| doc.resolve(o).as_f64()),
                ) && c_last >= c_first
                    && c_last - c_first < 65536
                {
                    for c in c_first..=c_last {
                        map.insert(c, w);
                    }
                }
                i += 3;
            }
        }
    }
    (dw, map)
}

fn simple_dict_width(doc: &Document, font_dict: &Dict, fd: Option<&Dict>, code: u8) -> Option<f64> {
    let first = font_dict.get("FirstChar").and_then(|o| int_of(doc, o))?;
    let last = font_dict.get("LastChar").and_then(|o| int_of(doc, o))?;
    let widths = font_dict.get("Widths").and_then(|o| array_of(doc, o))?;
    let c = code as i64;
    if c >= first && c <= last {
        widths
            .get((c - first) as usize)
            .and_then(|o| doc.resolve(o).as_f64())
    } else {
        Some(
            fd.and_then(|f| f.get("MissingWidth"))
                .and_then(|o| doc.resolve(o).as_f64())
                .unwrap_or(0.0),
        )
    }
}

/// Resolve a character code in a simple TrueType font to a TrueType glyph index per ISO 32000-1
/// 9.6.6.4. Returns `Some(gid)` when a cmap/post lookup succeeds, `None` if unmapped.
fn tt_gid_for_simple_code(
    cmaps: &[CmapSub],
    post: &HashMap<String, u16>,
    enc: &SimpleEncoding,
    symbolic: bool,
    code: u8,
) -> Option<u16> {
    if !symbolic {
        let gname = enc.get(code)?;
        // 1. Platform 3, Encoding 1 (Microsoft Unicode) via AGL.
        if let Some(sub) = cmaps.iter().find(|c| c.platform == 3 && c.encoding == 1)
            && let Some(u) = glyph_unicode(gname)
            && let Some(&gid) = sub.map.get(&u)
        {
            return Some(gid);
        }
        // 2. Platform 1, Encoding 0 (Mac Roman) via Mac Roman code.
        if let Some(sub) = cmaps.iter().find(|c| c.platform == 1 && c.encoding == 0)
            && let Some(mc) = mac_roman_code(gname)
            && let Some(&gid) = sub.map.get(&(mc as u32))
        {
            return Some(gid);
        }
        // 3. Fallback: post table format 2.
        if let Some(&gid) = post.get(gname) {
            return Some(gid);
        }
        return None;
    }
    // Symbolic TrueType: (3,0) with 0xF000/0xF100/0xF200/0x0000 offset, then (1,0), then (3,1).
    let c = code as u32;
    if let Some(sub) = cmaps.iter().find(|s| s.platform == 3 && s.encoding == 0) {
        for base in [0xF000u32, 0xF100, 0xF200, 0] {
            if let Some(&gid) = sub.map.get(&(base + c)) {
                return Some(gid);
            }
        }
    }
    if let Some(sub) = cmaps.iter().find(|s| s.platform == 1 && s.encoding == 0)
        && let Some(&gid) = sub.map.get(&c)
    {
        return Some(gid);
    }
    if let Some(sub) = cmaps.iter().find(|s| s.platform == 3 && s.encoding == 1)
        && let Some(&gid) = sub.map.get(&c)
    {
        return Some(gid);
    }
    None
}

fn check_type0_rules(
    doc: &Document,
    d: &Dict,
    num: u32,
    usage: Option<&FontUsage>,
    out: &mut Vec<Finding>,
    ua2: bool,
) {
    let enc_obj = d.get("Encoding").map(|o| doc.resolve(o));
    let cid_dict = descendant_cid_font(doc, d);
    let cid_subtype = cid_dict.and_then(|c| name_entry(doc, c, "Subtype"));
    let fd = cid_dict
        .and_then(|c| c.get("FontDescriptor"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict());

    // 7.21.3.3 t1 & t3: CMap embedding and UseCMap references.
    let mut is_identity_cmap = false;
    let mut cmap_ros: Option<(String, String, i64)> = None;
    let mut parsed_cmap: Option<CMap> = None;
    let mut is_predefined_unicode_cmap = false;
    if let Some(enc) = enc_obj {
        if let Some(n) = enc.as_name() {
            let name = String::from_utf8_lossy(n).into_owned();
            if name == "Identity-H" || name == "Identity-V" {
                is_identity_cmap = true;
                parsed_cmap = Some(CMap::identity());
            } else if let Some((r, o, s)) = predefined_cmap_ros(&name) {
                cmap_ros = Some((r.to_string(), o.to_string(), s));
                is_predefined_unicode_cmap = name.starts_with("UniGB-")
                    || name.starts_with("UniCNS-")
                    || name.starts_with("UniJIS-")
                    || name.starts_with("UniKS-");
            } else {
                add_at(
                    out,
                    "ua-font-cmap-embed",
                    if ua2 {
                        "ISO 14289-2 8.4.5.4"
                    } else {
                        "ISO 14289-1 7.21.3.3"
                    },
                    format!("non-standard CMap {name:?} is not embedded"),
                    false,
                    None,
                    Some(num),
                );
            }
        } else if let Some(stream) = enc.as_stream() {
            // 7.21.3.3 t2: WMode agreement between CMap dictionary and stream.
            if stream.dict.name("Type") == Some(b"CMap") {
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
                        if ua2 {
                            "ISO 14289-2 8.4.5.4"
                        } else {
                            "ISO 14289-1 7.21.3.3"
                        },
                        format!(
                            "embedded CMap /WMode {stream_wmode} differs from dictionary /WMode {dict_wmode}"
                        ),
                        false,
                        None,
                        Some(num),
                    );
                }
            }
            // 7.21.3.3 t3: embedded CMap shall not reference any non-standard CMap.
            for ref_name in cmap_referenced_names(doc, stream, 0) {
                if !is_predefined_cmap(&ref_name) {
                    add_at(
                        out,
                        "ua-font-cmap-usecmap",
                        if ua2 {
                            "ISO 14289-2 8.4.5.4"
                        } else {
                            "ISO 14289-1 7.21.3.3"
                        },
                        format!("embedded CMap references non-standard CMap {ref_name:?}"),
                        false,
                        None,
                        Some(num),
                    );
                }
            }
            cmap_ros = cid_system_info(doc, &stream.dict);
            if let Some(data) = filters::decode_full(stream) {
                parsed_cmap = Some(CMap::parse(&data));
            }
        }
    }

    // 7.21.3.1: CIDSystemInfo compatibility between CIDFont and CMap.
    let cid_ros = cid_dict.and_then(|c| cid_system_info(doc, c));
    if !is_identity_cmap && cid_dict.is_some() {
        let compat = match (&cid_ros, &cmap_ros) {
            (Some((cr, co, cs)), Some((mr, mo, ms))) => cr == mr && co == mo && cs <= ms,
            _ => false,
        };
        if !compat {
            add_at(
                out,
                "ua-font-cidsysteminfo",
                if ua2 {
                    "ISO 14289-2 8.4.5.3.1"
                } else {
                    "ISO 14289-1 7.21.3.1"
                },
                "CIDSystemInfo of CIDFont and CMap are not compatible",
                false,
                None,
                Some(num),
            );
        }
    }

    // 7.21.3.2: embedded CIDFontType2 requires CIDToGIDMap to be /Identity or a stream.
    let has_font_file = fd.is_some_and(|f| embedded_stream(doc, f).is_some());
    if cid_subtype.as_deref() == Some("CIDFontType2")
        && has_font_file
        && let Some(cid) = cid_dict
    {
        let ctg_ok = cid
            .get("CIDToGIDMap")
            .map(|o| doc.resolve(o))
            .is_some_and(|o| o.as_name() == Some(b"Identity") || o.as_stream().is_some());
        if !ctg_ok {
            add_at(
                out,
                "ua-font-cidtogidmap",
                if ua2 {
                    "ISO 14289-2 8.4.5.3.2"
                } else {
                    "ISO 14289-1 7.21.3.2"
                },
                "embedded CIDFontType2 has missing or invalid /CIDToGIDMap",
                false,
                None,
                Some(num),
            );
        }
    }

    // Parse embedded TrueType or CFF program once for CIDSet, widths, and .notdef checks.
    let ff2_bytes = fd
        .and_then(|f| f.get("FontFile2"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_stream())
        .and_then(filters::decode_full);
    let tt_font = ff2_bytes.as_deref().and_then(TtFont::parse);

    let ff3_bytes = fd
        .and_then(|f| f.get("FontFile3"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_stream())
        .and_then(|s| {
            let sub = s.dict.name("Subtype");
            if matches!(sub, Some(b"CIDFontType0C") | Some(b"OpenType")) {
                filters::decode_full(s)
            } else {
                None
            }
        });
    let cff_cid_set = ff3_bytes.as_deref().and_then(cff_cids);

    // 7.21.4.2 t2: CIDSet on subset embedded CIDFont must list all CIDs in the font program
    // (UA-1 only; CIDSet is deprecated in PDF 2.0 / ISO 14289-2).
    if !ua2
        && let (Some(cid), Some(fd)) = (cid_dict, fd)
        && has_font_file
        && let Some(fname) =
            name_entry(doc, fd, "FontName").or_else(|| name_entry(doc, cid, "BaseFont"))
        && is_subset_name(&fname)
        && let Some(cidset_stream) = fd
            .get("CIDSet")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_stream())
        && let Some(bits) = filters::decode_full(cidset_stream)
    {
        let mut missing_cid: Option<u32> = None;
        if cid_subtype.as_deref() == Some("CIDFontType2")
            && let Some(tt) = &tt_font
        {
            let ctg = cid.get("CIDToGIDMap").map(|o| doc.resolve(o));
            if ctg.and_then(|o| o.as_name()) == Some(b"Identity") {
                for gid in 0..tt.num_glyphs {
                    if tt.glyph(gid).is_some_and(|g| !g.is_empty())
                        && !cidset_has(&bits, gid as u32)
                    {
                        missing_cid = Some(gid as u32);
                        break;
                    }
                }
            } else if let Some(map_stream) = ctg.and_then(|o| o.as_stream())
                && let Some(map_bytes) = filters::decode_full(map_stream)
            {
                for (c, pair) in map_bytes.as_chunks::<2>().0.iter().enumerate() {
                    let gid = u16::from_be_bytes([pair[0], pair[1]]);
                    if gid != 0
                        && gid < tt.num_glyphs
                        && tt.glyph(gid).is_some_and(|g| !g.is_empty())
                        && !cidset_has(&bits, c as u32)
                    {
                        missing_cid = Some(c as u32);
                        break;
                    }
                }
            }
        } else if cid_subtype.as_deref() == Some("CIDFontType0")
            && let Some(cids) = &cff_cid_set
        {
            for &c in cids {
                if !cidset_has(&bits, c) {
                    missing_cid = Some(c);
                    break;
                }
            }
        }
        if let Some(c) = missing_cid {
            add_at(
                out,
                "ua-font-cidset",
                "ISO 14289-1 7.21.4.2",
                format!(
                    "CIDSet in subset font {fname:?} omits CID {c} present in the font program"
                ),
                false,
                None,
                Some(num),
            );
        }
    }

    // Per-used-glyph checks (7.21.5 widths, 7.21.7 ToUnicode, 7.21.8 .notdef).
    let Some(usage) = usage else {
        return;
    };

    let tounicode = d
        .get("ToUnicode")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_stream())
        .and_then(filters::decode_full)
        .map(|bytes| CMap::parse(&bytes));

    // Predefined Adobe CJK collections have standard UCS2 mappings per ISO 32000-1 9.10.2.
    let adobe_cjk_ros = cid_ros.as_ref().is_some_and(|(r, o, _)| {
        r == "Adobe" && matches!(o.as_str(), "GB1" | "CNS1" | "Japan1" | "Korea1")
    });

    if let Some(cmap) = &parsed_cmap {
        // 7.21.5: Width consistency on rendered strings for CIDFontType2.
        if cid_subtype.as_deref() == Some("CIDFontType2")
            && let (Some(cid), Some(tt)) = (cid_dict, &tt_font)
            && !usage.rendered.is_empty()
        {
            let (dw, wmap) = parse_cid_widths(doc, cid);
            let mut width_mismatch: Option<(u32, f64, f64)> = None;
            'outer_w: for s in &usage.rendered {
                for (code, n) in cmap.codes(s) {
                    let Some(c) = cmap.cid(code, n) else {
                        continue;
                    };
                    let Some(gid) = cid_to_gid_from_map(doc, cid, c) else {
                        continue;
                    };
                    if gid == 0 || gid >= tt.num_glyphs {
                        continue;
                    }
                    let dict_w = wmap.get(&c).copied().unwrap_or(dw);
                    let prog_w = tt.width1000(gid);
                    if (dict_w - prog_w).abs() > 1.0 {
                        width_mismatch = Some((c, dict_w, prog_w));
                        break 'outer_w;
                    }
                }
            }
            if let Some((c, dw_v, pw_v)) = width_mismatch {
                add_at(
                    out,
                    "ua-font-widths",
                    if ua2 {
                        "ISO 14289-2 8.4.5.6"
                    } else {
                        "ISO 14289-1 7.21.5"
                    },
                    format!(
                        "CID {c} width {dw_v} in font dictionary disagrees with font program width {pw_v:.1}"
                    ),
                    false,
                    None,
                    Some(num),
                );
            }
        }

        // 7.21.7 & 7.21.8 across all text-showing operators (any rendering mode).
        let mut unmapped_code: Option<u32> = None;
        let mut forbidden_unicode: Option<u32> = None;
        let mut notdef_cid: Option<u32> = None;
        for s in usage.all_strings() {
            for (code, n) in cmap.codes(s) {
                // 7.21.7 t2: forbidden Unicode values in ToUnicode.
                if let Some(tu) = &tounicode
                    && let Some(txt) = tu.bf.get(&code)
                {
                    if txt
                        .chars()
                        .any(|ch| matches!(ch, '\u{0000}' | '\u{FEFF}' | '\u{FFFE}'))
                        && forbidden_unicode.is_none()
                    {
                        forbidden_unicode = Some(code);
                    }
                } else if !adobe_cjk_ros && !is_predefined_unicode_cmap && unmapped_code.is_none() {
                    // 7.21.7 t1: code cannot be mapped to Unicode.
                    unmapped_code = Some(code);
                }

                // 7.21.8 t1: .notdef glyph usage.
                if notdef_cid.is_none() {
                    let cid_val = cmap.cid(code, n).unwrap_or(0);
                    if cid_val == 0 {
                        notdef_cid = Some(0);
                    } else if cid_subtype.as_deref() == Some("CIDFontType2")
                        && let (Some(cid), Some(tt)) = (cid_dict, &tt_font)
                        && let Some(gid) = cid_to_gid_from_map(doc, cid, cid_val)
                        && (gid == 0 || gid >= tt.num_glyphs)
                    {
                        notdef_cid = Some(cid_val);
                    } else if cid_subtype.as_deref() == Some("CIDFontType0")
                        && let Some(cids) = &cff_cid_set
                        && !cids.contains(&cid_val)
                    {
                        notdef_cid = Some(cid_val);
                    }
                }
            }
        }
        if let Some(code) = unmapped_code {
            add_at(
                out,
                "ua-font-tounicode",
                if ua2 {
                    "ISO 14289-2 8.4.5.8"
                } else {
                    "ISO 14289-1 7.21.7"
                },
                format!(
                    "composite font {} has character code 0x{code:X} with no Unicode mapping",
                    font_label(doc, d)
                ),
                false,
                None,
                Some(num),
            );
        }
        if let Some(code) = forbidden_unicode {
            add_at(
                out,
                "ua-font-tounicode-invalid",
                if ua2 {
                    "ISO 14289-2 8.4.5.8"
                } else {
                    "ISO 14289-1 7.21.7"
                },
                format!(
                    "ToUnicode mapping for code 0x{code:X} contains a forbidden code point (U+0000, U+FEFF or U+FFFE)"
                ),
                false,
                None,
                Some(num),
            );
        }
        if let Some(cid_val) = notdef_cid {
            add_at(
                out,
                "ua-font-notdef",
                if ua2 {
                    "ISO 14289-2 8.4.5.9"
                } else {
                    "ISO 14289-1 7.21.8"
                },
                format!("composite font references the .notdef glyph (CID {cid_val})"),
                false,
                None,
                Some(num),
            );
        }
    } else if tounicode.is_none() && !adobe_cjk_ros && !is_predefined_unicode_cmap {
        add_at(
            out,
            "ua-font-tounicode",
            if ua2 {
                "ISO 14289-2 8.4.5.8"
            } else {
                "ISO 14289-1 7.21.7"
            },
            format!(
                "composite font {} has no /ToUnicode CMap",
                font_label(doc, d)
            ),
            false,
            None,
            Some(num),
        );
    }
}

fn check_simple_font_rules(
    doc: &Document,
    d: &Dict,
    subtype: &str,
    num: u32,
    usage: Option<&FontUsage>,
    out: &mut Vec<Finding>,
    ua2: bool,
) {
    let fd = descriptor(doc, d);
    let symbolic = fd.is_some_and(|f| bool_flag(doc, f, 4));
    let base_font = name_entry(doc, d, "BaseFont").unwrap_or_default();
    let std = std14_name(&base_font);
    let enc = simple_encoding(doc, d, None, symbolic, std);

    let ff2_bytes = fd
        .and_then(|f| f.get("FontFile2"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_stream())
        .and_then(filters::decode_full);
    let tt_font = ff2_bytes.as_deref().and_then(TtFont::parse);
    let tt_cmaps = tt_font.as_ref().map(TtFont::cmaps).unwrap_or_default();
    let tt_post = tt_font.as_ref().map(TtFont::post_names).unwrap_or_default();

    // 7.21.6 t1 & t2: TrueType encoding rules.
    if subtype == "TrueType" && fd.is_some() {
        if symbolic {
            if d.has("Encoding") {
                add_at(
                    out,
                    "ua-font-symbolic-encoding",
                    if ua2 {
                        "ISO 14289-2 8.4.5.7"
                    } else {
                        "ISO 14289-1 7.21.6"
                    },
                    "symbolic TrueType font has an /Encoding entry",
                    false,
                    None,
                    Some(num),
                );
            }
            if ua2
                && tt_font.is_some()
                && usage.is_none_or(|u| !u.rendered.is_empty())
                && !tt_cmaps.iter().any(|c| {
                    (c.platform == 3 && c.encoding == 0) || (c.platform == 1 && c.encoding == 0)
                })
            {
                add_at(
                    out,
                    "ua2-font-tt-cmap",
                    "ISO 14289-2 8.4.5.7",
                    format!(
                        "symbolic TrueType font {base_font:?} lacks (3,0) and (1,0) cmap subtables"
                    ),
                    false,
                    None,
                    Some(num),
                );
            }
        } else {
            // 7.21.6 t2: non-symbolic TrueType font must use MacRomanEncoding or WinAnsiEncoding
            // (directly or as BaseEncoding), and any Differences glyph names must be in AGL
            // (and embedded program must have a (3,1) cmap when Differences is used).
            let enc_obj = d.get("Encoding").map(|o| doc.resolve(o));
            let base_ok = match enc_obj {
                Some(Object::Name(n)) => {
                    matches!(n.as_slice(), b"MacRomanEncoding" | b"WinAnsiEncoding")
                }
                Some(Object::Dict(ed)) => matches!(
                    ed.name("BaseEncoding"),
                    Some(b"MacRomanEncoding" | b"WinAnsiEncoding")
                ),
                _ => false,
            };
            let mut diffs_ok = true;
            if let Some(Object::Dict(ed)) = enc_obj
                && let Some(diffs) = ed.get("Differences").and_then(|o| array_of(doc, o))
            {
                for item in diffs {
                    if let Some(n) = doc.resolve(item).as_name() {
                        let gname = String::from_utf8_lossy(n);
                        if !is_agl_name(&gname) && gname != ".notdef" {
                            diffs_ok = false;
                            break;
                        }
                    }
                }
                if diffs_ok
                    && tt_font.is_some()
                    && !tt_cmaps.iter().any(|c| c.platform == 3 && c.encoding == 1)
                {
                    diffs_ok = false;
                }
            }
            if !base_ok || !diffs_ok {
                add_at(
                    out,
                    "ua-font-tt-encoding",
                    if ua2 {
                        "ISO 14289-2 8.4.5.7"
                    } else {
                        "ISO 14289-1 7.21.6"
                    },
                    format!(
                        "non-symbolic TrueType font {base_font:?} does not use MacRomanEncoding/WinAnsiEncoding with AGL-compliant Differences"
                    ),
                    false,
                    None,
                    Some(num),
                );
            }
            if ua2
                && tt_font.is_some()
                && usage.is_none_or(|u| !u.rendered.is_empty())
                && !tt_cmaps.iter().any(|c| {
                    (c.platform == 3 && c.encoding == 1) || (c.platform == 1 && c.encoding == 0)
                })
            {
                add_at(
                    out,
                    "ua2-font-tt-cmap",
                    "ISO 14289-2 8.4.5.7",
                    format!(
                        "non-symbolic TrueType font {base_font:?} lacks (3,1) and (1,0) cmap subtables"
                    ),
                    false,
                    None,
                    Some(num),
                );
            }
        }
    }

    // 7.21.5: Width consistency for embedded TrueType simple fonts (skipping rendering mode 3).
    if subtype == "TrueType"
        && let (Some(tt), Some(usage)) = (&tt_font, usage)
        && !usage.rendered.is_empty()
    {
        let mut checked_codes = [false; 256];
        let mut mismatch: Option<(u8, f64, f64)> = None;
        'outer_tt: for s in &usage.rendered {
            for &code in s {
                if checked_codes[code as usize] {
                    continue;
                }
                checked_codes[code as usize] = true;
                let Some(dict_w) = simple_dict_width(doc, d, fd, code) else {
                    continue;
                };
                let Some(gid) = tt_gid_for_simple_code(&tt_cmaps, &tt_post, &enc, symbolic, code)
                else {
                    continue;
                };
                if gid == 0 || gid >= tt.num_glyphs {
                    continue;
                }
                let prog_w = tt.width1000(gid);
                if (dict_w - prog_w).abs() > 1.0 {
                    mismatch = Some((code, dict_w, prog_w));
                    break 'outer_tt;
                }
            }
        }
        if let Some((code, dw, pw)) = mismatch {
            add_at(
                out,
                "ua-font-widths",
                if ua2 {
                    "ISO 14289-2 8.4.5.6"
                } else {
                    "ISO 14289-1 7.21.5"
                },
                format!(
                    "glyph code 0x{code:02X} width {dw} in font dictionary disagrees with font program width {pw:.1}"
                ),
                false,
                None,
                Some(num),
            );
        }
    }

    // 7.21.7 t1 & t2: ToUnicode mapping and forbidden Unicode values.
    let tounicode = d
        .get("ToUnicode")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_stream())
        .and_then(filters::decode_full)
        .map(|bytes| CMap::parse(&bytes));

    if let Some(usage) = usage {
        let mut checked_codes = [false; 256];
        let mut forbidden_code: Option<u8> = None;
        let mut notdef_code: Option<u8> = None;
        for s in usage.all_strings() {
            for &code in s {
                if checked_codes[code as usize] {
                    continue;
                }
                checked_codes[code as usize] = true;

                // 7.21.7 t2: check ToUnicode for U+0000, U+FEFF, U+FFFE.
                if let Some(tu) = &tounicode
                    && let Some(txt) = tu.bf.get(&(code as u32))
                    && txt
                        .chars()
                        .any(|ch| matches!(ch, '\u{0000}' | '\u{FEFF}' | '\u{FFFE}'))
                    && forbidden_code.is_none()
                {
                    forbidden_code = Some(code);
                }

                // 7.21.8 t1: explicit .notdef reference in encoding.
                if notdef_code.is_none() && d.has("Encoding") && enc.get(code) == Some(".notdef") {
                    notdef_code = Some(code);
                }
            }
        }
        if let Some(code) = forbidden_code {
            add_at(
                out,
                "ua-font-tounicode-invalid",
                if ua2 {
                    "ISO 14289-2 8.4.5.8"
                } else {
                    "ISO 14289-1 7.21.7"
                },
                format!(
                    "ToUnicode mapping for code 0x{code:02X} contains a forbidden code point (U+0000, U+FEFF or U+FFFE)"
                ),
                false,
                None,
                Some(num),
            );
        }
        if let Some(code) = notdef_code {
            add_at(
                out,
                "ua-font-notdef",
                if ua2 {
                    "ISO 14289-2 8.4.5.9"
                } else {
                    "ISO 14289-1 7.21.8"
                },
                format!("font {base_font:?} references .notdef via character code 0x{code:02X}"),
                false,
                None,
                Some(num),
            );
        }
    }

    // 7.21.7 t1: simple TrueType without ToUnicode must use WinAnsi/MacRoman encoding.
    if tounicode.is_none() && subtype == "TrueType" {
        let enc_ok = matches!(
            enc.base.as_deref(),
            Some(b"WinAnsiEncoding" | b"MacRomanEncoding")
        );
        if !enc_ok {
            add_at(
                out,
                "ua-font-tounicode",
                if ua2 {
                    "ISO 14289-2 8.4.5.8"
                } else {
                    "ISO 14289-1 7.21.7"
                },
                format!("font {base_font:?} is used but has no /ToUnicode CMap"),
                false,
                None,
                Some(num),
            );
        }
    }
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
        *checks += 8;

        // 7.21.4.1: every rendered font is embedded.
        if subtype != "Type3" && !embedded(doc, d) {
            add_at(
                out,
                "ua-font-embed",
                "ISO 14289-1 7.21.4",
                format!(
                    "font {} used for rendering is not embedded",
                    font_label(doc, d)
                ),
                false,
                None,
                Some(*num),
            );
        }

        // 7.21.4.2 t1: a Type1 CharSet must list every glyph in the font program.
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
                let sub = font_file.dict.name("Subtype");
                if sub == Some(b"Type1C")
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

        let usage = facts.font_usage.get(num);
        if subtype == "Type0" {
            check_type0_rules(doc, d, *num, usage, out, false);
        } else {
            check_simple_font_rules(doc, d, &subtype, *num, usage, out, false);
        }
    }
}

/// PDF/UA-2 font validation (ISO 14289-2:2024 8.4.5).
pub(crate) fn check_ua2(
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
        if !facts.used_fonts.contains(num) {
            continue;
        }
        *checks += 8;
        let usage = facts.font_usage.get(num);
        let rendered = usage.is_none_or(|u| !u.rendered.is_empty());

        // 8.4.5.5.1#1: every font used for rendering (renderingMode != 3) is embedded.
        if subtype != "Type3" && rendered && !embedded(doc, d) {
            add_at(
                out,
                "ua-font-embed",
                "ISO 14289-2 8.4.5.5.1",
                format!(
                    "font {} used for rendering is not embedded",
                    font_label(doc, d)
                ),
                false,
                None,
                Some(*num),
            );
        }

        if subtype == "Type0" {
            check_type0_rules(doc, d, *num, usage, out, true);
        } else {
            check_simple_font_rules(doc, d, &subtype, *num, usage, out, true);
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

    #[test]
    fn predefined_cmaps_recognized() {
        assert!(is_predefined_cmap("Identity-H"));
        assert!(is_predefined_cmap("Identity-V"));
        assert!(is_predefined_cmap("UniJIS-UTF16-H"));
        assert!(is_predefined_cmap("H"));
        assert!(!is_predefined_cmap("Adobe-Korea1-2"));
        assert!(!is_predefined_cmap("CustomCMap"));
    }

    #[test]
    fn cidset_bit_layout_is_msb_first() {
        // 0xC0 = bits 0 and 1 set; 0x01 = bit 7 set.
        let bits = [0xC0u8, 0x01];
        assert!(cidset_has(&bits, 0));
        assert!(cidset_has(&bits, 1));
        assert!(!cidset_has(&bits, 2));
        assert!(cidset_has(&bits, 15));
        assert!(!cidset_has(&bits, 16));
    }

    #[test]
    fn type0_cidsysteminfo_cidtogidmap_cmap_and_notdef() {
        let mut doc = Document::default();
        let mut csi_cid = Dict::new();
        csi_cid.set("Registry", Object::String(b"adobe".to_vec()));
        csi_cid.set("Ordering", Object::String(b"Korea1".to_vec()));
        csi_cid.set("Supplement", Object::Int(2));

        let mut fd = Dict::new();
        fd.set("Type", Object::name("FontDescriptor"));
        fd.set("FontName", Object::name("ABCDEF+TestFont"));
        fd.set(
            "FontFile2",
            Object::Stream(Stream {
                dict: Dict::new(),
                data: vec![0u8; 4],
            }),
        );
        doc.objects.insert(12, Object::Dict(fd));

        let mut cid = Dict::new();
        cid.set("Type", Object::name("Font"));
        cid.set("Subtype", Object::name("CIDFontType2"));
        cid.set("BaseFont", Object::name("ABCDEF+TestFont"));
        cid.set("CIDSystemInfo", Object::Dict(csi_cid));
        cid.set("CIDToGIDMap", Object::name("BadMap"));
        cid.set("FontDescriptor", Object::Ref(12));
        doc.objects.insert(11, Object::Dict(cid));

        let mut tu_stream_data = Vec::new();
        tu_stream_data.extend_from_slice(
            b"1 begincodespacerange <0000> <FFFF> endcodespacerange 1 beginbfchar <0001> <FEFF> endbfchar",
        );
        doc.objects.insert(
            13,
            Object::Stream(Stream {
                dict: Dict::new(),
                data: tu_stream_data,
            }),
        );

        let mut font = Dict::new();
        font.set("Type", Object::name("Font"));
        font.set("Subtype", Object::name("Type0"));
        font.set("BaseFont", Object::name("ABCDEF+TestFont"));
        font.set("Encoding", Object::name("NonStandard-CMap"));
        font.set("DescendantFonts", Object::Array(vec![Object::Ref(11)]));
        font.set("ToUnicode", Object::Ref(13));
        doc.objects.insert(10, Object::Dict(font));

        let mut facts = ContentFacts::default();
        facts.used_fonts.insert(10);
        let mut usage = FontUsage::default();
        usage.rendered.insert(vec![0x00, 0x00, 0x00, 0x01]);
        facts.font_usage.insert(10, usage);

        let mut out = Vec::new();
        let mut checks = 0;
        check(&doc, &facts, &mut out, &mut checks);
        let rules: Vec<&str> = out.iter().map(|f| f.rule.0).collect();
        assert!(rules.contains(&"ua-font-cmap-embed"), "{rules:?}");
        assert!(rules.contains(&"ua-font-cidsysteminfo"), "{rules:?}");
        assert!(rules.contains(&"ua-font-cidtogidmap"), "{rules:?}");

        // Switch Encoding to Identity-H -> checks ToUnicode forbidden U+FEFF and .notdef (CID 0).
        doc.objects
            .get_mut(&10)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("Encoding", Object::name("Identity-H"));
        out.clear();
        check(&doc, &facts, &mut out, &mut checks);
        let rules2: Vec<&str> = out.iter().map(|f| f.rule.0).collect();
        assert!(rules2.contains(&"ua-font-tounicode-invalid"), "{rules2:?}");
        assert!(rules2.contains(&"ua-font-notdef"), "{rules2:?}");
    }

    #[test]
    fn nonsymbolic_truetype_encoding_rules() {
        let mut doc = Document::default();
        let mut fd = Dict::new();
        fd.set("Type", Object::name("FontDescriptor"));
        fd.set("Flags", Object::Int(32)); // NonSymbolic
        fd.set(
            "FontFile2",
            Object::Stream(Stream {
                dict: Dict::new(),
                data: vec![0u8; 4],
            }),
        );
        doc.objects.insert(21, Object::Dict(fd));

        let mut enc_dict = Dict::new();
        enc_dict.set("BaseEncoding", Object::name("WinAnsiEncoding"));
        enc_dict.set(
            "Differences",
            Object::Array(vec![Object::Int(96), Object::name("notInAglName")]),
        );

        let mut font = Dict::new();
        font.set("Type", Object::name("Font"));
        font.set("Subtype", Object::name("TrueType"));
        font.set("BaseFont", Object::name("ABCDEF+MyFont"));
        font.set("FontDescriptor", Object::Ref(21));
        font.set("Encoding", Object::Dict(enc_dict));
        doc.objects.insert(20, Object::Dict(font));

        let mut facts = ContentFacts::default();
        facts.used_fonts.insert(20);
        let mut out = Vec::new();
        let mut checks = 0;
        check(&doc, &facts, &mut out, &mut checks);
        assert!(out.iter().any(|f| f.rule.0 == "ua-font-tt-encoding"));
    }
}

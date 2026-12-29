//! PDF text strings: UTF-16BE/LE with BOM, UTF-8 with BOM, otherwise UTF-8 if it is
//! valid (common, though not standard) and PDFDocEncoding if not.

pub fn decode_text_string(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = bytes[2..]
            .chunks(2)
            .map(|c| {
                if c.len() == 2 {
                    u16::from_be_bytes([c[0], c[1]])
                } else {
                    u16::from(c[0])
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    } else if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .chunks(2)
            .map(|c| {
                if c.len() == 2 {
                    u16::from_le_bytes([c[0], c[1]])
                } else {
                    u16::from(c[0])
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    } else if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8_lossy(&bytes[3..]).into_owned()
    } else {
        match std::str::from_utf8(bytes) {
            Ok(s) => s.to_string(),
            Err(_) => crate::xmp::decode_text(bytes),
        }
    }
}

/// The character data of an XML document's root element: every text node and CDATA section
/// joined with nothing between them, entities decoded and line ends normalised to `\n`. This is
/// what a DOM parser reports as the text of a rich-text `/RC` value (ISO 32000-2 12.7.3.4), so
/// it is the value ISO 14289-2 8.9.2.3 compares with `/Contents`.
///
/// Returns `None` when the markup is not well formed enough to read: an unterminated tag,
/// comment, CDATA section or processing instruction, an unknown entity, or text outside the root
/// element.
pub fn xml_text_content(xml: &str) -> Option<String> {
    let src = xml.replace("\r\n", "\n").replace('\r', "\n");
    let s = src.strip_prefix('\u{feff}').unwrap_or(&src);
    let mut out = String::new();
    let mut depth: usize = 0;
    let mut seen_root = false;
    let mut rest = s;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = &after[after.find("-->")? + 3..];
        } else if let Some(after) = rest.strip_prefix("<![CDATA[") {
            let end = after.find("]]>")?;
            if depth == 0 {
                return None;
            }
            out.push_str(&after[..end]);
            rest = &after[end + 3..];
        } else if let Some(after) = rest.strip_prefix("<?") {
            rest = &after[after.find("?>")? + 2..];
        } else if let Some(after) = rest.strip_prefix("<!") {
            rest = &after[after.find('>')? + 1..];
        } else if rest.starts_with('<') {
            // A tag: find its end outside quoted attribute values.
            let bytes = rest.as_bytes();
            let mut quote: Option<u8> = None;
            let mut end = None;
            for (i, &b) in bytes.iter().enumerate().skip(1) {
                match quote {
                    Some(q) if b == q => quote = None,
                    Some(_) => {}
                    None if b == b'"' || b == b'\'' => quote = Some(b),
                    None if b == b'>' => {
                        end = Some(i);
                        break;
                    }
                    None => {}
                }
            }
            let end = end?;
            let tag = &rest[1..end];
            if tag.starts_with('/') {
                depth = depth.checked_sub(1)?;
            } else if !tag.ends_with('/') {
                if depth == 0 && seen_root {
                    return None;
                }
                depth += 1;
                seen_root = true;
            } else if depth == 0 {
                if seen_root {
                    return None;
                }
                seen_root = true;
            }
            rest = &rest[end + 1..];
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            let text = &rest[..end];
            if depth == 0 {
                if !text.trim().is_empty() {
                    return None;
                }
            } else {
                decode_xml_entities(text, &mut out)?;
            }
            rest = &rest[end..];
        }
    }
    (depth == 0 && seen_root).then_some(out)
}

fn decode_xml_entities(text: &str, out: &mut String) -> Option<()> {
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        let semi = after.find(';')?;
        let name = &after[..semi];
        let ch = match name {
            "lt" => '<',
            "gt" => '>',
            "amp" => '&',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let code = if let Some(hex) = name.strip_prefix("#x").or(name.strip_prefix("#X")) {
                    u32::from_str_radix(hex, 16).ok()?
                } else {
                    name.strip_prefix('#')?.parse::<u32>().ok()?
                };
                char::from_u32(code)?
            }
        };
        out.push(ch);
        rest = &after[semi + 1..];
    }
    out.push_str(rest);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::xml_text_content;

    #[test]
    fn rich_text_content_joins_text_nodes() {
        let rc = r#"<?xml version="1.0"?><body xmlns="http://www.w3.org/1999/xhtml"><p>Fish &amp; <span style="x>y">chips</span></p><p>Second</p></body>"#;
        assert_eq!(xml_text_content(rc).as_deref(), Some("Fish & chipsSecond"));
        let empty = r#"<?xml version="1.0"?><body><p><span></span></p></body>"#;
        assert_eq!(xml_text_content(empty).as_deref(), Some(""));
        assert_eq!(
            xml_text_content("<body>a\r\nb<![CDATA[<c>]]>&#233;&#x41;</body>").as_deref(),
            Some("a\nb<c>éA")
        );
        assert_eq!(xml_text_content("<body>&nbsp;</body>"), None);
        assert_eq!(xml_text_content("<body><p>open</body"), None);
        assert_eq!(xml_text_content("plain text"), None);
    }
}

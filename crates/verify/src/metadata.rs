//! PDF/UA identification (ISO 14289-1 clause 5) and document metadata (7.1.8, 7.1.9).

use crate::{add, metadata_bytes};
use pagetree_core::ir::Profile;
use pagetree_core::report::Finding;
use pagetree_pdfobj::document::Document;
use std::collections::BTreeMap;

pub(crate) const UA_NS: &str = "http://www.aiim.org/pdfua/ns/id/";

#[derive(Debug, Clone, PartialEq, Eq)]
struct XmlTag {
    name: String,
    attrs: Vec<(String, String)>,
    self_closing: bool,
}

fn split_qname(name: &str) -> (Option<&str>, &str) {
    match name.split_once(':') {
        Some((prefix, local)) if !prefix.is_empty() && !local.is_empty() => (Some(prefix), local),
        _ => (None, name),
    }
}

fn trim_ws(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_ascii_whitespace())
}

/// Parse the inside of a start tag. Returns `None` when the syntax is not XML.
fn parse_start_tag(inner: &str) -> Option<XmlTag> {
    let mut rest = trim_ws(inner);
    if rest.is_empty() {
        return None;
    }
    let (self_closing, body) = match rest.strip_suffix('/') {
        Some(b) => (true, trim_ws(b)),
        None => (false, rest),
    };
    let name_end = body
        .find(|c: char| c.is_ascii_whitespace())
        .unwrap_or(body.len());
    let name = &body[..name_end];
    if name.is_empty()
        || name
            .bytes()
            .any(|b| !(b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':')))
    {
        return None;
    }
    let mut attrs = Vec::new();
    rest = &body[name_end..];
    loop {
        rest = trim_ws(rest);
        if rest.is_empty() {
            break;
        }
        let n_end = rest
            .find(|c: char| c.is_ascii_whitespace() || c == '=')
            .unwrap_or(rest.len());
        if n_end == 0 {
            return None;
        }
        let attr_name = &rest[..n_end];
        rest = trim_ws(&rest[n_end..]);
        let after_eq = rest.strip_prefix('=')?;
        rest = trim_ws(after_eq);
        let quote = rest.chars().next().filter(|c| *c == '"' || *c == '\'')?;
        rest = &rest[1..];
        let end = rest.find(quote)?;
        let value = &rest[..end];
        if value.contains('<') {
            return None;
        }
        attrs.push((attr_name.to_string(), value.to_string()));
        rest = &rest[end + 1..];
    }
    Some(XmlTag {
        name: name.to_string(),
        attrs,
        self_closing,
    })
}

/// A deliberately small XML well-formedness check. XMP is regular enough that this catches the
/// malformed packets a browser or producer emits without pulling in a parser dependency.
pub fn xml_well_formed(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0usize;
    let mut stack: Vec<Vec<u8>> = Vec::new();
    let mut root_seen = false;
    while i < b.len() {
        if b[i] != b'<' {
            i += 1;
            continue;
        }
        let rest = &b[i..];
        if rest.starts_with(b"<!--") {
            let Some(p) = find(rest, b"-->") else {
                return false;
            };
            i += p + 3;
        } else if rest.starts_with(b"<![CDATA[") {
            let Some(p) = find(rest, b"]]>") else {
                return false;
            };
            i += p + 3;
        } else if rest.starts_with(b"<?") {
            let Some(p) = find(rest, b"?>") else {
                return false;
            };
            i += p + 2;
        } else if rest.starts_with(b"<!") {
            // DOCTYPE and other declarations.
            let Some(p) = find(rest, b">") else {
                return false;
            };
            i += p + 1;
        } else if rest.starts_with(b"</") {
            let Some(p) = find(rest, b">") else {
                return false;
            };
            let inner = String::from_utf8_lossy(&rest[2..p]);
            let name = trim_ws(&inner);
            if name.is_empty()
                || name
                    .bytes()
                    .any(|c| !(c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b':')))
            {
                return false;
            }
            if stack.pop().as_deref() != Some(name.as_bytes()) {
                return false;
            }
            i += p + 1;
        } else {
            let mut j = 1usize;
            let mut quote = None;
            while j < rest.len() {
                let c = rest[j];
                match quote {
                    Some(q) if c == q => quote = None,
                    Some(_) => {}
                    None if c == b'"' || c == b'\'' => quote = Some(c),
                    None if c == b'>' => break,
                    None => {}
                }
                j += 1;
            }
            if j >= rest.len() || quote.is_some() {
                return false;
            }
            let inner = String::from_utf8_lossy(&rest[1..j]);
            let Some(tag) = parse_start_tag(&inner) else {
                return false;
            };
            if stack.is_empty() && root_seen {
                return false;
            }
            root_seen = true;
            if !tag.self_closing {
                stack.push(tag.name.into_bytes());
            }
            i += j + 1;
        }
    }
    root_seen && stack.is_empty()
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Namespace prefix declarations anywhere in the packet. Scoped redefinitions are ignored; XMP
/// packets declare the Dublin Core and PDF/UA namespaces once.
pub(crate) fn namespaces(s: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let b = s.as_bytes();
    let mut i = 0usize;
    while let Some(p) = find(&b[i..], b"xmlns") {
        let mut j = i + p + 5;
        if j < b.len() && b[j] == b':' {
            j += 1;
            let start = j;
            while j < b.len()
                && (b[j].is_ascii_alphanumeric() || matches!(b[j], b'_' | b'-' | b'.'))
            {
                j += 1;
            }
            let prefix = String::from_utf8_lossy(&b[start..j]).into_owned();
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < b.len() && b[j] == b'=' {
                j += 1;
                while j < b.len() && b[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < b.len() && (b[j] == b'"' || b[j] == b'\'') {
                    let q = b[j];
                    j += 1;
                    let start = j;
                    while j < b.len() && b[j] != q {
                        j += 1;
                    }
                    map.insert(prefix, String::from_utf8_lossy(&b[start..j]).into_owned());
                }
            }
        }
        i = j.max(i + 1);
    }
    map
}

/// The document title in an XMP packet, with XML entities decoded.
pub fn dc_title(xmp: &str) -> Option<String> {
    let t = element_text(xmp, "dc", "title").or_else(|| attribute_value(xmp, "dc", "title"))?;
    let t = pagetree_pdfobj::text::xml_text_content(&format!("<t>{t}</t>")).unwrap_or(t);
    Some(t.trim().to_string()).filter(|t| !t.is_empty())
}

/// Every prefixed element and attribute occurrence in the packet.
pub(crate) fn prefixed_occurrences(s: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0usize;
    while let Some(p) = find(&b[i..], b"<") {
        i += p + 1;
        if i >= b.len() || b[i] == b'!' || b[i] == b'?' || b[i] == b'/' {
            continue;
        }
        let mut j = i;
        while j < b.len() && !b[j].is_ascii_whitespace() && b[j] != b'>' && b[j] != b'/' {
            j += 1;
        }
        let tag_name = String::from_utf8_lossy(&b[i..j]).into_owned();
        let (prefix, local) = split_qname(&tag_name);
        if let Some(p) = prefix {
            out.push((p.to_string(), local.to_string()));
        }
        // Attributes: scan the rest of the tag.
        let mut k = j;
        while k < b.len() && b[k] != b'>' {
            while k < b.len() && b[k].is_ascii_whitespace() {
                k += 1;
            }
            let start = k;
            while k < b.len()
                && !b[k].is_ascii_whitespace()
                && b[k] != b'='
                && b[k] != b'>'
                && b[k] != b'/'
            {
                k += 1;
            }
            if start == k {
                k += 1;
                continue;
            }
            let attr_name = String::from_utf8_lossy(&b[start..k]).into_owned();
            while k < b.len() && b[k].is_ascii_whitespace() {
                k += 1;
            }
            if k < b.len() && b[k] == b'=' {
                k += 1;
                while k < b.len() && b[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < b.len() && (b[k] == b'"' || b[k] == b'\'') {
                    let q = b[k];
                    k += 1;
                    while k < b.len() && b[k] != q {
                        k += 1;
                    }
                    if k < b.len() {
                        k += 1;
                    }
                }
            }
            let (prefix, local) = split_qname(&attr_name);
            if let Some(p) = prefix
                && p != "xmlns"
            {
                out.push((p.to_string(), local.to_string()));
            }
        }
        i = k.min(b.len());
    }
    out
}

/// Text inside the first element with this qualified name.
pub(crate) fn element_text(s: &str, prefix: &str, local: &str) -> Option<String> {
    let open = format!("<{prefix}:{local}");
    let close = format!("</{prefix}:{local}>");
    let mut from = 0usize;
    while let Some(rel) = s[from..].find(&open) {
        let start = from + rel;
        let after = s[start + open.len()..].chars().next();
        let boundary = after.is_some_and(|c| c == '>' || c == '/' || c.is_ascii_whitespace());
        if !boundary {
            from = start + open.len();
            continue;
        }
        let tag_end = s[start..].find('>')? + start;
        if s[start..tag_end].ends_with('/') {
            return None;
        }
        let body = &s[tag_end + 1..];
        let end = body.find(&close)?;
        let inner = &body[..end];
        let stripped = strip_tags(inner);
        if !stripped.trim().is_empty() {
            return Some(stripped);
        }
        from = tag_end + 1;
    }
    None
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth = 0usize;
    for c in s.chars() {
        match c {
            '<' => depth += 1,
            '>' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// Attribute value for a prefixed attribute such as `pdfuaid:part="1"`.
pub(crate) fn attribute_value(s: &str, prefix: &str, local: &str) -> Option<String> {
    let needle = format!("{prefix}:{local}");
    let mut from = 0usize;
    while let Some(rel) = s[from..].find(&needle) {
        let start = from + rel;
        let before_ok = start == 0
            || s[..start]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_whitespace() || c == '<');
        let mut j = start + needle.len();
        let after = s[j..].chars().next();
        let boundary = after.is_some_and(|c| c == '=' || c.is_ascii_whitespace());
        if !before_ok || !boundary {
            from = j;
            continue;
        }
        while j < s.len() && s.as_bytes()[j].is_ascii_whitespace() {
            j += 1;
        }
        if j >= s.len() || s.as_bytes()[j] != b'=' {
            from = j;
            continue;
        }
        j += 1;
        while j < s.len() && s.as_bytes()[j].is_ascii_whitespace() {
            j += 1;
        }
        if j >= s.len() || (s.as_bytes()[j] != b'"' && s.as_bytes()[j] != b'\'') {
            return None;
        }
        let q = s.as_bytes()[j] as char;
        j += 1;
        let end = s[j..].find(q)? + j;
        return Some(s[j..end].to_string());
    }
    None
}

pub(crate) fn check(doc: &Document, profile: Profile, out: &mut Vec<Finding>, checks: &mut u32) {
    // 7.1.8: the catalog's metadata stream.
    *checks += 1;
    let meta_obj = doc.catalog().get("Metadata").map(|o| doc.resolve(o));
    let meta_stream = meta_obj.and_then(|o| o.as_stream());
    match meta_stream {
        None => add(
            out,
            "ua-metadata",
            "ISO 14289-1 7.1",
            "catalog has no /Metadata XML stream",
            true,
        ),
        Some(s) => {
            let ty_ok = s.dict.name("Type") == Some(b"Metadata");
            let sub_ok = s.dict.name("Subtype") == Some(b"XML");
            if !ty_ok || !sub_ok {
                add(
                    out,
                    "ua-metadata",
                    "ISO 14289-1 7.1",
                    "metadata stream lacks /Type /Metadata and /Subtype /XML",
                    true,
                );
            }
        }
    }

    let Some(bytes) = metadata_bytes(doc) else {
        // No metadata is already reported as ua-metadata; the identification rules cannot run.
        return;
    };
    *checks += 5;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let valid_xml = std::str::from_utf8(&bytes).is_ok() && xml_well_formed(&text);
    if !valid_xml {
        add(
            out,
            "ua-xmp-valid",
            "ISO 14289-1 6.1",
            "metadata stream is not well-formed XMP/XML",
            false,
        );
    }

    // 5.2: pdfuaid:part carries the part number of this standard.
    let want = match profile {
        Profile::Ua1 => "1",
        Profile::Ua2 => "2",
    };
    let part = element_text(&text, "pdfuaid", "part")
        .or_else(|| attribute_value(&text, "pdfuaid", "part"));
    match part.as_deref().map(str::trim) {
        Some(v) if v == want => {}
        Some(v) => add(
            out,
            "ua-pdfuaid",
            "ISO 14289-1 5.2",
            format!("XMP declares pdfuaid:part={v:?}, expected {want:?}"),
            true,
        ),
        None => add(
            out,
            "ua-pdfuaid",
            "ISO 14289-1 5.2",
            format!("XMP does not declare {} (pdfuaid:part)", profile.name()),
            true,
        ),
    }

    // 5.3-5.5: the identification schema properties must use the pdfuaid prefix.
    let ns = namespaces(&text);
    let mut wrong: Vec<(String, String)> = Vec::new();
    for (prefix, local) in prefixed_occurrences(&text) {
        if !matches!(local.as_str(), "part" | "amd" | "corr") {
            continue;
        }
        let uri = ns.get(&prefix).map(String::as_str);
        if uri == Some(UA_NS) && prefix != "pdfuaid" {
            let key = (prefix.clone(), local.clone());
            if !wrong.contains(&key) {
                wrong.push(key);
            }
        }
    }
    for (prefix, local) in wrong {
        let clause = match local.as_str() {
            "part" => "ISO 14289-1 5.3",
            "amd" => "ISO 14289-1 5.4",
            _ => "ISO 14289-1 5.5",
        };
        add(
            out,
            "ua-xmp-prefix",
            clause,
            format!(
                "PDF/UA identification property {local:?} uses prefix {prefix:?}, not \"pdfuaid\""
            ),
            false,
        );
    }

    // 7.1.9: dc:title identifies the document.
    let title = element_text(&text, "dc", "title")
        .or_else(|| attribute_value(&text, "dc", "title"))
        .filter(|t| !t.trim().is_empty());
    if title.is_none() {
        add(
            out,
            "ua-dc-title",
            "ISO 14289-1 7.1",
            "XMP has no non-empty dc:title",
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_check_accepts_xmp_packet() {
        let s = r#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/">
   <dc:title><rdf:Alt><rdf:li xml:lang="x-default">T</rdf:li></rdf:Alt></dc:title>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
<?xpacket end="w"?>"#;
        assert!(xml_well_formed(s));
    }

    #[test]
    fn xml_check_rejects_unbalanced() {
        assert!(!xml_well_formed("<a><b></a>"));
        assert!(!xml_well_formed("<a attr=value></a>"));
        assert!(!xml_well_formed("<a></a><b></b>"));
    }

    #[test]
    fn finds_wrong_ua_namespace_prefix() {
        let s = r#"<rdf:Description xmlns:pdfuaia="http://www.aiim.org/pdfua/ns/id/" xmlns:pdfuaid="http://www.aiim.org/pdfua/ns/id/"><pdfuaid:part>1</pdfuaid:part><pdfuaia:amd>A</pdfuaia:amd></rdf:Description>"#;
        let ns = namespaces(s);
        assert_eq!(ns.get("pdfuaia").map(String::as_str), Some(UA_NS));
        let occ = prefixed_occurrences(s);
        assert!(occ.contains(&("pdfuaia".into(), "amd".into())));
        assert_eq!(element_text(s, "pdfuaid", "part").as_deref(), Some("1"));
    }
}

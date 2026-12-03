//! Native PDF/UA-2 (ISO 14289-2:2024) validator.
//!
//! Kept separate from the PDF/UA-1 modules so ISO 14289-1 (J1) behavior stays completely
//! untouched while ISO 14289-2 (J2) follows the PDF 2.0 specification faithfully.

use crate::content::{ContentFacts, FormFacts, PageFacts};
use crate::fonts;
use crate::metadata::{
    UA_NS, attribute_value, element_text, namespaces, prefixed_occurrences, xml_well_formed,
};
use crate::structure::{
    ParentTree, attr_dicts, class_attr_dicts, elem_has_mcid, is_standard as is_pdf17_standard,
    load_role_map, valid_lang_tag,
};
use crate::{add, add_at, array_of, dict_of, int_of, metadata_bytes, name_of, text_of};
use pagetree_core::ir::Profile;
use pagetree_core::report::{Finding, ReportStats, Severity, ValidationReport};
use pagetree_pdfobj::content::{self as pdf_content, Op};
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::filters;
use pagetree_pdfobj::object::{Dict, Object, Stream};
use std::collections::{BTreeMap, BTreeSet, HashSet};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

const NS_PDF17: &str = "http://iso.org/pdf/ssn";
const NS_PDF20: &str = "http://iso.org/pdf2/ssn";
const NS_MATHML: &str = "http://www.w3.org/1998/Math/MathML";

/// Standard structure types in the PDF 2.0 namespace (`http://iso.org/pdf2/ssn`),
/// ISO 32000-2:2020, 14.8.4 (excluding `Hn` which is matched dynamically).
const PDF20_STANDARD_ROLES: &[&str] = &[
    "Document",
    "DocumentFragment",
    "Part",
    "Sect",
    "Div",
    "Aside",
    "NonStruct",
    "P",
    "H",
    "Title",
    "FENote",
    "Sub",
    "Lbl",
    "Span",
    "Em",
    "Strong",
    "Link",
    "Annot",
    "Form",
    "Ruby",
    "RB",
    "RT",
    "RP",
    "Warichu",
    "WT",
    "WP",
    "L",
    "LI",
    "LBody",
    "Table",
    "TR",
    "TH",
    "TD",
    "THead",
    "TBody",
    "TFoot",
    "Caption",
    "Figure",
    "Formula",
    "Artifact",
];

/// Standard MathML 3.0 element names (`http://www.w3.org/1998/Math/MathML`).
const MATHML_ROLES: &[&str] = &[
    "math",
    "maction",
    "maligngroup",
    "malignmark",
    "menclose",
    "merror",
    "mfenced",
    "mfrac",
    "mglyph",
    "mi",
    "mlabeledtr",
    "mlongdiv",
    "mmultiscripts",
    "mn",
    "mo",
    "mover",
    "mpadded",
    "mphantom",
    "mprescripts",
    "mroot",
    "mrow",
    "ms",
    "mscarries",
    "mscarry",
    "msgroup",
    "msline",
    "mspace",
    "msqrt",
    "msrow",
    "mstack",
    "mstyle",
    "msub",
    "msubsup",
    "msup",
    "mtable",
    "mtd",
    "mtext",
    "mtr",
    "munder",
    "munderover",
    "none",
    "semantics",
    "annotation",
    "annotation-xml",
];

const MARKUP_ANNOTS: &[&str] = &[
    "Text",
    "FreeText",
    "Line",
    "Square",
    "Circle",
    "Polygon",
    "PolyLine",
    "Highlight",
    "Underline",
    "Squiggly",
    "StrikeOut",
    "Stamp",
    "Caret",
    "Ink",
    "FileAttachment",
    "Sound",
    "Redact",
    "Projection",
];

fn is_pdf20_hn(role: &str) -> bool {
    let Some(rest) = role.strip_prefix('H') else {
        return false;
    };
    !rest.is_empty() && !rest.starts_with('0') && rest.bytes().all(|b| b.is_ascii_digit())
}

fn is_pdf20_standard(role: &str) -> bool {
    PDF20_STANDARD_ROLES.contains(&role) || is_pdf20_hn(role)
}

fn is_mathml_standard(role: &str) -> bool {
    MATHML_ROLES.contains(&role)
}

fn is_standard_in_ns(ns_uri: &str, role: &str) -> bool {
    match ns_uri {
        NS_PDF17 => is_pdf17_standard(role),
        NS_PDF20 => is_pdf20_standard(role),
        NS_MATHML => is_mathml_standard(role),
        _ => false,
    }
}

fn contains_pua(s: &str) -> bool {
    s.chars().any(|c| {
        let cp = c as u32;
        (0xE000..=0xF8FF).contains(&cp)
            || (0xF0000..=0xFFFFD).contains(&cp)
            || (0x100000..=0x10FFFD).contains(&cp)
    })
}

fn parse_pdf_version(s: &str) -> Option<(u32, u32)> {
    let s = s.trim();
    let (maj, min) = s.split_once('.')?;
    Some((maj.parse().ok()?, min.parse().ok()?))
}

fn check_version(doc: &Document, out: &mut Vec<Finding>, checks: &mut u32) {
    *checks += 1;
    let hdr = parse_pdf_version(&doc.version);
    let cat = doc
        .catalog()
        .get("Version")
        .and_then(|o| name_of(doc, o))
        .and_then(|s| parse_pdf_version(&s));
    let effective = match (hdr, cat) {
        (Some(h), Some(c)) if c > h => Some(c),
        (Some(h), _) => Some(h),
        (None, Some(c)) => Some(c),
        (None, None) => None,
    };
    if effective != Some((2, 0)) {
        add(
            out,
            "ua2-version",
            "ISO 14289-2 6.1",
            format!(
                "PDF/UA-2 requires PDF 2.0 (effective version is {:?})",
                effective.map(|(a, b)| format!("{a}.{b}"))
            ),
            true,
        );
    }
}

fn check_metadata(doc: &Document, out: &mut Vec<Finding>, checks: &mut u32) {
    // 8.11.1#2: catalog Metadata stream with /Type /Metadata and /Subtype /XML.
    *checks += 1;
    let meta_obj = doc.catalog().get("Metadata").map(|o| doc.resolve(o));
    let meta_stream = meta_obj.and_then(|o| o.as_stream());
    match meta_stream {
        None => add(
            out,
            "ua2-metadata",
            "ISO 14289-2 8.11.1",
            "catalog has no /Metadata XML stream",
            true,
        ),
        Some(s) => {
            let ty_ok = s.dict.name("Type") == Some(b"Metadata");
            let sub_ok = s.dict.name("Subtype") == Some(b"XML");
            if !ty_ok || !sub_ok {
                add(
                    out,
                    "ua2-metadata",
                    "ISO 14289-2 8.11.1",
                    "metadata stream lacks /Type /Metadata and /Subtype /XML",
                    true,
                );
            }
        }
    }

    let Some(bytes) = metadata_bytes(doc) else {
        return;
    };
    *checks += 6;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let valid_xml = std::str::from_utf8(&bytes).is_ok() && xml_well_formed(&text);
    if !valid_xml {
        add(
            out,
            "ua2-xmp-valid",
            "ISO 14289-2 8.11.1",
            "metadata stream is not well-formed XMP/XML",
            false,
        );
    }

    // 5#1, 5#2: pdfuaid:part == 2
    let part = element_text(&text, "pdfuaid", "part")
        .or_else(|| attribute_value(&text, "pdfuaid", "part"));
    match part.as_deref().map(str::trim) {
        Some("2") => {}
        Some(v) => add(
            out,
            "ua2-pdfuaid-part",
            "ISO 14289-2 5",
            format!("XMP declares pdfuaid:part={v:?}, expected \"2\""),
            true,
        ),
        None => add(
            out,
            "ua2-pdfuaid-part",
            "ISO 14289-2 5",
            "XMP does not declare PDF/UA-2 (pdfuaid:part)",
            true,
        ),
    }

    // 5#3, 5#4: part and rev in PDF/UA identification namespace must use prefix "pdfuaid".
    let ns = namespaces(&text);
    let mut wrong: Vec<(String, String)> = Vec::new();
    for (prefix, local) in prefixed_occurrences(&text) {
        if !matches!(local.as_str(), "part" | "rev") {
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
        add(
            out,
            "ua2-xmp-prefix",
            "ISO 14289-2 5",
            format!(
                "PDF/UA identification property {local:?} uses prefix {prefix:?}, not \"pdfuaid\""
            ),
            false,
        );
    }

    // 5#5: pdfuaid:rev == "2024".
    let rev =
        element_text(&text, "pdfuaid", "rev").or_else(|| attribute_value(&text, "pdfuaid", "rev"));
    match rev.as_deref().map(str::trim) {
        Some("2024") => {}
        Some(v) => add(
            out,
            "ua2-pdfuaid-rev",
            "ISO 14289-2 5",
            format!("XMP declares pdfuaid:rev={v:?}, expected \"2024\""),
            true,
        ),
        None => add(
            out,
            "ua2-pdfuaid-rev",
            "ISO 14289-2 5",
            "XMP does not declare pdfuaid:rev=\"2024\"",
            true,
        ),
    }

    // 8.11.1#1: dc:title present and non-empty.
    let title = element_text(&text, "dc", "title")
        .or_else(|| attribute_value(&text, "dc", "title"))
        .filter(|t| !t.trim().is_empty());
    if title.is_none() {
        add(
            out,
            "ua2-dc-title",
            "ISO 14289-2 8.11.1",
            "XMP has no non-empty dc:title",
            true,
        );
    }
}

// ============================================================================
// Content stream walker (8.2.2, 8.4.3, 8.4.4 property list Lang, font usage)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    Artifact,
    Tagged,
    Other,
}

struct ContentWalk<'a> {
    doc: &'a Document,
    mcids: Vec<u32>,
    untagged: u32,
    bad_prop_lang: u32,
    pua_prop_text: u32,
    used_fonts: BTreeSet<u32>,
    font_usage: BTreeMap<u32, crate::content::FontUsage>,
    form_path: BTreeSet<u32>,
    forms: &'a mut BTreeMap<u32, FormFacts>,
}

fn props<'a>(doc: &'a Document, resources: Option<&'a Dict>, o: &'a Object) -> Option<&'a Dict> {
    let r = doc.resolve(o);
    if let Some(d) = r.as_dict() {
        return Some(d);
    }
    let name = r.as_name()?;
    let props = resources?.get("Properties").map(|p| doc.resolve(p))?;
    let pd = props.as_dict()?;
    pd.get(std::str::from_utf8(name).ok()?)
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
}

fn xobject<'a>(doc: &'a Document, resources: Option<&'a Dict>, name: &[u8]) -> Option<&'a Object> {
    let xo = resources?.get("XObject").map(|o| doc.resolve(o))?;
    xo.as_dict()?.get(std::str::from_utf8(name).ok()?)
}

impl<'a> ContentWalk<'a> {
    fn font(&self, resources: Option<&Dict>, name: &[u8]) -> Option<u32> {
        let fonts = resources?.get("Font").map(|o| self.doc.resolve(o))?;
        let n = std::str::from_utf8(name).ok()?;
        fonts.as_dict()?.get(n)?.as_ref()
    }

    fn mark(
        &mut self,
        op: &Op,
        resources: Option<&Dict>,
        stack: &mut Vec<Mark>,
        current_font: &mut Option<u32>,
    ) {
        let doc = self.doc;
        match op.op.as_slice() {
            b"BDC" | b"BMC" => {
                let tag = op.args.first().map(|o| doc.resolve(o));
                let artifact = tag
                    .and_then(|o| o.as_name())
                    .is_some_and(|n| n == b"Artifact");
                let prop_dict = if op.op == b"BDC" {
                    op.args.get(1).and_then(|o| props(doc, resources, o))
                } else {
                    None
                };
                if let Some(pd) = prop_dict {
                    // 8.4.4#2: Lang entry in property list must be a valid RFC 3066 tag.
                    if let Some(lang_obj) = pd.get("Lang") {
                        match text_of(doc, lang_obj) {
                            Some(lang) => {
                                if !valid_lang_tag(&lang) {
                                    self.bad_prop_lang += 1;
                                }
                                if contains_pua(&lang) {
                                    self.pua_prop_text += 1;
                                }
                            }
                            None => self.bad_prop_lang += 1,
                        }
                    }
                    // 8.4.3#2, #3 & 8.6#1: ActualText / Alt / E in property list must not use PUA.
                    for key in ["ActualText", "Alt", "E"] {
                        if let Some(s) = pd.get(key).and_then(|o| text_of(doc, o))
                            && contains_pua(&s)
                        {
                            self.pua_prop_text += 1;
                        }
                    }
                }
                let tagged = if artifact {
                    false
                } else {
                    prop_dict
                        .and_then(|d| d.get("MCID"))
                        .and_then(|o| int_of(doc, o))
                        .is_some()
                };
                let mark = if artifact {
                    Mark::Artifact
                } else if tagged {
                    Mark::Tagged
                } else {
                    Mark::Other
                };
                if tagged
                    && let Some(mcid) = prop_dict
                        .and_then(|d| d.get("MCID"))
                        .and_then(|o| int_of(doc, o))
                    && mcid >= 0
                    && mcid <= u32::MAX as i64
                {
                    self.mcids.push(mcid as u32);
                }
                stack.push(mark);
            }
            b"EMC" => {
                stack.pop();
            }
            _ => {}
        }
        if op.is("Tf")
            && let Some(name) = op.args.first().and_then(|o| o.as_name())
        {
            *current_font = self.font(resources, name);
        }
    }

    fn item(
        &mut self,
        stack: &[Mark],
        inherited_marked: bool,
        current_font: Option<u32>,
        text: bool,
    ) {
        let marked = inherited_marked || stack.iter().any(|m| *m != Mark::Other);
        if !marked {
            self.untagged += 1;
        }
        if text && let Some(f) = current_font {
            self.used_fonts.insert(f);
        }
    }

    fn record_text(&mut self, op: &Op, current_font: Option<u32>, render_mode: i64) {
        let Some(f) = current_font else {
            return;
        };
        let entry = self.font_usage.entry(f).or_default();
        let target = if render_mode == 3 {
            &mut entry.invisible
        } else {
            &mut entry.rendered
        };
        match op.op.as_slice() {
            b"Tj" | b"'" => {
                if let Some(s) = op.args.first().and_then(|o| o.as_string())
                    && !s.is_empty()
                {
                    target.insert(s.to_vec());
                }
            }
            b"\"" => {
                if let Some(s) = op.args.get(2).and_then(|o| o.as_string())
                    && !s.is_empty()
                {
                    target.insert(s.to_vec());
                }
            }
            b"TJ" => {
                if let Some(items) = op.args.first().and_then(|o| o.as_array()) {
                    for it in items {
                        if let Some(s) = it.as_string()
                            && !s.is_empty()
                        {
                            target.insert(s.to_vec());
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn walk(
        &mut self,
        data: &[u8],
        resources: Option<&Dict>,
        depth: usize,
        inherited_marked: bool,
    ) {
        if depth > 16 || data.is_empty() {
            return;
        }
        let ops = pdf_content::parse(data);
        let mut stack: Vec<Mark> = Vec::new();
        let mut current_font: Option<u32> = None;
        let mut render_mode: i64 = 0;
        let mut gs_stack: Vec<(Option<u32>, i64)> = Vec::new();
        for op in &ops {
            match op.op.as_slice() {
                b"q" => {
                    gs_stack.push((current_font, render_mode));
                }
                b"Q" => {
                    if let Some((f, m)) = gs_stack.pop() {
                        current_font = f;
                        render_mode = m;
                    }
                }
                b"Tr" => {
                    if let Some(m) = op.args.first().and_then(|o| int_of(self.doc, o)) {
                        render_mode = m;
                    }
                }
                b"BDC" | b"BMC" | b"EMC" | b"Tf" => {
                    self.mark(op, resources, &mut stack, &mut current_font);
                }
                b"Tj" | b"TJ" | b"'" | b"\"" => {
                    self.item(&stack, inherited_marked, current_font, true);
                    self.record_text(op, current_font, render_mode);
                }
                b"BI" | b"S" | b"s" | b"f" | b"F" | b"f*" | b"B" | b"B*" | b"b" | b"b*" | b"sh" => {
                    self.item(&stack, inherited_marked, current_font, false);
                }
                b"Do" => {
                    let Some(name) = op.args.first().and_then(|o| o.as_name()) else {
                        continue;
                    };
                    let Some(obj) = xobject(self.doc, resources, name) else {
                        continue;
                    };
                    let resolved = self.doc.resolve(obj);
                    let Some(stream) = resolved.as_stream() else {
                        continue;
                    };
                    let subtype = stream.dict.name("Subtype");
                    if subtype == Some(b"Image") {
                        self.item(&stack, inherited_marked, current_font, false);
                    } else if subtype == Some(b"Form")
                        && depth < 16
                        && let Some(r) = obj.as_ref()
                    {
                        let mut resources2 = stream
                            .dict
                            .get("Resources")
                            .map(|o| self.doc.resolve(o))
                            .and_then(|o| o.as_dict());
                        if resources2.is_none() {
                            resources2 = resources;
                        }
                        let cur_marked =
                            inherited_marked || stack.iter().any(|m| *m != Mark::Other);
                        self.walk_form(r, stream, resources2, depth + 1, cur_marked);
                    }
                }
                _ => {}
            }
        }
    }

    fn walk_form(
        &mut self,
        obj: u32,
        stream: &Stream,
        resources: Option<&Dict>,
        depth: usize,
        inherited_marked: bool,
    ) {
        if self.form_path.contains(&obj) {
            return;
        }
        self.form_path.insert(obj);
        let entry = self.forms.entry(obj).or_insert_with(|| FormFacts {
            object: obj,
            struct_parents: int_of(
                self.doc,
                stream.dict.get("StructParents").unwrap_or(&Object::Null),
            ),
            ..Default::default()
        });
        entry.uses += 1;
        entry.struct_parents = int_of(
            self.doc,
            stream.dict.get("StructParents").unwrap_or(&Object::Null),
        );
        let data = filters::decode_full(stream).unwrap_or_default();
        let before = self.mcids.len();
        self.walk(&data, resources, depth, inherited_marked);
        let mcids: Vec<u32> = self.mcids[before..].to_vec();
        self.mcids.truncate(before);
        if let Some(f) = self.forms.get_mut(&obj) {
            f.mcids.extend(mcids);
            f.mcids.sort_unstable();
            f.mcids.dedup();
        }
        self.form_path.remove(&obj);
    }
}

fn page_resources(doc: &Document, page: u32) -> Option<&Dict> {
    let mut cur = page;
    for _ in 0..16 {
        let d = doc.get(cur)?.as_dict()?;
        if let Some(r) = d.get("Resources") {
            return doc.resolve(r).as_dict();
        }
        cur = d.get("Parent")?.as_ref()?;
    }
    None
}

fn content_bytes(doc: &Document, o: &Object) -> Vec<u8> {
    let mut out = Vec::new();
    fn append(doc: &Document, o: &Object, out: &mut Vec<u8>, depth: usize) {
        if depth > 8 {
            return;
        }
        match doc.resolve(o) {
            Object::Stream(s) => {
                if let Some(data) = filters::decode_full(s) {
                    out.extend_from_slice(&data);
                    out.push(b'\n');
                }
            }
            Object::Array(items) => {
                for it in items {
                    append(doc, it, out, depth + 1);
                }
            }
            _ => {}
        }
    }
    append(doc, o, &mut out, 0);
    out
}

fn check_content(doc: &Document, out: &mut Vec<Finding>, checks: &mut u32) -> ContentFacts {
    let mut facts = ContentFacts::default();
    let mut forms: BTreeMap<u32, FormFacts> = BTreeMap::new();
    let pages = doc.pages();
    let mut total_bad_prop_lang = 0u32;
    let mut total_pua_prop = 0u32;
    for (index, page_obj) in pages.iter().copied().enumerate() {
        let Some(dict) = doc.get(page_obj).and_then(|o| o.as_dict()) else {
            continue;
        };
        let resources = page_resources(doc, page_obj);
        let data = dict
            .get("Contents")
            .map(|c| content_bytes(doc, c))
            .unwrap_or_default();
        let mut walk = ContentWalk {
            doc,
            mcids: Vec::new(),
            untagged: 0,
            bad_prop_lang: 0,
            pua_prop_text: 0,
            used_fonts: BTreeSet::new(),
            font_usage: BTreeMap::new(),
            form_path: BTreeSet::new(),
            forms: &mut forms,
        };
        walk.walk(&data, resources, 0, false);
        let untagged = walk.untagged;
        total_bad_prop_lang += walk.bad_prop_lang;
        total_pua_prop += walk.pua_prop_text;
        let used_fonts = std::mem::take(&mut walk.used_fonts);
        let font_usage = std::mem::take(&mut walk.font_usage);
        let mut mcids = std::mem::take(&mut walk.mcids);
        drop(walk);

        if untagged > 0 {
            add_at(
                out,
                "ua2-content-tagged",
                "ISO 14289-2 8.2.2",
                format!("{untagged} page content item(s) neither tagged nor marked as Artifact"),
                true,
                Some(index as u32),
                Some(page_obj),
            );
        }
        facts.used_fonts.extend(used_fonts);
        for (f, u) in font_usage {
            let entry = facts.font_usage.entry(f).or_default();
            entry.rendered.extend(u.rendered);
            entry.invisible.extend(u.invisible);
        }
        mcids.sort_unstable();
        mcids.dedup();
        facts.pages.push(PageFacts {
            index: index as u32,
            struct_parents: int_of(doc, dict.get("StructParents").unwrap_or(&Object::Null)),
            mcids,
        });
    }
    *checks += 3;
    if total_bad_prop_lang > 0 {
        add(
            out,
            "ua2-lang-valid",
            "ISO 14289-2 8.4.4",
            format!(
                "{total_bad_prop_lang} marked-content property list /Lang value(s) are not valid RFC 3066 tags"
            ),
            true,
        );
    }
    if total_pua_prop > 0 {
        add(
            out,
            "ua2-pua-alt-actualtext",
            "ISO 14289-2 8.4.3",
            format!(
                "{total_pua_prop} marked-content property list text string(s) contain Unicode PUA characters"
            ),
            false,
        );
    }
    for form in forms.into_values() {
        facts.forms.push(form);
    }
    facts
}

// ============================================================================
// PDF 2.0 Namespaces & RoleMapNS resolution (ISO 32000-2 14.8.6, ISO 14289-2 8.2.4)
// ============================================================================

struct NsInfo {
    uri: String,
    /// Map from source role name -> (target_role, target_ns_obj_num_if_explicit)
    role_map_ns: BTreeMap<String, (String, Option<u32>)>,
}

struct RoleResolver {
    /// All Namespace dictionaries indexed by object number.
    ns_map: BTreeMap<u32, NsInfo>,
    /// Legacy PDF 1.7 /StructTreeRoot /RoleMap (default PDF 1.7 namespace).
    legacy_role_map: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
struct RoleResolution {
    /// Final resolved standard role name (or last role reached if unmapped).
    role: String,
    /// Final resolved namespace URI.
    ns_uri: String,
    /// True if resolved to a standard role in PDF 1.7, PDF 2.0, or MathML.
    is_standard: bool,
    /// True if a circular mapping was encountered.
    circular: bool,
    /// Some((ns_uri, role)) if a role in an explicitly provided namespace mapped
    /// directly or transitively to another role in the same namespace.
    same_ns_remap: Option<(String, String)>,
    /// Some(role) if a standard role was remapped to a non-standard role.
    remapped_standard: Option<String>,
}

impl RoleResolver {
    fn load(doc: &Document, root: &Dict) -> Self {
        let mut ns_map = BTreeMap::new();
        // Collect every Namespace dictionary in the document (from StructTreeRoot /Namespaces
        // and any /NS or /RoleMapNS references).
        for (num, obj) in doc.objects.iter() {
            let Some(d) = obj.as_dict() else {
                continue;
            };
            if d.name("Type") != Some(b"Namespace") && !d.has("NS") {
                continue;
            }
            let Some(uri) = d.get("NS").and_then(|o| text_of(doc, o)) else {
                continue;
            };
            let mut role_map_ns = BTreeMap::new();
            if let Some(rm) = d.get("RoleMapNS").and_then(|o| dict_of(doc, o)) {
                for (k, v) in rm.iter() {
                    let src = String::from_utf8_lossy(k).into_owned();
                    let resolved_v = doc.resolve(v);
                    if let Some(name) = resolved_v.as_name() {
                        role_map_ns.insert(src, (String::from_utf8_lossy(name).into_owned(), None));
                    } else if let Some(arr) = resolved_v.as_array()
                        && !arr.is_empty()
                        && let Some(tname) = name_of(doc, &arr[0])
                    {
                        let target_ns = arr.get(1).and_then(|o| o.as_ref());
                        role_map_ns.insert(src, (tname, target_ns));
                    }
                }
            }
            ns_map.insert(*num, NsInfo { uri, role_map_ns });
        }
        let legacy_role_map = load_role_map(doc, root);
        Self {
            ns_map,
            legacy_role_map,
        }
    }

    fn uri_of(&self, ns_obj: Option<u32>) -> String {
        match ns_obj.and_then(|n| self.ns_map.get(&n)) {
            Some(info) => info.uri.clone(),
            None => NS_PDF17.to_string(),
        }
    }

    /// Resolve a structure element's `(ns_obj, raw_role)` through `/RoleMapNS` and `/RoleMap`.
    fn resolve(&self, start_ns: Option<u32>, raw_role: &str) -> RoleResolution {
        let mut cur_ns = start_ns;
        let mut cur_uri = self.uri_of(cur_ns);
        let mut cur_role = raw_role.to_string();

        // Track visited `(uri, role)` pairs for cycle detection.
        let mut visited: Vec<(Option<u32>, String, String)> = Vec::new();
        let mut circular = false;
        let mut same_ns_remap: Option<(String, String)> = None;
        let mut remapped_standard: Option<String> = None;

        for _ in 0..64 {
            // Check cycle before stepping.
            if visited
                .iter()
                .any(|(_, u, r)| u == &cur_uri && r == &cur_role)
            {
                circular = true;
                break;
            }
            // Check 8.2.4#3: did any earlier step with an explicitly provided namespace
            // have the same namespace URI as this step (different role)?
            if same_ns_remap.is_none() {
                for (prev_ns, prev_u, prev_r) in &visited {
                    if prev_ns.is_some() && prev_u == &cur_uri && prev_r != &cur_role {
                        same_ns_remap = Some((prev_u.clone(), prev_r.clone()));
                        break;
                    }
                }
            }

            visited.push((cur_ns, cur_uri.clone(), cur_role.clone()));

            // Look up a mapping out of `(cur_ns, cur_role)`.
            let next: Option<(String, Option<u32>, String)> = if let Some(ns_num) = cur_ns {
                self.ns_map
                    .get(&ns_num)
                    .and_then(|info| info.role_map_ns.get(&cur_role))
                    .map(|(trole, tns)| (trole.clone(), *tns, self.uri_of(*tns)))
            } else {
                // Default PDF 1.7 namespace: consult /StructTreeRoot /RoleMap.
                self.legacy_role_map
                    .get(&cur_role)
                    .map(|trole| (trole.clone(), None, NS_PDF17.to_string()))
            };

            match next {
                Some((next_role, next_ns, next_uri)) => {
                    // Record if a standard type in PDF 1.7/2.0 was remapped to a non-standard type
                    // (8.2.4#4). Note: mapping PDF 1.7 `Note` to PDF 2.0 `FENote` is allowed.
                    if is_standard_in_ns(&cur_uri, &cur_role)
                        && !is_standard_in_ns(&next_uri, &next_role)
                        && remapped_standard.is_none()
                    {
                        remapped_standard = Some(cur_role.clone());
                    }
                    cur_role = next_role;
                    cur_ns = next_ns;
                    cur_uri = next_uri;
                }
                None => break,
            }
        }

        let is_std = is_standard_in_ns(&cur_uri, &cur_role);
        // If we started from a standard type and remapped it (e.g. H1 -> Standard in /RoleMap),
        // also ensure remapped_standard is noted if it didn't land on a standard type.
        if !is_std
            && remapped_standard.is_none()
            && let Some((_, u, r)) = visited.first()
            && is_standard_in_ns(u, r)
        {
            remapped_standard = Some(r.clone());
        }

        RoleResolution {
            role: cur_role,
            ns_uri: cur_uri,
            is_standard: is_std,
            circular,
            same_ns_remap,
            remapped_standard,
        }
    }
}

// ============================================================================
// Structure tree walk & ISO 14289-2 8.2 checks
// ============================================================================

struct Elem<'a> {
    dict: &'a Dict,
    raw_role: String,
    res: RoleResolution,
    parent: Option<usize>,
    has_p: bool,
    has_alt: bool,
    has_actual_text: bool,
    alt: Option<String>,
    actual_text: Option<String>,
    id: Option<String>,
    lang: Option<String>,
    mcids: Vec<u32>,
    objr_objs: Vec<u32>,
    kid_indices: Vec<usize>,
}

struct StructWalker<'a, 'r> {
    doc: &'a Document,
    resolver: &'r RoleResolver,
    elems: Vec<Elem<'a>>,
    root_kids: Vec<usize>,
    seen: HashSet<u32>,
}

fn is_struct_dict(d: &Dict) -> bool {
    d.name("S").is_some() || d.name("Type") == Some(b"StructElem") || d.has("P") || d.has("K")
}

impl<'a> StructWalker<'a, '_> {
    fn walk_k(
        &mut self,
        k: &'a Object,
        current: Option<usize>,
        parent: Option<usize>,
        depth: usize,
    ) {
        if depth > 64 {
            return;
        }
        match k {
            Object::Array(items) => {
                for item in items {
                    self.walk_k(item, current, parent, depth + 1);
                }
            }
            Object::Int(m) => {
                if let (Some(i), Ok(m)) = (current, u32::try_from(*m)) {
                    self.elems[i].mcids.push(m);
                }
            }
            Object::Ref(r) => {
                if self.seen.contains(r) {
                    return;
                }
                let Some(d) = self.doc.get(*r).and_then(|o| o.as_dict()) else {
                    return;
                };
                self.walk_dict(d, Some(*r), current, parent, depth + 1);
            }
            Object::Dict(d) => self.walk_dict(d, None, current, parent, depth + 1),
            _ => {}
        }
    }

    fn walk_dict(
        &mut self,
        d: &'a Dict,
        obj: Option<u32>,
        current: Option<usize>,
        parent: Option<usize>,
        depth: usize,
    ) {
        if d.name("Type") == Some(b"MCR") {
            if let Some(mcid) = d.get("MCID").and_then(|o| int_of(self.doc, o))
                && mcid >= 0
                && mcid <= u32::MAX as i64
                && let Some(i) = current
            {
                self.elems[i].mcids.push(mcid as u32);
            }
            return;
        }
        if d.name("Type") == Some(b"OBJR") {
            if let Some(target) = d.get("Obj").and_then(|o| o.as_ref())
                && let Some(i) = current
            {
                self.elems[i].objr_objs.push(target);
            }
            return;
        }
        if !is_struct_dict(d) {
            if let Some(k) = d.get("K") {
                self.walk_k(k, current, parent, depth + 1);
            }
            return;
        }
        if let Some(r) = obj
            && !self.seen.insert(r)
        {
            return;
        }
        let raw_role = d
            .get("S")
            .and_then(|o| name_of(self.doc, o))
            .unwrap_or_default();
        if raw_role.is_empty()
            && d.name("Type") != Some(b"StructElem")
            && !d.has("P")
            && !d.has("K")
        {
            return;
        }
        let ns_obj = d.get("NS").and_then(|o| o.as_ref());
        let res = self.resolver.resolve(ns_obj, &raw_role);
        let alt = d.get("Alt").and_then(|o| text_of(self.doc, o));
        let actual_text = d.get("ActualText").and_then(|o| text_of(self.doc, o));
        let idx = self.elems.len();
        self.elems.push(Elem {
            dict: d,
            raw_role,
            res,
            parent,
            has_p: d.has("P"),
            has_alt: alt.is_some(),
            has_actual_text: actual_text.is_some(),
            alt,
            actual_text,
            id: d.get("ID").and_then(|o| text_of(self.doc, o)),
            lang: d.get("Lang").and_then(|o| text_of(self.doc, o)),
            mcids: Vec::new(),
            objr_objs: Vec::new(),
            kid_indices: Vec::new(),
        });
        match parent {
            Some(p) => self.elems[p].kid_indices.push(idx),
            None => self.root_kids.push(idx),
        }
        if let Some(k) = d.get("K") {
            self.walk_k(k, Some(idx), Some(idx), depth + 1);
        }
    }
}

fn table_span(doc: &Document, d: &Dict, class_map: Option<&Dict>, key: &str) -> usize {
    for a in class_attr_dicts(doc, d, class_map) {
        if let Some(v) = a.get(key).and_then(|o| int_of(doc, o))
            && v >= 1
        {
            return (v as usize).min(1000);
        }
    }
    1
}

fn scope_of(doc: &Document, d: &Dict, class_map: Option<&Dict>) -> Option<String> {
    for a in class_attr_dicts(doc, d, class_map) {
        if let Some(s) = a.get("Scope").and_then(|o| name_of(doc, o)) {
            return Some(s);
        }
    }
    None
}

fn headers_of(doc: &Document, d: &Dict, class_map: Option<&Dict>) -> Vec<String> {
    let mut out = Vec::new();
    let collect = |o: &Object, out: &mut Vec<String>| {
        if let Some(items) = array_of(doc, o) {
            for it in items {
                if let Some(s) = text_of(doc, it) {
                    out.push(s);
                }
            }
        }
    };
    if let Some(h) = d.get("Headers") {
        collect(h, &mut out);
    }
    for a in class_attr_dicts(doc, d, class_map) {
        if let Some(h) = a.get("Headers") {
            collect(h, &mut out);
        }
    }
    out
}

fn list_numbering_of(doc: &Document, d: &Dict, class_map: Option<&Dict>) -> Option<String> {
    for a in class_attr_dicts(doc, d, class_map) {
        if let Some(ln) = a.get("ListNumbering").and_then(|o| name_of(doc, o)) {
            return Some(ln);
        }
    }
    None
}

#[derive(Clone)]
struct CellInfo {
    elem_idx: usize,
    row: usize,
    col: usize,
    row_span: usize,
    col_span: usize,
    is_th: bool,
    in_thead: bool,
    scope: Option<String>,
    id: Option<String>,
    headers: Vec<String>,
    has_content: bool,
}

fn check_table(
    doc: &Document,
    elems: &[Elem<'_>],
    table_idx: usize,
    class_map: Option<&Dict>,
    out: &mut Vec<Finding>,
) {
    // Collect row groups: each group is (is_thead, vec of TR elem indices).
    let mut groups: Vec<(bool, Vec<usize>)> = Vec::new();
    let mut ungrouped: Vec<usize> = Vec::new();
    for &kid in &elems[table_idx].kid_indices {
        match elems[kid].res.role.as_str() {
            "TR" => ungrouped.push(kid),
            "THead" | "TBody" | "TFoot" => {
                if !ungrouped.is_empty() {
                    groups.push((false, std::mem::take(&mut ungrouped)));
                }
                let is_thead = elems[kid].res.role == "THead";
                let mut rows = Vec::new();
                for &gk in &elems[kid].kid_indices {
                    if elems[gk].res.role == "TR" {
                        rows.push(gk);
                    }
                }
                if !rows.is_empty() {
                    groups.push((is_thead, rows));
                }
            }
            _ => {}
        }
    }
    if !ungrouped.is_empty() {
        groups.push((false, ungrouped));
    }

    let total_rows: usize = groups.iter().map(|(_, r)| r.len()).sum();
    if total_rows == 0 {
        return;
    }

    let mut has_intersection = false;
    let mut bad_row_span = false;
    let mut row_col_counts: Vec<usize> = Vec::with_capacity(total_rows);
    let mut cells: Vec<CellInfo> = Vec::new();
    let mut global_row = 0usize;

    for (is_thead, rows) in &groups {
        let g_rows = rows.len();
        // Grid of occupied (r, c) within this row group.
        let mut occupied: Vec<Vec<bool>> = vec![Vec::new(); g_rows];
        for (lr, &row_idx) in rows.iter().enumerate() {
            let mut c = 0usize;
            for &cell_idx in &elems[row_idx].kid_indices {
                let role = elems[cell_idx].res.role.as_str();
                if !matches!(role, "TH" | "TD") {
                    continue;
                }
                while c < occupied[lr].len() && occupied[lr][c] {
                    c += 1;
                }
                let cs = table_span(doc, elems[cell_idx].dict, class_map, "ColSpan");
                let rs = table_span(doc, elems[cell_idx].dict, class_map, "RowSpan");
                if lr + rs > g_rows {
                    bad_row_span = true;
                }
                for dr in 0..rs {
                    let rr = lr + dr;
                    if rr >= g_rows {
                        break;
                    }
                    if occupied[rr].len() < c + cs {
                        occupied[rr].resize(c + cs, false);
                    }
                    for dc in 0..cs {
                        if occupied[rr][c + dc] {
                            has_intersection = true;
                        }
                        occupied[rr][c + dc] = true;
                    }
                }
                let has_content = !elems[cell_idx].mcids.is_empty()
                    || !elems[cell_idx].kid_indices.is_empty()
                    || !elems[cell_idx].objr_objs.is_empty();
                cells.push(CellInfo {
                    elem_idx: cell_idx,
                    row: global_row + lr,
                    col: c,
                    row_span: rs,
                    col_span: cs,
                    is_th: role == "TH",
                    in_thead: *is_thead,
                    scope: scope_of(doc, elems[cell_idx].dict, class_map),
                    id: elems[cell_idx].id.clone(),
                    headers: headers_of(doc, elems[cell_idx].dict, class_map),
                    has_content,
                });
                c += cs;
            }
            row_col_counts.push(occupied[lr].len());
        }
        // Check column row-span consistency within the group: every occupied column should be
        // covered in every row of the group.
        let max_cols = occupied.iter().map(Vec::len).max().unwrap_or(0);
        for row_occ in &occupied {
            if row_occ.len() != max_cols || row_occ.iter().any(|&v| !v) {
                // Handled by row_col_counts difference or intersection; don't double-flag unless needed.
            }
        }
        global_row += g_rows;
    }

    let mut irregular = false;
    if has_intersection {
        irregular = true;
        add(
            out,
            "ua2-table-intersection",
            "ISO 14289-2 8.2.5.26",
            "table has overlapping cells",
            false,
        );
    }
    if bad_row_span {
        irregular = true;
        add(
            out,
            "ua2-table-rowspan",
            "ISO 14289-2 8.2.5.26",
            "table cell RowSpan extends past its row group or table",
            false,
        );
    }
    if let Some(&first_cols) = row_col_counts.first()
        && row_col_counts.iter().any(|&c| c != first_cols)
    {
        irregular = true;
        add(
            out,
            "ua2-table-columns",
            "ISO 14289-2 8.2.5.26",
            format!("table rows span different numbers of columns: {row_col_counts:?}"),
            false,
        );
    }
    if irregular {
        return;
    }

    // 8.2.5.26#5 & #6: When a table contains TH cells, every TD must be associated with
    // headers via valid /Headers IDs or algorithmic Scope determination.
    let th_cells: Vec<&CellInfo> = cells.iter().filter(|c| c.is_th).collect();
    if th_cells.is_empty() {
        return;
    }
    let th_ids: BTreeSet<String> = th_cells.iter().filter_map(|c| c.id.clone()).collect();

    let mut missing_headers = 0u32;
    let mut unknown_headers = 0u32;
    for td in cells.iter().filter(|c| !c.is_th) {
        // Explicit /Headers check.
        if !td.headers.is_empty() {
            let bad: Vec<&String> = td.headers.iter().filter(|h| !th_ids.contains(*h)).collect();
            if bad.is_empty() {
                continue;
            }
            // If explicit Headers reference unknown IDs, check whether algorithmic determination
            // still connects headers (ISO 14289-2 8.2.5.26#6).
            if !td_has_algorithmic_header(td, &th_cells) {
                unknown_headers += 1;
            }
            continue;
        }
        // Empty corner/spacer TD (no content, e.g. top-left cell above/before all headers).
        if !td.has_content {
            continue;
        }
        if !td_has_algorithmic_header(td, &th_cells) {
            missing_headers += 1;
        }
    }
    if missing_headers > 0 {
        add(
            out,
            "ua2-table-headers",
            "ISO 14289-2 8.2.5.26",
            format!(
                "{missing_headers} TD cell(s) have no /Headers attribute and headers cannot be determined algorithmically"
            ),
            false,
        );
    }
    if unknown_headers > 0 {
        add(
            out,
            "ua2-table-headers-unknown",
            "ISO 14289-2 8.2.5.26",
            format!("{unknown_headers} TD cell(s) reference undefined /Headers ID(s)"),
            false,
        );
    }
    // Keep elem_idx used for potential future diagnostics.
    let _ = cells.first().map(|c| c.elem_idx);
}

fn td_has_algorithmic_header(td: &CellInfo, th_cells: &[&CellInfo]) -> bool {
    // Column header: TH above TD with overlapping columns and Scope Column/Both (or in THead with valid/absent Scope).
    let has_col_hdr = th_cells.iter().any(|th| {
        th.row < td.row
            && th.col < td.col + td.col_span
            && td.col < th.col + th.col_span
            && match th.scope.as_deref() {
                Some("Column" | "Both") => true,
                None => th.in_thead,
                _ => false,
            }
    });
    // Row header: TH to the left of TD with overlapping rows and Scope Row/Both.
    let has_row_hdr = th_cells.iter().any(|th| {
        th.col < td.col
            && th.row < td.row + td.row_span
            && td.row < th.row + th.row_span
            && matches!(th.scope.as_deref(), Some("Row" | "Both"))
    });
    has_col_hdr || has_row_hdr
}

fn elem_or_descendant_has_ref(elems: &[Elem<'_>], idx: usize, depth: usize) -> bool {
    if depth > 16 {
        return false;
    }
    if elems[idx].dict.has("Ref") {
        return true;
    }
    elems[idx]
        .kid_indices
        .iter()
        .any(|&k| elem_or_descendant_has_ref(elems, k, depth + 1))
}

fn elem_has_lbl_child(elems: &[Elem<'_>], idx: usize) -> bool {
    elems[idx]
        .kid_indices
        .iter()
        .any(|&k| elems[k].res.role == "Lbl")
}

/// Canonical target description of a Link annotation for ISO 14289-2 8.2.5.20#2 comparison.
fn link_target_key(doc: &Document, annot: &Dict) -> Option<String> {
    if let Some(dest) = annot.get("Dest") {
        return Some(format!("DEST:{}", dest_target_key(doc, dest)));
    }
    if let Some(act) = annot.get("A").and_then(|o| dict_of(doc, o)) {
        let s = act
            .get("S")
            .and_then(|o| name_of(doc, o))
            .unwrap_or_default();
        match s.as_str() {
            "GoTo" => {
                if let Some(sd) = act.get("SD") {
                    return Some(format!("GOTO_SD:{}", dest_target_key(doc, sd)));
                }
                if let Some(d) = act.get("D") {
                    return Some(format!("GOTO_D:{}", dest_target_key(doc, d)));
                }
            }
            "URI" => {
                if let Some(u) = act.get("URI").and_then(|o| text_of(doc, o)) {
                    return Some(format!("URI:{u}"));
                }
            }
            "GoToR" | "GoToE" => {
                let f = act
                    .get("F")
                    .and_then(|o| text_of(doc, o))
                    .unwrap_or_default();
                let d = act
                    .get("D")
                    .map(|o| dest_target_key(doc, o))
                    .unwrap_or_default();
                return Some(format!("{s}:{f}:{d}"));
            }
            _ => {
                return Some(format!("ACT:{s}"));
            }
        }
    }
    None
}

fn dest_target_key(doc: &Document, o: &Object) -> String {
    match doc.resolve(o) {
        Object::Array(items) => {
            let first = match items.first() {
                Some(Object::Ref(r)) => format!("R{r}"),
                Some(Object::Int(i)) => format!("I{i}"),
                Some(other) => format!("{other:?}"),
                None => String::new(),
            };
            let rest: Vec<String> = items
                .iter()
                .skip(1)
                .map(|it| match doc.resolve(it) {
                    Object::Name(n) => format!("/{}", String::from_utf8_lossy(n)),
                    Object::Int(i) => i.to_string(),
                    Object::Real(r) => format!("{r:.3}"),
                    Object::Null => "null".to_string(),
                    other => format!("{other:?}"),
                })
                .collect();
            format!("[{first};{}]", rest.join(","))
        }
        Object::Name(n) => format!("N:{}", String::from_utf8_lossy(n)),
        Object::String(s) => format!("S:{}", pagetree_pdfobj::text::decode_text_string(s)),
        other => format!("{other:?}"),
    }
}

struct StructInfo<'a> {
    elems: Vec<Elem<'a>>,
    parent_tree: Option<ParentTree<'a>>,
    resolver: RoleResolver,
}

fn check_structure<'a>(
    doc: &'a Document,
    root: &'a Dict,
    facts: &ContentFacts,
    out: &mut Vec<Finding>,
    checks: &mut u32,
) -> StructInfo<'a> {
    *checks += 12;
    let resolver = RoleResolver::load(doc, root);
    let class_map = root.get("ClassMap").and_then(|o| dict_of(doc, o));

    let mut walker = StructWalker {
        doc,
        resolver: &resolver,
        elems: Vec::new(),
        root_kids: Vec::new(),
        seen: HashSet::new(),
    };
    if let Some(k) = root.get("K") {
        walker.walk_k(k, None, None, 0);
    }
    let elems = walker.elems;
    let root_kids = walker.root_kids;

    // 8.2.5.2#1 & #2: StructTreeRoot shall contain a single Document element as its only child,
    // and its namespace must be http://iso.org/pdf2/ssn.
    if root_kids.len() != 1 || elems[root_kids[0]].res.role != "Document" {
        let found: Vec<&str> = root_kids
            .iter()
            .map(|&i| elems[i].res.role.as_str())
            .collect();
        add(
            out,
            "ua2-root-document",
            "ISO 14289-2 8.2.5.2",
            format!(
                "StructTreeRoot contains {found:?} instead of a single Document structure element"
            ),
            true,
        );
    } else if elems[root_kids[0]].res.ns_uri != NS_PDF20 {
        add(
            out,
            "ua2-root-document-ns",
            "ISO 14289-2 8.2.5.2",
            format!(
                "root Document element namespace is {:?}, expected {:?}",
                elems[root_kids[0]].res.ns_uri, NS_PDF20
            ),
            true,
        );
    }

    // Per-element checks.
    let mut missing_p = 0u32;
    let mut bad_lang = 0u32;
    let mut pua_alt = 0u32;
    let mut unmapped_roles: BTreeSet<String> = BTreeSet::new();
    let mut circular_roles: BTreeSet<String> = BTreeSet::new();
    let mut same_ns_roles: BTreeSet<(String, String)> = BTreeSet::new();
    let mut remapped_std_roles: BTreeSet<String> = BTreeSet::new();
    let mut uses_h = false;
    let mut uses_note = false;
    let mut bad_fenote_type = 0u32;
    let mut bad_toci_ref = 0u32;
    let mut bad_ruby = 0u32;
    let mut bad_warichu = 0u32;
    let mut bad_list_numbering = 0u32;
    let mut bad_li_content = 0u32;
    let mut bad_caption_pos = 0u32;
    let mut fig_missing = 0u32;
    let mut bad_mathml_parent = 0u32;
    let mut form_multi_widget = 0u32;
    let mut link_diff_targets = 0u32;

    for (idx, e) in elems.iter().enumerate() {
        if !e.has_p {
            missing_p += 1;
        }
        // 8.2.4#1..#4 role mapping rules.
        if e.res.circular {
            circular_roles.insert(e.raw_role.clone());
        }
        if let Some(pair) = &e.res.same_ns_remap {
            same_ns_roles.insert(pair.clone());
        }
        if let Some(std_r) = &e.res.remapped_standard {
            remapped_std_roles.insert(std_r.clone());
        }
        if !e.res.is_standard && !e.res.circular && e.res.remapped_standard.is_none() {
            unmapped_roles.insert(e.raw_role.clone());
        }

        // 8.4.4#2: Lang on StructElem or attribute dict.
        if let Some(lang) = &e.lang
            && !valid_lang_tag(lang)
        {
            bad_lang += 1;
        }
        for a in attr_dicts(doc, e.dict) {
            if let Some(lang) = a.get("Lang").and_then(|o| text_of(doc, o))
                && !valid_lang_tag(&lang)
            {
                bad_lang += 1;
            }
        }

        // 8.4.3#2 & #3: Alt and ActualText shall not contain PUA.
        if e.alt.as_deref().is_some_and(contains_pua)
            || e.actual_text.as_deref().is_some_and(contains_pua)
        {
            pua_alt += 1;
        }

        // 8.2.5.27#1: Caption must be first or last child of its parent.
        if e.kid_indices.len() >= 3 {
            for &kid in &e.kid_indices[1..e.kid_indices.len() - 1] {
                if elems[kid].res.role == "Caption" {
                    bad_caption_pos += 1;
                }
            }
        }

        // 8.2.5.29#1: MathML element must have a parent that is Formula or MathML.
        if e.res.ns_uri == NS_MATHML {
            let parent_ok = e
                .parent
                .and_then(|p| elems.get(p))
                .is_some_and(|p| p.res.role == "Formula" || p.res.ns_uri == NS_MATHML);
            if !parent_ok {
                bad_mathml_parent += 1;
            }
        }

        match e.res.role.as_str() {
            // 8.2.5.12#1: H structure type forbidden in PDF/UA-2.
            "H" => uses_h = true,
            // 8.2.5.14#1: Note structure type (PDF 1.7) forbidden unless mapped to PDF 2.0.
            "Note" if e.res.ns_uri == NS_PDF17 => uses_note = true,
            // 8.2.5.14#4: FENote NoteType must be Footnote, Endnote, or None.
            "FENote" => {
                for a in class_attr_dicts(doc, e.dict, class_map) {
                    if let Some(nt) = a.get("NoteType").and_then(|o| name_of(doc, o))
                        && !matches!(nt.as_str(), "Footnote" | "Endnote" | "None")
                    {
                        bad_fenote_type += 1;
                    }
                }
            }
            // 8.2.5.8#1: TOCI must identify target via Ref on itself or a child.
            "TOCI" => {
                if !elem_or_descendant_has_ref(&elems, idx, 0) {
                    bad_toci_ref += 1;
                }
            }
            // 8.2.5.23#1: Ruby kids must be [RB, RT] or [RB, RP, RT, RP].
            "Ruby" => {
                let kids: Vec<&str> = e
                    .kid_indices
                    .iter()
                    .map(|&k| elems[k].res.role.as_str())
                    .collect();
                if kids != ["RB", "RT"] && kids != ["RB", "RP", "RT", "RP"] {
                    bad_ruby += 1;
                }
            }
            // 8.2.5.24#1: Warichu kids must be [WP, WT, WP].
            "Warichu" => {
                let kids: Vec<&str> = e
                    .kid_indices
                    .iter()
                    .map(|&k| elems[k].res.role.as_str())
                    .collect();
                if kids != ["WP", "WT", "WP"] {
                    bad_warichu += 1;
                }
            }
            // 8.2.5.25#1: If any LI in L contains Lbl, L must have ListNumbering != None.
            "L" => {
                let has_lbl = e
                    .kid_indices
                    .iter()
                    .any(|&k| elems[k].res.role == "LI" && elem_has_lbl_child(&elems, k));
                if has_lbl {
                    let ln = list_numbering_of(doc, e.dict, class_map);
                    if ln.as_deref().is_none_or(|v| v == "None") {
                        bad_list_numbering += 1;
                    }
                }
            }
            // 8.2.5.25#2: Real content inside LI must be in Lbl or LBody (not directly in LI).
            "LI" => {
                if !e.mcids.is_empty() {
                    bad_li_content += 1;
                }
            }
            // 8.2.5.26: Table regularity and header association.
            "Table" => {
                check_table(doc, &elems, idx, class_map, out);
            }
            // 8.2.5.28.2#1: Figure must have Alt or ActualText.
            "Figure" => {
                if !e.has_alt && !e.has_actual_text {
                    fig_missing += 1;
                }
            }
            // 8.10.1#2: Form structure element shall contain at most one Widget annotation.
            "Form" => {
                let widget_count = e
                    .objr_objs
                    .iter()
                    .filter(|&&obj_num| {
                        doc.get(obj_num)
                            .and_then(|o| o.as_dict())
                            .and_then(|d| d.get("Subtype"))
                            .and_then(|o| name_of(doc, o))
                            .as_deref()
                            == Some("Widget")
                    })
                    .count();
                if widget_count > 1 {
                    form_multi_widget += 1;
                }
            }
            // 8.2.5.20#2: Link annotations in the same Link/Reference must target the same location.
            "Link" | "Reference" => {
                let mut targets: BTreeSet<String> = BTreeSet::new();
                for &obj_num in &e.objr_objs {
                    let Some(ad) = doc.get(obj_num).and_then(|o| o.as_dict()) else {
                        continue;
                    };
                    if ad.get("Subtype").and_then(|o| name_of(doc, o)).as_deref() != Some("Link") {
                        continue;
                    }
                    if let Some(t) = link_target_key(doc, ad) {
                        targets.insert(t);
                    }
                }
                if targets.len() > 1 {
                    link_diff_targets += 1;
                }
            }
            _ => {}
        }
    }

    if missing_p > 0 {
        add(
            out,
            "ua2-struct-elem-p",
            "ISO 14289-2 8.2.1",
            format!("{missing_p} structure element(s) have no /P"),
            true,
        );
    }
    for r in circular_roles {
        add(
            out,
            "ua2-rolemap-cycle",
            "ISO 14289-2 8.2.4",
            format!("circular role mapping exists for structure type {r:?}"),
            false,
        );
    }
    for (u, r) in same_ns_roles {
        add(
            out,
            "ua2-rolemap-same-ns",
            "ISO 14289-2 8.2.4",
            format!("structure type {u}:{r} is role mapped to another type in the same namespace"),
            false,
        );
    }
    for r in remapped_std_roles {
        add(
            out,
            "ua2-rolemap-standard",
            "ISO 14289-2 8.2.4",
            format!("standard structure type {r:?} is remapped to a non-standard type"),
            false,
        );
    }
    for r in unmapped_roles {
        add(
            out,
            "ua2-rolemap-target",
            "ISO 14289-2 8.2.4",
            format!("non-standard structure type {r:?} does not map to a standard namespace type"),
            false,
        );
    }
    if bad_lang > 0 {
        add(
            out,
            "ua2-lang-valid",
            "ISO 14289-2 8.4.4",
            format!("{bad_lang} structure element /Lang value(s) are not valid RFC 3066 tags"),
            true,
        );
    }
    if pua_alt > 0 {
        add(
            out,
            "ua2-pua-alt-actualtext",
            "ISO 14289-2 8.4.3",
            format!(
                "{pua_alt} structure element /Alt or /ActualText value(s) contain Unicode PUA characters"
            ),
            false,
        );
    }
    if uses_h {
        add(
            out,
            "ua2-heading-h",
            "ISO 14289-2 8.2.5.12",
            "document uses forbidden H structure type (PDF/UA-2 requires H1..Hn)",
            false,
        );
    }
    if uses_note {
        add(
            out,
            "ua2-note-deprecated",
            "ISO 14289-2 8.2.5.14",
            "document uses deprecated PDF 1.7 Note structure type without mapping to PDF 2.0",
            false,
        );
    }
    if bad_fenote_type > 0 {
        add(
            out,
            "ua2-fenote-type",
            "ISO 14289-2 8.2.5.14",
            format!("{bad_fenote_type} FENote element(s) have invalid NoteType attribute"),
            false,
        );
    }
    if bad_toci_ref > 0 {
        add(
            out,
            "ua2-toci-ref",
            "ISO 14289-2 8.2.5.8",
            format!("{bad_toci_ref} TOCI element(s) lack a /Ref entry"),
            false,
        );
    }
    if bad_ruby > 0 {
        add(
            out,
            "ua2-ruby-structure",
            "ISO 14289-2 8.2.5.23",
            format!("{bad_ruby} Ruby element(s) violate RB/RT/RP child structure"),
            false,
        );
    }
    if bad_warichu > 0 {
        add(
            out,
            "ua2-warichu-structure",
            "ISO 14289-2 8.2.5.24",
            format!("{bad_warichu} Warichu element(s) violate WP/WT/WP child structure"),
            false,
        );
    }
    if bad_list_numbering > 0 {
        add(
            out,
            "ua2-list-numbering",
            "ISO 14289-2 8.2.5.25",
            format!(
                "{bad_list_numbering} list(s) contain Lbl elements but lack a non-None ListNumbering attribute"
            ),
            true,
        );
    }
    if bad_li_content > 0 {
        add(
            out,
            "ua2-li-content",
            "ISO 14289-2 8.2.5.25",
            format!(
                "{bad_li_content} LI element(s) directly contain real content outside Lbl/LBody"
            ),
            false,
        );
    }
    if bad_caption_pos > 0 {
        add(
            out,
            "ua2-caption-position",
            "ISO 14289-2 8.2.5.27",
            format!("{bad_caption_pos} Caption element(s) are neither first nor last child"),
            false,
        );
    }
    if fig_missing > 0 {
        add(
            out,
            "ua2-figure-alt",
            "ISO 14289-2 8.2.5.28.2",
            format!("{fig_missing} Figure element(s) have neither /Alt nor /ActualText"),
            true,
        );
    }
    if bad_mathml_parent > 0 {
        add(
            out,
            "ua2-mathml-parent",
            "ISO 14289-2 8.2.5.29",
            format!(
                "{bad_mathml_parent} MathML element(s) are not nested inside a Formula element"
            ),
            false,
        );
    }
    if form_multi_widget > 0 {
        add(
            out,
            "ua2-form-single-widget",
            "ISO 14289-2 8.10.1",
            format!(
                "{form_multi_widget} Form structure element(s) contain more than one Widget annotation"
            ),
            false,
        );
    }
    if link_diff_targets > 0 {
        add(
            out,
            "ua2-link-targets",
            "ISO 14289-2 8.2.5.20",
            format!(
                "{link_diff_targets} Link/Reference structure element(s) contain Link annotations targeting different locations"
            ),
            false,
        );
    }

    // ParentTree check for MCIDs.
    let parent_tree = ParentTree::load(doc, root);
    let mut unresolved: Vec<String> = Vec::new();
    for page in &facts.pages {
        if page.mcids.is_empty() {
            continue;
        }
        let Some(key) = page.struct_parents else {
            unresolved.push(format!("page {} missing /StructParents", page.index));
            continue;
        };
        let Some(pt) = &parent_tree else {
            continue;
        };
        let mut bad = Vec::new();
        for mcid in &page.mcids {
            match pt.elem_at(key, *mcid) {
                Some(d) if elem_has_mcid(doc, d, *mcid) => {}
                _ => bad.push(*mcid),
            }
        }
        if !bad.is_empty() {
            unresolved.push(format!("page {}: MCIDs {bad:?}", page.index));
        }
    }
    if !unresolved.is_empty() {
        add(
            out,
            "ua2-mcid-resolve",
            "ISO 14289-2 8.2.2",
            format!("MCIDs absent from /ParentTree: {}", unresolved.join("; ")),
            true,
        );
    }

    StructInfo {
        elems,
        parent_tree,
        resolver,
    }
}

// ============================================================================
// Clause 8.6: Text string objects (Unicode PUA check)
// ============================================================================

fn check_text_strings_pua(doc: &Document, out: &mut Vec<Finding>, checks: &mut u32) {
    *checks += 1;
    let mut found = false;

    let mut check_str = |o: &Object| {
        if let Some(s) = text_of(doc, o)
            && contains_pua(&s)
        {
            found = true;
        }
    };

    // Catalog /Lang.
    if let Some(l) = doc.catalog().get("Lang") {
        check_str(l);
    }

    // Trailer /Info human-readable entries.
    if let Some(info) = doc.trailer.get("Info").and_then(|o| dict_of(doc, o)) {
        for key in ["Title", "Author", "Subject", "Keywords"] {
            if let Some(v) = info.get(key) {
                check_str(v);
            }
        }
    }

    // Scan dicts in doc.objects for human-readable text strings.
    for obj in doc.objects.values() {
        let Some(d) = obj.as_dict() else {
            continue;
        };
        // Outline items: /Title
        if d.has("Title")
            && (d.has("Parent") || d.has("Next") || d.has("Prev") || d.has("Dest") || d.has("A"))
            && let Some(v) = d.get("Title")
        {
            check_str(v);
        }
        // Structure elements: /T, /Alt, /ActualText, /E, /Lang
        if d.name("Type") == Some(b"StructElem") || d.has("S") {
            for key in ["T", "Alt", "ActualText", "E", "Lang"] {
                if let Some(v) = d.get(key) {
                    check_str(v);
                }
            }
        }
        // Annotations / Form fields: /Contents, /TU, /Subj, /T
        if d.name("Type") == Some(b"Annot") || d.has("Subtype") || d.has("FT") {
            for key in ["Contents", "TU", "Subj", "T"] {
                if let Some(v) = d.get(key) {
                    check_str(v);
                }
            }
        }
        // File specifications: /Desc
        if (d.name("Type") == Some(b"Filespec") || d.has("EF"))
            && let Some(v) = d.get("Desc")
        {
            check_str(v);
        }
    }

    if found {
        add(
            out,
            "ua2-text-pua",
            "ISO 14289-2 8.6",
            "human-readable text string contains Unicode Private Use Area (PUA) characters",
            false,
        );
    }
}

// ============================================================================
// Clause 8.7: Optional content
// ============================================================================

fn check_optional_content(doc: &Document, out: &mut Vec<Finding>, checks: &mut u32) {
    *checks += 2;
    let Some(oc) = doc
        .catalog()
        .get("OCProperties")
        .and_then(|o| dict_of(doc, o))
    else {
        return;
    };
    let configs_arr = oc.get("Configs").and_then(|o| array_of(doc, o));
    let has_configs = configs_arr.is_some_and(|a| !a.is_empty());

    let mut all_cfgs: Vec<(&Dict, Option<u32>)> = Vec::new();
    if let Some(d_obj) = oc.get("D")
        && let Some(d) = dict_of(doc, d_obj)
    {
        all_cfgs.push((d, d_obj.as_ref()));
    }
    if let Some(cfgs) = configs_arr {
        for c_obj in cfgs {
            if let Some(d) = dict_of(doc, c_obj) {
                all_cfgs.push((d, c_obj.as_ref()));
            }
        }
    }

    for (cfg, obj_num) in all_cfgs {
        // 8.7#1: Name required on D and all Configs ONLY when Configs is present and non-empty.
        if has_configs {
            let name_ok = cfg
                .get("Name")
                .and_then(|o| text_of(doc, o))
                .is_some_and(|s| !s.is_empty());
            if !name_ok {
                add_at(
                    out,
                    "ua2-oc-name",
                    "ISO 14289-2 8.7",
                    "optional content configuration dictionary has missing or empty /Name",
                    false,
                    None,
                    obj_num,
                );
            }
        }
        // 8.7#2: AS key forbidden.
        if cfg
            .get("AS")
            .map(|o| doc.resolve(o))
            .is_some_and(|o| !matches!(o, Object::Null))
        {
            add_at(
                out,
                "ua2-oc-as",
                "ISO 14289-2 8.7",
                "optional content configuration dictionary contains forbidden /AS key",
                false,
                None,
                obj_num,
            );
        }
    }
}

// ============================================================================
// Clause 8.8: Intra-document destinations
// ============================================================================

fn collect_name_tree<'a>(
    doc: &'a Document,
    node: &'a Dict,
    out: &mut BTreeMap<String, &'a Object>,
    depth: usize,
) {
    if depth > 16 {
        return;
    }
    if let Some(names) = node.get("Names").and_then(|o| array_of(doc, o)) {
        let mut i = 0usize;
        while i + 1 < names.len() {
            if let Some(k) = text_of(doc, &names[i]) {
                out.insert(k, &names[i + 1]);
            }
            i += 2;
        }
    }
    if let Some(kids) = node.get("Kids").and_then(|o| array_of(doc, o)) {
        for kid in kids {
            if let Some(kd) = dict_of(doc, kid) {
                collect_name_tree(doc, kd, out, depth + 1);
            }
        }
    }
}

fn is_struct_elem_obj(doc: &Document, o: &Object) -> bool {
    let Some(d) = dict_of(doc, o) else {
        return false;
    };
    if d.name("Type") == Some(b"Page") {
        return false;
    }
    d.name("Type") == Some(b"StructElem") || d.name("S").is_some()
}

fn is_struct_destination(
    doc: &Document,
    dest: &Object,
    named_dests: &BTreeMap<String, &Object>,
    depth: usize,
) -> bool {
    if depth > 8 {
        return false;
    }
    match doc.resolve(dest) {
        Object::Array(items) => items.first().is_some_and(|f| is_struct_elem_obj(doc, f)),
        Object::Dict(d) => d
            .get("SD")
            .is_some_and(|sd| is_struct_destination(doc, sd, named_dests, depth + 1)),
        Object::Name(n) => {
            let key = String::from_utf8_lossy(n);
            if let Some(target) = named_dests.get(key.as_ref()) {
                return is_struct_destination(doc, target, named_dests, depth + 1);
            }
            if let Some(dests_dict) = doc.catalog().get("Dests").and_then(|o| dict_of(doc, o))
                && let Some(target) = dests_dict.get(key.as_ref())
            {
                return is_struct_destination(doc, target, named_dests, depth + 1);
            }
            false
        }
        Object::String(s) => {
            let key = pagetree_pdfobj::text::decode_text_string(s);
            if let Some(target) = named_dests.get(&key) {
                return is_struct_destination(doc, target, named_dests, depth + 1);
            }
            false
        }
        _ => false,
    }
}

fn check_action_for_goto(
    doc: &Document,
    act_obj: &Object,
    named_dests: &BTreeMap<String, &Object>,
    out: &mut Vec<Finding>,
    seen: &mut HashSet<u32>,
    depth: usize,
) {
    if depth > 16 {
        return;
    }
    if let Some(r) = act_obj.as_ref()
        && !seen.insert(r)
    {
        return;
    }
    let Some(d) = dict_of(doc, act_obj) else {
        return;
    };
    if d.get("S").and_then(|o| name_of(doc, o)).as_deref() == Some("GoTo") {
        let ok = d
            .get("SD")
            .is_some_and(|sd| is_struct_destination(doc, sd, named_dests, 0));
        if !ok {
            add_at(
                out,
                "ua2-goto-structure",
                "ISO 14289-2 8.8",
                "GoTo action does not specify a structure destination (/SD)",
                false,
                None,
                act_obj.as_ref(),
            );
        }
    }
    if let Some(next) = d.get("Next") {
        match doc.resolve(next) {
            Object::Array(items) => {
                for it in items {
                    check_action_for_goto(doc, it, named_dests, out, seen, depth + 1);
                }
            }
            _ => check_action_for_goto(doc, next, named_dests, out, seen, depth + 1),
        }
    }
}

fn check_destinations(doc: &Document, out: &mut Vec<Finding>, checks: &mut u32) {
    *checks += 2;
    let mut named_dests: BTreeMap<String, &Object> = BTreeMap::new();
    if let Some(names) = doc.catalog().get("Names").and_then(|o| dict_of(doc, o))
        && let Some(dests_tree) = names.get("Dests").and_then(|o| dict_of(doc, o))
    {
        collect_name_tree(doc, dests_tree, &mut named_dests, 0);
    }

    let mut seen_actions = HashSet::new();

    // 1. Catalog /OpenAction.
    if let Some(oa) = doc.catalog().get("OpenAction") {
        match doc.resolve(oa) {
            Object::Dict(_) => {
                check_action_for_goto(doc, oa, &named_dests, out, &mut seen_actions, 0);
            }
            Object::Array(_) | Object::Name(_) | Object::String(_)
                if !is_struct_destination(doc, oa, &named_dests, 0) =>
            {
                add(
                    out,
                    "ua2-dest-structure",
                    "ISO 14289-2 8.8",
                    "Catalog /OpenAction destination is not a structure destination",
                    false,
                );
            }
            _ => {}
        }
    }

    // 2. Outlines (/Dest and /A).
    if let Some(outlines) = doc.catalog().get("Outlines").and_then(|o| dict_of(doc, o))
        && let Some(first) = outlines.get("First")
    {
        fn walk_outline(
            doc: &Document,
            o: &Object,
            named_dests: &BTreeMap<String, &Object>,
            out: &mut Vec<Finding>,
            seen_outlines: &mut HashSet<u32>,
            seen_actions: &mut HashSet<u32>,
            depth: usize,
        ) {
            if depth > 32 {
                return;
            }
            let mut cur = o;
            for _ in 0..1024 {
                if let Some(r) = cur.as_ref()
                    && !seen_outlines.insert(r)
                {
                    break;
                }
                let Some(d) = dict_of(doc, cur) else {
                    break;
                };
                if let Some(dest) = d.get("Dest")
                    && !is_struct_destination(doc, dest, named_dests, 0)
                {
                    add_at(
                        out,
                        "ua2-dest-structure",
                        "ISO 14289-2 8.8",
                        "Outline item /Dest is not a structure destination",
                        false,
                        None,
                        cur.as_ref(),
                    );
                }
                if let Some(act) = d.get("A") {
                    check_action_for_goto(doc, act, named_dests, out, seen_actions, 0);
                }
                if let Some(child) = d.get("First") {
                    walk_outline(
                        doc,
                        child,
                        named_dests,
                        out,
                        seen_outlines,
                        seen_actions,
                        depth + 1,
                    );
                }
                match d.get("Next") {
                    Some(n) => cur = n,
                    None => break,
                }
            }
        }
        let mut seen_outlines = HashSet::new();
        walk_outline(
            doc,
            first,
            &named_dests,
            out,
            &mut seen_outlines,
            &mut seen_actions,
            0,
        );
    }

    // 3. Page annotations (Link /Dest and /A).
    for (page_idx, page) in doc.pages().iter().copied().enumerate() {
        let Some(pd) = doc.get(page).and_then(|o| o.as_dict()) else {
            continue;
        };
        let Some(annots) = pd.get("Annots").and_then(|o| array_of(doc, o)) else {
            continue;
        };
        for a in annots {
            let Some(ad) = dict_of(doc, a) else {
                continue;
            };
            if ad.get("Subtype").and_then(|o| name_of(doc, o)).as_deref() == Some("Link")
                && let Some(dest) = ad.get("Dest")
                && !is_struct_destination(doc, dest, &named_dests, 0)
            {
                add_at(
                    out,
                    "ua2-dest-structure",
                    "ISO 14289-2 8.8",
                    "Link annotation /Dest is not a structure destination",
                    false,
                    Some(page_idx as u32),
                    a.as_ref(),
                );
            }
            if let Some(act) = ad.get("A") {
                check_action_for_goto(doc, act, &named_dests, out, &mut seen_actions, 0);
            }
        }
    }
}

// ============================================================================
// Clause 8.9 & 8.10: Annotations and Forms
// ============================================================================

fn collect_field_widgets(doc: &Document) -> HashSet<u32> {
    let mut widgets = HashSet::new();
    let Some(acro) = doc.catalog().get("AcroForm").and_then(|o| dict_of(doc, o)) else {
        return widgets;
    };
    let Some(fields) = acro.get("Fields").and_then(|o| array_of(doc, o)) else {
        return widgets;
    };
    fn walk(
        doc: &Document,
        obj: &Object,
        has_ft: bool,
        widgets: &mut HashSet<u32>,
        seen: &mut HashSet<u32>,
        depth: usize,
    ) {
        if depth > 16 {
            return;
        }
        if let Some(r) = obj.as_ref()
            && !seen.insert(r)
        {
            return;
        }
        let Some(d) = dict_of(doc, obj) else {
            return;
        };
        let ft = has_ft || d.has("FT");
        let is_widget = d.get("Subtype").and_then(|o| name_of(doc, o)).as_deref() == Some("Widget");
        if is_widget
            && ft
            && let Some(r) = obj.as_ref()
        {
            widgets.insert(r);
        }
        if let Some(kids) = d.get("Kids").and_then(|o| array_of(doc, o)) {
            for k in kids {
                walk(doc, k, ft, widgets, seen, depth + 1);
            }
        }
    }
    let mut seen = HashSet::new();
    for f in fields {
        walk(doc, f, false, &mut widgets, &mut seen, 0);
    }
    widgets
}

fn rect_zero_size(doc: &Document, d: &Dict) -> bool {
    let Some(arr) = d.get("Rect").and_then(|o| array_of(doc, o)) else {
        return false;
    };
    if arr.len() != 4 {
        return false;
    }
    let (Some(x0), Some(y0), Some(x1), Some(y1)) = (
        doc.resolve(&arr[0]).as_f64(),
        doc.resolve(&arr[1]).as_f64(),
        doc.resolve(&arr[2]).as_f64(),
        doc.resolve(&arr[3]).as_f64(),
    ) else {
        return false;
    };
    (x1 - x0).abs() == 0.0 && (y1 - y0).abs() == 0.0
}

fn check_annotations_and_forms(
    doc: &Document,
    struct_info: Option<&StructInfo<'_>>,
    out: &mut Vec<Finding>,
    checks: &mut u32,
) {
    *checks += 12;

    // 8.10.1#3: XFA forms forbidden.
    if let Some(acro) = doc.catalog().get("AcroForm").and_then(|o| dict_of(doc, o)) {
        if acro.has("XFA") {
            add(
                out,
                "ua2-xfa",
                "ISO 14289-2 8.10.1",
                "AcroForm contains forbidden /XFA entry",
                false,
            );
        }
        // 8.10.3.3#1: Text fields with RV must have V textually equivalent.
        if let Some(fields) = acro.get("Fields").and_then(|o| array_of(doc, o)) {
            fn check_rv(
                doc: &Document,
                o: &Object,
                inherited_ft: Option<&str>,
                out: &mut Vec<Finding>,
                seen: &mut HashSet<u32>,
                depth: usize,
            ) {
                if depth > 16 {
                    return;
                }
                if let Some(r) = o.as_ref()
                    && !seen.insert(r)
                {
                    return;
                }
                let Some(d) = dict_of(doc, o) else {
                    return;
                };
                let ft_own = d.get("FT").and_then(|x| name_of(doc, x));
                let ft = ft_own.as_deref().or(inherited_ft);
                if ft == Some("Tx")
                    && d.has("RV")
                    && d.get("V").and_then(|x| text_of(doc, x)).is_none()
                {
                    add_at(
                        out,
                        "ua2-textfield-rv",
                        "ISO 14289-2 8.10.3.3",
                        "text field has /RV without matching /V entry",
                        false,
                        None,
                        o.as_ref(),
                    );
                }
                if let Some(kids) = d.get("Kids").and_then(|x| array_of(doc, x)) {
                    for k in kids {
                        check_rv(doc, k, ft, out, seen, depth + 1);
                    }
                }
            }
            let mut seen = HashSet::new();
            for f in fields {
                check_rv(doc, f, None, out, &mut seen, 0);
            }
        }
    }

    let field_widgets = collect_field_widgets(doc);
    let pt = struct_info.and_then(|si| si.parent_tree.as_ref());

    for (index, page) in doc.pages().iter().copied().enumerate() {
        let Some(pd) = doc.get(page).and_then(|o| o.as_dict()) else {
            continue;
        };
        let Some(annots) = pd.get("Annots").and_then(|o| array_of(doc, o)) else {
            continue;
        };
        // 8.9.3.3#1: Page with annotations must have /Tabs in {A, W, S}.
        let has_annot_dict = annots.iter().any(|a| dict_of(doc, a).is_some());
        if has_annot_dict {
            let tabs = pd.get("Tabs").and_then(|o| name_of(doc, o));
            if !matches!(tabs.as_deref(), Some("A" | "W" | "S")) {
                add_at(
                    out,
                    "ua2-page-tabs",
                    "ISO 14289-2 8.9.3.3",
                    format!("page with annotation(s) has /Tabs={tabs:?}, expected A, W, or S"),
                    true,
                    Some(index as u32),
                    Some(page),
                );
            }
        }

        for a in annots {
            let Some(d) = dict_of(doc, a) else {
                continue;
            };
            let subtype = d
                .get("Subtype")
                .and_then(|o| name_of(doc, o))
                .unwrap_or_default();
            if subtype.is_empty() {
                continue;
            }
            let flags = d.get("F").and_then(|o| int_of(doc, o)).unwrap_or(0);
            let struct_parent = d.get("StructParent").and_then(|o| int_of(doc, o));
            let parent_elem_dict =
                struct_parent.and_then(|key| pt.and_then(|p| p.single_elem(key)));
            let parent_role: Option<String> = parent_elem_dict.map(|ed| {
                let raw = ed
                    .get("S")
                    .and_then(|o| name_of(doc, o))
                    .unwrap_or_default();
                let ns_obj = ed.get("NS").and_then(|o| o.as_ref());
                match struct_info {
                    Some(si) => si.resolver.resolve(ns_obj, &raw).role,
                    None => raw,
                }
            });
            let is_artifact = parent_role.as_deref() == Some("Artifact");
            let in_struct = parent_role.is_some();

            // 8.9.2.2#1: Invisible flag (bit 1, value 1) -> must be artifact.
            if in_struct && !is_artifact && (flags & 1) != 0 {
                add_at(
                    out,
                    "ua2-annot-invisible",
                    "ISO 14289-2 8.9.2.2",
                    format!(
                        "invisible {subtype} annotation is included in logical structure instead of being an artifact"
                    ),
                    false,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // 8.9.2.2#2: NoView (32) without ToggleNoView (256) -> must be artifact.
            if in_struct && !is_artifact && (flags & 32) != 0 && (flags & 256) == 0 {
                add_at(
                    out,
                    "ua2-annot-noview",
                    "ISO 14289-2 8.9.2.2",
                    format!(
                        "NoView {subtype} annotation is included in logical structure instead of being an artifact"
                    ),
                    false,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // 8.9.2.4.11#1, #2 & 8.9.2.4.15#1: Sound, Movie, TrapNet forbidden.
            if matches!(subtype.as_str(), "Sound" | "Movie" | "TrapNet") {
                add_at(
                    out,
                    "ua2-annot-forbidden",
                    if subtype == "TrapNet" {
                        "ISO 14289-2 8.9.2.4.15"
                    } else {
                        "ISO 14289-2 8.9.2.4.11"
                    },
                    format!("{subtype} annotation is not permitted in PDF/UA-2"),
                    false,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // 8.9.2.4.9#1: Popup must not be in structure tree.
            if subtype == "Popup" && in_struct {
                add_at(
                    out,
                    "ua2-annot-popup-struct",
                    "ISO 14289-2 8.9.2.4.9",
                    "Popup annotation shall not be present in the structure tree",
                    false,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // 8.9.2.4.14#1: PrinterMark must be artifact.
            if subtype == "PrinterMark" && in_struct && !is_artifact {
                add_at(
                    out,
                    "ua2-annot-printermark",
                    "ISO 14289-2 8.9.2.4.14",
                    "PrinterMark annotation shall be an artifact",
                    false,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // 8.9.2.4.10#1: FileAttachment referencing /FS must have /AFRelationship on filespec.
            if subtype == "FileAttachment"
                && let Some(fs) = d.get("FS").and_then(|o| dict_of(doc, o))
                && fs
                    .get("AFRelationship")
                    .and_then(|o| name_of(doc, o))
                    .is_none()
            {
                add_at(
                    out,
                    "ua2-annot-fileattach-af",
                    "ISO 14289-2 8.9.2.4.10",
                    "FileAttachment file specification dictionary lacks /AFRelationship entry",
                    true,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // 8.9.2.4.7, .8, .12, .19: Contents requirements for specific annotation subtypes.
            let contents = d.get("Contents").and_then(|o| text_of(doc, o));
            if matches!(subtype.as_str(), "Ink" | "Screen" | "3D" | "RichMedia")
                && contents.is_none()
            {
                add_at(
                    out,
                    "ua2-annot-contents",
                    "ISO 14289-2 8.9.2.4",
                    format!("{subtype} annotation lacks required /Contents entry"),
                    false,
                    Some(index as u32),
                    a.as_ref(),
                );
            }
            if subtype == "Stamp" && contents.is_none() && d.get("Name").is_none() {
                add_at(
                    out,
                    "ua2-annot-contents",
                    "ISO 14289-2 8.9.2.4.7",
                    "Stamp annotation lacks both /Name and /Contents",
                    false,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // 8.9.2.3#1: Markup annotations in structure tree must be enclosed in Annot.
            if MARKUP_ANNOTS.contains(&subtype.as_str())
                && in_struct
                && !is_artifact
                && parent_role.as_deref() != Some("Annot")
            {
                add_at(
                    out,
                    "ua2-annot-markup-struct",
                    "ISO 14289-2 8.9.2.3",
                    format!(
                        "{subtype} markup annotation is not enclosed in an Annot structure element"
                    ),
                    false,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // 8.9.2.3#2: a markup annotation's rich text and /Contents must say the same thing.
            // Like veraPDF, compare /Contents with the joined text nodes of /RC; rich text that
            // cannot be read is not judged here.
            if MARKUP_ANNOTS.contains(&subtype.as_str())
                && let Some(rc) = d.get("RC")
                && let Some(contents) = d
                    .get("Contents")
                    .and_then(|o| doc.resolve(o).as_string())
                    .map(pagetree_pdfobj::xmp::decode_text)
                && let Some(rich) = pagetree_pdfobj::edit::rich_text_value(doc, rc)
                && rich != contents
            {
                add_at(
                    out,
                    "ua2-annot-markup-rc",
                    "ISO 14289-2 8.9.2.3",
                    format!(
                        "{subtype} markup annotation has /RC and /Contents with different text"
                    ),
                    true,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // 8.9.2.4.16#1: Watermark in structure tree must be enclosed in Annot.
            if subtype == "Watermark"
                && in_struct
                && !is_artifact
                && parent_role.as_deref() != Some("Annot")
            {
                add_at(
                    out,
                    "ua2-annot-watermark-struct",
                    "ISO 14289-2 8.9.2.4.16",
                    "Watermark annotation is not enclosed in an Annot structure element",
                    false,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // 8.2.5.20#1: Link annotation in structure tree must be enclosed in Link or Reference.
            if subtype == "Link"
                && in_struct
                && !is_artifact
                && !matches!(parent_role.as_deref(), Some("Link" | "Reference"))
            {
                add_at(
                    out,
                    "ua2-link-structure",
                    "ISO 14289-2 8.2.5.20",
                    "Link annotation is not enclosed in a Link or Reference structure element",
                    false,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // 8.9.4.2#1: If annotation has Contents and enclosing StructElem has Alt, they must match.
            if let (Some(c), Some(ed)) = (&contents, parent_elem_dict)
                && let Some(alt) = ed.get("Alt").and_then(|o| text_of(doc, o))
                && c != &alt
            {
                add_at(
                    out,
                    "ua2-annot-contents-alt",
                    "ISO 14289-2 8.9.4.2",
                    "annotation /Contents and enclosing structure element /Alt differ",
                    false,
                    Some(index as u32),
                    a.as_ref(),
                );
            }

            // Widget-specific rules (8.9.2.4.13, 8.10.1#1, 8.10.2.3#1, #2).
            if subtype == "Widget" {
                if in_struct && !is_artifact && rect_zero_size(doc, d) {
                    add_at(
                        out,
                        "ua2-annot-widget-zero",
                        "ISO 14289-2 8.9.2.4.13",
                        "zero-size Widget annotation shall be an artifact",
                        false,
                        Some(index as u32),
                        a.as_ref(),
                    );
                }
                let is_field_widget = a.as_ref().is_some_and(|r| field_widgets.contains(&r))
                    || d.has("FT")
                    || d.get("Parent")
                        .and_then(|o| dict_of(doc, o))
                        .is_some_and(|p| p.has("FT"));
                if is_field_widget && in_struct && !is_artifact {
                    if parent_role.as_deref() != Some("Form") {
                        add_at(
                            out,
                            "ua2-widget-form",
                            "ISO 14289-2 8.10.1",
                            "Widget annotation is not enclosed in a Form structure element",
                            false,
                            Some(index as u32),
                            a.as_ref(),
                        );
                    }
                    // 8.10.2.3#1: If no label (Lbl) is present for widget, /Contents must be provided.
                    let has_lbl = parent_elem_dict.is_some_and(|ed| {
                        // Check if enclosing Form struct elem has an Lbl child or sibling in StructInfo.
                        if let Some(si) = struct_info {
                            // Find the elem matching `ed` by pointer.
                            let ed_ptr = ed as *const Dict;
                            if let Some(idx) =
                                si.elems.iter().position(|e| std::ptr::eq(e.dict, ed_ptr))
                            {
                                if elem_has_lbl_child(&si.elems, idx) {
                                    return true;
                                }
                                // Check if parent of Form has an Lbl sibling pointing to Form or adjacent.
                                if let Some(pidx) = si.elems[idx].parent
                                    && elem_has_lbl_child(&si.elems, pidx)
                                {
                                    return true;
                                }
                            }
                        }
                        false
                    });
                    if !has_lbl && contents.is_none() {
                        add_at(
                            out,
                            "ua2-widget-contents",
                            "ISO 14289-2 8.10.2.3",
                            "Widget annotation has neither a label (Lbl) nor a /Contents entry",
                            false,
                            Some(index as u32),
                            a.as_ref(),
                        );
                    }
                    // 8.10.2.3#2: If AA present on widget, Contents must be present.
                    if d.has("AA") && contents.is_none() {
                        add_at(
                            out,
                            "ua2-widget-aa-contents",
                            "ISO 14289-2 8.10.2.3",
                            "Widget annotation with /AA lacks /Contents entry",
                            false,
                            Some(index as u32),
                            a.as_ref(),
                        );
                    }
                }
            }
        }
    }
}

// ============================================================================
// Clause 8.14: Embedded files
// ============================================================================

fn check_embedded_files(doc: &Document, out: &mut Vec<Finding>, checks: &mut u32) {
    *checks += 1;
    let Some(names) = doc.catalog().get("Names").and_then(|o| dict_of(doc, o)) else {
        return;
    };
    let Some(ef_tree) = names.get("EmbeddedFiles").and_then(|o| dict_of(doc, o)) else {
        return;
    };
    let mut entries: BTreeMap<String, &Object> = BTreeMap::new();
    collect_name_tree(doc, ef_tree, &mut entries, 0);
    for (name, obj) in entries {
        let Some(fs) = dict_of(doc, obj) else {
            continue;
        };
        if fs.get("Desc").and_then(|o| text_of(doc, o)).is_none() {
            add_at(
                out,
                "ua2-embedded-desc",
                "ISO 14289-2 8.14.1",
                format!("embedded file {name:?} file specification dictionary lacks /Desc entry"),
                true,
                None,
                obj.as_ref(),
            );
        }
    }
}

// ============================================================================
// Top-level PDF/UA-2 entry point
// ============================================================================

pub(crate) fn validate(doc: &Document) -> ValidationReport {
    #[cfg(not(target_arch = "wasm32"))]
    let start = Instant::now();
    let mut findings = Vec::new();
    let mut checks = 0u32;
    let catalog = doc.catalog();

    // 6.1#1: PDF 2.0 version.
    check_version(doc, &mut findings, &mut checks);

    // 6.2#1: MarkInfo /Marked == true.
    checks += 1;
    let marked = catalog
        .get("MarkInfo")
        .and_then(|o| dict_of(doc, o))
        .and_then(|d| d.get("Marked"))
        .and_then(|o| doc.resolve(o).as_bool())
        .unwrap_or(false);
    if !marked {
        add(
            &mut findings,
            "ua2-marked",
            "ISO 14289-2 6.2",
            "catalog has no /MarkInfo << /Marked true >>",
            true,
        );
    }

    // 8.2.1#1: StructTreeRoot present.
    checks += 1;
    let struct_root = catalog.get("StructTreeRoot").and_then(|o| dict_of(doc, o));
    if struct_root.is_none() {
        add(
            &mut findings,
            "ua2-structtree",
            "ISO 14289-2 8.2.1",
            "catalog has no /StructTreeRoot",
            true,
        );
    }

    // 8.4.4#1 & #2: Catalog /Lang must be present, non-empty, and a valid RFC 3066 tag.
    checks += 2;
    match catalog.get("Lang").map(|o| doc.resolve(o)) {
        None => add(
            &mut findings,
            "ua2-lang",
            "ISO 14289-2 8.4.4",
            "catalog dictionary has no /Lang entry",
            true,
        ),
        Some(o) => match o.as_string() {
            None => add(
                &mut findings,
                "ua2-lang",
                "ISO 14289-2 8.4.4",
                "catalog /Lang is not a string",
                true,
            ),
            Some([]) => add(
                &mut findings,
                "ua2-lang",
                "ISO 14289-2 8.4.4",
                "catalog /Lang is empty",
                true,
            ),
            Some(s) => {
                let tag = pagetree_pdfobj::text::decode_text_string(s);
                if !valid_lang_tag(&tag) {
                    add(
                        &mut findings,
                        "ua2-lang-valid",
                        "ISO 14289-2 8.4.4",
                        format!("catalog /Lang {tag:?} is not a valid RFC 3066 language tag"),
                        true,
                    );
                }
            }
        },
    }

    // 8.11.2#1: ViewerPreferences /DisplayDocTitle == true.
    checks += 1;
    let display_title = catalog
        .get("ViewerPreferences")
        .and_then(|o| dict_of(doc, o))
        .and_then(|d| d.get("DisplayDocTitle"))
        .and_then(|o| doc.resolve(o).as_bool())
        .unwrap_or(false);
    if !display_title {
        add(
            &mut findings,
            "ua2-displaydoctitle",
            "ISO 14289-2 8.11.2",
            "/ViewerPreferences /DisplayDocTitle is not true",
            true,
        );
    }

    // 5 & 8.11.1: XMP metadata and PDF/UA-2 identification.
    check_metadata(doc, &mut findings, &mut checks);

    // 8.2.2, 8.4.3, 8.4.4 (property lists), font usage.
    let facts = check_content(doc, &mut findings, &mut checks);

    // 8.2: logical structure, namespaces, RoleMapNS, specific structure types.
    let struct_info =
        struct_root.map(|root| check_structure(doc, root, &facts, &mut findings, &mut checks));

    // 8.4.5: fonts.
    fonts::check_ua2(doc, &facts, &mut findings, &mut checks);

    // 8.6: human-readable text strings PUA check.
    check_text_strings_pua(doc, &mut findings, &mut checks);

    // 8.7: optional content.
    check_optional_content(doc, &mut findings, &mut checks);

    // 8.8: intra-document destinations.
    check_destinations(doc, &mut findings, &mut checks);

    // 8.9 & 8.10: annotations and forms.
    check_annotations_and_forms(doc, struct_info.as_ref(), &mut findings, &mut checks);

    // 8.14: embedded files.
    check_embedded_files(doc, &mut findings, &mut checks);

    let errors = findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .count() as u32;
    let warnings = findings
        .iter()
        .filter(|f| f.severity == Severity::Warning)
        .count() as u32;
    ValidationReport {
        profile: Profile::Ua2,
        findings,
        stats: ReportStats {
            pages: doc.pages().len() as u32,
            errors,
            warnings,
            infos: 0,
            checks_run: checks,
            #[cfg(not(target_arch = "wasm32"))]
            duration_ms: start.elapsed().as_millis() as u64,
            #[cfg(target_arch = "wasm32")]
            duration_ms: 0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate as validate_profile;

    fn minimal_ua2_doc() -> Document {
        let mut doc = Document {
            version: "2.0".to_string(),
            ..Default::default()
        };

        // Object 1: Catalog
        let mut cat = Dict::new();
        cat.set("Type", Object::name("Catalog"));
        cat.set("Lang", Object::String(b"en-US".to_vec()));
        let mut mi = Dict::new();
        mi.set("Marked", Object::Bool(true));
        cat.set("MarkInfo", Object::Dict(mi));
        let mut vp = Dict::new();
        vp.set("DisplayDocTitle", Object::Bool(true));
        cat.set("ViewerPreferences", Object::Dict(vp));
        cat.set("Metadata", Object::Ref(2));
        cat.set("Pages", Object::Ref(3));
        cat.set("StructTreeRoot", Object::Ref(5));
        doc.objects.insert(1, Object::Dict(cat));

        // Object 2: XMP metadata stream with pdfuaid:part=2 and pdfuaid:rev=2024
        let xmp = br#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:pdfuaid="http://www.aiim.org/pdfua/ns/id/">
   <pdfuaid:part>2</pdfuaid:part>
   <pdfuaid:rev>2024</pdfuaid:rev>
   <dc:title><rdf:Alt><rdf:li xml:lang="x-default">UA-2 Test</rdf:li></rdf:Alt></dc:title>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
<?xpacket end="w"?>"#;
        let mut md = Dict::new();
        md.set("Type", Object::name("Metadata"));
        md.set("Subtype", Object::name("XML"));
        doc.objects.insert(
            2,
            Object::Stream(Stream {
                dict: md,
                data: xmp.to_vec(),
            }),
        );

        // Object 3: Pages, Object 4: Page 1
        let mut pages = Dict::new();
        pages.set("Type", Object::name("Pages"));
        pages.set("Count", Object::Int(1));
        pages.set("Kids", Object::Array(vec![Object::Ref(4)]));
        doc.objects.insert(3, Object::Dict(pages));

        let mut page = Dict::new();
        page.set("Type", Object::name("Page"));
        page.set("Parent", Object::Ref(3));
        page.set(
            "MediaBox",
            Object::Array(vec![
                Object::Int(0),
                Object::Int(0),
                Object::Int(612),
                Object::Int(792),
            ]),
        );
        doc.objects.insert(4, Object::Dict(page));

        // Object 8: PDF 2.0 Namespace
        let mut ns2 = Dict::new();
        ns2.set("Type", Object::name("Namespace"));
        ns2.set("NS", Object::String(NS_PDF20.as_bytes().to_vec()));
        doc.objects.insert(8, Object::Dict(ns2));

        // Object 7: ParentTree
        let mut pt = Dict::new();
        pt.set("Nums", Object::Array(vec![]));
        doc.objects.insert(7, Object::Dict(pt));

        // Object 6: Document elem in PDF 2.0 namespace
        let mut doc_elem = Dict::new();
        doc_elem.set("Type", Object::name("StructElem"));
        doc_elem.set("S", Object::name("Document"));
        doc_elem.set("NS", Object::Ref(8));
        doc_elem.set("P", Object::Ref(5));
        doc.objects.insert(6, Object::Dict(doc_elem));

        // Object 5: StructTreeRoot
        let mut sr = Dict::new();
        sr.set("Type", Object::name("StructTreeRoot"));
        sr.set("K", Object::Ref(6));
        sr.set("ParentTree", Object::Ref(7));
        sr.set("Namespaces", Object::Array(vec![Object::Ref(8)]));
        doc.objects.insert(5, Object::Dict(sr));

        doc.trailer.set("Root", Object::Ref(1));
        doc.next_num = 30;
        doc
    }

    fn has_rule(report: &ValidationReport, rule: &str) -> bool {
        report
            .findings
            .iter()
            .any(|f| f.severity == Severity::Error && f.rule.0 == rule)
    }

    #[test]
    fn minimal_ua2_doc_passes() {
        let doc = minimal_ua2_doc();
        let r = validate_profile(&doc, Profile::Ua2);
        assert!(r.passed(), "unexpected findings: {:?}", r.findings);
    }

    #[test]
    fn clause_5_and_6_version_and_xmp_rev() {
        let mut doc = minimal_ua2_doc();
        doc.version = "1.7".to_string();
        assert!(has_rule(
            &validate_profile(&doc, Profile::Ua2),
            "ua2-version"
        ));

        // Catalog /Version /2.0 satisfies PDF 2.0 even with 1.7 header.
        doc.objects
            .get_mut(&1)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("Version", Object::name("2.0"));
        assert!(!has_rule(
            &validate_profile(&doc, Profile::Ua2),
            "ua2-version"
        ));

        // Wrong rev prefix and wrong rev value.
        let bad_xmp = br#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:pdfuaid="http://www.aiim.org/pdfua/ns/id/" xmlns:pdfuadd="http://www.aiim.org/pdfua/ns/id/">
   <pdfuaid:part>2</pdfuaid:part>
   <pdfuadd:rev>2024</pdfuadd:rev>
   <dc:title><rdf:Alt><rdf:li xml:lang="x-default">T</rdf:li></rdf:Alt></dc:title>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>"#;
        let mut md = Dict::new();
        md.set("Type", Object::name("Metadata"));
        md.set("Subtype", Object::name("XML"));
        doc.objects.insert(
            2,
            Object::Stream(Stream {
                dict: md,
                data: bad_xmp.to_vec(),
            }),
        );
        let r = validate_profile(&doc, Profile::Ua2);
        assert!(has_rule(&r, "ua2-xmp-prefix"));
        assert!(has_rule(&r, "ua2-pdfuaid-rev"));
    }

    #[test]
    fn clause_8_2_4_namespaces_and_rolemap_ns() {
        let mut doc = minimal_ua2_doc();
        // Custom namespace mapping /Q -> [/P same_ns], /P -> [/P pdf2_ns] -> same-ns remap error!
        let mut custom_rm = Dict::new();
        custom_rm.set("Q", Object::Array(vec![Object::name("P"), Object::Ref(20)]));
        custom_rm.set("P", Object::Array(vec![Object::name("P"), Object::Ref(8)]));
        let mut custom_ns = Dict::new();
        custom_ns.set("Type", Object::name("Namespace"));
        custom_ns.set(
            "NS",
            Object::String(b"http://www.w3.org/1999/xhtml".to_vec()),
        );
        custom_ns.set("RoleMapNS", Object::Dict(custom_rm));
        doc.objects.insert(20, Object::Dict(custom_ns));

        let mut q = Dict::new();
        q.set("Type", Object::name("StructElem"));
        q.set("S", Object::name("Q"));
        q.set("NS", Object::Ref(20));
        q.set("P", Object::Ref(6));
        doc.objects.insert(21, Object::Dict(q));
        doc.objects
            .get_mut(&6)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("K", Object::Ref(21));

        let r = validate_profile(&doc, Profile::Ua2);
        assert!(has_rule(&r, "ua2-rolemap-same-ns"));
    }

    #[test]
    fn clause_8_2_5_root_doc_heading_h_mathml_and_list() {
        let mut doc = minimal_ua2_doc();

        // Remove NS from Document -> fails ua2-root-document-ns.
        doc.objects
            .get_mut(&6)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .remove("NS");
        assert!(has_rule(
            &validate_profile(&doc, Profile::Ua2),
            "ua2-root-document-ns"
        ));
        doc.objects
            .get_mut(&6)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("NS", Object::Ref(8));

        // Add forbidden H element, MathML outside Formula, and List with Lbl but ListNumbering=None.
        let mut h = Dict::new();
        h.set("Type", Object::name("StructElem"));
        h.set("S", Object::name("H"));
        h.set("NS", Object::Ref(8));
        h.set("P", Object::Ref(6));
        doc.objects.insert(20, Object::Dict(h));

        let mut math_ns = Dict::new();
        math_ns.set("Type", Object::name("Namespace"));
        math_ns.set("NS", Object::String(NS_MATHML.as_bytes().to_vec()));
        doc.objects.insert(21, Object::Dict(math_ns));

        let mut math_elem = Dict::new();
        math_elem.set("Type", Object::name("StructElem"));
        math_elem.set("S", Object::name("math"));
        math_elem.set("NS", Object::Ref(21));
        math_elem.set("P", Object::Ref(6));
        doc.objects.insert(22, Object::Dict(math_elem));

        let mut lbl = Dict::new();
        lbl.set("S", Object::name("Lbl"));
        lbl.set("P", Object::Ref(24));
        doc.objects.insert(23, Object::Dict(lbl));

        let mut li = Dict::new();
        li.set("S", Object::name("LI"));
        li.set("P", Object::Ref(25));
        li.set("K", Object::Ref(23));
        doc.objects.insert(24, Object::Dict(li));

        let mut list_a = Dict::new();
        list_a.set("O", Object::name("List"));
        list_a.set("ListNumbering", Object::name("None"));
        let mut list = Dict::new();
        list.set("S", Object::name("L"));
        list.set("P", Object::Ref(6));
        list.set("A", Object::Dict(list_a));
        list.set("K", Object::Ref(24));
        doc.objects.insert(25, Object::Dict(list));

        doc.objects.get_mut(&6).unwrap().as_dict_mut().unwrap().set(
            "K",
            Object::Array(vec![Object::Ref(20), Object::Ref(22), Object::Ref(25)]),
        );

        let r = validate_profile(&doc, Profile::Ua2);
        assert!(has_rule(&r, "ua2-heading-h"));
        assert!(has_rule(&r, "ua2-mathml-parent"));
        assert!(has_rule(&r, "ua2-list-numbering"));
    }

    #[test]
    fn clause_8_6_8_7_8_8_8_9_8_10_8_14_rules() {
        let mut doc = minimal_ua2_doc();

        // 8.6: Outline item with PUA character AND non-structure /Dest (8.8#1) + GoTo without /SD (8.8#2).
        let mut goto = Dict::new();
        goto.set("S", Object::name("GoTo"));
        goto.set(
            "D",
            Object::Array(vec![Object::Ref(4), Object::name("Fit")]),
        );
        doc.objects.insert(30, Object::Dict(goto));

        let mut item = Dict::new();
        item.set("Title", Object::String(vec![0xFE, 0xFF, 0xF0, 0x0C]));
        item.set(
            "Dest",
            Object::Array(vec![Object::Ref(4), Object::name("Fit")]),
        );
        item.set("A", Object::Ref(30));
        doc.objects.insert(31, Object::Dict(item));

        let mut outlines = Dict::new();
        outlines.set("First", Object::Ref(31));
        doc.objects.insert(32, Object::Dict(outlines));

        // 8.7: OCProperties with non-empty Configs lacking /Name.
        let mut cfg = Dict::new();
        cfg.set("ON", Object::Array(vec![]));
        let mut ocp = Dict::new();
        ocp.set("D", Object::Dict(Dict::new()));
        ocp.set("Configs", Object::Array(vec![Object::Dict(cfg)]));

        // 8.14: EmbeddedFiles without /Desc.
        let mut fs = Dict::new();
        fs.set("Type", Object::name("Filespec"));
        fs.set("F", Object::String(b"a.txt".to_vec()));
        doc.objects.insert(33, Object::Dict(fs));
        let mut ef = Dict::new();
        ef.set(
            "Names",
            Object::Array(vec![Object::String(b"a.txt".to_vec()), Object::Ref(33)]),
        );
        let mut names = Dict::new();
        names.set("EmbeddedFiles", Object::Dict(ef));

        let cat = doc.objects.get_mut(&1).unwrap().as_dict_mut().unwrap();
        cat.set("Outlines", Object::Ref(32));
        cat.set("OCProperties", Object::Dict(ocp));
        cat.set("Names", Object::Dict(names));

        // 8.9.2.2 Invisible annot in struct + 8.9.2.4.10 FileAttachment without AFRelationship.
        let mut fa_fs = Dict::new();
        fa_fs.set("Type", Object::name("Filespec"));
        fa_fs.set("F", Object::String(b"b.txt".to_vec()));
        doc.objects.insert(34, Object::Dict(fa_fs));

        let mut annot = Dict::new();
        annot.set("Subtype", Object::name("FileAttachment"));
        annot.set("F", Object::Int(1)); // Invisible
        annot.set("FS", Object::Ref(34));
        annot.set("StructParent", Object::Int(0));
        doc.objects.insert(35, Object::Dict(annot));

        let mut annot_se = Dict::new();
        annot_se.set("S", Object::name("Annot"));
        annot_se.set("P", Object::Ref(6));
        doc.objects.insert(36, Object::Dict(annot_se));
        doc.objects
            .get_mut(&6)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("K", Object::Ref(36));
        doc.objects
            .get_mut(&7)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("Nums", Object::Array(vec![Object::Int(0), Object::Ref(35)]));
        // Point ParentTree 0 -> Annot StructElem 36.
        doc.objects
            .get_mut(&7)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("Nums", Object::Array(vec![Object::Int(0), Object::Ref(36)]));
        let page = doc.objects.get_mut(&4).unwrap().as_dict_mut().unwrap();
        page.set("Annots", Object::Array(vec![Object::Ref(35)]));
        page.set("Tabs", Object::name("S"));

        let r = validate_profile(&doc, Profile::Ua2);
        assert!(has_rule(&r, "ua2-text-pua"));
        assert!(has_rule(&r, "ua2-dest-structure"));
        assert!(has_rule(&r, "ua2-goto-structure"));
        assert!(has_rule(&r, "ua2-oc-name"));
        assert!(has_rule(&r, "ua2-embedded-desc"));
        assert!(has_rule(&r, "ua2-annot-invisible"));
        assert!(has_rule(&r, "ua2-annot-fileattach-af"));
    }
}

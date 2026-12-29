//! Native PDF/UA checks. This is Pagetree's own validator, not the release judge: the release
//! judge is veraPDF (J1/J2). Its job is fast, rule-level feedback and agreement testing.

mod content;
mod fonts;
pub mod metadata;
mod objects;
mod structure;
mod ua2;

use pagetree_core::ir::Profile;
use pagetree_core::report::{Finding, ReportStats, RuleId, Severity, ValidationReport};
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::filters;
use pagetree_pdfobj::object::{Dict, Object};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

/// Record an error finding against a rule.
pub(crate) fn add(
    out: &mut Vec<Finding>,
    rule: &'static str,
    clause: &'static str,
    message: impl Into<String>,
    fixable: bool,
) {
    add_at(out, rule, clause, message, fixable, None, None);
}

/// Record an error finding with the page and object it applies to.
pub(crate) fn add_at(
    out: &mut Vec<Finding>,
    rule: &'static str,
    clause: &'static str,
    message: impl Into<String>,
    fixable: bool,
    page: Option<u32>,
    object: Option<u32>,
) {
    out.push(Finding {
        rule: RuleId(rule),
        severity: Severity::Error,
        clause: Some(clause),
        message: message.into(),
        page,
        object,
        bbox: None,
        fixable,
    });
}

/// Record a warning finding against a rule.
pub(crate) fn warn(
    out: &mut Vec<Finding>,
    rule: &'static str,
    clause: &'static str,
    message: impl Into<String>,
    fixable: bool,
) {
    out.push(Finding {
        rule: RuleId(rule),
        severity: Severity::Warning,
        clause: Some(clause),
        message: message.into(),
        page: None,
        object: None,
        bbox: None,
        fixable,
    });
}

/// A name delivered as a UTF-8-ish string.
pub(crate) fn name_of(doc: &Document, o: &Object) -> Option<String> {
    doc.resolve(o)
        .as_name()
        .map(|n| String::from_utf8_lossy(n).into_owned())
}

/// A PDF text string, decoded.
pub(crate) fn text_of(doc: &Document, o: &Object) -> Option<String> {
    doc.resolve(o)
        .as_string()
        .map(pagetree_pdfobj::text::decode_text_string)
}

/// Resolved array.
pub(crate) fn array_of<'a>(doc: &'a Document, o: &'a Object) -> Option<&'a Vec<Object>> {
    doc.resolve(o).as_array()
}

/// Resolved integer.
pub(crate) fn int_of(doc: &Document, o: &Object) -> Option<i64> {
    doc.resolve(o).as_i64()
}

/// Resolved dictionary.
pub(crate) fn dict_of<'a>(doc: &'a Document, o: &'a Object) -> Option<&'a Dict> {
    doc.resolve(o).as_dict()
}

/// The metadata stream's decoded bytes, if the catalog has one.
pub(crate) fn metadata_bytes(doc: &Document) -> Option<Vec<u8>> {
    let o = doc.catalog().get("Metadata")?;
    let s = doc.resolve(o).as_stream()?;
    filters::decode_full(s)
}

fn info_title(doc: &Document) -> Option<String> {
    let info = doc.trailer.get("Info")?;
    let d = doc.resolve(info).as_dict()?;
    let t = d
        .get("Title")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_string())?;
    Some(String::from_utf8_lossy(t).into_owned())
}

pub fn validate(doc: &Document, profile: Profile) -> ValidationReport {
    if profile == Profile::Ua2 {
        return ua2::validate(doc);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let start = Instant::now();
    let mut findings = Vec::new();
    let mut checks = 0u32;

    let catalog = doc.catalog();

    // 7.1: marked content is declared, and Suspects is not true (ISO 32000-1 Table 321).
    checks += 2;
    let mark_info = catalog
        .get("MarkInfo")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict());
    let marked = mark_info
        .and_then(|d| d.get("Marked"))
        .map(|o| doc.resolve(o).as_bool().unwrap_or(false))
        .unwrap_or(false);
    if !marked {
        add(
            &mut findings,
            "ua-marked",
            "ISO 14289-1 7.1",
            "catalog has no /MarkInfo << /Marked true >>",
            true,
        );
    }
    if mark_info
        .and_then(|d| d.get("Suspects"))
        .and_then(|o| doc.resolve(o).as_bool())
        == Some(true)
    {
        add(
            &mut findings,
            "ua-suspects",
            "ISO 14289-1 7.1",
            "/MarkInfo /Suspects is true",
            false,
        );
    }

    // 7.1: logical structure root.
    checks += 1;
    let struct_root = catalog
        .get("StructTreeRoot")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict());
    if struct_root.is_none() {
        add(
            &mut findings,
            "ua-structtree",
            "ISO 14289-1 7.1",
            "catalog has no /StructTreeRoot",
            true,
        );
    }

    // 7.2: document language. A missing catalog /Lang is still conforming when every carrier of
    // natural language determines its own language; outline entries are the one carrier we can
    // decide without duplicating veraPDF's text-extraction heuristics.
    checks += 1;
    match catalog.get("Lang").map(|o| doc.resolve(o)) {
        None => {
            if structure::outline_language_missing(doc) {
                add(
                    &mut findings,
                    "ua-lang",
                    "ISO 14289-1 7.2",
                    "catalog has no /Lang and outline entries have no /Lang",
                    true,
                );
            }
        }
        Some(o) => match o.as_string() {
            None => add(
                &mut findings,
                "ua-lang",
                "ISO 14289-1 7.2",
                "catalog /Lang is not a string",
                true,
            ),
            Some([]) => add(
                &mut findings,
                "ua-lang",
                "ISO 14289-1 7.2",
                "catalog /Lang is empty",
                true,
            ),
            Some(s) => {
                let tag = pagetree_pdfobj::text::decode_text_string(s);
                if !structure::valid_lang_tag(&tag) {
                    add(
                        &mut findings,
                        "ua-lang-valid",
                        "ISO 14289-1 7.2",
                        format!("catalog /Lang {tag:?} is not an RFC 3066 language tag"),
                        true,
                    );
                }
            }
        },
    }

    // 7.1: title shown in the viewer's window.
    checks += 1;
    let display_title = catalog
        .get("ViewerPreferences")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("DisplayDocTitle"))
        .map(|o| doc.resolve(o).as_bool().unwrap_or(false))
        .unwrap_or(false);
    if !display_title {
        add(
            &mut findings,
            "ua-displaydoctitle",
            "ISO 14289-1 7.1",
            "/ViewerPreferences /DisplayDocTitle is not true",
            true,
        );
    }

    // 7.1.8, 7.1.9, 5.1-5.5: the XMP packet.
    metadata::check(doc, profile, &mut findings, &mut checks);

    // 7.1: the document info title is a warning only (dc:title is the normative one).
    checks += 1;
    if info_title(doc).is_none_or(|t| t.trim().is_empty()) {
        warn(
            &mut findings,
            "ua-title",
            "ISO 14289-1 7.1",
            "document info has no /Title",
            false,
        );
    }

    // Page/content facts are needed by both the content and structure rules.
    let facts = content::check(doc, &mut findings, &mut checks);
    if let Some(root) = struct_root {
        structure::check(doc, root, &facts, &mut findings, &mut checks);
    }
    objects::check(doc, struct_root, &mut findings, &mut checks);
    fonts::check(doc, &facts, &mut findings, &mut checks);

    let errors = findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .count() as u32;
    let warnings = findings
        .iter()
        .filter(|f| f.severity == Severity::Warning)
        .count() as u32;
    ValidationReport {
        profile,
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

/// Parse `/Encrypt` -> `/P` from raw PDF bytes when `Document::load` decrypted and removed the
/// `/Encrypt` trailer entry. Returns `Some(p_opt)` when an `/Encrypt` dictionary is found.
fn encrypt_p_from_raw(bytes: &[u8]) -> Option<Option<i64>> {
    use pagetree_pdfobj::lexer::ObjParser;

    let needle = b"/Encrypt";
    let pos = bytes.windows(needle.len()).rposition(|w| w == needle)?;
    let obj = ObjParser::new(bytes, pos + needle.len()).object()?;
    match obj {
        Object::Dict(d) => Some(d.get("P").and_then(|o| o.as_i64())),
        Object::Ref(num) => {
            let pat = format!("{num} 0 obj");
            let pat_bytes = pat.as_bytes();
            let mut search_from = 0usize;
            while search_from + pat_bytes.len() <= bytes.len() {
                let Some(rel) = bytes[search_from..]
                    .windows(pat_bytes.len())
                    .position(|w| w == pat_bytes)
                else {
                    break;
                };
                let at = search_from + rel;
                let before_ok = at == 0 || !bytes[at - 1].is_ascii_digit();
                let after = at + pat_bytes.len();
                let after_ok = after >= bytes.len()
                    || bytes[after].is_ascii_whitespace()
                    || bytes[after] == b'<';
                if before_ok
                    && after_ok
                    && let Some(Object::Dict(d)) = ObjParser::new(bytes, after).object()
                {
                    return Some(d.get("P").and_then(|o| o.as_i64()));
                }
                search_from = at + 1;
            }
            None
        }
        _ => None,
    }
}

/// Convenience for callers that only have bytes.
pub fn validate_bytes(bytes: &[u8], profile: Profile) -> Option<ValidationReport> {
    let doc = Document::load(bytes).ok()?;
    let mut report = validate(&doc, profile);
    if profile == Profile::Ua1
        && doc.was_encrypted
        && doc.trailer.get("Encrypt").is_none()
        && let Some(p_opt) = encrypt_p_from_raw(bytes)
        && !p_opt.is_some_and(|p| (p & 512) == 512)
    {
        add(
            &mut report.findings,
            "ua-encrypt-permissions",
            "ISO 14289-1 7.16",
            "encrypted file lacks /P with bit 10 (accessibility text/graphics extraction) set",
            false,
        );
        report.stats.errors += 1;
    }
    Some(report)
}

/// True when a serialized object is a structure element.
pub fn is_struct_elem(doc: &Document, o: &Object) -> bool {
    o.as_ref()
        .and_then(|n| doc.get(n))
        .and_then(|o| o.as_dict())
        .is_some_and(|d| d.name("S").is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pagetree_pdfobj::object::Stream;

    fn minimal_ua1_doc() -> Document {
        let mut doc = Document::default();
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

        // Object 2: XMP metadata stream
        let xmp = br#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:pdfuaid="http://www.aiim.org/pdfua/ns/id/">
   <pdfuaid:part>1</pdfuaid:part>
   <dc:title><rdf:Alt><rdf:li xml:lang="x-default">Test</rdf:li></rdf:Alt></dc:title>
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

        // Object 5: StructTreeRoot, Object 6: Document elem, Object 7: ParentTree
        let mut pt = Dict::new();
        pt.set("Nums", Object::Array(vec![]));
        doc.objects.insert(7, Object::Dict(pt));

        let mut doc_elem = Dict::new();
        doc_elem.set("Type", Object::name("StructElem"));
        doc_elem.set("S", Object::name("Document"));
        doc_elem.set("P", Object::Ref(5));
        doc.objects.insert(6, Object::Dict(doc_elem));

        let mut sr = Dict::new();
        sr.set("Type", Object::name("StructTreeRoot"));
        sr.set("K", Object::Ref(6));
        sr.set("ParentTree", Object::Ref(7));
        doc.objects.insert(5, Object::Dict(sr));

        doc.trailer.set("Root", Object::Ref(1));
        doc.next_num = 20;
        doc
    }

    /// A W-9 made with LiveCycle nests its fields under groups that have no /FT, each field merged
    /// with its widget. Those fields still need a name.
    #[test]
    fn unnamed_fields_nested_in_groups_are_reported() {
        let mut doc = minimal_ua1_doc();
        let text = |s: &str| Object::String(s.as_bytes().to_vec());
        let mut group = Dict::new();
        group.set("T", text("Page1"));
        group.set(
            "Kids",
            Object::Array(vec![Object::Ref(11), Object::Ref(12)]),
        );
        doc.objects.insert(10, Object::Dict(group));
        for (num, name, tu) in [(11, "f1", None), (12, "f2", Some("Your name"))] {
            let mut f = Dict::new();
            f.set("Type", Object::name("Annot"));
            f.set("Subtype", Object::name("Widget"));
            f.set("FT", Object::name("Tx"));
            f.set("T", text(name));
            f.set("Parent", Object::Ref(10));
            f.set(
                "Rect",
                Object::Array([10, 10, 90, 30].map(Object::Int).to_vec()),
            );
            if let Some(tu) = tu {
                f.set("TU", text(tu));
            }
            doc.objects.insert(num, Object::Dict(f));
        }
        if let Some(Object::Dict(page)) = doc.objects.get_mut(&4) {
            page.set(
                "Annots",
                Object::Array(vec![Object::Ref(11), Object::Ref(12)]),
            );
        }
        let mut form = Dict::new();
        form.set("Fields", Object::Array(vec![Object::Ref(10)]));
        if let Some(Object::Dict(cat)) = doc.objects.get_mut(&1) {
            cat.set("AcroForm", Object::Dict(form));
        }
        let report = validate(&doc, Profile::Ua1);
        let unnamed: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.rule.0 == "ua-form-tu")
            .map(|f| f.object)
            .collect();
        assert_eq!(unnamed, vec![Some(11)]);
    }

    fn has_rule(report: &ValidationReport, rule: &str) -> bool {
        report
            .findings
            .iter()
            .any(|f| f.severity == Severity::Error && f.rule.0 == rule)
    }

    fn stream(dict: Dict, data: &[u8]) -> Object {
        Object::Stream(Stream {
            dict,
            data: data.to_vec(),
        })
    }

    /// Page content `page_ops` drawing form /Fm0, whose own content draws image /Im0 unmarked.
    fn doc_with_form_drawing_an_image(page_ops: &[u8]) -> Document {
        let mut doc = minimal_ua1_doc();
        let mut im = Dict::new();
        im.set("Type", Object::name("XObject"));
        im.set("Subtype", Object::name("Image"));
        im.set("Width", Object::Int(1));
        im.set("Height", Object::Int(1));
        im.set("ColorSpace", Object::name("DeviceGray"));
        im.set("BitsPerComponent", Object::Int(8));
        doc.objects.insert(30, stream(im, &[0]));
        let mut form_xo = Dict::new();
        form_xo.set("Im0", Object::Ref(30));
        let mut form_res = Dict::new();
        form_res.set("XObject", Object::Dict(form_xo));
        let mut form = Dict::new();
        form.set("Type", Object::name("XObject"));
        form.set("Subtype", Object::name("Form"));
        form.set(
            "BBox",
            Object::Array(vec![
                Object::Int(0),
                Object::Int(0),
                Object::Int(10),
                Object::Int(10),
            ]),
        );
        form.set("Resources", Object::Dict(form_res));
        doc.objects
            .insert(31, stream(form, b"q 10 0 0 10 0 0 cm /Im0 Do Q"));
        doc.objects.insert(32, stream(Dict::new(), page_ops));
        let mut page_xo = Dict::new();
        page_xo.set("Fm0", Object::Ref(31));
        let mut page_res = Dict::new();
        page_res.set("XObject", Object::Dict(page_xo));
        let page = doc.objects.get_mut(&4).unwrap().as_dict_mut().unwrap();
        page.set("Resources", Object::Dict(page_res));
        page.set("Contents", Object::Ref(32));
        doc
    }

    #[test]
    fn form_content_inherits_the_marking_of_its_invocation() {
        let artifact = doc_with_form_drawing_an_image(b"/Artifact BMC /Fm0 Do EMC");
        let r = validate(&artifact, Profile::Ua1);
        assert!(!has_rule(&r, "ua-content-tagged"), "{:?}", r.findings);

        let bare = doc_with_form_drawing_an_image(b"/Fm0 Do");
        let r = validate(&bare, Profile::Ua1);
        assert!(has_rule(&r, "ua-content-tagged"), "{:?}", r.findings);
    }

    fn doc_with_xfa(config: &[u8]) -> Document {
        let mut doc = minimal_ua1_doc();
        doc.objects.insert(33, stream(Dict::new(), config));
        let mut af = Dict::new();
        af.set("Fields", Object::Array(vec![]));
        af.set(
            "XFA",
            Object::Array(vec![Object::String(b"config".to_vec()), Object::Ref(33)]),
        );
        doc.objects
            .get_mut(&1)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("AcroForm", Object::Dict(af));
        doc
    }

    #[test]
    fn only_dynamic_xfa_fails_7_15() {
        let fixed = doc_with_xfa(b"<config><acrobat><acroForm><dynamicRender>forbidden</dynamicRender></acroForm></acrobat></config>");
        assert!(!has_rule(&validate(&fixed, Profile::Ua1), "ua-xfa"));
        let unset = doc_with_xfa(b"<config><present/></config>");
        assert!(!has_rule(&validate(&unset, Profile::Ua1), "ua-xfa"));
        let dynamic = doc_with_xfa(b"<config><acrobat><acroForm><dynamicRender>required</dynamicRender></acroForm></acrobat></config>");
        assert!(has_rule(&validate(&dynamic, Profile::Ua1), "ua-xfa"));
    }

    #[test]
    fn minimal_doc_passes() {
        let doc = minimal_ua1_doc();
        let r = validate(&doc, Profile::Ua1);
        assert!(r.passed(), "unexpected findings: {:?}", r.findings);
    }

    #[test]
    fn markinfo_suspects_true_fails_7_1() {
        let mut doc = minimal_ua1_doc();
        let cat = doc.objects.get_mut(&1).unwrap().as_dict_mut().unwrap();
        let mut mi = Dict::new();
        mi.set("Marked", Object::Bool(true));
        mi.set("Suspects", Object::Bool(true));
        cat.set("MarkInfo", Object::Dict(mi));
        let r = validate(&doc, Profile::Ua1);
        assert!(has_rule(&r, "ua-suspects"));
    }

    #[test]
    fn table_tr_children_and_column_spans() {
        let mut doc = minimal_ua1_doc();
        // Table with row 0 (ColSpan=2, RowSpan=2 -> 2 cols) + row 1 (1 TD -> 2+1 = 3 cols).
        let mut a1 = Dict::new();
        a1.set("O", Object::name("Table"));
        a1.set("ColSpan", Object::Int(2));
        a1.set("RowSpan", Object::Int(2));
        let mut td1 = Dict::new();
        td1.set("S", Object::name("TD"));
        td1.set("P", Object::Ref(21));
        td1.set("A", Object::Dict(a1));
        doc.objects.insert(22, Object::Dict(td1));

        let mut tr1 = Dict::new();
        tr1.set("S", Object::name("TR"));
        tr1.set("P", Object::Ref(20));
        tr1.set("K", Object::Array(vec![Object::Ref(22)]));
        doc.objects.insert(21, Object::Dict(tr1));

        let mut td2 = Dict::new();
        td2.set("S", Object::name("TD"));
        td2.set("P", Object::Ref(23));
        doc.objects.insert(24, Object::Dict(td2));

        let mut tr2 = Dict::new();
        tr2.set("S", Object::name("TR"));
        tr2.set("P", Object::Ref(20));
        tr2.set("K", Object::Array(vec![Object::Ref(24)]));
        doc.objects.insert(23, Object::Dict(tr2));

        let mut table = Dict::new();
        table.set("S", Object::name("Table"));
        table.set("P", Object::Ref(6));
        table.set("K", Object::Array(vec![Object::Ref(21), Object::Ref(23)]));
        doc.objects.insert(20, Object::Dict(table));

        doc.objects
            .get_mut(&6)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("K", Object::Ref(20));

        let r = validate(&doc, Profile::Ua1);
        assert!(has_rule(&r, "ua-table-columns"));

        // Non-cell child inside TR fails ua-table-structure.
        let mut span = Dict::new();
        span.set("S", Object::name("Span"));
        span.set("P", Object::Ref(23));
        doc.objects.insert(25, Object::Dict(span));
        doc.objects
            .get_mut(&23)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("K", Object::Array(vec![Object::Ref(24), Object::Ref(25)]));
        let r2 = validate(&doc, Profile::Ua1);
        assert!(has_rule(&r2, "ua-table-structure"));
    }

    #[test]
    fn heading_h_multiple_and_mixed_rules() {
        let mut doc = minimal_ua1_doc();
        let mut h1 = Dict::new();
        h1.set("S", Object::name("H"));
        h1.set("P", Object::Ref(6));
        let mut h2 = Dict::new();
        h2.set("S", Object::name("H"));
        h2.set("P", Object::Ref(6));
        doc.objects.insert(20, Object::Dict(h1));
        doc.objects.insert(21, Object::Dict(h2));
        doc.objects
            .get_mut(&6)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("K", Object::Array(vec![Object::Ref(20), Object::Ref(21)]));
        let r = validate(&doc, Profile::Ua1);
        assert!(has_rule(&r, "ua-heading-h-multiple"));

        // Change second heading to H1 -> triggers ua-heading-mixed.
        doc.objects
            .get_mut(&21)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("S", Object::name("H1"));
        let r2 = validate(&doc, Profile::Ua1);
        assert!(!has_rule(&r2, "ua-heading-h-multiple"));
        assert!(has_rule(&r2, "ua-heading-mixed"));
    }

    #[test]
    fn oc_security_annot_mediaclip_and_ref_xobject_rules() {
        let mut doc = minimal_ua1_doc();

        // 7.10: OCProperties with empty Name and forbidden /AS.
        let mut oc_d = Dict::new();
        oc_d.set("Name", Object::String(b"".to_vec()));
        oc_d.set("AS", Object::Array(vec![]));
        let mut ocp = Dict::new();
        ocp.set("D", Object::Dict(oc_d));
        doc.objects
            .get_mut(&1)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("OCProperties", Object::Dict(ocp));

        // 7.16: Encrypt dictionary with bit 10 clear (-3904).
        let mut enc = Dict::new();
        enc.set("P", Object::Int(-3904));
        doc.trailer.set("Encrypt", Object::Dict(enc));

        // 7.18.2 TrapNet + 7.18.3 missing Tabs + 7.18.6.2 MediaClip + 7.20 Ref XObject.
        let mut annot = Dict::new();
        annot.set("Subtype", Object::name("TrapNet"));
        annot.set("Contents", Object::String(b"trap".to_vec()));
        annot.set(
            "Rect",
            Object::Array(vec![
                Object::Int(10),
                Object::Int(10),
                Object::Int(50),
                Object::Int(50),
            ]),
        );
        doc.objects.insert(30, Object::Dict(annot));
        doc.objects
            .get_mut(&4)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set("Annots", Object::Array(vec![Object::Ref(30)]));

        let mut mcd = Dict::new();
        mcd.set("Type", Object::name("MediaClip"));
        mcd.set("S", Object::name("MCD"));
        mcd.set(
            "Alt",
            Object::Array(vec![
                Object::String(b"".to_vec()),
                Object::String(b"".to_vec()),
            ]),
        );
        doc.objects.insert(31, Object::Dict(mcd));

        let mut xod = Dict::new();
        xod.set("Subtype", Object::name("Form"));
        xod.set("Ref", Object::Dict(Dict::new()));
        doc.objects.insert(
            32,
            Object::Stream(Stream {
                dict: xod,
                data: vec![],
            }),
        );

        let r = validate(&doc, Profile::Ua1);
        assert!(has_rule(&r, "ua-oc-name"));
        assert!(has_rule(&r, "ua-oc-as"));
        assert!(has_rule(&r, "ua-encrypt-permissions"));
        assert!(has_rule(&r, "ua-annot-trapnet"));
        assert!(has_rule(&r, "ua-page-tabs"));
        assert!(has_rule(&r, "ua-mediaclip-ct"));
        assert!(has_rule(&r, "ua-mediaclip-alt"));
        assert!(has_rule(&r, "ua-xobject-ref"));

        // Setting bit 10 (-3392) clears ua-encrypt-permissions.
        let mut enc_ok = Dict::new();
        enc_ok.set("P", Object::Int(-3392));
        doc.trailer.set("Encrypt", Object::Dict(enc_ok));
        let r2 = validate(&doc, Profile::Ua1);
        assert!(!has_rule(&r2, "ua-encrypt-permissions"));
    }

    #[test]
    fn raw_encrypt_p_extraction() {
        let raw_fail =
            b"30 0 obj\n<</Filter/Standard/P -3904/V 4>>\nendobj\ntrailer<</Encrypt 30 0 R>>";
        assert_eq!(encrypt_p_from_raw(raw_fail), Some(Some(-3904)));
        let raw_pass =
            b"10 0 obj\n<</Filter/Standard/P -3392/V 4>>\nendobj\ntrailer<</Encrypt 10 0 R>>";
        assert_eq!(encrypt_p_from_raw(raw_pass), Some(Some(-3392)));
    }
}

//! Native PDF/UA checks. This is Pagetree's own validator, not the release judge: the release
//! judge is veraPDF (J1/J2). Its job is fast, rule-level feedback and agreement testing.

mod content;
mod fonts;
mod metadata;
mod objects;
mod structure;

use pagetree_core::ir::Profile;
use pagetree_core::report::{Finding, ReportStats, RuleId, Severity, ValidationReport};
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::filters;
use pagetree_pdfobj::object::{Dict, Object};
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
    let start = Instant::now();
    let mut findings = Vec::new();
    let mut checks = 0u32;

    let catalog = doc.catalog();

    // 7.1: marked content is declared.
    checks += 1;
    let marked = catalog
        .get("MarkInfo")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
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
            duration_ms: start.elapsed().as_millis() as u64,
        },
    }
}

/// Convenience for callers that only have bytes.
pub fn validate_bytes(bytes: &[u8], profile: Profile) -> Option<ValidationReport> {
    let doc = Document::load(bytes).ok()?;
    Some(validate(&doc, profile))
}

/// True when a serialized object is a structure element.
pub fn is_struct_elem(doc: &Document, o: &Object) -> bool {
    o.as_ref()
        .and_then(|n| doc.get(n))
        .and_then(|o| o.as_dict())
        .is_some_and(|d| d.name("S").is_some())
}

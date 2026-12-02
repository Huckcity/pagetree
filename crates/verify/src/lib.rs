//! Native PDF/UA checks. This is Pagetree's own validator, not the release judge: the release
//! judge is veraPDF (J1/J2). Its job is fast, rule-level feedback and agreement testing.

use pagetree_core::ir::{Profile, StructChild, StructNode};
use pagetree_core::report::{Finding, ReportStats, RuleId, Severity, ValidationReport};
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::filters;
use pagetree_pdfobj::object::Object;
use pagetree_pdfobj::read::read_structure;
use std::time::Instant;

fn finding(
    out: &mut Vec<Finding>,
    rule: &'static str,
    clause: &'static str,
    message: String,
    fixable: bool,
) {
    out.push(Finding {
        rule: RuleId(rule),
        severity: Severity::Error,
        clause: Some(clause),
        message,
        page: None,
        object: None,
        bbox: None,
        fixable,
    });
}

fn metadata_text(doc: &Document) -> Option<String> {
    let o = doc.catalog().get("Metadata")?;
    let s = doc.resolve(o).as_stream()?;
    let bytes = filters::decode_full(s)?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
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

fn has_alt(node: &StructNode) -> bool {
    node.alt.as_ref().is_some_and(|s| !s.trim().is_empty())
        || node
            .children
            .iter()
            .any(|c| matches!(c, StructChild::Object(_)))
}

fn walk<'a>(node: &'a StructNode, out: &mut Vec<&'a StructNode>) {
    out.push(node);
    for c in &node.children {
        if let StructChild::Node(n) = c {
            walk(n, out);
        }
    }
}

fn has_mcid(node: &StructNode) -> bool {
    node.children
        .iter()
        .any(|c| matches!(c, StructChild::Mcid(_)))
}

pub fn validate(doc: &Document, profile: Profile) -> ValidationReport {
    let start = Instant::now();
    let mut findings = Vec::new();
    let mut checks = 0u32;

    let catalog = doc.catalog();
    checks += 1;
    let marked = catalog
        .get("MarkInfo")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("Marked"))
        .map(|o| doc.resolve(o).as_bool().unwrap_or(false))
        .unwrap_or(false);
    if !marked {
        finding(
            &mut findings,
            "ua-marked",
            "ISO 14289-1 7.1",
            "catalog has no /MarkInfo << /Marked true >>".into(),
            true,
        );
    }

    checks += 1;
    let struct_root = catalog.get("StructTreeRoot").map(|o| doc.resolve(o));
    if struct_root.is_none() {
        finding(
            &mut findings,
            "ua-structtree",
            "ISO 14289-1 7.1",
            "catalog has no /StructTreeRoot".into(),
            true,
        );
    }

    checks += 1;
    if catalog
        .get("Lang")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_string())
        .is_none_or(|s| s.is_empty())
    {
        finding(
            &mut findings,
            "ua-lang",
            "ISO 14289-1 7.2",
            "catalog has no /Lang".into(),
            true,
        );
    }

    checks += 1;
    let display_title = catalog
        .get("ViewerPreferences")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("DisplayDocTitle"))
        .map(|o| doc.resolve(o).as_bool().unwrap_or(false))
        .unwrap_or(false);
    if !display_title {
        finding(
            &mut findings,
            "ua-displaydoctitle",
            "ISO 14289-1 7.1",
            "/ViewerPreferences /DisplayDocTitle is not true".into(),
            true,
        );
    }

    checks += 1;
    let meta = metadata_text(doc).unwrap_or_default();
    let want = match profile {
        Profile::Ua1 => "<pdfuaid:part>1</pdfuaid:part>",
        Profile::Ua2 => "<pdfuaid:part>2</pdfuaid:part>",
    };
    if !meta.contains(want) {
        finding(
            &mut findings,
            "ua-pdfuaid",
            "ISO 14289-1 6.1",
            format!("XMP does not declare {} (pdfuaid:part)", profile.name()),
            true,
        );
    }

    checks += 1;
    if info_title(doc).is_none_or(|t| t.trim().is_empty()) {
        findings.push(Finding {
            rule: RuleId("ua-title"),
            severity: Severity::Warning,
            clause: Some("ISO 14289-1 7.1"),
            message: "document info has no /Title".into(),
            page: None,
            object: None,
            bbox: None,
            fixable: false,
        });
    }

    let pages = doc.pages();
    checks += 1;
    if struct_root.is_some() {
        let mut missing = Vec::new();
        for (i, p) in pages.iter().enumerate() {
            let has = doc
                .get(*p)
                .and_then(|o| o.as_dict())
                .is_some_and(|d| d.has("StructParents"));
            if !has {
                missing.push(i);
            }
        }
        if !missing.is_empty() {
            findings.push(Finding {
                rule: RuleId("ua-structparents"),
                severity: Severity::Error,
                clause: Some("ISO 14289-1 7.1"),
                message: format!("pages without /StructParents: {missing:?}"),
                page: None,
                object: None,
                bbox: None,
                fixable: true,
            });
        }
        checks += 1;
        let has_parent_tree = struct_root
            .and_then(|o| o.as_dict())
            .is_some_and(|d| d.has("ParentTree"));
        if !has_parent_tree {
            finding(
                &mut findings,
                "ua-parenttree",
                "ISO 14289-1 7.1",
                "/StructTreeRoot has no /ParentTree".into(),
                true,
            );
        }
    }

    if let Some(tree) = read_structure(doc) {
        let mut nodes = Vec::new();
        walk(&tree.root, &mut nodes);
        let mut fig_missing = 0u32;
        let mut empty = 0u32;
        for n in &nodes {
            if n.role == pagetree_core::ir::Role::Figure && !has_alt(n) {
                fig_missing += 1;
            }
            let textless = matches!(
                n.role,
                pagetree_core::ir::Role::P
                    | pagetree_core::ir::Role::H1
                    | pagetree_core::ir::Role::H2
                    | pagetree_core::ir::Role::H3
                    | pagetree_core::ir::Role::H4
                    | pagetree_core::ir::Role::H5
                    | pagetree_core::ir::Role::H6
                    | pagetree_core::ir::Role::Li
                    | pagetree_core::ir::Role::LBody
            );
            if textless && !has_mcid(n) && n.children.is_empty() {
                empty += 1;
            }
        }
        checks += 2;
        if fig_missing > 0 {
            findings.push(Finding {
                rule: RuleId("ua-figure-alt"),
                severity: Severity::Error,
                clause: Some("ISO 14289-1 7.3"),
                message: format!("{fig_missing} figure(s) without /Alt"),
                page: None,
                object: None,
                bbox: None,
                fixable: true,
            });
        }
        if empty > 0 {
            findings.push(Finding {
                rule: RuleId("ua-empty-elem"),
                severity: Severity::Warning,
                clause: Some("ISO 14289-1 7.1"),
                message: format!("{empty} text element(s) with no content"),
                page: None,
                object: None,
                bbox: None,
                fixable: true,
            });
        }
    }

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
            pages: pages.len() as u32,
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

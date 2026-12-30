//! Structure editing: marked content, structure tree, metadata.
//!
//! This is new code (not vendored from aspic). It writes the objects PDF/UA requires and keeps
//! the page content visually unchanged.

use crate::content::{self, Op};
use crate::document::Document;
use crate::filters;
use crate::object::{Dict, ObjNum, Object, Stream};
use crate::text::decode_text_string;
use pagetree_core::ir::{Mcid, Role, StructChild, StructNode, StructureTree};
use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    NoPage(u32),
    NoCatalog,
    BadContents(String),
    RunMismatch(String),
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EditError::NoPage(p) => write!(f, "no page {p}"),
            EditError::NoCatalog => write!(f, "no catalog"),
            EditError::BadContents(m) => write!(f, "bad page contents: {m}"),
            EditError::RunMismatch(m) => write!(f, "text run mismatch: {m}"),
        }
    }
}

impl std::error::Error for EditError {}

/// How one text-showing operation is tagged in the rewritten content stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McidSpec {
    Tagged(Mcid),
    Artifact,
}

pub(crate) fn page_obj(doc: &Document, index: u32) -> Result<ObjNum, EditError> {
    doc.pages()
        .get(index as usize)
        .copied()
        .ok_or(EditError::NoPage(index))
}

/// Concatenated, decoded content stream bytes for a page.
pub fn page_content(doc: &Document, index: u32) -> Result<Vec<u8>, EditError> {
    let p = page_obj(doc, index)?;
    let page = doc
        .get(p)
        .and_then(|o| o.as_dict())
        .ok_or(EditError::NoPage(index))?;
    let Some(contents) = page.get("Contents") else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    let mut push = |o: &Object| {
        if let Some(s) = doc.resolve(o).as_stream()
            && let Some(bytes) = filters::decode_full(s)
        {
            out.extend_from_slice(&bytes);
            out.push(b'\n');
        }
    };
    match doc.resolve(contents) {
        Object::Array(items) => {
            for it in items {
                push(it);
            }
        }
        other => push(other),
    }
    Ok(out)
}

pub(crate) fn replace_page_content(
    doc: &mut Document,
    index: u32,
    data: Vec<u8>,
) -> Result<(), EditError> {
    let p = page_obj(doc, index)?;
    let mut stream = Stream {
        dict: Dict::new(),
        data: Vec::new(),
    };
    filters::set_stream_data(&mut stream, &data, &[]);
    let n = doc.add(Object::Stream(stream));
    let page = doc
        .get_mut(p)
        .and_then(|o| o.as_dict_mut())
        .ok_or(EditError::NoPage(index))?;
    page.set("Contents", Object::Ref(n));
    Ok(())
}

fn is_structure_tag(tag: &[u8]) -> bool {
    const TAGS: &[&[u8]] = &[
        b"Document",
        b"Part",
        b"Art",
        b"Sect",
        b"Div",
        b"BlockQuote",
        b"Caption",
        b"TOC",
        b"TOCI",
        b"Index",
        b"NonStruct",
        b"Private",
        b"P",
        b"H",
        b"H1",
        b"H2",
        b"H3",
        b"H4",
        b"H5",
        b"H6",
        b"L",
        b"LI",
        b"Lbl",
        b"LBody",
        b"Table",
        b"THead",
        b"TBody",
        b"TFoot",
        b"TR",
        b"TH",
        b"TD",
        b"Span",
        b"Quote",
        b"Note",
        b"Reference",
        b"BibEntry",
        b"Code",
        b"Link",
        b"Annot",
        b"Ruby",
        b"RB",
        b"RT",
        b"RP",
        b"Warichu",
        b"WT",
        b"WP",
        b"Figure",
        b"Formula",
        b"Form",
        b"Artifact",
    ];
    TAGS.contains(&tag)
}

/// True when this marked-content sequence belongs to the old structure and must be replaced.
fn bdc_remove(doc: &Document, op: &Op, tag: &[u8], props: Option<&Dict>) -> bool {
    if tag == b"Artifact" || is_structure_tag(tag) {
        return true;
    }
    if !op.is("BDC") {
        return false;
    }
    match op.args.get(1) {
        Some(Object::Dict(d)) => d.has("MCID"),
        Some(Object::Name(name)) => props
            .and_then(|p| std::str::from_utf8(name).ok().and_then(|k| p.get(k)))
            .and_then(|o| doc.resolve_dict(o))
            .is_some_and(|d| d.has("MCID")),
        _ => false,
    }
}

/// Resolve `/Resources` for a page, walking up the `/Pages` `/Parent` chain if inherited.
pub(crate) fn page_resources_dict(doc: &Document, page: ObjNum) -> Option<Dict> {
    let mut cur = Some(page);
    let mut depth = 0;
    while let Some(n) = cur {
        depth += 1;
        if depth > 64 {
            break;
        }
        let d = doc.get(n).and_then(|o| o.as_dict())?;
        if let Some(r) = d.get("Resources") {
            return doc.resolve_dict(r).cloned();
        }
        cur = d.get("Parent").and_then(|o| o.as_ref());
    }
    None
}

/// Strip structure marked-content operators from a list of content ops, preserving non-structure
/// marked content (such as `/OC` optional-content sequences). Returns `(cleaned_ops, removed_count)`.
fn strip_structure_ops(doc: &Document, ops: Vec<Op>, props: Option<&Dict>) -> (Vec<Op>, usize) {
    let mut out = Vec::with_capacity(ops.len());
    let mut stack: Vec<bool> = Vec::new();
    let mut removed = 0usize;
    for op in ops {
        if op.is("EMC") {
            if stack.pop().unwrap_or(false) {
                removed += 1;
                continue;
            }
            out.push(op);
            continue;
        }
        if let Some(tag) = bdc_tag(&op) {
            let remove = bdc_remove(doc, &op, tag, props);
            stack.push(remove);
            if remove {
                removed += 1;
                continue;
            }
            out.push(op);
            continue;
        }
        out.push(op);
    }
    (out, removed)
}

/// Recursively strip structure marked content and `/StructParents` from Form XObjects referenced
/// by `resources`. Prevents ISO 14289-1 7.1-2 ("Tagged content inside Artifact") when a page's
/// `Do` operator is wrapped in an Artifact sequence.
fn strip_form_xobjects_in_resources(
    doc: &mut Document,
    resources: Option<&Dict>,
    visited: &mut HashSet<ObjNum>,
    depth: usize,
) {
    if depth > 40 {
        return;
    }
    let Some(res) = resources else {
        return;
    };
    let Some(xobjs) = res
        .get("XObject")
        .and_then(|o| doc.resolve_dict(o))
        .cloned()
    else {
        return;
    };
    for (_, v) in xobjs.iter() {
        let Some(r) = v.as_ref() else {
            continue;
        };
        if !visited.insert(r) {
            continue;
        }
        let (is_form, form_res, decoded) = match doc.get(r) {
            Some(Object::Stream(s)) if s.dict.name("Subtype") == Some(b"Form") => {
                let form_res = s
                    .dict
                    .get("Resources")
                    .and_then(|o| doc.resolve_dict(o))
                    .cloned();
                let decoded = filters::decode_full(s);
                (true, form_res, decoded)
            }
            _ => (false, None, None),
        };
        if !is_form {
            continue;
        }
        let props = form_res
            .as_ref()
            .and_then(|fr| fr.get("Properties"))
            .and_then(|o| doc.resolve_dict(o))
            .cloned();
        if let Some(raw) = decoded {
            let ops = content::parse(&raw);
            let (cleaned, removed) = strip_structure_ops(doc, ops, props.as_ref());
            if removed > 0 {
                let bytes = content::serialize(&cleaned);
                if let Some(Object::Stream(s)) = doc.get_mut(r) {
                    filters::set_stream_data(s, &bytes, &[]);
                }
            }
        }
        if let Some(Object::Stream(s)) = doc.get_mut(r) {
            s.dict.remove("StructParents");
            s.dict.remove("StructParent");
        }
        strip_form_xobjects_in_resources(doc, form_res.as_ref(), visited, depth + 1);
    }
}

/// Wrap the content of every Form XObject reachable from `resources` in `/Artifact BDC … EMC`
/// when that form carries no marked content of its own. Returns the number of forms wrapped.
///
/// [`inject_marked_content_with_images`] strips structure tags out of the forms a page invokes so
/// no tagged content ends up inside the page-level artifact that wraps the `Do`; that leaves the
/// form's own text neither tagged nor marked, which ISO 14289-1 7.1 forbids and Pagetree's own
/// checker reports. Marking the form as an artifact is behaviour-preserving — BDC/EMC do not
/// render and the extracted text is unchanged — and assistive technology already skipped this
/// content because it is not in the structure tree.
fn artifact_mark_untagged_forms_in_resources(
    doc: &mut Document,
    resources: Option<&Dict>,
    visited: &mut HashSet<ObjNum>,
    depth: usize,
) -> usize {
    if depth > 40 {
        return 0;
    }
    let Some(res) = resources else {
        return 0;
    };
    let Some(xobjs) = res
        .get("XObject")
        .and_then(|o| doc.resolve_dict(o))
        .cloned()
    else {
        return 0;
    };
    let mut wrapped = 0usize;
    for (_, v) in xobjs.iter() {
        let Some(r) = v.as_ref() else {
            continue;
        };
        if !visited.insert(r) {
            continue;
        }
        let (form_res, decoded) = match doc.get(r) {
            Some(Object::Stream(s)) if s.dict.name("Subtype") == Some(b"Form") => (
                s.dict
                    .get("Resources")
                    .and_then(|o| doc.resolve_dict(o))
                    .cloned(),
                filters::decode_full(s),
            ),
            _ => continue,
        };
        if let Some(raw) = decoded {
            let ops = content::parse(&raw);
            let has_marks = ops
                .iter()
                .any(|op| op.is("BDC") || op.is("BMC") || op.is("EMC"));
            let has_items = ops
                .iter()
                .any(|op| is_text_op(op) || op.is("BI") || op.is("Do"));
            if !has_marks && has_items {
                let mut out = Vec::with_capacity(ops.len() + 2);
                out.push(Op::new(
                    "BDC",
                    vec![
                        Object::Name(b"Artifact".to_vec()),
                        Object::Dict(Dict::new()),
                    ],
                ));
                out.extend(ops);
                out.push(Op::new("EMC", Vec::new()));
                let bytes = content::serialize(&out);
                if let Some(Object::Stream(s)) = doc.get_mut(r) {
                    filters::set_stream_data(s, &bytes, &[]);
                    wrapped += 1;
                }
            }
        }
        wrapped +=
            artifact_mark_untagged_forms_in_resources(doc, form_res.as_ref(), visited, depth + 1);
    }
    wrapped
}

fn bdc_tag(op: &Op) -> Option<&[u8]> {
    if op.is("BDC") || op.is("BMC") {
        op.args.first().and_then(|o| o.as_name())
    } else {
        None
    }
}

fn is_text_op(op: &Op) -> bool {
    op.is("Tj") || op.is("TJ") || op.is("'") || op.is("\"")
}

/// Names of `/Subtype /Image` XObjects in `page_res`.
fn page_image_xobject_names(doc: &Document, page_res: Option<&Dict>) -> HashSet<Vec<u8>> {
    let mut names = HashSet::new();
    let Some(xobjs) = page_res
        .and_then(|r| r.get("XObject"))
        .and_then(|o| doc.resolve_dict(o))
    else {
        return names;
    };
    for (k, v) in xobjs.iter() {
        let is_image = doc
            .resolve(v)
            .as_stream()
            .is_some_and(|s| s.dict.name("Subtype") == Some(b"Image"));
        if is_image {
            names.insert(k.clone());
        }
    }
    names
}

fn is_image_do(op: &Op, image_names: &HashSet<Vec<u8>>) -> bool {
    op.is("Do")
        && op
            .args
            .first()
            .and_then(|o| o.as_name())
            .is_some_and(|name| image_names.contains(name))
}

/// Rewrite one page's content so each coalesced run of text-showing operations is tagged with
/// its MCID (or marked as an artifact). `specs[i]` and `run_lengths[i]` describe run `i`, in
/// content order; `specs.len()` and `run_lengths.len()` must agree. Existing structure tagged
/// content is removed first; optional-content BDCs are left alone. Images are marked as artifacts.
/// Returns the number of text operations tagged.
pub fn inject_marked_content(
    doc: &mut Document,
    index: u32,
    specs: &[McidSpec],
    run_lengths: &[u32],
) -> Result<usize, EditError> {
    inject_marked_content_with_images(doc, index, specs, run_lengths, &[])
}

/// Rewrite one page's content so each coalesced run of text-showing operations and (when
/// `image_specs` is non-empty) each image-drawing `Do` operator is tagged with its MCID or
/// marked as an artifact.
///
/// When `image_specs` is empty, all images are wrapped as `/Artifact` (identical to
/// [`inject_marked_content`]). When `image_specs` is non-empty, its length must match the number
/// of image-drawing `Do` operators on the page (where the named XObject resolves to
/// `/Subtype /Image`), in content order: `McidSpec::Tagged(m)` wraps the `Do` operator in
/// `/Figure << /MCID m >> BDC ... EMC`, and `McidSpec::Artifact` wraps it in
/// `/Artifact << >> BDC ... EMC`, cleanly outside any other `/Artifact` wrapper.
/// Returns the number of text operations tagged.
pub fn inject_marked_content_with_images(
    doc: &mut Document,
    index: u32,
    text_specs: &[McidSpec],
    run_lengths: &[u32],
    image_specs: &[McidSpec],
) -> Result<usize, EditError> {
    if text_specs.len() != run_lengths.len() {
        return Err(EditError::RunMismatch(format!(
            "{} tag specs for {} text runs",
            text_specs.len(),
            run_lengths.len()
        )));
    }
    let p = page_obj(doc, index)?;
    let page_res = page_resources_dict(doc, p);
    let props = page_res
        .as_ref()
        .and_then(|r| r.get("Properties"))
        .and_then(|o| doc.resolve_dict(o))
        .cloned();
    let image_names = if image_specs.is_empty() {
        HashSet::new()
    } else {
        page_image_xobject_names(doc, page_res.as_ref())
    };
    let raw = page_content(doc, index)?;
    let ops = content::parse(&raw);
    // 1. Remove the old structure tags; keep optional-content BDCs.
    let (cleaned, _) = strip_structure_ops(doc, ops, props.as_ref());
    // Also strip structure marked content from nested Form XObjects invoked by this page so
    // wrapping `Do` in `/Artifact` cannot produce tagged content inside an artifact (7.1-2).
    let mut visited_xobjs = HashSet::new();
    strip_form_xobjects_in_resources(doc, page_res.as_ref(), &mut visited_xobjs, 0);
    // A form that just lost its tags would otherwise hold content that is neither tagged nor
    // marked as an artifact, which 7.1 forbids; mark those forms as artifacts.
    let mut marked_xobjs = HashSet::new();
    artifact_mark_untagged_forms_in_resources(doc, page_res.as_ref(), &mut marked_xobjs, 0);
    let text_ops = cleaned.iter().filter(|op| is_text_op(op)).count();
    let covered: u64 = run_lengths.iter().map(|&n| u64::from(n)).sum();
    if covered != text_ops as u64 {
        return Err(EditError::RunMismatch(format!(
            "run lengths cover {covered} of {text_ops} text operations"
        )));
    }
    if !image_specs.is_empty() {
        let image_ops = cleaned
            .iter()
            .filter(|op| is_image_do(op, &image_names))
            .count();
        if image_specs.len() != image_ops {
            return Err(EditError::RunMismatch(format!(
                "{} image specs for {} image operations",
                image_specs.len(),
                image_ops
            )));
        }
    }
    // 2. One marked-content sequence per text run and (when provided) per image Do;
    // wrap all remaining non-MC content between them as artifacts.
    let mut out: Vec<Op> =
        Vec::with_capacity(cleaned.len() + (text_specs.len() + image_specs.len()) * 2);
    let mut i = 0usize;
    let mut run = 0usize;
    let mut img_idx = 0usize;
    let mut tagged = 0usize;
    while i < cleaned.len() {
        if is_text_op(&cleaned[i]) {
            let Some(&spec) = text_specs.get(run) else {
                return Err(EditError::RunMismatch(format!(
                    "more text runs than tag specs ({} of {})",
                    run + 1,
                    text_specs.len()
                )));
            };
            let Some(&length) = run_lengths.get(run) else {
                return Err(EditError::RunMismatch(format!("run {run} has no length")));
            };
            let start = i;
            let mut seen = 0usize;
            while i < cleaned.len() && seen < length as usize {
                if cleaned[i].is("BDC") || cleaned[i].is("BMC") || cleaned[i].is("EMC") {
                    return Err(EditError::RunMismatch(format!(
                        "run {run} spans marked content"
                    )));
                }
                if !image_specs.is_empty() && is_image_do(&cleaned[i], &image_names) {
                    return Err(EditError::RunMismatch(format!(
                        "run {run} spans image operation"
                    )));
                }
                if is_text_op(&cleaned[i]) {
                    seen += 1;
                }
                i += 1;
            }
            if seen != length as usize {
                return Err(EditError::RunMismatch(format!(
                    "run {run} has {seen} of {length} text operations"
                )));
            }
            match spec {
                McidSpec::Tagged(mcid) => {
                    let mut props = Dict::new();
                    props.set("MCID", Object::Int(i64::from(mcid)));
                    out.push(Op::new(
                        "BDC",
                        vec![Object::Name(b"P".to_vec()), Object::Dict(props)],
                    ));
                }
                McidSpec::Artifact => {
                    out.push(Op::new(
                        "BDC",
                        vec![
                            Object::Name(b"Artifact".to_vec()),
                            Object::Dict(Dict::new()),
                        ],
                    ));
                }
            }
            out.extend_from_slice(&cleaned[start..i]);
            out.push(Op::new("EMC", Vec::new()));
            tagged += seen;
            run += 1;
        } else if !image_specs.is_empty() && is_image_do(&cleaned[i], &image_names) {
            let Some(&spec) = image_specs.get(img_idx) else {
                return Err(EditError::RunMismatch(format!(
                    "more image operations than image specs ({} of {})",
                    img_idx + 1,
                    image_specs.len()
                )));
            };
            match spec {
                McidSpec::Tagged(mcid) => {
                    let mut props = Dict::new();
                    props.set("MCID", Object::Int(i64::from(mcid)));
                    out.push(Op::new(
                        "BDC",
                        vec![Object::Name(b"Figure".to_vec()), Object::Dict(props)],
                    ));
                }
                McidSpec::Artifact => {
                    out.push(Op::new(
                        "BDC",
                        vec![
                            Object::Name(b"Artifact".to_vec()),
                            Object::Dict(Dict::new()),
                        ],
                    ));
                }
            }
            out.push(cleaned[i].clone());
            out.push(Op::new("EMC", Vec::new()));
            img_idx += 1;
            i += 1;
        } else if cleaned[i].is("BDC") || cleaned[i].is("BMC") || cleaned[i].is("EMC") {
            // Preserved marked-content operators (such as optional-content /OC sequences)
            // must stay outside our /Artifact wrapper so /Artifact BDC ... EMC stays
            // strictly balanced and never leaks over subsequent tagged runs (ISO 14289-1 7.1-2).
            out.push(cleaned[i].clone());
            i += 1;
        } else {
            let start = i;
            while i < cleaned.len()
                && !is_text_op(&cleaned[i])
                && (image_specs.is_empty() || !is_image_do(&cleaned[i], &image_names))
                && !cleaned[i].is("BDC")
                && !cleaned[i].is("BMC")
                && !cleaned[i].is("EMC")
            {
                i += 1;
            }
            out.push(Op::new(
                "BDC",
                vec![
                    Object::Name(b"Artifact".to_vec()),
                    Object::Dict(Dict::new()),
                ],
            ));
            out.extend_from_slice(&cleaned[start..i]);
            out.push(Op::new("EMC", Vec::new()));
        }
    }
    if run != text_specs.len() {
        return Err(EditError::RunMismatch(format!(
            "tagged {run} of {} text runs",
            text_specs.len()
        )));
    }
    if !image_specs.is_empty() && img_idx != image_specs.len() {
        return Err(EditError::RunMismatch(format!(
            "tagged {img_idx} of {} image operations",
            image_specs.len()
        )));
    }
    let bytes = content::serialize(&out);
    replace_page_content(doc, index, bytes)?;
    Ok(tagged)
}

/// Remove marked-content operators from one page and its referenced Form XObjects, leaving the
/// drawing operators in place.
pub fn strip_marked_content(doc: &mut Document, index: u32) -> Result<usize, EditError> {
    let p = page_obj(doc, index)?;
    let page_res = page_resources_dict(doc, p);
    let props = page_res
        .as_ref()
        .and_then(|r| r.get("Properties"))
        .and_then(|o| doc.resolve_dict(o))
        .cloned();
    let raw = page_content(doc, index)?;
    let ops = content::parse(&raw);
    let (out, removed) = strip_structure_ops(doc, ops, props.as_ref());
    replace_page_content(doc, index, content::serialize(&out))?;
    let mut visited_xobjs = HashSet::new();
    strip_form_xobjects_in_resources(doc, page_res.as_ref(), &mut visited_xobjs, 0);
    Ok(removed)
}

/// True when `tag` is a syntactically valid RFC 3066 language tag.
///
/// `Language-Tag = Primary-subtag *( "-" Subtag )`; the primary subtag is 1–8 ASCII letters and
/// every following subtag is 1–8 ASCII letters or digits. Tags are case-insensitive, so the
/// value is not rewritten to a canonical case.
pub fn valid_lang(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let Some(primary) = parts.next() else {
        return false;
    };
    if !(1..=8).contains(&primary.len()) || !primary.bytes().all(|b| b.is_ascii_alphabetic()) {
        return false;
    }
    parts.all(|sub| (1..=8).contains(&sub.len()) && sub.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Trim and validate one language tag, accepting `_` as a separator. `None` when invalid.
pub fn normalize_lang(tag: &str) -> Option<String> {
    let tag = tag.trim().replace('_', "-");
    valid_lang(&tag).then_some(tag)
}

/// Set `/Lang` on the catalog.
///
/// `lang` may be raw PDF text-string bytes (UTF-16BE/LE or UTF-8, with or without a BOM) or plain
/// text. Invalid tags are replaced with `en` so a non-conforming value can never be written.
/// Returns whether the supplied tag was valid.
pub fn set_lang(doc: &mut Document, lang: impl AsRef<[u8]>) -> bool {
    let tag = decode_text_string(lang.as_ref());
    let (tag, ok) = match normalize_lang(&tag) {
        Some(tag) => (tag, true),
        None => ("en".to_string(), false),
    };
    doc.catalog_mut()
        .set("Lang", Object::String(tag.into_bytes()));
    ok
}

/// Set `/ViewerPreferences /DisplayDocTitle true`.
pub fn set_display_doc_title(doc: &mut Document) {
    let cat = doc.catalog_mut();
    let mut vp = cat
        .get("ViewerPreferences")
        .and_then(|o| o.as_dict())
        .cloned()
        .unwrap_or_default();
    vp.set("DisplayDocTitle", Object::Bool(true));
    cat.set("ViewerPreferences", Object::Dict(vp));
}

/// Ensure `/MarkInfo << /Marked true >>`.
pub fn set_marked(doc: &mut Document) {
    let cat = doc.catalog_mut();
    let mut mi = cat
        .get("MarkInfo")
        .and_then(|o| o.as_dict())
        .cloned()
        .unwrap_or_default();
    mi.set("Marked", Object::Bool(true));
    cat.set("MarkInfo", Object::Dict(mi));
}

const XMP_PACKET: &str = r#"<?xpacket begin="\u{feff}" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about="" xmlns:pdfuaid="http://www.aiim.org/pdfua/ns/id/" xmlns:dc="http://purl.org/dc/elements/1.1/">
   <dc:title><rdf:Alt><rdf:li xml:lang="x-default">__TITLE__</rdf:li></rdf:Alt></dc:title>
   <pdfuaid:part>__PART__</pdfuaid:part>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
<?xpacket end="w"?>"#;

const XMP_PACKET_UA2: &str = r#"<?xpacket begin="\u{feff}" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about="" xmlns:pdfuaid="http://www.aiim.org/pdfua/ns/id/" xmlns:dc="http://purl.org/dc/elements/1.1/">
   <dc:title><rdf:Alt><rdf:li xml:lang="x-default">__TITLE__</rdf:li></rdf:Alt></dc:title>
   <pdfuaid:part>2</pdfuaid:part>
   <pdfuaid:rev>2024</pdfuaid:rev>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
<?xpacket end="w"?>"#;

/// Write a minimal XMP packet declaring PDF/UA-1 (`part == 1`) or PDF/UA-2 (`part == 2`, with
/// `pdfuaid:rev = 2024`). Existing metadata is replaced.
pub fn set_pdfua_metadata(doc: &mut Document, part: u8, title: &str) {
    let esc = title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let data = if part == 2 {
        XMP_PACKET_UA2.replace("__TITLE__", &esc).into_bytes()
    } else {
        XMP_PACKET
            .replace("__TITLE__", &esc)
            .replace("__PART__", &part.to_string())
            .into_bytes()
    };
    let mut dict = Dict::new();
    dict.set("Type", Object::Name(b"Metadata".to_vec()));
    dict.set("Subtype", Object::Name(b"XML".to_vec()));
    dict.set("Length", Object::Int(data.len() as i64));
    let n = doc.add(Object::Stream(Stream { dict, data }));
    doc.catalog_mut().set("Metadata", Object::Ref(n));
}

fn role_name(role: &Role) -> Vec<u8> {
    role.name().as_bytes().to_vec()
}

/// `/A` attribute dictionary for a table cell: `/O /Table`, plus `/Scope` or `/Headers`.
fn table_attributes(scope: Option<&[u8]>, headers: &[ObjNum]) -> Dict {
    let mut a = Dict::new();
    a.set("O", Object::Name(b"Table".to_vec()));
    if let Some(scope) = scope {
        a.set("Scope", Object::Name(scope.to_vec()));
    }
    if !headers.is_empty() {
        a.set(
            "Headers",
            Object::Array(headers.iter().map(|n| Object::Ref(*n)).collect()),
        );
    }
    a
}

struct TreeWriter<'a> {
    doc: &'a mut Document,
    /// page -> MCID -> struct element object number.
    parents: Vec<Vec<ObjNum>>,
    page_of_elem: Vec<(ObjNum, u32)>,
    /// Table element -> TH object numbers per column (in header-row order).
    table_headers: HashMap<ObjNum, Vec<Vec<ObjNum>>>,
    /// TD cells waiting for their table's header cells: (cell, table, column).
    table_cells: Vec<(ObjNum, ObjNum, usize)>,
    /// Page object numbers by page index, for `/Pg` on OBJR kids.
    page_objs: Vec<ObjNum>,
    /// Link annotation -> the `Link` element that already holds it as an OBJR kid.
    annot_elems: HashMap<ObjNum, ObjNum>,
}

impl TreeWriter<'_> {
    fn elem(
        &mut self,
        node: &StructNode,
        parent: ObjNum,
        page: u32,
        table: Option<ObjNum>,
    ) -> ObjNum {
        let mut d = Dict::new();
        d.set("Type", Object::Name(b"StructElem".to_vec()));
        d.set("S", Object::Name(role_name(&node.role)));
        d.set("P", Object::Ref(parent));
        // An integer kid is an MCID on the page this names (ISO 32000-1 14.7.4.2). Without it a
        // reader can't find the element's text, and `/Pg` isn't inherited from the parent.
        if let Some(&pg) = self.page_objs.get(page as usize)
            && node
                .children
                .iter()
                .any(|c| matches!(c, StructChild::Mcid(_)))
        {
            d.set("Pg", Object::Ref(pg));
        }
        if let Some(alt) = &node.alt {
            d.set("Alt", Object::String(crate::xmp::encode_text(alt)));
        }
        if let Some(t) = &node.actual_text {
            d.set("ActualText", Object::String(crate::xmp::encode_text(t)));
        }
        if let Some(lang) = &node.lang {
            d.set("Lang", Object::String(lang.as_bytes().to_vec()));
        }
        // A header cell in a table declares itself a column header; body cells are resolved to
        // these object numbers after the whole tree is written.
        if node.role == Role::Th && table.is_some() {
            d.set("A", Object::Dict(table_attributes(Some(b"Column"), &[])));
        } else if node.role == Role::Figure
            && let Some(bbox) = node.bbox
        {
            let mut layout = Dict::new();
            layout.set("O", Object::Name(b"Layout".to_vec()));
            layout.set(
                "BBox",
                Object::Array(vec![
                    Object::Real(bbox.x0),
                    Object::Real(bbox.y0),
                    Object::Real(bbox.x1),
                    Object::Real(bbox.y1),
                ]),
            );
            d.set("A", Object::Dict(layout));
        }
        let this = self.doc.add(Object::Dict(d));
        self.page_of_elem.push((this, page));
        let table = if node.role == Role::Table {
            self.table_headers.insert(this, Vec::new());
            Some(this)
        } else {
            table
        };
        let mut kids: Vec<Object> = Vec::new();
        let mut column = 0usize;
        for child in &node.children {
            match child {
                StructChild::Node(n) => {
                    let r = self.elem(n, this, page, table);
                    kids.push(Object::Ref(r));
                    if node.role == Role::Tr
                        && let Some(table) = table
                    {
                        if n.role == Role::Th {
                            let columns = self.table_headers.entry(table).or_default();
                            if columns.len() <= column {
                                columns.resize(column + 1, Vec::new());
                            }
                            columns[column].push(r);
                            column += 1;
                        } else if n.role == Role::Td {
                            self.table_cells.push((r, table, column));
                            column += 1;
                        }
                    }
                }
                StructChild::Mcid(m) => {
                    kids.push(Object::Int(i64::from(*m)));
                    if let Some(slot) = self
                        .parents
                        .get_mut(page as usize)
                        .and_then(|v| v.get_mut(*m as usize))
                    {
                        *slot = this;
                    }
                }
                StructChild::Object(o) => {
                    let is_link_annot = node.role == Role::Link
                        && self
                            .doc
                            .get(*o)
                            .and_then(|x| x.as_dict())
                            .is_some_and(|a| a.name("Subtype") == Some(b"Link"));
                    match self.page_objs.get(page as usize) {
                        Some(&pg) if is_link_annot && !self.annot_elems.contains_key(o) => {
                            let mut objr = Dict::new();
                            objr.set("Type", Object::Name(b"OBJR".to_vec()));
                            objr.set("Obj", Object::Ref(*o));
                            objr.set("Pg", Object::Ref(pg));
                            kids.push(Object::Dict(objr));
                            self.annot_elems.insert(*o, this);
                        }
                        _ if is_link_annot => {}
                        _ => kids.push(Object::Ref(*o)),
                    }
                }
            }
        }
        if !kids.is_empty() {
            let k = if kids.len() == 1 {
                kids.pop().unwrap()
            } else {
                Object::Array(kids)
            };
            if let Some(o) = self.doc.get_mut(this).and_then(|o| o.as_dict_mut()) {
                o.set("K", k);
            }
        }
        this
    }

    /// Give every body cell a `/Headers` array referencing the header cells of its column.
    fn attach_table_headers(&mut self) {
        for (cell, table, column) in std::mem::take(&mut self.table_cells) {
            let headers = self
                .table_headers
                .get(&table)
                .and_then(|columns| columns.get(column))
                .cloned()
                .unwrap_or_default();
            if headers.is_empty() {
                continue;
            }
            if let Some(d) = self.doc.get_mut(cell).and_then(|o| o.as_dict_mut()) {
                d.set("A", Object::Dict(table_attributes(None, &headers)));
            }
        }
    }
}

/// Make every direct annotation dictionary on `page` an indirect object and return all indirect
/// annotation object numbers in `/Annots` order. Direct annotation dictionaries are promoted to
/// indirect objects so `/StructParent`, `/TU`, `/Contents`, and `OBJR` entries can reference them.
fn indirect_page_annots(doc: &mut Document, page: ObjNum) -> Vec<ObjNum> {
    let Some(annots) = doc
        .get(page)
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("Annots"))
        .cloned()
    else {
        return Vec::new();
    };
    let Some(items) = doc.resolve(&annots).as_array().cloned() else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(items.len());
    let mut rewritten: Vec<Object> = Vec::with_capacity(items.len());
    let mut changed = false;
    for item in items {
        match item {
            Object::Ref(r) => {
                if doc.get(r).and_then(|o| o.as_dict()).is_some() {
                    out.push(r);
                }
                rewritten.push(Object::Ref(r));
            }
            Object::Dict(d) => {
                let r = doc.add(Object::Dict(d));
                out.push(r);
                rewritten.push(Object::Ref(r));
                changed = true;
            }
            other => rewritten.push(other),
        }
    }
    if changed {
        match annots {
            Object::Ref(arr_ref) => {
                doc.objects.insert(arr_ref, Object::Array(rewritten));
            }
            _ => {
                if let Some(d) = doc.get_mut(page).and_then(|o| o.as_dict_mut()) {
                    d.set("Annots", Object::Array(rewritten));
                }
            }
        }
    }
    out
}

/// Convert a PDF AcroForm `/T` field name into a human-readable tooltip label.
fn readable_field_label(raw: &str) -> String {
    // Take the final dotted segment if present (e.g. "form1[0].Page1[0].FirstName[0]").
    let seg = raw
        .rsplit('.')
        .find(|s| !s.trim().is_empty())
        .unwrap_or(raw);
    // Strip trailing bracketed array indices like "[0]".
    let mut base = seg.trim();
    while let Some(open) = base.rfind('[') {
        if base.ends_with(']')
            && base[open + 1..base.len() - 1]
                .bytes()
                .all(|b| b.is_ascii_digit())
        {
            base = base[..open].trim_end();
        } else {
            break;
        }
    }
    // Split on separators and camelCase boundaries.
    let mut words = String::with_capacity(base.len() + 8);
    let chars: Vec<char> = base.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        if ch == '_' || ch == '-' || ch == '.' {
            words.push(' ');
            continue;
        }
        if i > 0 && ch.is_uppercase() {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|c| c.is_lowercase());
            if prev.is_lowercase() || prev.is_ascii_digit() || (prev.is_uppercase() && next_lower) {
                words.push(' ');
            }
        }
        words.push(ch);
    }
    let cleaned: String = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        "Form field".to_string()
    } else {
        cleaned
    }
}

fn non_empty_string_entry(doc: &Document, d: &Dict, key: &str) -> Option<String> {
    let raw = d
        .get(key)
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_string())?;
    let s = decode_text_string(raw);
    let trimmed = s.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// Look up a non-empty string key (`TU` or `T`) on a widget/field or its `/Parent` chain.
fn inherited_field_string(doc: &Document, start: ObjNum, key: &str) -> Option<String> {
    let mut cur = Some(start);
    let mut seen = HashSet::new();
    let mut hops = 0;
    while let Some(n) = cur {
        hops += 1;
        if hops > 16 || !seen.insert(n) {
            break;
        }
        let d = doc.get(n).and_then(|o| o.as_dict())?;
        if let Some(s) = non_empty_string_entry(doc, d, key) {
            return Some(s);
        }
        cur = d.get("Parent").and_then(|o| o.as_ref());
    }
    None
}

fn derive_widget_tu(doc: &Document, annot: ObjNum) -> String {
    if let Some(tu) = inherited_field_string(doc, annot, "TU") {
        return tu;
    }
    if let Some(t) = inherited_field_string(doc, annot, "T") {
        return readable_field_label(&t);
    }
    "Form field".to_string()
}

fn derive_link_contents(doc: &Document, d: &Dict) -> String {
    if let Some(action) = d.get("A").and_then(|o| doc.resolve_dict(o)) {
        match action.name("S") {
            Some(b"URI") => {
                if let Some(uri) = non_empty_string_entry(doc, action, "URI") {
                    return format!("Link to {uri}");
                }
            }
            Some(b"GoToR") => return "External document link".to_string(),
            Some(b"GoTo") => return "Internal link".to_string(),
            Some(b"Launch") => return "Launch link".to_string(),
            _ => {}
        }
    }
    if d.has("Dest") {
        return "Internal link".to_string();
    }
    "Link".to_string()
}

/// The text value of a rich-text entry (`/RC`, `/RV`): a text string or a text stream holding
/// XHTML, reduced to its character data the way ISO 14289-2 8.9.2.3 compares it with
/// `/Contents`. `None` when the entry is missing, unreadable or not well-formed XML.
pub fn rich_text_value(doc: &Document, o: &Object) -> Option<String> {
    let xml = match doc.resolve(o) {
        Object::String(b) => crate::xmp::decode_text(b),
        Object::Stream(st) => crate::text::decode_text_string(&crate::filters::decode_full(st)?),
        _ => return None,
    };
    crate::text::xml_text_content(&xml)
}

/// Make a markup annotation's `/Contents` agree with its rich text `/RC` (ISO 14289-2 8.9.2.3):
/// a non-empty rich text value becomes `/Contents`; an empty or unreadable one is removed, since
/// `/Contents` must stay non-empty and the appearance stream still draws the annotation.
fn reconcile_rich_text(doc: &mut Document, annot: ObjNum, ad: &Dict) {
    let Some(rc) = ad.get("RC") else { return };
    let text = rich_text_value(doc, rc);
    let contents = ad
        .get("Contents")
        .and_then(|o| doc.resolve(o).as_string())
        .map(crate::xmp::decode_text);
    let Some(d) = doc.get_mut(annot).and_then(|o| o.as_dict_mut()) else {
        return;
    };
    match text {
        Some(t) if !t.is_empty() => {
            if contents.as_deref() != Some(t.as_str()) {
                d.set("Contents", Object::String(crate::xmp::encode_text(&t)));
            }
        }
        _ => {
            d.remove("RC");
        }
    }
}

fn derive_annot_contents(doc: &Document, d: &Dict) -> String {
    if let Some(subj) = non_empty_string_entry(doc, d, "Subj") {
        return subj;
    }
    if let Some(title) = non_empty_string_entry(doc, d, "T") {
        return title;
    }
    if let Some(sub) = d.name("Subtype") {
        let name = String::from_utf8_lossy(sub);
        if !name.is_empty() {
            return format!("{name} annotation");
        }
    }
    "Annotation".to_string()
}

fn repair_acroform_field(doc: &mut Document, field_num: ObjNum, visited: &mut HashSet<ObjNum>) {
    if !visited.insert(field_num) {
        return;
    }
    let kids: Vec<ObjNum> = doc
        .get(field_num)
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("Kids"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
        .map(|arr| arr.iter().filter_map(|o| o.as_ref()).collect())
        .unwrap_or_default();
    if kids.is_empty() {
        if inherited_field_string(doc, field_num, "TU").is_none() {
            let tu = derive_widget_tu(doc, field_num);
            if let Some(d) = doc.get_mut(field_num).and_then(|o| o.as_dict_mut()) {
                d.set("TU", Object::String(crate::xmp::encode_text(&tu)));
            }
        }
        return;
    }
    for kid in kids {
        repair_acroform_field(doc, kid, visited);
    }
}

/// Repair annotations, form field tooltips, and page `/Tabs /S` entries (ISO 14289-1 clause 7.18):
///
/// - Sets `/Tabs /S` on every page that has annotations (`7.18.3-1`).
/// - Promotes direct annotations to indirect objects.
/// - Marks any forbidden `/TrapNet` annotations as hidden (`7.18.2-1`).
/// - Ensures every `/Link` annotation has non-empty `/Contents` (`7.18.5-2`, `7.18.1-2`).
/// - Ensures every visible non-Widget, non-PrinterMark annotation has non-empty `/Contents` (`7.18.1-2`).
/// - Ensures every `/Widget` annotation and leaf AcroForm field has a non-empty `/TU` tooltip (`7.18.1-3`).
pub fn repair_annotations_and_forms(doc: &mut Document) {
    let pages = doc.pages();
    for page_num in pages {
        let annots = indirect_page_annots(doc, page_num);
        if annots.is_empty() {
            continue;
        }
        if let Some(pd) = doc.get_mut(page_num).and_then(|o| o.as_dict_mut()) {
            pd.set("Tabs", Object::Name(b"S".to_vec()));
        }
        for annot in annots {
            let Some(mut ad) = doc.get(annot).and_then(|o| o.as_dict()).cloned() else {
                continue;
            };
            let sub = ad.name("Subtype").unwrap_or(b"").to_vec();
            let sub = sub.as_slice();
            let flags = ad
                .get("F")
                .map(|o| doc.resolve(o))
                .and_then(|o| o.as_i64())
                .unwrap_or(0);
            if sub == b"TrapNet" {
                if let Some(d) = doc.get_mut(annot).and_then(|o| o.as_dict_mut()) {
                    d.set("F", Object::Int(flags | 2));
                }
                continue;
            }
            // 8.9.2.3 applies to every markup annotation, hidden ones included.
            if ad.get("RC").is_some() {
                reconcile_rich_text(doc, annot, &ad);
                if let Some(fresh) = doc.get(annot).and_then(|o| o.as_dict()).cloned() {
                    ad = fresh;
                }
            }
            if flags & 2 != 0 {
                continue;
            }
            match sub {
                b"Link" => {
                    if non_empty_string_entry(doc, &ad, "Contents").is_none() {
                        let desc = derive_link_contents(doc, &ad);
                        if let Some(d) = doc.get_mut(annot).and_then(|o| o.as_dict_mut()) {
                            d.set("Contents", Object::String(crate::xmp::encode_text(&desc)));
                        }
                    }
                }
                b"Widget" => {
                    if inherited_field_string(doc, annot, "TU").is_none() {
                        let tu = derive_widget_tu(doc, annot);
                        if let Some(d) = doc.get_mut(annot).and_then(|o| o.as_dict_mut()) {
                            d.set("TU", Object::String(crate::xmp::encode_text(&tu)));
                        }
                    }
                }
                b"PrinterMark" => {}
                _ => {
                    if non_empty_string_entry(doc, &ad, "Contents").is_none() {
                        let desc = derive_annot_contents(doc, &ad);
                        if let Some(d) = doc.get_mut(annot).and_then(|o| o.as_dict_mut()) {
                            d.set("Contents", Object::String(crate::xmp::encode_text(&desc)));
                        }
                    }
                }
            }
        }
    }
    // Also ensure AcroForm leaf fields without page-level widgets have `/TU`.
    let root_fields: Vec<ObjNum> = doc
        .catalog()
        .get("AcroForm")
        .and_then(|o| doc.resolve_dict(o))
        .and_then(|af| af.get("Fields"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
        .map(|arr| arr.iter().filter_map(|o| o.as_ref()).collect())
        .unwrap_or_default();
    let mut visited = HashSet::new();
    for f in root_fields {
        repair_acroform_field(doc, f, &mut visited);
    }
}

fn repair_oc_config_dict(doc: &Document, d: &mut Dict, default_name: &str) {
    d.remove("AS");
    let has_name = non_empty_string_entry(doc, d, "Name").is_some();
    if !has_name {
        d.set("Name", Object::String(default_name.as_bytes().to_vec()));
    }
}

fn repair_oc_config_obj(doc: &mut Document, obj: &mut Object, default_name: &str) {
    match obj {
        Object::Ref(r) => {
            let r = *r;
            let Some(mut d) = doc.get(r).and_then(|o| o.as_dict()).cloned() else {
                return;
            };
            repair_oc_config_dict(doc, &mut d, default_name);
            if let Some(slot) = doc.get_mut(r).and_then(|o| o.as_dict_mut()) {
                *slot = d;
            }
        }
        Object::Dict(d) => {
            let mut copy = d.clone();
            repair_oc_config_dict(doc, &mut copy, default_name);
            *d = copy;
        }
        _ => {}
    }
}

/// Repair optional content configuration dictionaries in `/OCProperties` (ISO 14289-1 clause 7.10):
///
/// - Ensures `/D` and every entry of `/Configs` has a non-empty `/Name` (`7.10-1`).
/// - Removes any `/AS` usage-application array from `/D` and every `/Configs` entry (`7.10-2`).
pub fn repair_optional_content(doc: &mut Document) {
    let Some(oc_obj) = doc.catalog().get("OCProperties").cloned() else {
        return;
    };
    let (oc_ref, mut oc_dict) = match oc_obj {
        Object::Ref(r) => {
            let Some(d) = doc.get(r).and_then(|o| o.as_dict()).cloned() else {
                return;
            };
            (Some(r), d)
        }
        Object::Dict(d) => (None, d),
        _ => return,
    };

    if let Some(mut d_obj) = oc_dict.get("D").cloned() {
        repair_oc_config_obj(doc, &mut d_obj, "Default");
        oc_dict.set("D", d_obj);
    }

    if let Some(cfgs_obj) = oc_dict.get("Configs").cloned() {
        match cfgs_obj {
            Object::Ref(arr_ref) => {
                if let Some(mut arr) = doc.get(arr_ref).and_then(|o| o.as_array()).cloned() {
                    for (i, item) in arr.iter_mut().enumerate() {
                        repair_oc_config_obj(doc, item, &format!("Configuration {}", i + 1));
                    }
                    doc.objects.insert(arr_ref, Object::Array(arr));
                }
            }
            Object::Array(mut arr) => {
                for (i, item) in arr.iter_mut().enumerate() {
                    repair_oc_config_obj(doc, item, &format!("Configuration {}", i + 1));
                }
                oc_dict.set("Configs", Object::Array(arr));
            }
            _ => {}
        }
    }

    if let Some(r) = oc_ref {
        if let Some(slot) = doc.get_mut(r).and_then(|o| o.as_dict_mut()) {
            *slot = oc_dict;
        }
    } else {
        doc.catalog_mut().set("OCProperties", Object::Dict(oc_dict));
    }
}

/// Repair embedded-file `/Filespec` dictionaries (ISO 14289-1 clause 7.11): every file
/// specification with an `/EF` entry must carry both non-empty `/F` and `/UF` keys.
fn repair_filespec_in_obj(obj: &mut Object, depth: usize) {
    if depth > 32 {
        return;
    }
    match obj {
        Object::Dict(d) => {
            if d.has("EF") && (d.is_type("Filespec") || d.has("F") || d.has("UF")) {
                let f_val = d
                    .get("F")
                    .and_then(|o| o.as_string())
                    .map(decode_text_string)
                    .filter(|s| !s.trim().is_empty());
                let uf_val = d
                    .get("UF")
                    .and_then(|o| o.as_string())
                    .map(decode_text_string)
                    .filter(|s| !s.trim().is_empty());
                if f_val.is_none() {
                    let fallback = uf_val.clone().unwrap_or_else(|| "attachment".to_string());
                    d.set("F", Object::String(fallback.into_bytes()));
                }
                if uf_val.is_none() {
                    let fallback = f_val.unwrap_or_else(|| "attachment".to_string());
                    d.set("UF", Object::String(crate::xmp::encode_text(&fallback)));
                }
            }
            for (_, v) in d.0.iter_mut() {
                repair_filespec_in_obj(v, depth + 1);
            }
        }
        Object::Array(arr) => {
            for item in arr.iter_mut() {
                repair_filespec_in_obj(item, depth + 1);
            }
        }
        _ => {}
    }
}

/// Ensure every embedded file specification dictionary has non-empty `/F` and `/UF` keys
/// (ISO 14289-1 clause 7.11-1).
pub fn repair_embedded_files(doc: &mut Document) {
    for obj in doc.objects.values_mut() {
        repair_filespec_in_obj(obj, 0);
    }
}

/// Run document-level PDF/UA-1 object repairs: optional content (clause 7.10), embedded files
/// (clause 7.11), annotations and forms (clause 7.18), and fonts (clause 7.21).
pub fn repair_document_ua1(doc: &mut Document) {
    repair_optional_content(doc);
    repair_embedded_files(doc);
    repair_annotations_and_forms(doc);
    crate::fonts::repair_fonts(doc);
}

/// Append a kid to a structure element's `/K`, turning a single kid into an array.
fn append_kid(doc: &mut Document, elem: ObjNum, kid: ObjNum) {
    let Some(d) = doc.get_mut(elem).and_then(|o| o.as_dict_mut()) else {
        return;
    };
    let kids = match d.get("K").cloned() {
        Some(Object::Array(mut v)) => {
            v.push(Object::Ref(kid));
            v
        }
        Some(v) => vec![v, Object::Ref(kid)],
        None => vec![Object::Ref(kid)],
    };
    d.set("K", Object::Array(kids));
}

/// Build `/StructTreeRoot` and `/ParentTree` from a tree whose MCID leaves are page-local.
///
/// The tree's MCIDs must have been assigned by [`inject_marked_content`] for the same page.
/// Also repairs optional content configurations (7.10), page `/Tabs /S`, link `/Contents`,
/// widget `/TU` tooltips, and wraps visible `/Link`, `/Widget`, and other non-`PrinterMark`
/// annotations in `/Link`, `/Form`, and `/Annot` structure elements with OBJR kids and their own
/// `/ParentTree` keys (ISO 14289-1 7.18).
pub fn build_structure_tree(
    doc: &mut Document,
    tree: &StructureTree,
    page_mcid_counts: &[u32],
) -> Result<(), EditError> {
    build_structure_tree_with_part(doc, tree, page_mcid_counts, 1)
}

fn build_structure_tree_with_part(
    doc: &mut Document,
    tree: &StructureTree,
    page_mcid_counts: &[u32],
    part: u8,
) -> Result<(), EditError> {
    let pages = doc.pages();
    if pages.is_empty() {
        return Err(EditError::NoCatalog);
    }
    repair_optional_content(doc);
    repair_embedded_files(doc);
    repair_annotations_and_forms(doc);
    let parents: Vec<Vec<ObjNum>> = page_mcid_counts
        .iter()
        .map(|n| vec![0u32; *n as usize])
        .collect();
    let root_num = doc.add(Object::Dict(Dict::new()));
    let mut tw = TreeWriter {
        doc,
        parents,
        page_of_elem: Vec::new(),
        table_headers: HashMap::new(),
        table_cells: Vec::new(),
        page_objs: pages.clone(),
        annot_elems: HashMap::new(),
    };
    // One top-level element per page keeps the ParentTree unambiguous.
    let mut top: Vec<ObjNum> = Vec::new();
    for (page, _) in page_mcid_counts.iter().enumerate() {
        let page_node = match tree.root.children.get(page) {
            Some(StructChild::Node(n)) => n.clone(),
            _ => StructNode::new(page as u32, Role::Sect),
        };
        top.push(tw.elem(&page_node, root_num, page as u32, None));
    }
    tw.attach_table_headers();
    let parent_arrays: Vec<Object> = (0..pages.len())
        .map(|page| {
            let kids = tw
                .parents
                .get(page)
                .map(|v| v.iter().map(|n| Object::Ref(*n)).collect())
                .unwrap_or_default();
            Object::Array(kids)
        })
        .collect();
    let annot_elems = std::mem::take(&mut tw.annot_elems);
    let doc = tw.doc;
    // ParentTree number tree: Nums [pageIndex array ...], then one key per tagged annotation.
    let mut nums: Vec<Object> = Vec::new();
    for (i, arr) in parent_arrays.into_iter().enumerate() {
        nums.push(Object::Int(i as i64));
        nums.push(arr);
    }
    let mut next_key = pages.len() as i64;
    for (page_index, &page_num) in pages.iter().enumerate() {
        let Some(&top_elem) = top.get(page_index) else {
            continue;
        };
        for annot in indirect_page_annots(doc, page_num) {
            let Some(ad) = doc.get(annot).and_then(|o| o.as_dict()).cloned() else {
                continue;
            };
            // A link whose text was tagged already sits in its own `Link` element.
            if let Some(&elem_num) = annot_elems.get(&annot) {
                if let Some(a) = doc.get_mut(annot).and_then(|o| o.as_dict_mut()) {
                    a.set("StructParent", Object::Int(next_key));
                }
                nums.push(Object::Int(next_key));
                nums.push(Object::Ref(elem_num));
                next_key += 1;
                continue;
            }
            let flags = ad
                .get("F")
                .map(|o| doc.resolve(o))
                .and_then(|o| o.as_i64())
                .unwrap_or(0);
            let sub = ad.name("Subtype").unwrap_or(b"");
            // ISO 14289-1 7.18.1 requires every annotation except Widget, PrinterMark and Link to
            // be nested in an Annot tag, Popup included; ISO 14289-2 8.9.2.4.9 forbids Popup in the
            // structure tree, so the profile decides.
            if flags & 2 != 0
                || sub == b"PrinterMark"
                || sub == b"TrapNet"
                || (sub == b"Popup" && part == 2)
            {
                continue;
            }
            let role: &[u8] = match sub {
                b"Link" => b"Link",
                b"Widget" => b"Form",
                _ => b"Annot",
            };
            let mut objr = Dict::new();
            objr.set("Type", Object::Name(b"OBJR".to_vec()));
            objr.set("Obj", Object::Ref(annot));
            objr.set("Pg", Object::Ref(page_num));
            let mut elem = Dict::new();
            elem.set("Type", Object::Name(b"StructElem".to_vec()));
            elem.set("S", Object::Name(role.to_vec()));
            elem.set("P", Object::Ref(top_elem));
            elem.set("Pg", Object::Ref(page_num));
            elem.set("K", Object::Array(vec![Object::Dict(objr)]));
            if role == b"Form" {
                let alt = derive_widget_tu(doc, annot);
                elem.set("Alt", Object::String(crate::xmp::encode_text(&alt)));
            }
            let elem_num = doc.add(Object::Dict(elem));
            if let Some(a) = doc.get_mut(annot).and_then(|o| o.as_dict_mut()) {
                a.set("StructParent", Object::Int(next_key));
            }
            append_kid(doc, top_elem, elem_num);
            nums.push(Object::Int(next_key));
            nums.push(Object::Ref(elem_num));
            next_key += 1;
        }
    }
    let mut pt = Dict::new();
    pt.set("Nums", Object::Array(nums));
    let pt_num = doc.add(Object::Dict(pt));
    // StructTreeRoot
    let mut root = Dict::new();
    root.set("Type", Object::Name(b"StructTreeRoot".to_vec()));
    root.set(
        "K",
        Object::Array(top.into_iter().map(Object::Ref).collect()),
    );
    root.set("ParentTree", Object::Ref(pt_num));
    root.set("ParentTreeNextKey", Object::Int(next_key));
    if let Some(o) = doc.get_mut(root_num).and_then(|o| o.as_dict_mut()) {
        *o = root;
    }
    doc.catalog_mut()
        .set("StructTreeRoot", Object::Ref(root_num));
    for (i, p) in pages.iter().enumerate() {
        if let Some(d) = doc.get_mut(*p).and_then(|o| o.as_dict_mut()) {
            d.set("StructParents", Object::Int(i as i64));
        }
    }
    Ok(())
}

/// Build `/StructTreeRoot` and `/ParentTree` for the requested PDF/UA profile (`part == 1` for
/// PDF/UA-1, `part == 2` for PDF/UA-2).
///
/// For `part == 1`, behavior is identical to [`build_structure_tree`]. For `part == 2`, also
/// upgrades the document to PDF 2.0 with the standard PDF 2.0 structure namespace, a single
/// `/Document` root element, and PDF/UA-2 structure/destination/widget repairs via
/// [`set_pdfua2_namespaces`].
pub fn build_structure_tree_for_profile(
    doc: &mut Document,
    tree: &StructureTree,
    page_mcid_counts: &[u32],
    part: u8,
) -> Result<(), EditError> {
    build_structure_tree_with_part(doc, tree, page_mcid_counts, part)?;
    if part == 2 {
        set_pdfua2_namespaces(doc);
    }
    Ok(())
}

const PDF2_STANDARD_NAMESPACE: &[u8] = b"http://iso.org/pdf2/ssn";

/// Collect direct child object references from a structure node's `/K` entry.
fn struct_kid_refs(doc: &Document, elem: ObjNum) -> Vec<ObjNum> {
    let Some(k) = doc
        .get(elem)
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("K"))
    else {
        return Vec::new();
    };
    match k {
        Object::Array(items) => items.iter().filter_map(|o| o.as_ref()).collect(),
        Object::Ref(r) => match doc.get(*r) {
            Some(Object::Array(items)) => items.iter().filter_map(|o| o.as_ref()).collect(),
            _ => vec![*r],
        },
        _ => Vec::new(),
    }
}

/// True when an `/L` structure element already carries a `/ListNumbering` attribute whose value
/// is not `/None`.
fn has_valid_list_numbering(doc: &Document, d: &Dict) -> bool {
    let check_dict = |ad: &Dict| -> bool {
        ad.name("O") == Some(b"List")
            && ad
                .name("ListNumbering")
                .is_some_and(|v| v != b"None" && !v.is_empty())
    };
    let Some(a) = d.get("A") else {
        return false;
    };
    match doc.resolve(a) {
        Object::Dict(ad) => check_dict(ad),
        Object::Array(items) => items
            .iter()
            .filter_map(|o| doc.resolve_dict(o))
            .any(check_dict),
        _ => false,
    }
}

/// Ensure embedded-file `/Filespec` dicts have a non-empty `/Desc` (ISO 14289-2 clause 8.14.1).
fn ensure_filespec_desc_in_obj(obj: &mut Object, depth: usize) {
    if depth > 32 {
        return;
    }
    match obj {
        Object::Dict(d) => {
            if d.has("EF") && (d.is_type("Filespec") || d.has("F") || d.has("UF")) {
                let has_desc = d
                    .get("Desc")
                    .and_then(|o| o.as_string())
                    .map(decode_text_string)
                    .is_some_and(|s| !s.trim().is_empty());
                if !has_desc {
                    let fallback = d
                        .get("UF")
                        .or_else(|| d.get("F"))
                        .and_then(|o| o.as_string())
                        .map(decode_text_string)
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or_else(|| "Embedded file".to_string());
                    d.set("Desc", Object::String(crate::xmp::encode_text(&fallback)));
                }
            }
            for (_, v) in d.0.iter_mut() {
                ensure_filespec_desc_in_obj(v, depth + 1);
            }
        }
        Object::Array(arr) => {
            for item in arr.iter_mut() {
                ensure_filespec_desc_in_obj(item, depth + 1);
            }
        }
        _ => {}
    }
}

/// Walk the structure tree starting at `elem`, setting `/NS ns_ref` on every `StructElem`,
/// remapping PDF 1.7-only `/Note` to `/FENote`, attaching `/ListNumbering /Disc` on any `/L`
/// containing `/LI` -> `/Lbl` (ISO 14289-2 clause 8.2.5.25), and keeping `/Form /Alt` identical
/// to its child widget's `/Contents` (clause 8.9.4.2).
fn apply_pdfua2_to_elem(
    doc: &mut Document,
    elem: ObjNum,
    ns_ref: ObjNum,
    widget_contents: &HashMap<ObjNum, Vec<u8>>,
    visited: &mut HashSet<ObjNum>,
) {
    if !visited.insert(elem) {
        return;
    }
    let Some(d) = doc.get(elem).and_then(|o| o.as_dict()).cloned() else {
        return;
    };
    let is_struct_elem = d.is_type("StructElem") || (d.has("S") && d.has("P"));
    if !is_struct_elem {
        return;
    }
    let kids = struct_kid_refs(doc, elem);
    let mut has_lbl_in_list = false;
    let is_list = d.name("S") == Some(b"L");
    for &kid in &kids {
        apply_pdfua2_to_elem(doc, kid, ns_ref, widget_contents, visited);
        if is_list
            && let Some(kd) = doc.get(kid).and_then(|o| o.as_dict())
            && kd.name("S") == Some(b"LI")
        {
            for li_kid in struct_kid_refs(doc, kid) {
                if doc
                    .get(li_kid)
                    .and_then(|o| o.as_dict())
                    .is_some_and(|lk| lk.name("S") == Some(b"Lbl"))
                {
                    has_lbl_in_list = true;
                }
            }
        }
    }
    // Check if this StructElem directly encloses a widget via OBJR and already has `/Alt`.
    let synced_alt: Option<Vec<u8>> = if d.has("Alt") {
        let objr_items: Vec<Object> = match d.get("K") {
            Some(Object::Array(items)) => items.clone(),
            Some(single) => vec![single.clone()],
            None => Vec::new(),
        };
        objr_items.iter().find_map(|item| {
            let od = doc.resolve_dict(item)?;
            if od.is_type("OBJR")
                && let Some(annot_ref) = od.get("Obj").and_then(|o| o.as_ref())
            {
                widget_contents.get(&annot_ref).cloned()
            } else {
                None
            }
        })
    } else {
        None
    };
    let needs_list_attr = is_list && has_lbl_in_list && !has_valid_list_numbering(doc, &d);
    let is_note = d.name("S") == Some(b"Note");
    let is_blockquote = d.name("S") == Some(b"BlockQuote");
    if let Some(ed) = doc.get_mut(elem).and_then(|o| o.as_dict_mut()) {
        ed.set("NS", Object::Ref(ns_ref));
        if is_note {
            ed.set("S", Object::Name(b"FENote".to_vec()));
        } else if is_blockquote {
            // PDF 2.0 (ISO 32000-2) dropped BlockQuote from the standard namespace;
            // map direct-MCID BlockQuote elements to standard P in http://iso.org/pdf2/ssn.
            ed.set("S", Object::Name(b"P".to_vec()));
        }
        if let Some(alt_bytes) = synced_alt {
            ed.set("Alt", Object::String(alt_bytes));
        }
        if needs_list_attr {
            let mut list_attr = Dict::new();
            list_attr.set("O", Object::Name(b"List".to_vec()));
            list_attr.set("ListNumbering", Object::Name(b"Disc".to_vec()));
            match ed.get("A").cloned() {
                None => ed.set("A", Object::Dict(list_attr)),
                Some(Object::Array(mut arr)) => {
                    arr.push(Object::Dict(list_attr));
                    ed.set("A", Object::Array(arr));
                }
                Some(existing) => {
                    ed.set("A", Object::Array(vec![existing, Object::Dict(list_attr)]));
                }
            }
        }
    }
}

/// Convert a PDF 1.7 page or named destination into a PDF 2.0 structure destination `[elem /Fit]`.
/// Returns `None` if `dest` is already a structure destination (its first element is a StructElem).
fn to_struct_dest(
    doc: &Document,
    dest: &Object,
    page_to_elem: &HashMap<ObjNum, ObjNum>,
    fallback: ObjNum,
) -> Option<Object> {
    let resolved = doc.resolve(dest);
    match resolved {
        Object::Array(arr) => {
            let first = arr.first()?;
            if let Some(r) = first.as_ref() {
                if let Some(&elem) = page_to_elem.get(&r) {
                    return Some(Object::Array(vec![
                        Object::Ref(elem),
                        Object::Name(b"Fit".to_vec()),
                    ]));
                }
                let is_struct = doc
                    .get(r)
                    .and_then(|o| o.as_dict())
                    .is_some_and(|d| d.is_type("StructElem") || (d.has("S") && d.has("P")));
                if is_struct {
                    return None;
                }
            }
            Some(Object::Array(vec![
                Object::Ref(fallback),
                Object::Name(b"Fit".to_vec()),
            ]))
        }
        Object::String(_) | Object::Name(_) => Some(Object::Array(vec![
            Object::Ref(fallback),
            Object::Name(b"Fit".to_vec()),
        ])),
        _ => None,
    }
}

/// Ensure a `/GoTo` action dictionary carries a structure destination `/SD` (ISO 14289-2 8.8).
fn upgrade_goto_action(
    doc: &mut Document,
    action: &mut Object,
    page_to_elem: &HashMap<ObjNum, ObjNum>,
    fallback: ObjNum,
) {
    match action {
        Object::Ref(r) => {
            let r = *r;
            let Some(mut d) = doc.get(r).and_then(|o| o.as_dict()).cloned() else {
                return;
            };
            if d.name("S") == Some(b"GoTo") && !d.has("SD") {
                let sd = d
                    .get("D")
                    .and_then(|dest| to_struct_dest(doc, dest, page_to_elem, fallback))
                    .unwrap_or_else(|| {
                        Object::Array(vec![Object::Ref(fallback), Object::Name(b"Fit".to_vec())])
                    });
                d.set("SD", sd);
                if let Some(slot) = doc.get_mut(r).and_then(|o| o.as_dict_mut()) {
                    *slot = d;
                }
            }
        }
        Object::Dict(d) => {
            if d.name("S") == Some(b"GoTo") && !d.has("SD") {
                let sd = d
                    .get("D")
                    .and_then(|dest| to_struct_dest(doc, dest, page_to_elem, fallback))
                    .unwrap_or_else(|| {
                        Object::Array(vec![Object::Ref(fallback), Object::Name(b"Fit".to_vec())])
                    });
                d.set("SD", sd);
            }
        }
        _ => {}
    }
}

fn upgrade_outline_tree(
    doc: &mut Document,
    start: ObjNum,
    page_to_elem: &HashMap<ObjNum, ObjNum>,
    fallback: ObjNum,
    visited: &mut HashSet<ObjNum>,
) {
    let mut cur = Some(start);
    while let Some(n) = cur {
        if !visited.insert(n) {
            break;
        }
        let Some(mut d) = doc.get(n).and_then(|o| o.as_dict()).cloned() else {
            break;
        };
        let first_child = d.get("First").and_then(|o| o.as_ref());
        let next_sibling = d.get("Next").and_then(|o| o.as_ref());
        let mut changed = false;
        if let Some(dest) = d.get("Dest").cloned()
            && let Some(sd) = to_struct_dest(doc, &dest, page_to_elem, fallback)
        {
            d.set("Dest", sd);
            changed = true;
        }
        if let Some(mut act) = d.get("A").cloned() {
            upgrade_goto_action(doc, &mut act, page_to_elem, fallback);
            d.set("A", act);
            changed = true;
        }
        if changed && let Some(slot) = doc.get_mut(n).and_then(|o| o.as_dict_mut()) {
            *slot = d;
        }
        if let Some(child) = first_child {
            upgrade_outline_tree(doc, child, page_to_elem, fallback, visited);
        }
        cur = next_sibling;
    }
}

fn is_pua_char(c: char) -> bool {
    ('\u{E000}'..='\u{F8FF}').contains(&c)
        || ('\u{F0000}'..='\u{FFFFD}').contains(&c)
        || ('\u{100000}'..='\u{10FFFD}').contains(&c)
}

fn font_has_pua_tounicode(doc: &Document, font_obj: &Object) -> bool {
    let Some(fd) = doc.resolve_dict(font_obj) else {
        return false;
    };
    let Some(tu_stream) = fd.get("ToUnicode").and_then(|o| doc.resolve(o).as_stream()) else {
        return false;
    };
    let Some(raw) = filters::decode_full(tu_stream) else {
        return false;
    };
    let cmap = crate::fonts::cmap::CMap::parse(&raw);
    cmap.bf.values().any(|s| s.chars().any(is_pua_char))
}

fn wrap_pua_form_xobjects_ua2(doc: &mut Document) {
    let form_nums: Vec<ObjNum> = doc
        .objects
        .iter()
        .filter_map(|(&num, obj)| {
            let s = obj.as_stream()?;
            (s.dict.name("Subtype") == Some(b"Form")).then_some(num)
        })
        .collect();
    for num in form_nums {
        let needs_wrap = {
            let Some(Object::Stream(s)) = doc.get(num) else {
                continue;
            };
            let Some(fonts) = s
                .dict
                .get("Resources")
                .and_then(|o| doc.resolve_dict(o))
                .and_then(|r| r.get("Font"))
                .and_then(|o| doc.resolve_dict(o))
            else {
                continue;
            };
            fonts.iter().any(|(_, v)| font_has_pua_tounicode(doc, v))
        };
        if !needs_wrap {
            continue;
        }
        let decoded = match doc.get(num) {
            Some(Object::Stream(s)) => filters::decode_full(s),
            _ => None,
        };
        if let Some(raw) = decoded {
            if raw
                .windows(b"/ActualText".len())
                .any(|w| w == b"/ActualText")
            {
                continue;
            }
            let mut wrapped = Vec::with_capacity(raw.len() + 36);
            wrapped.extend_from_slice(b"/Span << /ActualText ( ) >> BDC\n");
            wrapped.extend_from_slice(&raw);
            wrapped.extend_from_slice(b"\nEMC\n");
            if let Some(Object::Stream(s)) = doc.get_mut(num) {
                filters::set_stream_data(s, &wrapped, &[]);
            }
        }
    }
}

/// Upgrade an existing document and its `/StructTreeRoot` for PDF/UA-2 (ISO 14289-2:2024):
///
/// - Sets PDF version to `2.0` (`doc.version` and catalog `/Version /2.0`, clause 6.1).
/// - Creates/reuses the standard PDF 2.0 structure namespace dictionary
///   `<< /Type /Namespace /NS (http://iso.org/pdf2/ssn) >>`, attaches `/Namespaces [ns_ref]` on
///   `/StructTreeRoot`, and sets `/NS ns_ref` on every structure element.
/// - Ensures `/StructTreeRoot /K` has a single `/Document` root element (clause 8.2.5.2,
///   ISO 32005 Table 5).
/// - Adds `/ListNumbering /Disc` to any `/L` element whose `/LI` children include `/Lbl`
///   (clause 8.2.5.25).
/// - Converts internal page destinations in `/Outlines`, `/OpenAction`, and `/Link` annotations
///   to structure destinations (clause 8.8).
/// - Ensures visible `/Widget` annotations have `/Contents` (clause 8.10.2.3) and removes
///   forbidden `/XFA` entries from `/AcroForm` (clause 8.10.1).
pub fn set_pdfua2_namespaces(doc: &mut Document) {
    doc.version = "2.0".to_string();
    doc.catalog_mut()
        .set("Version", Object::Name(b"2.0".to_vec()));

    // Ensure visible Widget annotations have `/Contents` (ISO 14289-2 clause 8.10.2.3),
    // and keep enclosing `/Form` structure element `/Alt` identical to `/Contents` (clause 8.9.4.2).
    let pages = doc.pages();
    let mut widget_contents: HashMap<ObjNum, Vec<u8>> = HashMap::new();
    for &page_num in &pages {
        for annot in indirect_page_annots(doc, page_num) {
            let Some(ad) = doc.get(annot).and_then(|o| o.as_dict()).cloned() else {
                continue;
            };
            let flags = ad
                .get("F")
                .map(|o| doc.resolve(o))
                .and_then(|o| o.as_i64())
                .unwrap_or(0);
            if flags & 2 == 0 && ad.name("Subtype") == Some(b"Widget") {
                let encoded = match ad
                    .get("Contents")
                    .map(|o| doc.resolve(o))
                    .and_then(|o| o.as_string())
                    .filter(|b| !b.is_empty())
                {
                    Some(existing_raw) => existing_raw.to_vec(),
                    None => {
                        let contents = derive_widget_tu(doc, annot);
                        let enc = crate::xmp::encode_text(&contents);
                        if let Some(d) = doc.get_mut(annot).and_then(|o| o.as_dict_mut()) {
                            d.set("Contents", Object::String(enc.clone()));
                        }
                        enc
                    }
                };
                widget_contents.insert(annot, encoded);
            } else if let Some(existing_raw) = ad
                .get("Contents")
                .map(|o| doc.resolve(o))
                .and_then(|o| o.as_string())
                .map(|b| b.to_vec())
            {
                widget_contents.insert(annot, existing_raw);
            }
        }
    }

    // Ensure embedded-file `/Filespec` dictionaries carry `/Desc` (ISO 14289-2 clause 8.14.1).
    for obj in doc.objects.values_mut() {
        ensure_filespec_desc_in_obj(obj, 0);
    }

    // Wrap Form XObjects that use fonts with Unicode PUA `/ToUnicode` mappings in a non-PUA
    // `/Span << /ActualText ( ) >> BDC ... EMC` so ISO 14289-2 clause 8.4.3-1 is satisfied.
    wrap_pua_form_xobjects_ua2(doc);

    // Remove forbidden `/XFA` from `/AcroForm` (ISO 14289-2 clause 8.10.1).
    if let Some(af_obj) = doc.catalog().get("AcroForm").cloned() {
        match af_obj {
            Object::Ref(r) => {
                if let Some(af) = doc.get_mut(r).and_then(|o| o.as_dict_mut()) {
                    af.remove("XFA");
                }
            }
            Object::Dict(mut af) => {
                if af.remove("XFA").is_some() {
                    doc.catalog_mut().set("AcroForm", Object::Dict(af));
                }
            }
            _ => {}
        }
    }

    let root_ref = match doc.catalog().get("StructTreeRoot").cloned() {
        Some(Object::Ref(r)) => r,
        Some(Object::Dict(d)) => {
            let r = doc.add(Object::Dict(d));
            doc.catalog_mut().set("StructTreeRoot", Object::Ref(r));
            r
        }
        _ => return,
    };

    // Find or create the PDF 2.0 standard structure namespace dictionary.
    let existing_ns: Option<ObjNum> = doc
        .get(root_ref)
        .and_then(|o| o.as_dict())
        .and_then(|r| r.get("Namespaces"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
        .and_then(|arr| {
            arr.iter().find_map(|item| {
                let r = item.as_ref()?;
                let d = doc.get(r)?.as_dict()?;
                (d.get("NS").and_then(|o| o.as_string()) == Some(PDF2_STANDARD_NAMESPACE))
                    .then_some(r)
            })
        });
    let ns_ref = match existing_ns {
        Some(r) => r,
        None => {
            let mut ns = Dict::new();
            ns.set("Type", Object::Name(b"Namespace".to_vec()));
            ns.set("NS", Object::String(PDF2_STANDARD_NAMESPACE.to_vec()));
            let r = doc.add(Object::Dict(ns));
            if let Some(root_d) = doc.get_mut(root_ref).and_then(|o| o.as_dict_mut()) {
                let mut namespaces = root_d
                    .get("Namespaces")
                    .and_then(|o| o.as_array())
                    .cloned()
                    .unwrap_or_default();
                namespaces.push(Object::Ref(r));
                root_d.set("Namespaces", Object::Array(namespaces));
            }
            r
        }
    };

    // Ensure `/StructTreeRoot /K` has a single `/Document` root element.
    let existing_kids: Vec<Object> = match doc
        .get(root_ref)
        .and_then(|o| o.as_dict())
        .and_then(|r| r.get("K"))
        .cloned()
    {
        Some(Object::Array(arr)) => arr,
        Some(single) => vec![single],
        None => Vec::new(),
    };
    let already_single_document = existing_kids.len() == 1
        && existing_kids[0].as_ref().is_some_and(|r| {
            doc.get(r)
                .and_then(|o| o.as_dict())
                .is_some_and(|d| d.name("S") == Some(b"Document"))
        });
    let doc_elem_ref = if already_single_document {
        existing_kids[0].as_ref().unwrap()
    } else {
        let mut doc_elem = Dict::new();
        doc_elem.set("Type", Object::Name(b"StructElem".to_vec()));
        doc_elem.set("S", Object::Name(b"Document".to_vec()));
        doc_elem.set("P", Object::Ref(root_ref));
        doc_elem.set("NS", Object::Ref(ns_ref));
        if !existing_kids.is_empty() {
            doc_elem.set("K", Object::Array(existing_kids.clone()));
        }
        let de_ref = doc.add(Object::Dict(doc_elem));
        for kid in &existing_kids {
            if let Some(kr) = kid.as_ref()
                && let Some(kd) = doc.get_mut(kr).and_then(|o| o.as_dict_mut())
            {
                kd.set("P", Object::Ref(de_ref));
            }
        }
        if let Some(root_d) = doc.get_mut(root_ref).and_then(|o| o.as_dict_mut()) {
            root_d.set("K", Object::Array(vec![Object::Ref(de_ref)]));
        }
        de_ref
    };

    let mut visited = HashSet::new();
    apply_pdfua2_to_elem(doc, doc_elem_ref, ns_ref, &widget_contents, &mut visited);

    // Map each page object to its top-level structure element (for structure destinations).
    let mut page_to_elem: HashMap<ObjNum, ObjNum> = HashMap::new();
    let doc_kids = struct_kid_refs(doc, doc_elem_ref);
    if doc_kids.len() == pages.len() {
        for (&page_num, &elem_num) in pages.iter().zip(doc_kids.iter()) {
            page_to_elem.insert(page_num, elem_num);
        }
    } else {
        for &page_num in &pages {
            page_to_elem.insert(page_num, doc_elem_ref);
        }
    }

    // Upgrade internal destinations to structure destinations (ISO 14289-2 clause 8.8).
    if let Some(outlines_ref) = doc
        .catalog()
        .get("Outlines")
        .and_then(|o| o.as_ref())
        .and_then(|r| {
            doc.get(r)
                .and_then(|o| o.as_dict())
                .and_then(|d| d.get("First"))
                .and_then(|o| o.as_ref())
        })
    {
        let mut ol_visited = HashSet::new();
        upgrade_outline_tree(
            doc,
            outlines_ref,
            &page_to_elem,
            doc_elem_ref,
            &mut ol_visited,
        );
    }
    if let Some(open_action) = doc.catalog().get("OpenAction").cloned() {
        match open_action {
            Object::Array(_) | Object::String(_) | Object::Name(_) => {
                if let Some(sd) = to_struct_dest(doc, &open_action, &page_to_elem, doc_elem_ref) {
                    doc.catalog_mut().set("OpenAction", sd);
                }
            }
            mut act => {
                upgrade_goto_action(doc, &mut act, &page_to_elem, doc_elem_ref);
                doc.catalog_mut().set("OpenAction", act);
            }
        }
    }
    for &page_num in &pages {
        for annot in indirect_page_annots(doc, page_num) {
            let Some(mut ad) = doc.get(annot).and_then(|o| o.as_dict()).cloned() else {
                continue;
            };
            if ad.name("Subtype") != Some(b"Link") {
                continue;
            }
            let mut changed = false;
            if let Some(dest) = ad.get("Dest").cloned()
                && let Some(sd) = to_struct_dest(doc, &dest, &page_to_elem, doc_elem_ref)
            {
                ad.set("Dest", sd);
                changed = true;
            }
            if let Some(mut act) = ad.get("A").cloned() {
                upgrade_goto_action(doc, &mut act, &page_to_elem, doc_elem_ref);
                ad.set("A", act);
                changed = true;
            }
            if changed && let Some(slot) = doc.get_mut(annot).and_then(|o| o.as_dict_mut()) {
                *slot = ad;
            }
        }
    }
}

/// Remove the structure tree, `/MarkInfo`, `/StructParents`, and annotation `/StructParent`,
/// and strip marked content from pages and their referenced Form XObjects.
pub fn strip_structure(doc: &mut Document) -> Result<usize, EditError> {
    let pages = doc.pages();
    for i in 0..pages.len() {
        strip_marked_content(doc, i as u32)?;
        if let Some(d) = doc.get_mut(pages[i]).and_then(|o| o.as_dict_mut()) {
            d.remove("StructParents");
        }
        let annots: Vec<ObjNum> = doc
            .get(pages[i])
            .and_then(|o| o.as_dict())
            .and_then(|d| d.get("Annots"))
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_ref()).collect())
            .unwrap_or_default();
        for a in annots {
            if let Some(ad) = doc.get_mut(a).and_then(|o| o.as_dict_mut()) {
                ad.remove("StructParent");
            }
        }
    }
    let cat = doc.catalog_mut();
    cat.remove("StructTreeRoot");
    cat.remove("MarkInfo");
    Ok(pages.len())
}

/// Page count, for callers that only have bytes.
pub fn page_count(doc: &Document) -> usize {
    doc.pages().len()
}

/// A one-page document with an uncompressed content stream and a Helvetica font. Test-only.
#[cfg(test)]
pub(crate) fn test_doc_with_content(content: &[u8]) -> Document {
    use std::collections::BTreeMap;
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
    let mut font = Dict::new();
    font.set("Type", Object::Name(b"Font".to_vec()));
    font.set("Subtype", Object::Name(b"Type1".to_vec()));
    font.set("BaseFont", Object::Name(b"Helvetica".to_vec()));
    objects.insert(5, Object::Dict(font));
    doc.objects = objects;
    doc.next_num = 6;
    doc.trailer.set("Root", Object::Ref(1));
    doc
}

/// A `/Document` root with one `/H1` page element containing MCID 0. Test-only.
#[cfg(test)]
pub(crate) fn test_heading_tree() -> StructureTree {
    let mut root = StructNode::new(0, Role::Document);
    let mut heading = StructNode::new(1, Role::H1);
    heading.children.push(StructChild::Mcid(0));
    root.children.push(StructChild::Node(heading));
    StructureTree { root }
}

/// A two-column table: one header row of TH cells and one body row of TD cells. Test-only.
#[cfg(test)]
pub(crate) fn test_table_tree() -> StructureTree {
    fn cell(id: u32, role: Role, mcid: Mcid) -> StructNode {
        let mut n = StructNode::new(id, role);
        n.children.push(StructChild::Mcid(mcid));
        n
    }
    let mut root = StructNode::new(0, Role::Document);
    let mut sect = StructNode::new(1, Role::Sect);
    let mut table = StructNode::new(2, Role::Table);
    let mut thead = StructNode::new(3, Role::THead);
    let mut head_row = StructNode::new(4, Role::Tr);
    head_row
        .children
        .push(StructChild::Node(cell(5, Role::Th, 0)));
    head_row
        .children
        .push(StructChild::Node(cell(6, Role::Th, 1)));
    thead.children.push(StructChild::Node(head_row));
    let mut tbody = StructNode::new(7, Role::TBody);
    let mut body_row = StructNode::new(8, Role::Tr);
    body_row
        .children
        .push(StructChild::Node(cell(9, Role::Td, 2)));
    body_row
        .children
        .push(StructChild::Node(cell(10, Role::Td, 3)));
    tbody.children.push(StructChild::Node(body_row));
    table.children.push(StructChild::Node(thead));
    table.children.push(StructChild::Node(tbody));
    sect.children.push(StructChild::Node(table));
    root.children.push(StructChild::Node(sect));
    StructureTree { root }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_with_link() -> (Document, ObjNum, ObjNum) {
        let mut doc = test_doc_with_content(b"BT /F1 12 Tf 72 700 Td (Hi) Tj ET");
        let mut annot = Dict::new();
        annot.set("Type", Object::Name(b"Annot".to_vec()));
        annot.set("Subtype", Object::Name(b"Link".to_vec()));
        annot.set(
            "Rect",
            Object::Array(vec![72.into(), 698.into(), 92.into(), 712.into()]),
        );
        let annot_num = doc.add(Object::Dict(annot));
        let page = doc.pages()[0];
        if let Some(d) = doc.get_mut(page).and_then(|o| o.as_dict_mut()) {
            d.set("Annots", Object::Array(vec![Object::Ref(annot_num)]));
        }
        (doc, page, annot_num)
    }

    fn page_with_free_text(rc: &[u8], contents: Option<&[u8]>) -> (Document, ObjNum) {
        let mut doc = test_doc_with_content(b"BT /F1 12 Tf 72 700 Td (Hi) Tj ET");
        let mut annot = Dict::new();
        annot.set("Type", Object::Name(b"Annot".to_vec()));
        annot.set("Subtype", Object::Name(b"FreeText".to_vec()));
        annot.set("Subj", Object::String(b"FreeText".to_vec()));
        annot.set(
            "Rect",
            Object::Array(vec![72.into(), 600.into(), 200.into(), 620.into()]),
        );
        annot.set("RC", Object::String(rc.to_vec()));
        if let Some(c) = contents {
            annot.set("Contents", Object::String(c.to_vec()));
        }
        let annot_num = doc.add(Object::Dict(annot));
        let page = doc.pages()[0];
        if let Some(d) = doc.get_mut(page).and_then(|o| o.as_dict_mut()) {
            d.set("Annots", Object::Array(vec![Object::Ref(annot_num)]));
        }
        (doc, annot_num)
    }

    #[test]
    fn markup_contents_follow_rich_text() {
        // Empty rich text cannot match a non-empty /Contents, so it is dropped.
        let (mut doc, a) = page_with_free_text(
            br#"<?xml version="1.0"?><body xmlns="http://www.w3.org/1999/xhtml"><p><span></span></p></body>"#,
            Some(b""),
        );
        repair_annotations_and_forms(&mut doc);
        let d = doc.get(a).and_then(|o| o.as_dict()).unwrap();
        assert!(d.get("RC").is_none());
        assert_eq!(
            d.get("Contents").and_then(|o| o.as_string()),
            Some(b"FreeText".as_slice())
        );

        // Non-empty rich text becomes /Contents, character for character.
        let (mut doc, a) = page_with_free_text(
            br#"<body xmlns="http://www.w3.org/1999/xhtml"><p>Check &amp; sign</p><p>page 4</p></body>"#,
            Some(b"Check and sign"),
        );
        repair_annotations_and_forms(&mut doc);
        let d = doc.get(a).and_then(|o| o.as_dict()).unwrap();
        assert!(d.get("RC").is_some());
        assert_eq!(
            d.get("Contents").and_then(|o| o.as_string()),
            Some(b"Check & signpage 4".as_slice())
        );
    }

    #[test]
    fn link_annotation_gets_own_parent_tree_key() {
        let (mut doc, page, annot) = page_with_link();
        build_structure_tree(&mut doc, &test_heading_tree(), &[1]).unwrap();

        let root_ref = doc
            .catalog()
            .get("StructTreeRoot")
            .and_then(|o| o.as_ref())
            .unwrap();
        let root = doc.get(root_ref).and_then(|o| o.as_dict()).unwrap();
        assert_eq!(
            root.get("ParentTreeNextKey").and_then(|o| o.as_i64()),
            Some(2)
        );
        let top = root.get("K").and_then(|o| o.as_array()).unwrap();
        assert_eq!(top.len(), 1);
        let top_ref = top[0].as_ref().unwrap();
        let top_dict = doc.get(top_ref).and_then(|o| o.as_dict()).unwrap();
        let kids = top_dict.get("K").and_then(|o| o.as_array()).unwrap();
        assert_eq!(kids[0].as_i64(), Some(0));
        let link_ref = kids[1].as_ref().unwrap();
        let link = doc.get(link_ref).and_then(|o| o.as_dict()).unwrap();
        assert_eq!(link.name("S"), Some(b"Link".as_slice()));
        assert_eq!(link.get("P").and_then(|o| o.as_ref()), Some(top_ref));
        assert_eq!(link.get("Pg").and_then(|o| o.as_ref()), Some(page));
        let objr = link
            .get("K")
            .and_then(|o| o.as_array())
            .and_then(|a| a.first())
            .and_then(|o| o.as_dict())
            .unwrap();
        assert_eq!(objr.name("Type"), Some(b"OBJR".as_slice()));
        assert_eq!(objr.get("Obj").and_then(|o| o.as_ref()), Some(annot));
        assert_eq!(objr.get("Pg").and_then(|o| o.as_ref()), Some(page));

        let annot_dict = doc.get(annot).and_then(|o| o.as_dict()).unwrap();
        assert_eq!(
            annot_dict.get("StructParent").and_then(|o| o.as_i64()),
            Some(1)
        );
        let page_dict = doc.get(page).and_then(|o| o.as_dict()).unwrap();
        assert_eq!(
            page_dict.get("StructParents").and_then(|o| o.as_i64()),
            Some(0)
        );

        let pt = root
            .get("ParentTree")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_dict())
            .unwrap();
        let nums = pt.get("Nums").and_then(|o| o.as_array()).unwrap();
        assert_eq!(nums.len(), 4);
        assert_eq!(nums[0].as_i64(), Some(0));
        let page_parents = doc.resolve(&nums[1]).as_array().unwrap();
        assert_eq!(page_parents[0].as_ref(), Some(top_ref));
        assert_eq!(nums[2].as_i64(), Some(1));
        assert_eq!(nums[3].as_ref(), Some(link_ref));
    }

    #[test]
    fn direct_link_annotation_becomes_indirect() {
        let mut doc = test_doc_with_content(b"BT /F1 12 Tf 72 700 Td (Hi) Tj ET");
        let page = doc.pages()[0];
        let mut annot = Dict::new();
        annot.set("Type", Object::Name(b"Annot".to_vec()));
        annot.set("Subtype", Object::Name(b"Link".to_vec()));
        if let Some(d) = doc.get_mut(page).and_then(|o| o.as_dict_mut()) {
            d.set("Annots", Object::Array(vec![Object::Dict(annot)]));
        }
        build_structure_tree(&mut doc, &test_heading_tree(), &[1]).unwrap();
        let page_dict = doc.get(page).and_then(|o| o.as_dict()).unwrap();
        let annot_ref = page_dict
            .get("Annots")
            .and_then(|o| o.as_array())
            .and_then(|a| a.first())
            .and_then(|o| o.as_ref())
            .unwrap();
        let annot_dict = doc.get(annot_ref).and_then(|o| o.as_dict()).unwrap();
        assert_eq!(
            annot_dict.get("StructParent").and_then(|o| o.as_i64()),
            Some(1)
        );
    }

    #[test]
    fn lang_tags_follow_rfc_3066() {
        for ok in [
            "en",
            "en-US",
            "EN-US",
            "portugue-pt",
            "nl-1234abcd",
            "zh-Hant",
            "x-private",
        ] {
            assert!(valid_lang(ok), "{ok} should be valid");
        }
        for bad in [
            "",
            "-pt",
            "1-pt",
            "portugues-pt",
            "nl-1234abcde",
            "en--US",
            "en-",
            "en_US",
            "pt-\u{041f}\u{0422}",
            " en",
        ] {
            assert!(!valid_lang(bad), "{bad} should be invalid");
        }
    }

    #[test]
    fn set_lang_decodes_and_normalises() {
        let mut doc = test_doc_with_content(b"BT /F1 12 Tf 72 700 Td (Hi) Tj ET");
        assert!(set_lang(&mut doc, "EN-US"));
        assert_eq!(
            doc.catalog().get("Lang").and_then(|o| o.as_string()),
            Some(b"EN-US".as_slice())
        );
        let utf16: &[u8] = &[0xFE, 0xFF, 0x00, 0x65, 0x00, 0x6E];
        assert!(set_lang(&mut doc, utf16));
        assert_eq!(
            doc.catalog().get("Lang").and_then(|o| o.as_string()),
            Some(b"en".as_slice())
        );
        assert!(!set_lang(&mut doc, "1-pt"));
        assert_eq!(
            doc.catalog().get("Lang").and_then(|o| o.as_string()),
            Some(b"en".as_slice())
        );
        assert!(normalize_lang(" pt_BR ").is_some_and(|t| t == "pt-BR"));
    }

    /// Kid object numbers of a structure element, whether `/K` is one kid or an array.
    fn kid_refs(doc: &Document, elem: ObjNum) -> Vec<ObjNum> {
        let Some(d) = doc.get(elem).and_then(|o| o.as_dict()) else {
            return Vec::new();
        };
        match d.get("K") {
            Some(Object::Array(items)) => items.iter().filter_map(|o| o.as_ref()).collect(),
            Some(o) => o.as_ref().into_iter().collect(),
            None => Vec::new(),
        }
    }

    #[test]
    fn table_cells_get_scope_and_headers_attributes() {
        let mut doc = test_doc_with_content(b"BT /F1 12 Tf 72 700 Td (Hi) Tj ET");
        build_structure_tree(&mut doc, &test_table_tree(), &[4]).unwrap();

        let root_ref = doc
            .catalog()
            .get("StructTreeRoot")
            .and_then(|o| o.as_ref())
            .unwrap();
        let sect_ref = kid_refs(&doc, root_ref)[0];
        let table_ref = kid_refs(&doc, sect_ref)[0];
        let parts = kid_refs(&doc, table_ref);
        assert_eq!(parts.len(), 2);
        let th_refs = kid_refs(&doc, kid_refs(&doc, parts[0])[0]);
        assert_eq!(th_refs.len(), 2);
        for th_ref in &th_refs {
            let th = doc.get(*th_ref).and_then(|o| o.as_dict()).unwrap();
            let attr = th.get("A").and_then(|o| o.as_dict()).unwrap();
            assert_eq!(attr.name("O"), Some(b"Table".as_slice()));
            assert_eq!(attr.name("Scope"), Some(b"Column".as_slice()));
        }

        let td_refs = kid_refs(&doc, kid_refs(&doc, parts[1])[0]);
        assert_eq!(td_refs.len(), 2);
        for (i, td_ref) in td_refs.iter().enumerate() {
            let td = doc.get(*td_ref).and_then(|o| o.as_dict()).unwrap();
            let attr = td.get("A").and_then(|o| o.as_dict()).unwrap();
            assert_eq!(attr.name("O"), Some(b"Table".as_slice()));
            let headers: Vec<ObjNum> = attr
                .get("Headers")
                .and_then(|o| o.as_array())
                .unwrap()
                .iter()
                .filter_map(|o| o.as_ref())
                .collect();
            assert_eq!(headers, vec![th_refs[i]]);
        }
    }

    fn mcids_in(content: &[u8]) -> Vec<i64> {
        content::parse(content)
            .iter()
            .filter_map(|op| {
                (op.is("BDC"))
                    .then(|| {
                        op.args
                            .get(1)
                            .and_then(|o| o.as_dict())
                            .and_then(|d| d.get("MCID"))
                            .and_then(|o| o.as_i64())
                    })
                    .flatten()
            })
            .collect()
    }

    #[test]
    fn one_mcid_wraps_a_whole_text_run() {
        let mut doc = test_doc_with_content(b"BT /F1 12 Tf 72 700 Td (A) Tj (B) Tj (C) Tj ET");
        let tagged = inject_marked_content(&mut doc, 0, &[McidSpec::Tagged(0)], &[3]).unwrap();
        assert_eq!(tagged, 3);
        let content = page_content(&doc, 0).unwrap();
        assert_eq!(mcids_in(&content), vec![0]);
        let ops = content::parse(&content);
        let start = ops
            .iter()
            .position(|op| {
                op.is("BDC")
                    && op
                        .args
                        .get(1)
                        .and_then(|o| o.as_dict())
                        .and_then(|d| d.get("MCID"))
                        .and_then(|o| o.as_i64())
                        == Some(0)
            })
            .unwrap();
        assert!(ops[start + 1].is("Tj"));
        assert!(ops[start + 2].is("Tj"));
        assert!(ops[start + 3].is("Tj"));
        assert!(ops[start + 4].is("EMC"));
    }

    #[test]
    fn oc_bdc_stays_outside_artifact_wrapper() {
        let mut doc =
            test_doc_with_content(b"BT /F1 12 Tf /OC /MC0 BDC 72 700 Td (Hello) Tj EMC ET");
        inject_marked_content(&mut doc, 0, &[McidSpec::Tagged(0)], &[1]).unwrap();
        let content = page_content(&doc, 0).unwrap();
        let ops = content::parse(&content);
        let mut stack: Vec<&str> = Vec::new();
        for op in &ops {
            if op.is("BDC") || op.is("BMC") {
                let tag = op
                    .args
                    .first()
                    .and_then(|o| o.as_name())
                    .and_then(|n| std::str::from_utf8(n).ok())
                    .unwrap_or("");
                if tag == "P" {
                    assert!(
                        !stack.contains(&"Artifact"),
                        "tagged /P nested inside /Artifact: stack={stack:?}"
                    );
                }
                stack.push(tag);
            } else if op.is("EMC") {
                assert!(stack.pop().is_some(), "unmatched EMC");
            }
        }
        assert!(stack.is_empty(), "unclosed BDCs: {stack:?}");
    }

    #[test]
    fn spec_and_run_length_mismatch_is_an_error() {
        let mut doc = test_doc_with_content(b"BT /F1 12 Tf 72 700 Td (A) Tj (B) Tj ET");
        let err = inject_marked_content(&mut doc, 0, &[McidSpec::Tagged(0)], &[1, 1]).unwrap_err();
        assert!(matches!(err, EditError::RunMismatch(_)));
        let err = inject_marked_content(&mut doc, 0, &[McidSpec::Tagged(0)], &[1]).unwrap_err();
        assert!(matches!(err, EditError::RunMismatch(_)));
    }

    fn add_image_xobject(doc: &mut Document, page_num: ObjNum, name: &str) -> ObjNum {
        let mut img_dict = Dict::new();
        img_dict.set("Type", Object::name("XObject"));
        img_dict.set("Subtype", Object::name("Image"));
        img_dict.set("Width", Object::Int(1));
        img_dict.set("Height", Object::Int(1));
        img_dict.set("ColorSpace", Object::name("DeviceRGB"));
        img_dict.set("BitsPerComponent", Object::Int(8));
        img_dict.set("Length", Object::Int(3));
        let img_ref = doc.add(Object::Stream(Stream {
            dict: img_dict,
            data: vec![0, 0, 0],
        }));
        if let Some(page) = doc.get_mut(page_num).and_then(|o| o.as_dict_mut())
            && let Some(res) = page.get_mut("Resources").and_then(|o| o.as_dict_mut())
        {
            let mut xobjs = res
                .get("XObject")
                .and_then(|o| o.as_dict())
                .cloned()
                .unwrap_or_default();
            xobjs.set(name, Object::Ref(img_ref));
            res.set("XObject", Object::Dict(xobjs));
        }
        img_ref
    }

    fn add_form_xobject(doc: &mut Document, page_num: ObjNum, name: &str) -> ObjNum {
        let mut fm_dict = Dict::new();
        fm_dict.set("Type", Object::name("XObject"));
        fm_dict.set("Subtype", Object::name("Form"));
        fm_dict.set(
            "BBox",
            Object::Array(vec![0.into(), 0.into(), 10.into(), 10.into()]),
        );
        fm_dict.set("Length", Object::Int(0));
        let fm_ref = doc.add(Object::Stream(Stream {
            dict: fm_dict,
            data: Vec::new(),
        }));
        if let Some(page) = doc.get_mut(page_num).and_then(|o| o.as_dict_mut())
            && let Some(res) = page.get_mut("Resources").and_then(|o| o.as_dict_mut())
        {
            let mut xobjs = res
                .get("XObject")
                .and_then(|o| o.as_dict())
                .cloned()
                .unwrap_or_default();
            xobjs.set(name, Object::Ref(fm_ref));
            res.set("XObject", Object::Dict(xobjs));
        }
        fm_ref
    }

    #[test]
    fn inject_marked_content_with_images_tags_figure_and_artifacts_decorative() {
        let mut doc = test_doc_with_content(
            b"BT /F1 12 Tf 72 700 Td (Caption) Tj ET q 100 0 0 80 72 500 cm /Im0 Do Q /OC /L0 BDC q 10 0 0 10 0 0 cm /Im1 Do Q /Fm0 Do EMC",
        );
        let page = doc.pages()[0];
        add_image_xobject(&mut doc, page, "Im0");
        add_image_xobject(&mut doc, page, "Im1");
        add_form_xobject(&mut doc, page, "Fm0");

        let tagged = inject_marked_content_with_images(
            &mut doc,
            0,
            &[McidSpec::Tagged(0)],
            &[1],
            &[McidSpec::Tagged(1), McidSpec::Artifact],
        )
        .unwrap();
        assert_eq!(tagged, 1);

        let content = page_content(&doc, 0).unwrap();
        assert_eq!(mcids_in(&content), vec![0, 1]);

        let ops = content::parse(&content);
        let mut stack: Vec<String> = Vec::new();
        let mut saw_figure_im0 = false;
        let mut saw_artifact_im1 = false;
        for (idx, op) in ops.iter().enumerate() {
            if op.is("BDC") || op.is("BMC") {
                let tag = op
                    .args
                    .first()
                    .and_then(|o| o.as_name())
                    .map(|n| String::from_utf8_lossy(n).into_owned())
                    .unwrap_or_default();
                if tag == "Figure" {
                    assert!(
                        !stack.iter().any(|t| t == "Artifact"),
                        "/Figure must not be nested inside /Artifact: stack={stack:?}"
                    );
                    let mcid = op
                        .args
                        .get(1)
                        .and_then(|o| o.as_dict())
                        .and_then(|d| d.get("MCID"))
                        .and_then(|o| o.as_i64());
                    assert_eq!(mcid, Some(1));
                    assert!(ops[idx + 1].is("Do"));
                    assert_eq!(
                        ops[idx + 1].args.first().and_then(|o| o.as_name()),
                        Some(b"Im0".as_slice())
                    );
                    assert!(ops[idx + 2].is("EMC"));
                    saw_figure_im0 = true;
                }
                stack.push(tag);
            } else if op.is("EMC") {
                assert!(stack.pop().is_some(), "unmatched EMC");
            } else if op.is("Do") && op.args.first().and_then(|o| o.as_name()) == Some(b"Im1") {
                assert_eq!(stack.last().map(String::as_str), Some("Artifact"));
                saw_artifact_im1 = true;
            }
        }
        assert!(stack.is_empty(), "unclosed BDCs: {stack:?}");
        assert!(saw_figure_im0, "Im0 must be wrapped in /Figure MCID 1");
        assert!(saw_artifact_im1, "Im1 must be wrapped in /Artifact");

        // Mismatched image_specs count is rejected.
        let err = inject_marked_content_with_images(
            &mut doc,
            0,
            &[McidSpec::Tagged(0)],
            &[1],
            &[McidSpec::Tagged(1)],
        )
        .unwrap_err();
        assert!(matches!(err, EditError::RunMismatch(_)));
    }

    #[test]
    fn figure_node_writes_alt_and_layout_bbox_attributes() {
        use pagetree_core::ir::Rect;

        let mut doc = test_doc_with_content(b"BT /F1 12 Tf 72 700 Td (Hi) Tj ET /Im0 Do");
        let page = doc.pages()[0];
        add_image_xobject(&mut doc, page, "Im0");

        let mut root = StructNode::new(0, Role::Document);
        let mut sect = StructNode::new(1, Role::Sect);
        let mut p = StructNode::new(2, Role::P);
        p.children.push(StructChild::Mcid(0));
        let mut fig = StructNode::new(3, Role::Figure);
        fig.alt = Some("Bar chart of quarterly sales".to_string());
        fig.bbox = Some(Rect::new(72.0, 400.0, 272.0, 560.0));
        fig.children.push(StructChild::Mcid(1));
        sect.children.push(StructChild::Node(p));
        sect.children.push(StructChild::Node(fig));
        root.children.push(StructChild::Node(sect));
        let tree = StructureTree { root };

        build_structure_tree(&mut doc, &tree, &[2]).unwrap();

        let root_ref = doc
            .catalog()
            .get("StructTreeRoot")
            .and_then(|o| o.as_ref())
            .unwrap();
        let sect_ref = kid_refs(&doc, root_ref)[0];
        let fig_ref = kid_refs(&doc, sect_ref)[1];
        let fig_dict = doc.get(fig_ref).and_then(|o| o.as_dict()).unwrap();
        assert_eq!(fig_dict.name("S"), Some(b"Figure".as_slice()));
        assert_eq!(
            fig_dict.get("Alt").and_then(|o| o.as_string()),
            Some(b"Bar chart of quarterly sales".as_slice())
        );
        let attr = fig_dict.get("A").and_then(|o| o.as_dict()).unwrap();
        assert_eq!(attr.name("O"), Some(b"Layout".as_slice()));
        let bbox = attr.get("BBox").and_then(|o| o.as_array()).unwrap();
        let vals: Vec<f64> = bbox.iter().filter_map(|o| o.as_f64()).collect();
        assert_eq!(vals, vec![72.0, 400.0, 272.0, 560.0]);
    }

    #[test]
    fn pdfua2_metadata_namespaces_single_document_root_and_list_numbering() {
        let mut doc = test_doc_with_content(b"BT /F1 12 Tf 72 700 Td (Item) Tj ET");
        let page = doc.pages()[0];
        // Add an Outline item with a page destination to verify structure destination conversion.
        let mut ol_item = Dict::new();
        ol_item.set("Title", Object::String(b"Intro".to_vec()));
        ol_item.set(
            "Dest",
            Object::Array(vec![Object::Ref(page), Object::name("Fit")]),
        );
        let ol_item_ref = doc.add(Object::Dict(ol_item));
        let mut outlines = Dict::new();
        outlines.set("Type", Object::name("Outlines"));
        outlines.set("First", Object::Ref(ol_item_ref));
        outlines.set("Last", Object::Ref(ol_item_ref));
        let outlines_ref = doc.add(Object::Dict(outlines));
        doc.catalog_mut().set("Outlines", Object::Ref(outlines_ref));

        // Build a tree with Sect -> L -> LI -> (Lbl, LBody)
        let mut root = StructNode::new(0, Role::Document);
        let mut sect = StructNode::new(1, Role::Sect);
        let mut list = StructNode::new(2, Role::L);
        let mut li = StructNode::new(3, Role::Li);
        let lbl = StructNode::new(4, Role::Lbl);
        let mut lbody = StructNode::new(5, Role::LBody);
        lbody.children.push(StructChild::Mcid(0));
        li.children.push(StructChild::Node(lbl));
        li.children.push(StructChild::Node(lbody));
        list.children.push(StructChild::Node(li));
        sect.children.push(StructChild::Node(list));
        root.children.push(StructChild::Node(sect));
        let tree = StructureTree { root };

        build_structure_tree_for_profile(&mut doc, &tree, &[1], 2).unwrap();
        set_pdfua_metadata(&mut doc, 2, "UA-2 Test");
        // Calling set_pdfua2_namespaces again must be idempotent.
        set_pdfua2_namespaces(&mut doc);

        assert_eq!(doc.version, "2.0");
        assert_eq!(doc.catalog().name("Version"), Some(b"2.0".as_slice()));

        // XMP declares pdfuaid:part = 2 and pdfuaid:rev = 2024.
        let meta_ref = doc
            .catalog()
            .get("Metadata")
            .and_then(|o| o.as_ref())
            .unwrap();
        let meta = doc.get(meta_ref).and_then(|o| o.as_stream()).unwrap();
        let xmp = std::str::from_utf8(&meta.data).unwrap();
        assert!(xmp.contains("<pdfuaid:part>2</pdfuaid:part>"));
        assert!(xmp.contains("<pdfuaid:rev>2024</pdfuaid:rev>"));

        // StructTreeRoot has single /Document root and PDF 2.0 namespace.
        let root_ref = doc
            .catalog()
            .get("StructTreeRoot")
            .and_then(|o| o.as_ref())
            .unwrap();
        let st_root = doc.get(root_ref).and_then(|o| o.as_dict()).unwrap();
        let namespaces = st_root
            .get("Namespaces")
            .and_then(|o| o.as_array())
            .unwrap();
        assert_eq!(namespaces.len(), 1);
        let ns_ref = namespaces[0].as_ref().unwrap();
        let ns_dict = doc.get(ns_ref).and_then(|o| o.as_dict()).unwrap();
        assert_eq!(ns_dict.name("Type"), Some(b"Namespace".as_slice()));
        assert_eq!(
            ns_dict.get("NS").and_then(|o| o.as_string()),
            Some(b"http://iso.org/pdf2/ssn".as_slice())
        );

        let top_kids = kid_refs(&doc, root_ref);
        assert_eq!(
            top_kids.len(),
            1,
            "StructTreeRoot must have single Document"
        );
        let doc_elem_ref = top_kids[0];
        let doc_elem = doc.get(doc_elem_ref).and_then(|o| o.as_dict()).unwrap();
        assert_eq!(doc_elem.name("S"), Some(b"Document".as_slice()));
        assert_eq!(doc_elem.get("NS").and_then(|o| o.as_ref()), Some(ns_ref));

        let sect_ref = kid_refs(&doc, doc_elem_ref)[0];
        let sect_d = doc.get(sect_ref).and_then(|o| o.as_dict()).unwrap();
        assert_eq!(sect_d.get("P").and_then(|o| o.as_ref()), Some(doc_elem_ref));
        assert_eq!(sect_d.get("NS").and_then(|o| o.as_ref()), Some(ns_ref));

        let list_ref = kid_refs(&doc, sect_ref)[0];
        let list_d = doc.get(list_ref).and_then(|o| o.as_dict()).unwrap();
        assert_eq!(list_d.get("NS").and_then(|o| o.as_ref()), Some(ns_ref));
        let list_attr = list_d.get("A").and_then(|o| o.as_dict()).unwrap();
        assert_eq!(list_attr.name("O"), Some(b"List".as_slice()));
        assert_eq!(list_attr.name("ListNumbering"), Some(b"Disc".as_slice()));

        // Outline item's /Dest must now target sect_ref (structure destination), not page.
        let ol_after = doc.get(ol_item_ref).and_then(|o| o.as_dict()).unwrap();
        let dest = ol_after.get("Dest").and_then(|o| o.as_array()).unwrap();
        assert_eq!(dest[0].as_ref(), Some(sect_ref));

        // Part 1 metadata must NOT include pdfuaid:rev.
        set_pdfua_metadata(&mut doc, 1, "UA-1 Test");
        let meta1_ref = doc
            .catalog()
            .get("Metadata")
            .and_then(|o| o.as_ref())
            .unwrap();
        let meta1 = doc.get(meta1_ref).and_then(|o| o.as_stream()).unwrap();
        let xmp1 = std::str::from_utf8(&meta1.data).unwrap();
        assert!(xmp1.contains("<pdfuaid:part>1</pdfuaid:part>"));
        assert!(!xmp1.contains("pdfuaid:rev"));
    }
}

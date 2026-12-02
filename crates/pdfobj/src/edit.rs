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
use std::collections::HashMap;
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

fn page_obj(doc: &Document, index: u32) -> Result<ObjNum, EditError> {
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

fn replace_page_content(doc: &mut Document, index: u32, data: Vec<u8>) -> Result<(), EditError> {
    let p = page_obj(doc, index)?;
    let mut dict = Dict::new();
    dict.set("Length", Object::Int(data.len() as i64));
    let stream = Stream { dict, data };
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
        b"P",
        b"Span",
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
        b"Figure",
        b"Caption",
        b"Form",
        b"Formula",
        b"Quote",
        b"Note",
        b"Reference",
        b"Artifact",
        b"Sect",
        b"Div",
        b"Document",
        b"Part",
    ];
    TAGS.contains(&tag)
}

/// True when this marked-content sequence belongs to the old structure and must be replaced.
fn bdc_remove(op: &Op, tag: &[u8]) -> bool {
    if tag == b"Artifact" || is_structure_tag(tag) {
        return true;
    }
    op.is("BDC")
        && op
            .args
            .get(1)
            .and_then(|o| o.as_dict())
            .is_some_and(|d| d.has("MCID"))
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

/// Rewrite one page's content so each coalesced run of text-showing operations is tagged with
/// its MCID (or marked as an artifact). `specs[i]` and `run_lengths[i]` describe run `i`, in
/// content order; `specs.len()` and `run_lengths.len()` must agree. Existing structure tagged
/// content is removed first; optional-content BDCs are left alone. Returns the number of text
/// operations tagged.
pub fn inject_marked_content(
    doc: &mut Document,
    index: u32,
    specs: &[McidSpec],
    run_lengths: &[u32],
) -> Result<usize, EditError> {
    if specs.len() != run_lengths.len() {
        return Err(EditError::RunMismatch(format!(
            "{} tag specs for {} text runs",
            specs.len(),
            run_lengths.len()
        )));
    }
    let raw = page_content(doc, index)?;
    let ops = content::parse(&raw);
    // 1. Remove the old structure tags; keep optional-content BDCs.
    let mut cleaned: Vec<Op> = Vec::with_capacity(ops.len());
    let mut stack: Vec<bool> = Vec::new();
    for op in ops {
        if op.is("EMC") {
            if stack.pop().unwrap_or(false) {
                continue;
            }
            cleaned.push(op);
            continue;
        }
        if let Some(tag) = bdc_tag(&op) {
            let remove = bdc_remove(&op, tag);
            stack.push(remove);
            if remove {
                continue;
            }
            cleaned.push(op);
            continue;
        }
        cleaned.push(op);
    }
    let text_ops = cleaned.iter().filter(|op| is_text_op(op)).count();
    let covered: u64 = run_lengths.iter().map(|&n| u64::from(n)).sum();
    if covered != text_ops as u64 {
        return Err(EditError::RunMismatch(format!(
            "run lengths cover {covered} of {text_ops} text operations"
        )));
    }
    // 2. One marked-content sequence per run; wrap the content between runs as artifacts.
    let mut out: Vec<Op> = Vec::with_capacity(cleaned.len() + specs.len() * 2);
    let mut i = 0usize;
    let mut run = 0usize;
    let mut tagged = 0usize;
    while i < cleaned.len() {
        if is_text_op(&cleaned[i]) {
            let Some(&spec) = specs.get(run) else {
                return Err(EditError::RunMismatch(format!(
                    "more text runs than tag specs ({} of {})",
                    run + 1,
                    specs.len()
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
        } else {
            let start = i;
            while i < cleaned.len() && !is_text_op(&cleaned[i]) {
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
    if run != specs.len() {
        return Err(EditError::RunMismatch(format!(
            "tagged {run} of {} text runs",
            specs.len()
        )));
    }
    let bytes = content::serialize(&out);
    replace_page_content(doc, index, bytes)?;
    Ok(tagged)
}

/// Remove marked-content operators from every page, leaving the drawing operators in place.
pub fn strip_marked_content(doc: &mut Document, index: u32) -> Result<usize, EditError> {
    let raw = page_content(doc, index)?;
    let ops = content::parse(&raw);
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
            let remove = bdc_remove(&op, tag);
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
    replace_page_content(doc, index, content::serialize(&out))?;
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

/// Write a minimal XMP packet declaring PDF/UA-1. Existing metadata is replaced.
pub fn set_pdfua_metadata(doc: &mut Document, part: u8, title: &str) {
    let esc = title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let data = XMP_PACKET
        .replace("__TITLE__", &esc)
        .replace("__PART__", &part.to_string())
        .into_bytes();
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
        if let Some(alt) = &node.alt {
            d.set("Alt", Object::String(alt.as_bytes().to_vec()));
        }
        if let Some(t) = &node.actual_text {
            d.set("ActualText", Object::String(t.as_bytes().to_vec()));
        }
        if let Some(lang) = &node.lang {
            d.set("Lang", Object::String(lang.as_bytes().to_vec()));
        }
        // A header cell in a table declares itself a column header; body cells are resolved to
        // these object numbers after the whole tree is written.
        if node.role == Role::Th && table.is_some() {
            d.set("A", Object::Dict(table_attributes(Some(b"Column"), &[])));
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
                StructChild::Object(o) => kids.push(Object::Ref(*o)),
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

/// Make every direct `/Link` annotation on `page` an indirect object and return the object
/// numbers in `/Annots` order. Entries whose value is already indirect are kept as they are;
/// a direct annotation dictionary is replaced by a reference so `/StructParent` and the OBJR can
/// point at it.
fn indirect_link_annots(doc: &mut Document, page: ObjNum) -> Vec<ObjNum> {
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
    let mut out = Vec::new();
    let mut rewritten: Vec<Object> = Vec::with_capacity(items.len());
    let mut changed = false;
    for item in items {
        let is_link = doc
            .resolve(&item)
            .as_dict()
            .is_some_and(|d| d.name("Subtype") == Some(b"Link"));
        if !is_link {
            rewritten.push(item);
            continue;
        }
        match item {
            Object::Ref(r) => {
                out.push(r);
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
    if changed && let Some(d) = doc.get_mut(page).and_then(|o| o.as_dict_mut()) {
        d.set("Annots", Object::Array(rewritten));
    }
    out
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
/// `/Link` annotations get a `/Link` structure element whose kid is an OBJR, with their own
/// `/ParentTree` key after the page keys (ISO 14289-1 7.18.5).
pub fn build_structure_tree(
    doc: &mut Document,
    tree: &StructureTree,
    page_mcid_counts: &[u32],
) -> Result<(), EditError> {
    let pages = doc.pages();
    if pages.is_empty() {
        return Err(EditError::NoCatalog);
    }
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
    let doc = tw.doc;
    // ParentTree number tree: Nums [pageIndex array ...], then one key per Link annotation.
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
        for annot in indirect_link_annots(doc, page_num) {
            let mut objr = Dict::new();
            objr.set("Type", Object::Name(b"OBJR".to_vec()));
            objr.set("Obj", Object::Ref(annot));
            objr.set("Pg", Object::Ref(page_num));
            let mut elem = Dict::new();
            elem.set("Type", Object::Name(b"StructElem".to_vec()));
            elem.set("S", Object::Name(b"Link".to_vec()));
            elem.set("P", Object::Ref(top_elem));
            elem.set("Pg", Object::Ref(page_num));
            elem.set("K", Object::Array(vec![Object::Dict(objr)]));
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

/// Remove the structure tree, `/MarkInfo` and `/StructParents`, and strip marked content.
pub fn strip_structure(doc: &mut Document) -> Result<usize, EditError> {
    let pages = doc.pages();
    for i in 0..pages.len() {
        strip_marked_content(doc, i as u32)?;
        if let Some(d) = doc.get_mut(pages[i]).and_then(|o| o.as_dict_mut()) {
            d.remove("StructParents");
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
    fn spec_and_run_length_mismatch_is_an_error() {
        let mut doc = test_doc_with_content(b"BT /F1 12 Tf 72 700 Td (A) Tj (B) Tj ET");
        let err = inject_marked_content(&mut doc, 0, &[McidSpec::Tagged(0)], &[1, 1]).unwrap_err();
        assert!(matches!(err, EditError::RunMismatch(_)));
        let err = inject_marked_content(&mut doc, 0, &[McidSpec::Tagged(0)], &[1]).unwrap_err();
        assert!(matches!(err, EditError::RunMismatch(_)));
    }
}

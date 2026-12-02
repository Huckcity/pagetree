//! Structure editing: marked content, structure tree, metadata.
//!
//! This is new code (not vendored from aspic). It writes the objects PDF/UA requires and keeps
//! the page content visually unchanged.

use crate::content::{self, Op};
use crate::document::Document;
use crate::filters;
use crate::object::{Dict, ObjNum, Object, Stream};
use pagetree_core::ir::{Mcid, Role, StructChild, StructNode, StructureTree};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    NoPage(u32),
    NoCatalog,
    BadContents(String),
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EditError::NoPage(p) => write!(f, "no page {p}"),
            EditError::NoCatalog => write!(f, "no catalog"),
            EditError::BadContents(m) => write!(f, "bad page contents: {m}"),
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

/// Rewrite one page's content so each text-showing operation is tagged with its MCID (or marked
/// as an artifact). Existing structure tagged content is removed first; optional-content BDCs
/// are left alone. Returns the number of text operations tagged.
pub fn inject_marked_content(
    doc: &mut Document,
    index: u32,
    specs: &[McidSpec],
) -> Result<usize, EditError> {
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
    // 2. Tag every text operation; wrap everything else as an artifact.
    let mut out: Vec<Op> = Vec::with_capacity(cleaned.len() + specs.len() * 2);
    let mut i = 0usize;
    let mut tagged = 0usize;
    while i < cleaned.len() {
        if is_text_op(&cleaned[i]) {
            let spec = specs.get(tagged).copied().unwrap_or(McidSpec::Artifact);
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
            out.push(cleaned[i].clone());
            out.push(Op::new("EMC", Vec::new()));
            tagged += 1;
            i += 1;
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

/// Set `/Lang` on the catalog.
pub fn set_lang(doc: &mut Document, lang: &str) {
    doc.catalog_mut()
        .set("Lang", Object::String(lang.as_bytes().to_vec()));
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

struct TreeWriter<'a> {
    doc: &'a mut Document,
    /// page -> MCID -> struct element object number.
    parents: Vec<Vec<ObjNum>>,
    page_of_elem: Vec<(ObjNum, u32)>,
}

impl TreeWriter<'_> {
    fn elem(&mut self, node: &StructNode, parent: ObjNum, page: u32) -> ObjNum {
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
        let this = self.doc.add(Object::Dict(d));
        self.page_of_elem.push((this, page));
        let mut kids: Vec<Object> = Vec::new();
        for child in &node.children {
            match child {
                StructChild::Node(n) => {
                    let r = self.elem(n, this, page);
                    kids.push(Object::Ref(r));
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
}

/// Build `/StructTreeRoot` and `/ParentTree` from a tree whose MCID leaves are page-local.
///
/// The tree's MCIDs must have been assigned by [`inject_marked_content`] for the same page.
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
    };
    // One top-level element per page keeps the ParentTree unambiguous.
    let mut top: Vec<Object> = Vec::new();
    for (page, _) in page_mcid_counts.iter().enumerate() {
        let page_node = match tree.root.children.get(page) {
            Some(StructChild::Node(n)) => n.clone(),
            _ => StructNode::new(page as u32, Role::Sect),
        };
        let r = tw.elem(&page_node, root_num, page as u32);
        top.push(Object::Ref(r));
    }
    let parent_arrays: Vec<Object> = tw
        .parents
        .iter()
        .map(|v| Object::Array(v.iter().map(|n| Object::Ref(*n)).collect()))
        .collect();
    let doc = tw.doc;
    // ParentTree number tree: Nums [pageIndex array ...]
    let mut nums: Vec<Object> = Vec::new();
    for (i, arr) in parent_arrays.into_iter().enumerate() {
        nums.push(Object::Int(i as i64));
        nums.push(arr);
    }
    let mut pt = Dict::new();
    pt.set("Nums", Object::Array(nums));
    let pt_num = doc.add(Object::Dict(pt));
    // StructTreeRoot
    let mut root = Dict::new();
    root.set("Type", Object::Name(b"StructTreeRoot".to_vec()));
    root.set("K", Object::Array(top));
    root.set("ParentTree", Object::Ref(pt_num));
    root.set(
        "ParentTreeNextKey",
        Object::Int(page_mcid_counts.len() as i64),
    );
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

//! Turn tagged content into page decoration: find the marked-content sequences a structure element
//! owns and rewrite them as `/Artifact`, leaving every drawing operator as it was.

use crate::content::{self, Op};
use crate::document::Document;
use crate::edit::{EditError, page_content, page_obj, page_resources_dict, replace_page_content};
use crate::filters;
use crate::object::{Dict, ObjNum, Object};
use std::collections::{HashMap, HashSet};

/// The content stream a marked-content id belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// Zero-based page index.
    Page(u32),
    /// Object number of a form XObject.
    Form(ObjNum),
}

fn read(doc: &Document, place: Place) -> Option<(Vec<Op>, Option<Dict>)> {
    let (raw, resources) = match place {
        Place::Page(i) => {
            let page = page_obj(doc, i).ok()?;
            (page_content(doc, i).ok()?, page_resources_dict(doc, page))
        }
        Place::Form(n) => {
            let s = doc.get(n)?.as_stream()?;
            let resources = s.dict.get("Resources").and_then(|o| doc.resolve_dict(o));
            (filters::decode_full(s)?, resources.cloned())
        }
    };
    let props = resources
        .as_ref()
        .and_then(|r| r.get("Properties"))
        .and_then(|o| doc.resolve_dict(o))
        .cloned();
    Some((content::parse(&raw), props))
}

fn mcid_of(doc: &Document, op: &Op, props: Option<&Dict>) -> Option<u32> {
    if !op.is("BDC") {
        return None;
    }
    let d = match op.args.get(1)? {
        Object::Name(n) => {
            let (_, v) = props?.iter().find(|(k, _)| *k == n)?;
            doc.resolve_dict(v)?
        }
        o => doc.resolve_dict(o)?,
    };
    u32::try_from(doc.resolve(d.get("MCID")?).as_i64()?).ok()
}

/// Every marked-content id in a stream, and whether its sequence stands alone: closed in the same
/// stream, and neither inside another tagged sequence nor around one. Only those can become
/// artifacts, because an artifact and tagged content may not contain each other (ISO 14289-1 7.1).
pub fn standalone(doc: &Document, place: Place) -> HashMap<u32, bool> {
    let Some((ops, props)) = read(doc, place) else {
        return HashMap::new();
    };
    let mut out: HashMap<u32, bool> = HashMap::new();
    let mut open: Vec<Option<u32>> = Vec::new();
    for op in &ops {
        if op.is("BDC") || op.is("BMC") {
            let id = mcid_of(doc, op, props.as_ref());
            if let Some(id) = id {
                let mut alone = true;
                for outer in open.iter().flatten() {
                    out.insert(*outer, false);
                    alone = false;
                }
                let e = out.entry(id).or_insert(true);
                *e &= alone;
            }
            open.push(id);
        } else if op.is("EMC") {
            open.pop();
        }
    }
    for id in open.into_iter().flatten() {
        out.insert(id, false);
    }
    out
}

/// Rewrite the sequences with these ids as `/Artifact`. Returns how many were rewritten.
pub fn make_artifacts(
    doc: &mut Document,
    place: Place,
    ids: &HashSet<u32>,
) -> Result<usize, EditError> {
    let Some((mut ops, props)) = read(doc, place) else {
        return Ok(0);
    };
    let mut changed = 0;
    for op in &mut ops {
        if mcid_of(doc, op, props.as_ref()).is_some_and(|m| ids.contains(&m)) {
            op.args = vec![
                Object::Name(b"Artifact".to_vec()),
                Object::Dict(Dict::new()),
            ];
            changed += 1;
        }
    }
    if changed == 0 {
        return Ok(0);
    }
    let bytes = content::serialize(&ops);
    match place {
        Place::Page(i) => replace_page_content(doc, i, bytes)?,
        Place::Form(n) => {
            if let Some(s) = doc.get_mut(n).and_then(|o| o.as_stream_mut()) {
                filters::set_stream_data(s, &bytes, &[]);
            }
        }
    }
    Ok(changed)
}

fn without(doc: &Document, k: &Object, gone: &HashSet<ObjNum>, depth: usize) -> Option<Object> {
    match k {
        Object::Ref(r) if gone.contains(r) => None,
        Object::Ref(r) if depth < 32 => match doc.get(*r) {
            // A list of children stored as its own object is copied into its owner.
            Some(a @ Object::Array(_)) => without(doc, a, gone, depth + 1),
            _ => Some(k.clone()),
        },
        Object::Array(items) if depth < 32 => {
            let left: Vec<Object> = items
                .iter()
                .filter_map(|o| without(doc, o, gone, depth + 1))
                .collect();
            (!left.is_empty()).then_some(Object::Array(left))
        }
        Object::Dict(d) if depth < 32 && d.has("K") => {
            let mut d = d.clone();
            match d.get("K").and_then(|k| without(doc, k, gone, depth + 1)) {
                Some(k) => d.set("K", k),
                None => {
                    d.remove("K");
                }
            }
            Some(Object::Dict(d))
        }
        other => Some(other.clone()),
    }
}

/// Take the elements in `gone` out of `/K` of `owner`. Returns true when `owner` has no children
/// left.
pub fn remove_children(doc: &mut Document, owner: ObjNum, gone: &HashSet<ObjNum>) -> bool {
    let Some(k) = doc
        .get(owner)
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("K"))
    else {
        return true;
    };
    let left = without(doc, k, gone, 0);
    let empty = left.is_none();
    if let Some(d) = doc.get_mut(owner).and_then(|o| o.as_dict_mut()) {
        match left {
            Some(k) => d.set("K", k),
            None => {
                d.remove("K");
            }
        }
    }
    empty
}

/// Blank the entries of the parent tree that point at `gone`.
pub fn forget_parents(doc: &mut Document, gone: &HashSet<ObjNum>) {
    let Some(root) = doc
        .catalog()
        .get("StructTreeRoot")
        .and_then(|o| doc.resolve_dict(o))
    else {
        return;
    };
    fn blank(o: &mut Object, gone: &HashSet<ObjNum>, next: &mut Vec<ObjNum>) {
        match o {
            Object::Ref(r) if gone.contains(r) => *o = Object::Null,
            Object::Ref(r) => next.push(*r),
            Object::Array(a) => a.iter_mut().for_each(|o| blank(o, gone, next)),
            _ => {}
        }
    }
    fn node(d: &mut Dict, gone: &HashSet<ObjNum>, next: &mut Vec<ObjNum>) {
        for key in ["Nums", "Kids"] {
            if let Some(o) = d.get_mut(key) {
                blank(o, gone, next);
            }
        }
    }
    let mut next = Vec::new();
    let tree = root.get("ParentTree").cloned();
    match tree {
        Some(Object::Ref(r)) => next.push(r),
        Some(Object::Dict(mut d)) => {
            node(&mut d, gone, &mut next);
            let holder = doc.catalog().get("StructTreeRoot").and_then(|o| o.as_ref());
            if let Some(r) = holder
                .and_then(|n| doc.get_mut(n))
                .and_then(|o| o.as_dict_mut())
            {
                r.set("ParentTree", Object::Dict(d));
            }
        }
        _ => return,
    }
    let mut seen = HashSet::new();
    while let Some(n) = next.pop() {
        if !seen.insert(n) {
            continue;
        }
        match doc.get_mut(n) {
            Some(o @ Object::Array(_)) => blank(o, gone, &mut next),
            // A structure element is where a branch of the tree ends.
            Some(Object::Dict(d)) if !d.has("S") => node(d, gone, &mut next),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object::Stream;

    fn form(content: &[u8]) -> (Document, Place) {
        let mut doc = Document::load(
            b"%PDF-1.7\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj 2 0 obj<</Type/Pages/Kids[]/Count 0>>endobj trailer<</Root 1 0 R>>",
        )
        .unwrap();
        let mut named = Dict::new();
        named.set("MCID", Object::Int(7));
        let mut props = Dict::new();
        props.set("MC0", Object::Dict(named));
        let mut resources = Dict::new();
        resources.set("Properties", Object::Dict(props));
        let mut dict = Dict::new();
        dict.set("Subtype", Object::name("Form"));
        dict.set("Resources", Object::Dict(resources));
        let n = doc.add(Object::Stream(Stream {
            dict,
            data: content.to_vec(),
        }));
        (doc, Place::Form(n))
    }

    #[test]
    fn only_sequences_that_stand_alone_can_become_artifacts() {
        let (doc, at) = form(
            b"/Figure <</MCID 1>> BDC 0 0 9 9 re f EMC \
              /P <</MCID 2>> BDC /Figure <</MCID 3>> BDC f EMC EMC \
              /OC /Layer BDC /Figure /MC0 BDC /Span BMC f EMC EMC EMC \
              /Figure <</MCID 4>> BDC f",
        );
        let s = standalone(&doc, at);
        assert_eq!(
            (s[&1], s[&2], s[&3], s[&4], s[&7]),
            (true, false, false, false, true)
        );
    }

    #[test]
    fn rewriting_changes_the_tag_and_nothing_else() {
        let (mut doc, at) =
            form(b"/Figure /MC0 BDC 0 0 9 9 re f EMC /Figure <</MCID 1>> BDC 1 1 8 8 re f EMC");
        let before = read(&doc, at).unwrap().0;
        assert_eq!(
            make_artifacts(&mut doc, at, &HashSet::from([7])).unwrap(),
            1
        );
        let after = read(&doc, at).unwrap().0;
        assert_eq!(after.len(), before.len());
        assert_eq!(after[0].args[0], Object::name("Artifact"));
        assert_eq!(after[1..], before[1..]);
    }
}

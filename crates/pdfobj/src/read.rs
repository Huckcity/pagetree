//! Read an existing structure tree back into the contract IR.

use crate::document::Document;
use crate::object::Object;
use crate::text::decode_text_string;
use pagetree_core::ir::{Role, StructChild, StructNode, StructureTree};
use std::collections::HashMap;

fn read_node(doc: &Document, obj: u32, next: &mut u32, depth: usize) -> Option<StructNode> {
    if depth > 64 {
        return None;
    }
    let d = doc.get(obj).and_then(|o| o.as_dict())?;
    let role = d
        .name("S")
        .map(|n| Role::from_name(&String::from_utf8_lossy(n)))
        .unwrap_or(Role::Other("Unknown".into()));
    let mut node = StructNode::new(*next, role);
    *next += 1;
    node.alt = d
        .get("Alt")
        .and_then(|o| doc.resolve(o).as_string())
        .map(decode_text_string);
    node.actual_text = d
        .get("ActualText")
        .and_then(|o| doc.resolve(o).as_string())
        .map(decode_text_string);
    node.lang = d
        .get("Lang")
        .and_then(|o| doc.resolve(o).as_string())
        .map(decode_text_string);
    if let Some(k) = d.get("K") {
        read_k(doc, k, &mut node, next, depth + 1);
    }
    Some(node)
}

fn read_k(doc: &Document, k: &Object, node: &mut StructNode, next: &mut u32, depth: usize) {
    if depth > 64 {
        return;
    }
    match k {
        Object::Array(items) => {
            for it in items {
                read_k(doc, it, node, next, depth + 1);
            }
        }
        Object::Int(m) => node.children.push(StructChild::Mcid(*m as u32)),
        Object::Ref(r) => {
            let r = *r;
            let is_elem = doc
                .get(r)
                .and_then(|o| o.as_dict())
                .is_some_and(|d| d.name("S").is_some());
            if is_elem {
                if let Some(n) = read_node(doc, r, next, depth + 1) {
                    node.children.push(StructChild::Node(n));
                }
            } else {
                node.children.push(StructChild::Object(r));
            }
        }
        Object::Dict(d) => {
            if d.name("S").is_some() {
                let role = d
                    .name("S")
                    .map(|n| Role::from_name(&String::from_utf8_lossy(n)))
                    .unwrap_or(Role::Other("Unknown".into()));
                let mut child = StructNode::new(*next, role);
                *next += 1;
                if let Some(k) = d.get("K") {
                    read_k(doc, k, &mut child, next, depth + 1);
                }
                node.children.push(StructChild::Node(child));
            }
        }
        _ => {}
    }
}

/// The document's structure tree, if it has one.
pub fn read_structure(doc: &Document) -> Option<StructureTree> {
    let root_ref = doc.catalog().get("StructTreeRoot")?.as_ref()?;
    let root_dict = doc.get(root_ref).and_then(|o| o.as_dict())?;
    let mut role_map: HashMap<String, String> = HashMap::new();
    if let Some(rm) = root_dict
        .get("RoleMap")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    {
        for (k, v) in rm.iter() {
            if let Some(n) = v.as_name() {
                role_map.insert(
                    String::from_utf8_lossy(k).into_owned(),
                    String::from_utf8_lossy(n).into_owned(),
                );
            }
        }
    }
    let mut next = 1u32;
    let mut root = StructNode::new(0, Role::Document);
    if let Some(k) = root_dict.get("K") {
        read_k(doc, k, &mut root, &mut next, 0);
    }
    resolve_roles(&mut root, &role_map);
    Some(StructureTree { root })
}

fn resolve_roles(node: &mut StructNode, map: &HashMap<String, String>) {
    if let Role::Other(name) = &node.role
        && let Some(mapped) = map.get(name.as_str())
    {
        node.role = Role::from_name(mapped);
    }
    for child in &mut node.children {
        if let StructChild::Node(n) = child {
            resolve_roles(n, map);
        }
    }
}

/// Count structure elements by role, for quick checks.
pub fn role_counts(doc: &Document) -> Vec<(String, u32)> {
    let Some(tree) = read_structure(doc) else {
        return Vec::new();
    };
    fn walk(n: &StructNode, out: &mut Vec<(String, u32)>) {
        let name = n.role.name().to_string();
        if let Some(slot) = out.iter_mut().find(|(k, _)| *k == name) {
            slot.1 += 1;
        } else {
            out.push((name, 1));
        }
        for c in &n.children {
            if let StructChild::Node(n) = c {
                walk(n, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(&tree.root, &mut out);
    out
}

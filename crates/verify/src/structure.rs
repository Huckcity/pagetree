//! Structure tree, ParentTree and RoleMap checks (ISO 14289-1 7.1, 7.2, 7.3, 7.5, 7.9).

use crate::content::ContentFacts;
use crate::{add, array_of, dict_of, int_of, name_of, text_of, warn};
use pagetree_core::report::Finding;
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::object::{Dict, Object};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Standard structure types from ISO 32000-1:2008, 14.8.4 (Tables 333 and 340).
const STANDARD_ROLES: &[&str] = &[
    "Document",
    "Part",
    "Art",
    "Sect",
    "Div",
    "BlockQuote",
    "Caption",
    "TOC",
    "TOCI",
    "Index",
    "NonStruct",
    "Private",
    "H",
    "H1",
    "H2",
    "H3",
    "H4",
    "H5",
    "H6",
    "P",
    "L",
    "LI",
    "Lbl",
    "LBody",
    "Table",
    "TR",
    "TH",
    "TD",
    "THead",
    "TBody",
    "TFoot",
    "Span",
    "Quote",
    "Note",
    "Reference",
    "BibEntry",
    "Code",
    "Link",
    "Annot",
    "Ruby",
    "RB",
    "RT",
    "RP",
    "Warichu",
    "WT",
    "WP",
    "Figure",
    "Formula",
    "Form",
];

pub(crate) fn is_standard(role: &str) -> bool {
    STANDARD_ROLES.contains(&role)
}

/// RFC 3066 Language-Tag, as required by ISO 14289-1 7.2.
pub(crate) fn valid_lang_tag(tag: &str) -> bool {
    if tag.is_empty() || !tag.is_ascii() {
        return false;
    }
    let mut parts = tag.split('-');
    let Some(first) = parts.next() else {
        return false;
    };
    if first.is_empty() || first.len() > 8 || !first.bytes().all(|b| b.is_ascii_alphabetic()) {
        return false;
    }
    parts.all(|p| !p.is_empty() && p.len() <= 8 && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// `/StructTreeRoot /ParentTree`, flattened to its leaf entries.
pub(crate) struct ParentTree<'a> {
    doc: &'a Document,
    entries: BTreeMap<i64, &'a Object>,
}

impl<'a> ParentTree<'a> {
    pub(crate) fn load(doc: &'a Document, root: &'a Dict) -> Option<Self> {
        let tree = dict_of(doc, root.get("ParentTree")?)?;
        let mut entries = BTreeMap::new();
        collect_parent_tree(doc, tree, &mut entries, 0);
        Some(Self { doc, entries })
    }

    fn entry(&self, key: i64) -> Option<&'a Object> {
        self.entries.get(&key).copied()
    }

    /// The structure element an annotation's /StructParent points at.
    pub(crate) fn single_elem(&self, key: i64) -> Option<&'a Dict> {
        let v = self.entry(key)?;
        let r = self.doc.resolve(v);
        if let Some(d) = r.as_dict() {
            return is_struct_dict(d).then_some(d);
        }
        if let Some(items) = r.as_array() {
            for it in items {
                if let Some(d) = self.doc.resolve(it).as_dict()
                    && is_struct_dict(d)
                {
                    return Some(d);
                }
            }
        }
        None
    }

    /// The structure element at `mcid` in a page or form's ParentTree array.
    pub(crate) fn elem_at(&self, key: i64, mcid: u32) -> Option<&'a Dict> {
        let v = self.entry(key)?;
        let r = self.doc.resolve(v);
        match r {
            Object::Array(items) => {
                let d = self.doc.resolve(items.get(mcid as usize)?).as_dict()?;
                is_struct_dict(d).then_some(d)
            }
            _ => self.single_elem(key),
        }
    }
}

fn collect_parent_tree<'a>(
    doc: &'a Document,
    node: &'a Dict,
    out: &mut BTreeMap<i64, &'a Object>,
    depth: usize,
) {
    if depth > 16 {
        return;
    }
    if let Some(nums) = node
        .get("Nums")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
    {
        let mut i = 0usize;
        while i + 1 < nums.len() {
            if let Some(key) = int_of(doc, &nums[i]) {
                out.insert(key, &nums[i + 1]);
            }
            i += 2;
        }
    }
    if let Some(kids) = node
        .get("Kids")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
    {
        for kid in kids {
            if let Some(d) = doc.resolve(kid).as_dict() {
                collect_parent_tree(doc, d, out, depth + 1);
            }
        }
    }
}

fn is_struct_dict(d: &Dict) -> bool {
    d.name("S").is_some() || d.name("Type") == Some(b"StructElem") || d.has("P") || d.has("K")
}

fn name_bytes(doc: &Document, d: &Dict, key: &str) -> Option<String> {
    d.get(key).and_then(|o| name_of(doc, o))
}

fn txt(doc: &Document, d: &Dict, key: &str) -> Option<String> {
    d.get(key).and_then(|o| text_of(doc, o))
}

struct Elem<'a> {
    dict: &'a Dict,
    raw_role: String,
    role: String,
    parent: Option<usize>,
    has_s: bool,
    has_p: bool,
    alt: Option<String>,
    actual_text: Option<String>,
    id: Option<String>,
    lang: Option<String>,
    mcids: Vec<u32>,
    kid_roles: Vec<String>,
    kid_indices: Vec<usize>,
}

struct Walker<'a> {
    doc: &'a Document,
    roles: &'a BTreeMap<String, String>,
    elems: Vec<Elem<'a>>,
    root_kids: Vec<usize>,
    seen: HashSet<u32>,
}

pub(crate) fn load_role_map(doc: &Document, root: &Dict) -> BTreeMap<String, String> {
    let mut roles = BTreeMap::new();
    if let Some(rm) = root
        .get("RoleMap")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    {
        for (k, v) in rm.iter() {
            let key = String::from_utf8_lossy(k).into_owned();
            if let Some(val) = name_of(doc, v) {
                roles.insert(key, val);
            }
        }
    }
    roles
}

pub(crate) fn resolve_role(roles: &BTreeMap<String, String>, raw: &str) -> (String, bool) {
    let mut cur = raw.to_string();
    let mut seen = BTreeSet::new();
    for _ in 0..32 {
        if is_standard(&cur) {
            return (cur, true);
        }
        if !seen.insert(cur.clone()) {
            return (cur, false);
        }
        match roles.get(&cur) {
            Some(next) => cur = next.clone(),
            None => return (cur, false),
        }
    }
    (cur, false)
}

impl<'a> Walker<'a> {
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
        // MCRs are leaves; OBJRs point at annotations.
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
            return;
        }
        if !is_struct_dict(d) {
            // Still descend: malformed producers wrap kid elements in anonymous dictionaries.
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
        let raw_role = name_bytes(self.doc, d, "S").unwrap_or_default();
        let has_s = !raw_role.is_empty();
        if !has_s && d.name("Type") != Some(b"StructElem") && !d.has("P") && !d.has("K") {
            return;
        }
        let (role, _) = resolve_role(self.roles, &raw_role);
        let idx = self.elems.len();
        self.elems.push(Elem {
            dict: d,
            raw_role: raw_role.clone(),
            role,
            parent,
            has_s,
            has_p: d.has("P"),
            alt: txt(self.doc, d, "Alt"),
            actual_text: txt(self.doc, d, "ActualText"),
            id: txt(self.doc, d, "ID"),
            lang: txt(self.doc, d, "Lang"),
            mcids: Vec::new(),
            kid_roles: Vec::new(),
            kid_indices: Vec::new(),
        });
        match parent {
            Some(p) => self.elems[p].kid_indices.push(idx),
            None => self.root_kids.push(idx),
        }
        if let Some(k) = d.get("K") {
            self.walk_k(k, Some(idx), Some(idx), depth + 1);
        }
        // Snapshot the child roles so parent/child constraints can be checked later.
        let mut kid_roles = Vec::new();
        if let Some(k) = d.get("K") {
            self.collect_kid_roles(k, &mut kid_roles, 0);
        }
        self.elems[idx].kid_roles = kid_roles;
    }

    fn collect_kid_roles(&self, k: &'a Object, out: &mut Vec<String>, depth: usize) {
        if depth > 8 {
            return;
        }
        match k {
            Object::Array(items) => {
                for it in items {
                    self.collect_kid_roles(it, out, depth + 1);
                }
            }
            Object::Ref(r) => {
                if let Some(d) = self.doc.get(*r).and_then(|o| o.as_dict())
                    && is_struct_dict(d)
                    && d.name("Type") != Some(b"MCR")
                    && d.name("Type") != Some(b"OBJR")
                {
                    let raw = name_bytes(self.doc, d, "S").unwrap_or_default();
                    out.push(resolve_role(self.roles, &raw).0);
                }
            }
            Object::Dict(d)
                if is_struct_dict(d)
                    && d.name("Type") != Some(b"MCR")
                    && d.name("Type") != Some(b"OBJR") =>
            {
                let raw = name_bytes(self.doc, d, "S").unwrap_or_default();
                out.push(resolve_role(self.roles, &raw).0);
            }
            _ => {}
        }
    }
}

pub(crate) fn attr_dicts<'a>(doc: &'a Document, d: &'a Dict) -> Vec<&'a Dict> {
    let mut out = Vec::new();
    let Some(a) = d.get("A").map(|o| doc.resolve(o)) else {
        return out;
    };
    if let Some(ad) = a.as_dict() {
        out.push(ad);
    } else if let Some(items) = a.as_array() {
        for it in items {
            if let Some(ad) = doc.resolve(it).as_dict() {
                out.push(ad);
            }
        }
    }
    out
}

pub(crate) fn class_attr_dicts<'a>(
    doc: &'a Document,
    d: &'a Dict,
    class_map: Option<&'a Dict>,
) -> Vec<&'a Dict> {
    let mut out = attr_dicts(doc, d);
    let Some(cm) = class_map else {
        return out;
    };
    let Some(c) = d.get("C").map(|o| doc.resolve(o)) else {
        return out;
    };
    let mut push_class = |name: &[u8]| {
        let Ok(s) = std::str::from_utf8(name) else {
            return;
        };
        let Some(entry) = cm.get(s).map(|o| doc.resolve(o)) else {
            return;
        };
        if let Some(ad) = entry.as_dict() {
            out.push(ad);
        } else if let Some(items) = entry.as_array() {
            for it in items {
                if let Some(ad) = doc.resolve(it).as_dict() {
                    out.push(ad);
                }
            }
        }
    };
    if let Some(n) = c.as_name() {
        push_class(n);
    } else if let Some(items) = c.as_array() {
        for it in items {
            if let Some(n) = doc.resolve(it).as_name() {
                push_class(n);
            }
        }
    }
    out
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

/// Check that all rows of a Table span the same number of columns (taking ColSpan and RowSpan
/// into account), matching ISO 14289-1 7.2.
fn table_columns_consistent(
    doc: &Document,
    elems: &[Elem<'_>],
    table_idx: usize,
    class_map: Option<&Dict>,
) -> bool {
    let mut rows: Vec<usize> = Vec::new();
    for &kid in &elems[table_idx].kid_indices {
        match elems[kid].role.as_str() {
            "TR" => rows.push(kid),
            "THead" | "TBody" | "TFoot" => {
                for &gk in &elems[kid].kid_indices {
                    if elems[gk].role == "TR" {
                        rows.push(gk);
                    }
                }
            }
            _ => {}
        }
    }
    if rows.len() < 2 {
        return true;
    }
    let mut extra = vec![0usize; rows.len()];
    let mut expected: Option<usize> = None;
    for (r, &row_idx) in rows.iter().enumerate() {
        // A row with no cells spans no columns, even where cells above reach into it with
        // RowSpan: veraPDF counts such a row as 0 for 7.2-43, and so do we.
        let has_cells = elems[row_idx]
            .kid_indices
            .iter()
            .any(|&k| matches!(elems[k].role.as_str(), "TH" | "TD"));
        let mut cols = if has_cells { extra[r] } else { 0 };
        for &cell_idx in &elems[row_idx].kid_indices {
            if !matches!(elems[cell_idx].role.as_str(), "TH" | "TD") {
                continue;
            }
            let cs = table_span(doc, elems[cell_idx].dict, class_map, "ColSpan");
            let rs = table_span(doc, elems[cell_idx].dict, class_map, "RowSpan");
            cols += cs;
            for dr in 1..rs {
                if r + dr < rows.len() {
                    extra[r + dr] += cs;
                }
            }
        }
        match expected {
            None => expected = Some(cols),
            Some(e) if e != cols => return false,
            _ => {}
        }
    }
    true
}

fn scope_of(doc: &Document, d: &Dict) -> Option<String> {
    for a in attr_dicts(doc, d) {
        if let Some(s) = a.get("Scope").and_then(|o| name_of(doc, o)) {
            return Some(s);
        }
    }
    None
}

fn headers_present(doc: &Document, d: &Dict) -> bool {
    fn nonempty_array(doc: &Document, o: &Object) -> bool {
        array_of(doc, o).is_some_and(|items| {
            items
                .iter()
                .any(|it| doc.resolve(it).as_string().is_some_and(|s| !s.is_empty()))
        })
    }
    if d.get("Headers").is_some_and(|o| nonempty_array(doc, o)) {
        return true;
    }
    attr_dicts(doc, d)
        .iter()
        .any(|a| a.get("Headers").is_some_and(|o| nonempty_array(doc, o)))
}

pub(crate) fn elem_has_mcid(doc: &Document, d: &Dict, want: u32) -> bool {
    let Some(k) = d.get("K") else {
        return false;
    };
    fn scan(doc: &Document, o: &Object, want: u32, depth: usize) -> bool {
        if depth > 8 {
            return false;
        }
        match doc.resolve(o) {
            Object::Int(i) => *i >= 0 && *i as u64 == want as u64,
            Object::Array(items) => items.iter().any(|it| scan(doc, it, want, depth + 1)),
            Object::Dict(d) => {
                if d.name("Type") == Some(b"MCR") {
                    return d.get("MCID").and_then(|o| int_of(doc, o)) == Some(want as i64);
                }
                if d.name("S").is_some() {
                    return false;
                }
                d.get("K").is_some_and(|k| scan(doc, k, want, depth + 1))
            }
            _ => false,
        }
    }
    scan(doc, k, want, 0)
}

/// True when the document has outline entries and none of them determines a language.
pub(crate) fn outline_language_missing(doc: &Document) -> bool {
    fn walk(
        doc: &Document,
        o: &Object,
        inherited: Option<String>,
        depth: usize,
        seen: &mut HashSet<u32>,
    ) -> bool {
        if depth > 32 {
            return false;
        }
        let mut cur = o;
        for _ in 0..64 {
            let Some(d) = doc.resolve(cur).as_dict() else {
                return false;
            };
            if let Some(r) = cur.as_ref()
                && !seen.insert(r)
            {
                return false;
            }
            let own = d.get("Lang").and_then(|l| text_of(doc, l));
            let lang = own
                .as_deref()
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .or_else(|| inherited.clone());
            if lang.as_deref().is_none_or(|s| !valid_lang_tag(s)) {
                return true;
            }
            if let Some(first) = d.get("First")
                && walk(
                    doc,
                    first,
                    Some(lang.clone().unwrap_or_default()),
                    depth + 1,
                    seen,
                )
            {
                return true;
            }
            match d.get("Next") {
                Some(next) => cur = next,
                None => break,
            }
        }
        false
    }

    let Some(outlines) = doc
        .catalog()
        .get("Outlines")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    else {
        return false;
    };
    let Some(first) = outlines.get("First") else {
        return false;
    };
    let mut seen = HashSet::new();
    walk(doc, first, None, 0, &mut seen)
}

pub(crate) fn check(
    doc: &Document,
    root: &Dict,
    facts: &ContentFacts,
    out: &mut Vec<Finding>,
    checks: &mut u32,
) {
    *checks += 6;
    let roles = load_role_map(doc, root);
    let class_map = root
        .get("ClassMap")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict());

    // RoleMap cycles and remapping of standard types.
    for key in roles.keys() {
        let mut cur = key.clone();
        let mut seen = BTreeSet::new();
        loop {
            if !seen.insert(cur.clone()) {
                *checks += 1;
                add(
                    out,
                    "ua-rolemap-cycle",
                    "ISO 14289-1 7.1",
                    format!("RoleMap mapping starting at {key:?} is circular"),
                    false,
                );
                break;
            }
            match roles.get(&cur) {
                Some(next) => cur = next.clone(),
                None => break,
            }
        }
        if is_standard(key) {
            *checks += 1;
            add(
                out,
                "ua-rolemap-standard",
                "ISO 14289-1 7.1",
                format!("standard structure type {key:?} is remapped in /RoleMap"),
                false,
            );
        }
    }

    let mut walker = Walker {
        doc,
        roles: &roles,
        elems: Vec::new(),
        root_kids: Vec::new(),
        seen: HashSet::new(),
    };
    if let Some(k) = root.get("K") {
        walker.walk_k(k, None, None, 0);
    }
    let elems = walker.elems;
    let root_kids = walker.root_kids;

    // 7.1.5: every non-standard structure type must terminate at a standard one.
    let mut checked_roles = BTreeSet::new();
    for e in &elems {
        if !e.has_s || is_standard(&e.raw_role) || !checked_roles.insert(e.raw_role.clone()) {
            continue;
        }
        let (resolved, ok) = resolve_role(&roles, &e.raw_role);
        if !ok {
            *checks += 1;
            add(
                out,
                "ua-rolemap-target",
                "ISO 14289-1 7.1",
                format!(
                    "non-standard structure type {:?} does not map to a standard type (ended at {resolved:?})",
                    e.raw_role
                ),
                false,
            );
        }
    }
    for key in roles.keys() {
        if !checked_roles.insert(key.clone()) {
            continue;
        }
        if !is_standard(key) {
            let (resolved, ok) = resolve_role(&roles, key);
            if !ok {
                *checks += 1;
                add(
                    out,
                    "ua-rolemap-target",
                    "ISO 14289-1 7.1",
                    format!(
                        "RoleMap key {key:?} does not terminate at a standard type (ended at {resolved:?})"
                    ),
                    false,
                );
            }
        }
    }

    // Per-element structure checks.
    let mut missing_s = 0u32;
    let mut missing_p = 0u32;
    let mut bad_lang = 0u32;
    for e in &elems {
        if !e.has_s {
            missing_s += 1;
        }
        if !e.has_p {
            missing_p += 1;
        }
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
    }
    if missing_s > 0 {
        add(
            out,
            "ua-struct-elem-s",
            "ISO 14289-1 7.1",
            format!("{missing_s} structure element(s) have no /S"),
            true,
        );
    }
    if missing_p > 0 {
        add(
            out,
            "ua-struct-elem-p",
            "ISO 14289-1 7.1",
            format!("{missing_p} structure element(s) have no /P"),
            true,
        );
    }
    if bad_lang > 0 {
        add(
            out,
            "ua-lang-valid",
            "ISO 14289-1 7.2",
            format!("{bad_lang} structure element language(s) are not RFC 3066 tags"),
            true,
        );
    }

    // 7.1.4: the structure tree must not declare unresolved content.
    if root
        .get("Suspects")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_bool())
        == Some(true)
    {
        add(
            out,
            "ua-suspects",
            "ISO 14289-1 7.1",
            "/StructTreeRoot /Suspects is true",
            false,
        );
    }

    // 7.15: dynamic XFA forms are not allowed; static XFA is.
    if doc
        .catalog()
        .get("AcroForm")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("XFA"))
        .is_some_and(|x| xfa_is_dynamic(doc, x))
    {
        add(
            out,
            "ua-xfa",
            "ISO 14289-1 7.15",
            "AcroForm contains a dynamic XFA form (dynamicRender is required)",
            false,
        );
    }

    // 7.2: parent/child constraints for tables, lists and TOC entries.
    let mut bad_table = 0u32;
    let mut bad_table_cols = 0u32;
    let mut bad_list = 0u32;
    let mut bad_toc = 0u32;
    let mut heading_levels: Vec<u8> = Vec::new();
    let mut uses_h = false;
    let mut multi_h_nodes = 0u32;
    let mut formula_missing = 0u32;
    if root_kids.iter().filter(|&&i| elems[i].role == "H").count() > 1 {
        multi_h_nodes += 1;
    }
    for (idx, e) in elems.iter().enumerate() {
        if e.kid_roles.iter().filter(|r| r.as_str() == "H").count() > 1 {
            multi_h_nodes += 1;
        }
        let parent_role = e.parent.and_then(|p| elems.get(p)).map(|p| p.role.as_str());
        match e.role.as_str() {
            "H" => uses_h = true,
            "TR" => {
                if !matches!(parent_role, Some("Table" | "THead" | "TBody" | "TFoot"))
                    || e.kid_roles
                        .iter()
                        .any(|r| !matches!(r.as_str(), "TH" | "TD"))
                {
                    bad_table += 1;
                }
            }
            "THead" | "TBody" | "TFoot" => {
                if parent_role != Some("Table") || e.kid_roles.iter().any(|r| r != "TR") {
                    bad_table += 1;
                }
            }
            "TH" | "TD" => {
                if parent_role != Some("TR") {
                    bad_table += 1;
                }
            }
            "Table" => {
                let heads = e.kid_roles.iter().filter(|r| *r == "THead").count();
                let foots = e.kid_roles.iter().filter(|r| *r == "TFoot").count();
                let bodies = e.kid_roles.iter().filter(|r| *r == "TBody").count();
                let allowed = e
                    .kid_roles
                    .iter()
                    .all(|r| matches!(r.as_str(), "TR" | "THead" | "TBody" | "TFoot" | "Caption"));
                let captions: Vec<usize> = e
                    .kid_roles
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.as_str() == "Caption")
                    .map(|(i, _)| i)
                    .collect();
                let caption_ok = captions.len() <= 1
                    && captions
                        .first()
                        .is_none_or(|i| *i == 0 || *i + 1 == e.kid_roles.len());
                if !allowed
                    || !caption_ok
                    || heads > 1
                    || foots > 1
                    || ((heads > 0 || foots > 0) && bodies == 0)
                {
                    bad_table += 1;
                }
                if !table_columns_consistent(doc, &elems, idx, class_map) {
                    bad_table_cols += 1;
                }
            }
            "LI" => {
                if parent_role != Some("L") {
                    bad_list += 1;
                }
                if e.kid_roles
                    .iter()
                    .any(|r| !matches!(r.as_str(), "Lbl" | "LBody"))
                {
                    bad_list += 1;
                }
            }
            "LBody" => {
                if parent_role != Some("LI") {
                    bad_list += 1;
                }
            }
            "L" => {
                let mut seen_li = false;
                for role in &e.kid_roles {
                    match role.as_str() {
                        "Caption" if !seen_li => {}
                        "LI" | "L" => seen_li = seen_li || role == "LI",
                        _ => bad_list += 1,
                    }
                }
            }
            "TOCI" => {
                if parent_role != Some("TOC") {
                    bad_toc += 1;
                }
            }
            "TOC" => {
                let mut seen_toci = false;
                for role in &e.kid_roles {
                    match role.as_str() {
                        "Caption" if !seen_toci => {}
                        "TOCI" => seen_toci = true,
                        "TOC" => {}
                        _ => bad_toc += 1,
                    }
                }
            }
            "Formula" => {
                let described = e.alt.as_deref().is_some_and(|a| !a.trim().is_empty())
                    || e.actual_text.is_some();
                if !described {
                    formula_missing += 1;
                }
            }
            _ => {}
        }
        if let Some(level) = match e.role.as_str() {
            "H1" => Some(1),
            "H2" => Some(2),
            "H3" => Some(3),
            "H4" => Some(4),
            "H5" => Some(5),
            "H6" => Some(6),
            _ => None,
        } {
            heading_levels.push(level);
        }
    }
    if bad_table > 0 {
        add(
            out,
            "ua-table-structure",
            "ISO 14289-1 7.2",
            format!("{bad_table} table structure element(s) violate the Table/TR/TH/TD hierarchy"),
            false,
        );
    }
    if bad_table_cols > 0 {
        add(
            out,
            "ua-table-columns",
            "ISO 14289-1 7.2",
            format!("{bad_table_cols} table(s) have rows spanning different numbers of columns"),
            false,
        );
    }
    if multi_h_nodes > 0 {
        add(
            out,
            "ua-heading-h-multiple",
            "ISO 14289-1 7.4.4",
            format!("{multi_h_nodes} structure node(s) contain more than one child H heading"),
            false,
        );
    }
    if uses_h && !heading_levels.is_empty() {
        add(
            out,
            "ua-heading-mixed",
            "ISO 14289-1 7.4.4",
            "document mixes unnumbered H headings with numbered H1-H6 headings",
            false,
        );
    }
    if bad_list > 0 {
        add(
            out,
            "ua-list-structure",
            "ISO 14289-1 7.2",
            format!("{bad_list} list structure element(s) violate the L/LI/LBody hierarchy"),
            false,
        );
    }
    if bad_toc > 0 {
        add(
            out,
            "ua-toc-structure",
            "ISO 14289-1 7.2",
            format!("{bad_toc} TOC/TOCI element(s) violate the TOC hierarchy"),
            false,
        );
    }
    if formula_missing > 0 {
        add(
            out,
            "ua-formula-alt",
            "ISO 14289-1 7.7",
            format!("{formula_missing} Formula element(s) without /Alt or /ActualText"),
            true,
        );
    }
    let mut bad_headings = 0u32;
    let mut previous = 0u8;
    for (i, level) in heading_levels.iter().copied().enumerate() {
        if (i == 0 && level != 1) || (i > 0 && level > previous.saturating_add(1)) {
            bad_headings += 1;
        }
        previous = level;
    }
    if bad_headings > 0 {
        add(
            out,
            "ua-heading-order",
            "ISO 14289-1 7.4",
            format!("{bad_headings} heading(s) start below H1 or skip a heading level"),
            false,
        );
    }

    // 7.3: figures need alternative text.
    let mut fig_missing = 0u32;
    // 7.5.1: TH scope when headers/ids do not determine the table structure.
    let mut scope_missing = 0u32;
    // 7.9.1/7.9.2: notes need non-empty, unique IDs.
    let mut note_missing = 0u32;
    let mut note_ids: BTreeSet<String> = BTreeSet::new();
    let mut note_dups = 0u32;
    // A table whose headers are related through IDs and Headers attributes does not need Scope.
    let table_determinable = elems
        .iter()
        .any(|e| e.role == "TH" && e.id.as_deref().is_some_and(|s| !s.trim().is_empty()))
        && elems
            .iter()
            .any(|e| matches!(e.role.as_str(), "TH" | "TD") && headers_present(doc, e.dict));
    for e in &elems {
        match e.role.as_str() {
            "Figure" => {
                let alt = e.alt.as_deref().is_some_and(|a| !a.trim().is_empty())
                    || e.actual_text.is_some();
                if !alt {
                    fig_missing += 1;
                }
            }
            "TH" => {
                let headers = e
                    .dict
                    .get("Headers")
                    .map(|o| array_of(doc, o).is_some_and(|a| !a.is_empty()))
                    .unwrap_or(false);
                let has_id = e.id.as_deref().is_some_and(|s| !s.trim().is_empty());
                if !table_determinable && !headers && !has_id {
                    let ok = scope_of(doc, e.dict)
                        .is_some_and(|s| matches!(s.as_str(), "Row" | "Column" | "Both"));
                    if !ok {
                        scope_missing += 1;
                    }
                }
            }
            "Note" => {
                let id = e.id.as_deref().map(str::trim).filter(|s| !s.is_empty());
                match id {
                    None => note_missing += 1,
                    Some(id) => {
                        if !note_ids.insert(id.to_string()) {
                            note_dups += 1;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if fig_missing > 0 {
        add(
            out,
            "ua-figure-alt",
            "ISO 14289-1 7.3",
            format!("{fig_missing} figure(s) without /Alt"),
            true,
        );
    }
    if scope_missing > 0 {
        add(
            out,
            "ua-table-scope",
            "ISO 14289-1 7.5.1",
            format!("{scope_missing} table header cell(s) without a valid /Scope"),
            false,
        );
    }
    if note_missing > 0 {
        add(
            out,
            "ua-note-id",
            "ISO 14289-1 7.9",
            format!("{note_missing} Note element(s) without a non-empty /ID"),
            false,
        );
    }
    if note_dups > 0 {
        add(
            out,
            "ua-note-id-unique",
            "ISO 14289-1 7.9",
            format!("{note_dups} duplicate Note /ID value(s)"),
            false,
        );
    }

    // 7.1: empty text elements are a warning, not a conformance failure.
    let mut empty = 0u32;
    for e in &elems {
        let textless = matches!(
            e.role.as_str(),
            "P" | "H1" | "H2" | "H3" | "H4" | "H5" | "H6" | "LI" | "LBody"
        );
        if textless && e.mcids.is_empty() && e.kid_roles.is_empty() {
            empty += 1;
        }
    }
    if empty > 0 {
        warn(
            out,
            "ua-empty-elem",
            "ISO 14289-1 7.1",
            format!("{empty} text element(s) with no content"),
            true,
        );
    }

    // 7.1: ParentTree exists and every MCID resolves through it.
    let parent_tree = ParentTree::load(doc, root);
    *checks += 1;
    if parent_tree.is_none() {
        add(
            out,
            "ua-parenttree",
            "ISO 14289-1 7.1",
            "/StructTreeRoot has no usable /ParentTree",
            true,
        );
    }
    let mut pages_missing_sp = Vec::new();
    let mut unresolved: Vec<String> = Vec::new();
    for page in &facts.pages {
        if page.mcids.is_empty() {
            continue;
        }
        let Some(key) = page.struct_parents else {
            pages_missing_sp.push(page.index);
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
    if !pages_missing_sp.is_empty() {
        add(
            out,
            "ua-structparents",
            "ISO 14289-1 7.1",
            format!("pages with tagged content but no /StructParents: {pages_missing_sp:?}"),
            true,
        );
    }
    for form in &facts.forms {
        if form.mcids.is_empty() {
            continue;
        }
        let Some(key) = form.struct_parents else {
            unresolved.push(format!(
                "Form XObject {}: tagged content but no /StructParents",
                form.object
            ));
            continue;
        };
        let Some(pt) = &parent_tree else {
            continue;
        };
        let mut bad = Vec::new();
        for mcid in &form.mcids {
            match pt.elem_at(key, *mcid) {
                Some(d) if elem_has_mcid(doc, d, *mcid) => {}
                _ => bad.push(*mcid),
            }
        }
        if !bad.is_empty() {
            unresolved.push(format!(
                "Form XObject {}: MCIDs {bad:?} do not resolve",
                form.object
            ));
        }
    }
    if !unresolved.is_empty() {
        add(
            out,
            "ua-mcid-resolve",
            "ISO 14289-1 7.1",
            format!(
                "{} tagged container(s) have MCIDs absent from /ParentTree: {}",
                unresolved.len(),
                unresolved.join("; ")
            ),
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::valid_lang_tag;

    #[test]
    fn rfc3066_language_tags() {
        for ok in [
            "en",
            "en-US",
            "pt-PT",
            "p",
            "portugue",
            "nl-1234abcd",
            "zh-Hant-TW",
        ] {
            assert!(valid_lang_tag(ok), "{ok}");
        }
        for bad in [
            "",
            "portugues-pt",
            "1-pt",
            "-pt",
            "nl-1234abcde",
            "пт-PT",
            "en--US",
            "en-",
        ] {
            assert!(!valid_lang_tag(bad), "{bad}");
        }
    }
}

/// Whether an `/XFA` entry describes a dynamic form: its config packet sets
/// `<dynamicRender>required</dynamicRender>` (the property veraPDF tests for 7.15). The entry is a
/// stream holding the whole XDP, or an array of packet-name / stream pairs.
pub(crate) fn xfa_is_dynamic(doc: &Document, xfa: &Object) -> bool {
    let mut xdp = Vec::new();
    match doc.resolve(xfa) {
        Object::Stream(s) => {
            xdp.extend(pagetree_pdfobj::filters::decode_full(s).unwrap_or_default())
        }
        Object::Array(items) => {
            for item in items {
                if let Some(s) = doc.resolve(item).as_stream() {
                    xdp.extend(pagetree_pdfobj::filters::decode_full(s).unwrap_or_default());
                }
            }
        }
        _ => {}
    }
    dynamic_render_value(&xdp).is_some_and(|v| v == b"required")
}

fn dynamic_render_value(xdp: &[u8]) -> Option<&[u8]> {
    let tag = b"<dynamicRender";
    let start = xdp.windows(tag.len()).position(|w| w == tag)? + tag.len();
    let rest = &xdp[start..];
    // `<dynamicRender>` or `<dynamicRender attr="…">`, but not `<dynamicRenderX>` or `<dynamicRender/>`.
    if !matches!(rest.first(), Some(b'>' | b' ' | b'\t' | b'\r' | b'\n')) {
        return None;
    }
    let open_end = rest.iter().position(|&b| b == b'>')?;
    if rest[..open_end].ends_with(b"/") {
        return None;
    }
    let body = &rest[open_end + 1..];
    let close = body.iter().position(|&b| b == b'<')?;
    Some(body[..close].trim_ascii())
}

#[cfg(test)]
mod xfa_tests {
    use super::dynamic_render_value;

    #[test]
    fn reads_the_dynamic_render_setting() {
        let cfg = b"<config><acrobat><acroForm><dynamicRender>\n required </dynamicRender></acroForm></acrobat></config>";
        assert_eq!(dynamic_render_value(cfg), Some(&b"required"[..]));
        assert_eq!(
            dynamic_render_value(b"<dynamicRender>forbidden</dynamicRender>"),
            Some(&b"forbidden"[..])
        );
        assert_eq!(dynamic_render_value(b"<dynamicRender/>"), None);
        assert_eq!(dynamic_render_value(b"<config><present/></config>"), None);
    }
}

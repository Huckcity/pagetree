//! Page and Form XObject content: marked-content nesting, tagging coverage, and MCIDs.

use crate::{add_at, int_of};
use pagetree_core::report::Finding;
use pagetree_pdfobj::content::{self, Op};
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::filters;
use pagetree_pdfobj::object::{Dict, Object};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default)]
pub(crate) struct FontUsage {
    /// Raw byte strings shown with text rendering mode != 3 (visible).
    pub rendered: BTreeSet<Vec<u8>>,
    /// Raw byte strings shown with text rendering mode == 3 (invisible).
    pub invisible: BTreeSet<Vec<u8>>,
}

impl FontUsage {
    pub fn all_strings(&self) -> impl Iterator<Item = &Vec<u8>> {
        self.rendered.iter().chain(self.invisible.iter())
    }
}

#[derive(Debug, Default)]
pub(crate) struct ContentFacts {
    pub pages: Vec<PageFacts>,
    pub forms: Vec<FormFacts>,
    pub used_fonts: BTreeSet<u32>,
    pub font_usage: BTreeMap<u32, FontUsage>,
}

#[derive(Debug, Default)]
pub(crate) struct PageFacts {
    pub index: u32,
    pub struct_parents: Option<i64>,
    pub mcids: Vec<u32>,
}

#[derive(Debug, Default)]
pub(crate) struct FormFacts {
    pub object: u32,
    pub struct_parents: Option<i64>,
    pub mcids: Vec<u32>,
    pub uses: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    Artifact,
    Tagged,
    Other,
}

struct Walk<'a> {
    doc: &'a Document,
    out: &'a mut Vec<Finding>,
    page_index: Option<u32>,
    page_obj: Option<u32>,
    mcids: Vec<u32>,
    untagged: u32,
    artifact_in_tagged: u32,
    tagged_in_artifact: u32,
    used_fonts: BTreeSet<u32>,
    font_usage: BTreeMap<u32, FontUsage>,
    /// Form XObjects already analyzed in this walk path (cycles).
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

impl<'a> Walk<'a> {
    fn finding(&mut self, rule: &'static str, clause: &'static str, msg: String) {
        add_at(
            self.out,
            rule,
            clause,
            msg,
            true,
            self.page_index,
            self.page_obj,
        );
    }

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
                let tagged = if artifact {
                    false
                } else if op.op == b"BDC" {
                    op.args
                        .get(1)
                        .and_then(|o| props(self.doc, resources, o))
                        .is_some_and(|d| {
                            int_of(doc, d.get("MCID").unwrap_or(&Object::Null)).is_some()
                        })
                } else {
                    false
                };
                let mark = if artifact {
                    Mark::Artifact
                } else if tagged {
                    Mark::Tagged
                } else {
                    Mark::Other
                };
                if mark == Mark::Artifact && stack.contains(&Mark::Tagged) {
                    self.artifact_in_tagged += 1;
                }
                if mark == Mark::Tagged && stack.contains(&Mark::Artifact) {
                    self.tagged_in_artifact += 1;
                }
                if tagged
                    && let Some(mcid) = op
                        .args
                        .get(1)
                        .and_then(|o| props(self.doc, resources, o))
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

    fn item(&mut self, stack: &[Mark], current_font: Option<u32>, text: bool) {
        let marked = stack.iter().any(|m| *m != Mark::Other);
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

    fn walk(&mut self, data: &[u8], resources: Option<&Dict>, depth: usize, allow_untagged: bool) {
        if depth > 16 || data.is_empty() {
            return;
        }
        let ops = content::parse(data);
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
                    self.item(&stack, current_font, true);
                    self.record_text(op, current_font, render_mode);
                }
                b"BI" => {
                    self.item(&stack, current_font, false);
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
                        self.item(&stack, current_font, false);
                    } else if subtype == Some(b"Form") {
                        // A form's content inherits the marked-content context of its invocation
                        // (ISO 32000-1 14.6), so its unmarked items count only when the `Do`
                        // itself is unmarked.
                        let invoked_marked = stack.iter().any(|m| *m != Mark::Other);
                        if depth < 16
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
                            let before = self.untagged;
                            self.walk_form(r, stream, resources2, depth + 1);
                            if invoked_marked {
                                self.untagged = before;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if !allow_untagged && self.untagged > 0 {
            let n = self.untagged;
            self.untagged = 0;
            self.finding(
                "ua-content-tagged",
                "ISO 14289-1 7.1",
                format!("{n} page content item(s) neither tagged nor marked as Artifact"),
            );
        }
    }

    fn walk_form(
        &mut self,
        obj: u32,
        stream: &pagetree_pdfobj::object::Stream,
        resources: Option<&Dict>,
        depth: usize,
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
        let saved_page = self.page_index;
        let saved_obj = self.page_obj;
        // Form content is not reported as page-level untagged content here: an artifact invocation
        // legitimately carries untagged form contents.
        self.walk(&data, resources, depth, true);
        let mcids: Vec<u32> = self.mcids[before..].to_vec();
        self.mcids.truncate(before);
        self.page_index = saved_page;
        self.page_obj = saved_obj;
        if let Some(f) = self.forms.get_mut(&obj) {
            f.mcids.extend(mcids);
            f.mcids.sort_unstable();
            f.mcids.dedup();
        }
        self.form_path.remove(&obj);
    }
}

fn page_dict(doc: &Document, page: u32) -> Option<&Dict> {
    doc.get(page).and_then(|o| o.as_dict())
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

pub(crate) fn check(doc: &Document, out: &mut Vec<Finding>, checks: &mut u32) -> ContentFacts {
    let mut facts = ContentFacts::default();
    let mut forms: BTreeMap<u32, FormFacts> = BTreeMap::new();
    let pages = doc.pages();
    for (index, page_obj) in pages.iter().copied().enumerate() {
        let Some(dict) = page_dict(doc, page_obj) else {
            continue;
        };
        let resources = page_resources(doc, page_obj);
        let data = dict
            .get("Contents")
            .map(|c| content_bytes(doc, c))
            .unwrap_or_default();
        let mut walk = Walk {
            doc,
            out,
            page_index: Some(index as u32),
            page_obj: Some(page_obj),
            mcids: Vec::new(),
            untagged: 0,
            artifact_in_tagged: 0,
            tagged_in_artifact: 0,
            used_fonts: BTreeSet::new(),
            font_usage: BTreeMap::new(),
            form_path: BTreeSet::new(),
            forms: &mut forms,
        };
        walk.walk(&data, resources, 0, false);
        let artifact_in_tagged = walk.artifact_in_tagged;
        let tagged_in_artifact = walk.tagged_in_artifact;
        let used_fonts = std::mem::take(&mut walk.used_fonts);
        let font_usage = std::mem::take(&mut walk.font_usage);
        let mut mcids = std::mem::take(&mut walk.mcids);
        drop(walk);
        if artifact_in_tagged > 0 {
            add_at(
                out,
                "ua-artifact-in-tagged",
                "ISO 14289-1 7.1",
                format!("{artifact_in_tagged} Artifact sequence(s) nested inside tagged content"),
                true,
                Some(index as u32),
                Some(page_obj),
            );
        }
        if tagged_in_artifact > 0 {
            add_at(
                out,
                "ua-tagged-in-artifact",
                "ISO 14289-1 7.1",
                format!(
                    "{tagged_in_artifact} tagged content sequence(s) nested inside an Artifact"
                ),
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
    *checks += 2;
    for form in forms.into_values() {
        if form.uses > 1 && !form.mcids.is_empty() {
            add_at(
                out,
                "ua-form-reused",
                "ISO 14289-1 7.20.2",
                format!(
                    "Form XObject {} contains MCIDs and is referenced {} times",
                    form.object, form.uses
                ),
                false,
                None,
                Some(form.object),
            );
        }
        facts.forms.push(form);
    }
    facts
}

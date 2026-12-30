//! Repair with a person in the loop: the engine does what a machine can be sure of, lists what
//! needs a person, and writes that person's answers into the file.
//!
//! [`prepare`] never discards tags a publisher wrote unless asked to. [`apply`] takes the bytes
//! `prepare` returned, so object ids in its lists stay valid.

use crate::PdfDoc;
use pagetree_core::Error;
use pagetree_core::api::DocumentReader;
use pagetree_core::ir::{ImageBlock, Options, Rect, TextRun};
use pagetree_core::report::{Severity, ValidationReport};
use pagetree_pdfobj::document::{Document, LoadError};
use pagetree_pdfobj::edit;
use pagetree_pdfobj::filters;
use pagetree_pdfobj::fonts::{MissingFont, matching_only};
use pagetree_pdfobj::marks::{self, Place};
use pagetree_pdfobj::object::{Dict, Object, Stream};
use pagetree_pdfobj::text::decode_text_string;
use pagetree_pdfobj::writer;
use pagetree_pdfobj::xmp::{encode_text, xml_clean, xml_escape};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Why a file is left alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// Opens only with a password.
    Password,
    /// Encrypted with an owner's restrictions. Saving a copy would drop them.
    Restricted,
    /// Carries a digital signature, which any change breaks.
    Signed,
    /// No page has text: a scan needs text recognition first.
    Scan,
}

impl Blocked {
    pub fn name(self) -> &'static str {
        match self {
            Blocked::Password => "password",
            Blocked::Restricted => "restricted",
            Blocked::Signed => "signed",
            Blocked::Scan => "scan",
        }
    }
}

/// A picture or formula in the structure tree.
#[derive(Clone, Debug, PartialEq)]
pub struct FigureItem {
    pub id: u32,
    pub page: Option<u32>,
    pub alt: String,
    /// The engine wrote this description; nobody has checked it.
    pub suggested: bool,
    /// Rough position on the page, when the file records one.
    pub place: Option<&'static str>,
    /// It can be marked as decoration: nothing but this picture's own content would lose its tag.
    pub can_hide: bool,
    /// Words drawn as part of the picture, which hiding it would silence.
    pub words: String,
    /// Marked-content ids of the picture in the page's own content stream.
    pub marks: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldItem {
    pub id: u32,
    pub page: Option<u32>,
    pub name: String,
    pub label: String,
    /// The engine read this label off the page; nobody has checked it.
    pub suggested: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeadingItem {
    pub id: u32,
    pub page: Option<u32>,
    pub level: u8,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Prepared {
    pub pdf: Vec<u8>,
    /// The file's own tags were kept.
    pub kept_tags: bool,
    /// The original already declared PDF/UA.
    pub declared: bool,
    pub before: ValidationReport,
    pub after: ValidationReport,
    /// The document's own title, when it has a usable one.
    pub title: Option<String>,
    /// A title read off the first heading.
    pub title_suggestion: Option<String>,
    pub language: Option<String>,
    pub figures: Vec<FigureItem>,
    pub fields: Vec<FieldItem>,
    pub headings: Vec<HeadingItem>,
    /// Fonts whose program isn't in the original.
    pub missing_fonts: Vec<MissingFont>,
    /// Zero-based pages with a page-sized picture and no text.
    pub scanned_pages: Vec<u32>,
    /// Zero-based pages where the file doesn't say which characters a fifth or more of the text is.
    pub unreadable_pages: Vec<u32>,
}

#[derive(Clone, Debug)]
pub enum Outcome {
    Ready(Box<Prepared>),
    Blocked(Blocked),
}

/// Whether the saved file may declare PDF/UA in its metadata.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Declare {
    /// Leave whatever the file says.
    #[default]
    Keep,
    /// Declare it when every machine check passes, and remove it otherwise.
    IfPassing,
    Never,
}

#[derive(Clone, Debug, Default)]
pub struct Edits {
    pub title: Option<String>,
    pub language: Option<String>,
    /// Figure id to description.
    pub alt: Vec<(u32, String)>,
    /// Figures that are decoration: their content becomes an artifact and their tag goes.
    pub hidden: Vec<u32>,
    /// Field id to label.
    pub labels: Vec<(u32, String)>,
    /// Heading id to level, 1 to 6.
    pub headings: Vec<(u32, u8)>,
    pub declare: Declare,
}

#[derive(Clone, Debug)]
pub struct Applied {
    pub pdf: Vec<u8>,
    pub report: ValidationReport,
    pub declared: bool,
}

fn load(bytes: &[u8]) -> Result<Document, Error> {
    Document::load(bytes).map_err(|e| Error::Parse {
        offset: 0,
        message: e.to_string(),
    })
}

fn save(doc: &Document) -> Vec<u8> {
    writer::write(doc, &doc.version.clone())
}

fn text_entry(doc: &Document, d: &Dict, key: &str) -> Option<String> {
    d.get(key)
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_string())
        .map(decode_text_string)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn is_signed(doc: &Document) -> bool {
    doc.objects.values().any(|o| {
        o.as_dict()
            .is_some_and(|d| d.has("ByteRange") && d.has("Contents"))
    })
}

fn metadata_text(doc: &Document) -> Option<String> {
    let s = doc
        .resolve(doc.catalog().get("Metadata")?)
        .as_stream()
        .and_then(filters::decode_full)?;
    String::from_utf8(s).ok()
}

/// Titles that producers write on their own, which tell a reader nothing.
fn usable_title(t: &str) -> bool {
    let l = t.trim().to_lowercase();
    let file_name = [
        ".doc", ".docx", ".pdf", ".xls", ".xlsx", ".ppt", ".pptx", ".indd", ".pub", ".dwg", ".wpd",
        ".rtf", ".pm6", ".pm7", ".cdr", ".ai", ".tif", ".jpg",
    ]
    .iter()
    .any(|e| l.ends_with(e));
    !(l.is_empty()
        || file_name
        || l.starts_with("microsoft word -")
        || l.starts_with("microsoft powerpoint -")
        || l.starts_with("microsoft excel -")
        || l.starts_with("untitled")
        || matches!(
            l.as_str(),
            "title" | "document" | "blank page" | "powerpoint presentation" | "slide 1"
        ))
}

fn document_title(doc: &Document) -> Option<String> {
    let xmp = metadata_text(doc).and_then(|t| pagetree_verify::metadata::dc_title(&t));
    let info = doc
        .trailer
        .get("Info")
        .and_then(|o| doc.resolve_dict(o))
        .and_then(|d| text_entry(doc, d, "Title"));
    [xmp, info]
        .into_iter()
        .flatten()
        .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
        .find(|t| usable_title(t))
}

fn declares_ua(doc: &Document) -> bool {
    metadata_text(doc).is_some_and(|t| t.contains("http://www.aiim.org/pdfua/ns/id/"))
}

struct Elem {
    id: u32,
    role: String,
    page: Option<u32>,
    alt: Option<String>,
    has_actual_text: bool,
    bbox: Option<Rect>,
    /// Everything tagged below this heading or figure.
    content: Vec<Mark>,
    /// Holds a link, field or other object, or an element that is more than a wrapper.
    holds_more: bool,
    /// Part of a link, which would be left with nothing to say.
    in_link: bool,
    parent: Option<u32>,
}

#[derive(Clone, Copy)]
struct Mark {
    page: u32,
    mcid: u32,
    /// The form XObject that holds it, when it isn't in the page's own stream.
    form: Option<u32>,
}

impl Mark {
    fn place(self) -> Place {
        self.form.map_or(Place::Page(self.page), Place::Form)
    }
}

/// Elements that only group a picture's own pieces.
fn is_wrapper(role: &str) -> bool {
    matches!(role, "Span" | "P" | "Div" | "Art" | "Sect" | "NonStruct")
}

fn numbers(doc: &Document, o: &Object) -> Option<Rect> {
    let a = doc.resolve(o).as_array()?;
    let v: Vec<f64> = a
        .iter()
        .filter_map(|o| doc.resolve(o).as_f64())
        .filter(|v| v.is_finite())
        .collect();
    (v.len() == 4).then(|| {
        Rect::new(
            v[0].min(v[2]),
            v[1].min(v[3]),
            v[0].max(v[2]),
            v[1].max(v[3]),
        )
    })
}

fn attribute_bbox(doc: &Document, d: &Dict) -> Option<Rect> {
    let a = doc.resolve(d.get("A")?);
    let one = |o: &Object| {
        doc.resolve(o)
            .as_dict()
            .and_then(|d| d.get("BBox"))
            .and_then(|b| numbers(doc, b))
    };
    match a.as_array() {
        Some(items) => items.iter().find_map(one),
        None => one(a),
    }
}

/// Every indirect structure element, in reading order.
struct TreeWalk<'a> {
    doc: &'a Document,
    roles: HashMap<String, String>,
    pages: HashMap<u32, u32>,
    seen: HashSet<u32>,
    elems: Vec<Elem>,
    marked: usize,
    /// How many elements claim each marked-content id.
    owners: HashMap<(Place, u32), u32>,
}

impl TreeWalk<'_> {
    fn role(&self, raw: &[u8]) -> String {
        let mut cur = String::from_utf8_lossy(raw).into_owned();
        for _ in 0..16 {
            match self.roles.get(&cur) {
                Some(next) if *next != cur && !is_known_role(&cur) => cur = next.clone(),
                _ => break,
            }
        }
        cur
    }

    fn page_of(&self, d: &Dict) -> Option<u32> {
        d.get("Pg")
            .and_then(|o| o.as_ref())
            .and_then(|n| self.pages.get(&n).copied())
    }

    fn walk(&mut self, k: &Object, page: Option<u32>, open: &mut Vec<usize>, depth: usize) {
        if depth > 200 {
            return;
        }
        let doc = self.doc;
        let (d, id) = match k {
            Object::Array(items) => {
                for it in items {
                    self.walk(it, page, open, depth + 1);
                }
                return;
            }
            Object::Int(m) => {
                self.content(page, *m, None, open);
                return;
            }
            Object::Ref(r) => match doc.get(*r) {
                Some(Object::Array(items)) if self.seen.insert(*r) => {
                    for it in items {
                        self.walk(it, page, open, depth + 1);
                    }
                    return;
                }
                Some(o) => match o.as_dict() {
                    Some(d) if self.seen.insert(*r) => (d, Some(*r)),
                    _ => return,
                },
                None => return,
            },
            Object::Dict(d) => (d, None),
            _ => return,
        };
        let page = self.page_of(d).or(page);
        if d.name("Type") == Some(b"MCR") {
            if let Some(m) = d.get("MCID").and_then(|o| doc.resolve(o).as_i64()) {
                self.content(page, m, d.get("Stm").and_then(|o| o.as_ref()), open);
            }
            return;
        }
        if d.name("Type") == Some(b"OBJR") {
            self.holds_more(open);
            return;
        }
        let mut opened = false;
        if d.name("S").is_none_or(|s| !is_wrapper(&self.role(s))) {
            self.holds_more(open);
        }
        if let (Some(id), Some(s)) = (id, d.name("S")) {
            let role = self.role(s);
            let up = open.last().map(|&i| &self.elems[i]);
            let parent = up.map(|e| e.id);
            let in_link = up.is_some_and(|e| e.in_link || e.role == "Link");
            open.push(self.elems.len());
            opened = true;
            self.elems.push(Elem {
                id,
                role,
                page,
                alt: text_entry(doc, d, "Alt"),
                has_actual_text: d.has("ActualText"),
                bbox: attribute_bbox(doc, d),
                content: Vec::new(),
                holds_more: false,
                in_link,
                parent,
            });
        }
        if let Some(k) = d.get("K") {
            self.walk(k, page, open, depth + 1);
        }
        if opened {
            open.pop();
        }
    }

    fn holds_more(&mut self, open: &[usize]) {
        for &i in open {
            self.elems[i].holds_more = true;
        }
    }

    fn content(&mut self, page: Option<u32>, mcid: i64, form: Option<u32>, open: &[usize]) {
        let (Some(page), Ok(mcid)) = (page, u32::try_from(mcid)) else {
            return;
        };
        self.marked += 1;
        let mark = Mark { page, mcid, form };
        *self.owners.entry((mark.place(), mcid)).or_default() += 1;
        for &i in open {
            let e = &mut self.elems[i];
            // Long sections hold everything; only headings and figures need their own content.
            if is_heading(&e.role).is_some() || is_figure(&e.role) {
                e.content.push(mark);
                e.page.get_or_insert(page);
            }
        }
    }
}

fn is_heading(role: &str) -> Option<u8> {
    match role.as_bytes() {
        [b'H', n @ b'1'..=b'6'] => Some(n - b'0'),
        _ => None,
    }
}

fn is_figure(role: &str) -> bool {
    matches!(role, "Figure" | "Formula")
}

fn is_known_role(role: &str) -> bool {
    is_heading(role).is_some() || is_figure(role)
}

#[derive(Default)]
struct Tree {
    elems: Vec<Elem>,
    /// Number of content items tagged.
    marked: usize,
    owners: HashMap<(Place, u32), u32>,
}

impl Tree {
    /// Figures that can become decoration without touching anything else on the page.
    fn hideable(&self, doc: &Document) -> HashSet<u32> {
        let mut streams: HashMap<Place, HashMap<u32, bool>> = HashMap::new();
        self.elems
            .iter()
            .filter(|e| e.role == "Figure" && !e.holds_more && !e.in_link)
            .filter(|e| {
                e.content.iter().all(|m| {
                    self.owners.get(&(m.place(), m.mcid)) == Some(&1)
                        && streams
                            .entry(m.place())
                            .or_insert_with(|| marks::standalone(doc, m.place()))
                            .get(&m.mcid)
                            == Some(&true)
                })
            })
            .map(|e| e.id)
            .collect()
    }
}

/// Make `ids` decoration: their content becomes an artifact, and their tags go, with any
/// paragraph or heading that held nothing else.
fn hide_figures(doc: &mut Document, ids: &[u32]) -> Result<(), Error> {
    let tree = read_tree(doc);
    let can = tree.hideable(doc);
    let mut gone: HashSet<u32> = ids.iter().copied().filter(|id| can.contains(id)).collect();
    if gone.is_empty() {
        return Ok(());
    }
    let mut streams: HashMap<Place, HashSet<u32>> = HashMap::new();
    for e in tree.elems.iter().filter(|e| gone.contains(&e.id)) {
        for m in &e.content {
            streams.entry(m.place()).or_default().insert(m.mcid);
        }
    }
    for (place, mcids) in &streams {
        marks::make_artifacts(doc, *place, mcids).map_err(|e| Error::State(e.to_string()))?;
    }
    let parents: HashMap<u32, (Option<u32>, &str)> = tree
        .elems
        .iter()
        .map(|e| (e.id, (e.parent, e.role.as_str())))
        .collect();
    let root = doc.catalog().get("StructTreeRoot").and_then(|o| o.as_ref());
    // Wrappers inside a hidden figure go with it.
    for e in &tree.elems {
        if e.parent.is_some_and(|p| gone.contains(&p)) {
            gone.insert(e.id);
        }
    }
    let mut owners: Vec<Option<u32>> = gone.iter().map(|id| parents[id].0).collect();
    while let Some(owner) = owners.pop() {
        if owner.is_some_and(|o| gone.contains(&o)) {
            continue;
        }
        let Some(n) = owner.or(root) else { continue };
        let empty = marks::remove_children(doc, n, &gone);
        if let (true, Some(id)) = (empty, owner) {
            let (up, role) = parents[&id];
            if is_wrapper(role) || is_heading(role).is_some() {
                gone.insert(id);
                owners.push(up);
            }
        }
    }
    marks::forget_parents(doc, &gone);
    for id in gone {
        doc.objects.remove(&id);
    }
    Ok(())
}

fn read_tree(doc: &Document) -> Tree {
    let Some(root) = doc
        .catalog()
        .get("StructTreeRoot")
        .and_then(|o| doc.resolve_dict(o))
    else {
        return Tree::default();
    };
    let mut roles = HashMap::new();
    if let Some(rm) = root.get("RoleMap").and_then(|o| doc.resolve_dict(o)) {
        for (k, v) in rm.iter() {
            if let Some(n) = doc.resolve(v).as_name() {
                roles.insert(
                    String::from_utf8_lossy(k).into_owned(),
                    String::from_utf8_lossy(n).into_owned(),
                );
            }
        }
    }
    let pages = doc
        .pages()
        .iter()
        .enumerate()
        .map(|(i, &n)| (n, i as u32))
        .collect();
    let mut w = TreeWalk {
        doc,
        roles,
        pages,
        seen: HashSet::new(),
        elems: Vec::new(),
        marked: 0,
        owners: HashMap::new(),
    };
    if let Some(k) = root.get("K") {
        w.walk(k, None, &mut Vec::new(), 0);
    }
    Tree {
        elems: w.elems,
        marked: w.marked,
        owners: w.owners,
    }
}

fn place(bbox: Rect, page: Rect) -> Option<&'static str> {
    let (w, h) = (page.x1 - page.x0, page.y1 - page.y0);
    if w <= 0.0 || h <= 0.0 || bbox.area() <= 0.0 {
        return None;
    }
    if bbox.area() / (w * h) > 0.6 {
        return Some("most of the page");
    }
    let x = ((bbox.x0 + bbox.x1) / 2.0 - page.x0) / w;
    let y = ((bbox.y0 + bbox.y1) / 2.0 - page.y0) / h;
    let col = usize::from(x > 0.38) + usize::from(x > 0.62);
    let row = usize::from(y < 0.62) + usize::from(y < 0.38);
    Some(
        [
            ["top left", "top middle", "top right"],
            ["middle left", "centre", "middle right"],
            ["bottom left", "bottom middle", "bottom right"],
        ][row][col],
    )
}

fn is_placeholder_alt(alt: &str) -> bool {
    alt.strip_prefix("Figure on page ")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Terminal AcroForm fields that appear on a page: id, page, full name and label.
fn read_fields(doc: &Document) -> Vec<FieldItem> {
    let mut widget_page: HashMap<u32, u32> = HashMap::new();
    for (i, p) in doc.pages().iter().enumerate() {
        let annots = doc
            .get(*p)
            .and_then(|o| o.as_dict())
            .and_then(|d| d.get("Annots"))
            .and_then(|o| doc.resolve(o).as_array());
        for a in annots.into_iter().flatten().filter_map(|o| o.as_ref()) {
            widget_page.insert(a, i as u32);
        }
    }

    struct Up {
        name: String,
        typed: bool,
        label: Option<String>,
    }
    fn walk(
        doc: &Document,
        id: u32,
        up: &Up,
        pages: &HashMap<u32, u32>,
        seen: &mut HashSet<u32>,
        out: &mut Vec<FieldItem>,
        depth: usize,
    ) {
        if depth > 32 || !seen.insert(id) {
            return;
        }
        let Some(d) = doc.get(id).and_then(|o| o.as_dict()) else {
            return;
        };
        let own = text_entry(doc, d, "T").unwrap_or_default();
        let name = match (up.name.is_empty(), own.is_empty()) {
            (true, _) => own,
            (_, true) => up.name.clone(),
            _ => format!("{}.{own}", up.name),
        };
        let here = Up {
            name,
            typed: up.typed || d.has("FT"),
            label: text_entry(doc, d, "TU").or_else(|| up.label.clone()),
        };
        let kids: Vec<u32> = d
            .get("Kids")
            .and_then(|o| doc.resolve(o).as_array())
            .map(|a| a.iter().filter_map(|o| o.as_ref()).collect())
            .unwrap_or_default();
        let is_field = |k: &u32| {
            doc.get(*k)
                .and_then(|o| o.as_dict())
                .is_some_and(|d| d.has("T"))
        };
        let (fields, widgets): (Vec<u32>, Vec<u32>) = kids.into_iter().partition(is_field);
        if fields.is_empty() {
            let shown: Vec<u32> = std::iter::once(id)
                .chain(widgets.iter().copied())
                .filter(|w| {
                    let hidden = doc
                        .get(*w)
                        .and_then(|o| o.as_dict())
                        .and_then(|d| d.get("F"))
                        .and_then(|o| doc.resolve(o).as_i64())
                        .is_some_and(|f| f & 2 != 0);
                    pages.contains_key(w) && !hidden
                })
                .collect();
            if here.typed && !shown.is_empty() {
                // A label set on the widget alone still counts.
                let label = here.label.clone().or_else(|| {
                    widgets.iter().find_map(|w| {
                        doc.get(*w)
                            .and_then(|o| o.as_dict())
                            .and_then(|d| text_entry(doc, d, "TU"))
                    })
                });
                out.push(FieldItem {
                    id,
                    page: pages.get(&shown[0]).copied(),
                    name: here.name.clone(),
                    suggested: false,
                    label: label.unwrap_or_default(),
                });
            }
            return;
        }
        for f in fields {
            walk(doc, f, &here, pages, seen, out, depth + 1);
        }
    }

    let roots: Vec<u32> = doc
        .catalog()
        .get("AcroForm")
        .and_then(|o| doc.resolve_dict(o))
        .and_then(|d| d.get("Fields"))
        .and_then(|o| doc.resolve(o).as_array())
        .map(|a| a.iter().filter_map(|o| o.as_ref()).collect())
        .unwrap_or_default();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let top = Up {
        name: String::new(),
        typed: false,
        label: None,
    };
    for r in roots {
        walk(doc, r, &top, &widget_page, &mut seen, &mut out, 0);
    }
    out
}

fn error_rules(r: &ValidationReport) -> BTreeSet<&'static str> {
    r.findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.rule.0)
        .collect()
}

/// Repairs that leave a publisher's own tags alone. The largest set that adds no new kind of
/// error is kept.
fn repair_keeping_tags(
    original: &[u8],
    before: &ValidationReport,
    runs: &[Vec<TextRun>],
) -> Result<(Vec<u8>, ValidationReport), Error> {
    let had = error_rules(before);
    for level in (0..3).rev() {
        let mut doc = load(original)?;
        edit::set_marked(&mut doc);
        if level >= 1 {
            pagetree_forms::repair_document_forms(&mut doc, runs);
            edit::repair_optional_content(&mut doc);
            edit::repair_embedded_files(&mut doc);
            edit::repair_annotations_and_forms(&mut doc);
        }
        if level >= 2 {
            pagetree_pdfobj::fonts::repair_fonts(&mut doc);
        }
        let out = save(&doc);
        let after = pagetree_verify::validate(&load(&out)?, before.profile);
        if level == 0 || error_rules(&after).is_subset(&had) {
            return Ok((out, after));
        }
    }
    unreachable!("level 0 always returns")
}

/// Do every repair a machine can be sure of and list what needs a person (PDF/UA-1).
///
/// `rebuild` replaces the file's own tags with new ones; without it they are kept.
pub fn prepare(original: &[u8], rebuild: bool) -> Result<Outcome, Error> {
    let doc = match Document::load(original) {
        Ok(d) => d,
        Err(LoadError::Encrypted(_)) => return Ok(Outcome::Blocked(Blocked::Password)),
        Err(e) => {
            return Err(Error::Parse {
                offset: 0,
                message: e.to_string(),
            });
        }
    };
    if doc.was_encrypted {
        return Ok(Outcome::Blocked(Blocked::Restricted));
    }
    if is_signed(&doc) {
        return Ok(Outcome::Blocked(Blocked::Signed));
    }

    let reader = PdfDoc { doc };
    let doc = &reader.doc;
    let pages = reader.page_count() as u32;
    let mut runs: Vec<Vec<TextRun>> = Vec::with_capacity(pages as usize);
    let mut boxes: Vec<Rect> = Vec::with_capacity(pages as usize);
    let mut scanned_pages = Vec::new();
    for i in 0..pages {
        let page_runs = reader.text_runs(i)?;
        let page_box = pagetree_pdftext::page_crop_box(doc, i)
            .or_else(|| reader.page(i).map(|p| p.media_box))
            .unwrap_or(Rect::new(0.0, 0.0, 612.0, 792.0));
        if page_runs.iter().all(|r| r.text.trim().is_empty())
            && covers_page(&reader.images(i)?, page_box)
        {
            scanned_pages.push(i);
        }
        runs.push(page_runs);
        boxes.push(page_box);
    }
    if pages > 0 && scanned_pages.len() as u32 == pages {
        return Ok(Outcome::Blocked(Blocked::Scan));
    }

    let opts = Options::default();
    let before = pagetree_verify::validate(doc, opts.profile);
    let declared = declares_ua(doc);
    let title = document_title(doc);
    let language = doc
        .catalog()
        .get("Lang")
        .and_then(|o| doc.resolve(o).as_string())
        .map(decode_text_string)
        .and_then(|l| edit::normalize_lang(&l));
    let unlabelled: HashSet<String> = read_fields(doc)
        .into_iter()
        .filter(|f| f.label.is_empty())
        .map(|f| f.name)
        .collect();

    // A tree that tags nothing is no use to a reader and nothing is lost by replacing it.
    let kept_tags = !rebuild && read_tree(doc).marked > 0;
    let (repaired, missing_fonts) = matching_only(|| -> Result<_, Error> {
        if kept_tags {
            return repair_keeping_tags(original, &before, &runs);
        }
        let out = crate::fix(
            original,
            &Options {
                rebuild_existing_structure: true,
                ..opts
            },
        )?;
        Ok((out.pdf, out.after))
    });
    let (pdf, after) = repaired?;

    let fixed = load(&pdf)?;
    let tree = read_tree(&fixed);
    let can_hide = tree.hideable(&fixed);
    let mut unreadable_pages = Vec::new();
    for i in 0..pages {
        let (mut all, mut unknown) = (0usize, 0usize);
        for r in pagetree_pdftext::extract(&fixed, i)? {
            for c in r.text.chars().filter(|c| !c.is_whitespace()) {
                all += 1;
                unknown += usize::from(c.is_control() || crate::is_pua(c) || c == '\u{FFFD}');
            }
        }
        if unknown * 5 >= all && unknown > 0 {
            unreadable_pages.push(i);
        }
    }
    let mut words: HashMap<u32, HashMap<u32, String>> = HashMap::new();
    let mut text_below = |e: &Elem| {
        let mut text = String::new();
        for m in e.content.iter().filter(|m| m.form.is_none()) {
            let on_page = words.entry(m.page).or_insert_with(|| {
                pagetree_pdftext::mcid_texts(&fixed, m.page)
                    .unwrap_or_default()
                    .into_iter()
                    .collect()
            });
            if let Some(t) = on_page.get(&m.mcid) {
                text.push_str(t);
                text.push(' ');
            }
        }
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let mut figures = Vec::new();
    let mut headings = Vec::new();
    for e in &tree.elems {
        if is_figure(&e.role) {
            if e.alt.is_none() && e.has_actual_text {
                continue;
            }
            let alt = e.alt.clone().unwrap_or_default();
            let bad = is_placeholder_alt(&alt);
            figures.push(FigureItem {
                id: e.id,
                page: e.page,
                suggested: !kept_tags && !bad && !alt.is_empty(),
                alt: if bad { String::new() } else { alt },
                place: e
                    .bbox
                    .zip(e.page.and_then(|p| boxes.get(p as usize).copied()))
                    .and_then(|(b, p)| place(b, p)),
                can_hide: can_hide.contains(&e.id),
                words: text_below(e),
                marks: e
                    .content
                    .iter()
                    .filter(|m| m.form.is_none() && Some(m.page) == e.page)
                    .map(|m| m.mcid)
                    .collect(),
            });
        } else if let Some(level) = is_heading(&e.role) {
            headings.push(HeadingItem {
                id: e.id,
                page: e.page,
                level,
                text: text_below(e),
            });
        }
    }
    let title_suggestion = headings
        .iter()
        .find(|h| h.page == Some(0) && h.text.chars().filter(|c| c.is_alphabetic()).count() > 3)
        .map(|h| h.text.chars().take(120).collect::<String>());
    let fields = read_fields(&fixed)
        .into_iter()
        .map(|mut f| {
            f.suggested = unlabelled.contains(&f.name);
            if f.suggested && f.label == "Form field" {
                f.label.clear();
            }
            f
        })
        .collect();
    Ok(Outcome::Ready(Box::new(Prepared {
        pdf,
        kept_tags,
        declared,
        before,
        after,
        title,
        title_suggestion,
        language,
        figures,
        fields,
        headings,
        missing_fonts,
        scanned_pages,
        unreadable_pages,
    })))
}

fn covers_page(images: &[ImageBlock], page: Rect) -> bool {
    let covered: f64 = images
        .iter()
        .filter_map(|i| i.bbox.intersection(&page))
        .map(|r| r.area())
        .sum();
    page.area() > 0.0 && covered / page.area() > 0.5
}

/// Write a person's answers into a file [`prepare`] returned.
pub fn apply(prepared: &[u8], edits: &Edits) -> Result<Applied, Error> {
    let mut doc = load(prepared)?;
    hide_figures(&mut doc, &edits.hidden)?;
    let figure_ids: HashSet<u32> = read_tree(&doc)
        .elems
        .iter()
        .filter(|e| is_known_role(&e.role))
        .map(|e| e.id)
        .collect();
    let mut set = |id: u32, key: &str, value: Object| {
        if let Some(d) = doc.get_mut(id).and_then(|o| o.as_dict_mut()) {
            d.set(key, value);
        }
    };
    for (id, alt) in &edits.alt {
        let alt = alt.trim();
        if figure_ids.contains(id) && !alt.is_empty() {
            set(*id, "Alt", Object::String(encode_text(alt)));
        }
    }
    for (id, level) in &edits.headings {
        if figure_ids.contains(id) && (1..=6).contains(level) {
            set(*id, "S", Object::Name(format!("H{level}").into_bytes()));
        }
    }
    let field_ids: HashSet<u32> = read_fields(&load(prepared)?).iter().map(|f| f.id).collect();
    for (id, label) in &edits.labels {
        let label = label.trim();
        if field_ids.contains(id) && !label.is_empty() {
            set(*id, "TU", Object::String(encode_text(label)));
        }
    }
    if let Some(l) = edits.language.as_deref().and_then(edit::normalize_lang) {
        edit::set_lang(&mut doc, l);
    }

    let title = edits
        .title
        .as_deref()
        .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|t| !t.is_empty());
    if let Some(t) = &title {
        set_info_title(&mut doc, t);
        show_title(&mut doc);
    }
    let finish = |declare: Option<bool>| -> Result<(Vec<u8>, ValidationReport), Error> {
        let mut doc = load(&save(&doc))?;
        write_metadata(&mut doc, title.as_deref(), declare);
        let out = save(&doc);
        let report = pagetree_verify::validate(&load(&out)?, Options::default().profile);
        Ok((out, report))
    };
    let (pdf, report) = match edits.declare {
        Declare::Keep => finish(None)?,
        Declare::Never => finish(Some(false))?,
        Declare::IfPassing => {
            let (pdf, report) = finish(Some(true))?;
            if report.passed() {
                (pdf, report)
            } else {
                finish(Some(false))?
            }
        }
    };
    let declared = declares_ua(&load(&pdf)?);
    Ok(Applied {
        pdf,
        report,
        declared,
    })
}

fn set_info_title(doc: &mut Document, title: &str) {
    let value = Object::String(encode_text(title));
    let existing = doc.trailer.get("Info").cloned();
    if let Some(Object::Ref(n)) = existing
        && let Some(d) = doc.get_mut(n).and_then(|o| o.as_dict_mut())
    {
        d.set("Title", value);
        return;
    }
    let mut d = existing
        .and_then(|o| o.as_dict().cloned())
        .unwrap_or_default();
    d.set("Title", value);
    let n = doc.add(Object::Dict(d));
    doc.trailer.set("Info", Object::Ref(n));
}

/// `/DisplayDocTitle true`, keeping the other viewer preferences.
fn show_title(doc: &mut Document) {
    let mut vp = doc
        .catalog()
        .get("ViewerPreferences")
        .and_then(|o| doc.resolve_dict(o))
        .cloned()
        .unwrap_or_default();
    vp.set("DisplayDocTitle", Object::Bool(true));
    doc.catalog_mut().set("ViewerPreferences", Object::Dict(vp));
}

/// Update the title and the PDF/UA declaration, keeping everything else in the XMP packet.
fn write_metadata(doc: &mut Document, title: Option<&str>, declare: Option<bool>) {
    if title.is_none() && declare.is_none() {
        return;
    }
    let old = metadata_text(doc);
    let packet = old
        .as_deref()
        .and_then(|t| edit_packet(t, title, declare))
        .unwrap_or_else(|| {
            let blank = "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n\
                <x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\n\
                <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n\
                </rdf:RDF>\n</x:xmpmeta>\n<?xpacket end=\"w\"?>";
            let title = title
                .map(str::to_string)
                .or_else(|| old.as_deref().and_then(pagetree_verify::metadata::dc_title));
            edit_packet(blank, title.as_deref(), declare).unwrap_or_else(|| blank.to_string())
        });
    let mut dict = Dict::new();
    dict.set("Type", Object::name("Metadata"));
    dict.set("Subtype", Object::name("XML"));
    dict.set("Length", Object::Int(packet.len() as i64));
    let n = doc.add(Object::Stream(Stream {
        dict,
        data: packet.into_bytes(),
    }));
    doc.catalog_mut().set("Metadata", Object::Ref(n));
}

/// `None` when the packet isn't one this can edit safely.
fn edit_packet(xmp: &str, title: Option<&str>, declare: Option<bool>) -> Option<String> {
    let mut s = xmp.to_string();
    let mut add = String::new();
    if let Some(t) = title {
        remove_property(&mut s, "dc:title")?;
        add.push_str(&format!(
            "<dc:title><rdf:Alt><rdf:li xml:lang=\"x-default\">{}</rdf:li></rdf:Alt></dc:title>",
            xml_escape(&xml_clean(t))
        ));
    }
    if let Some(yes) = declare {
        for p in ["part", "amd", "corr", "rev"] {
            remove_property(&mut s, &format!("pdfuaid:{p}"))?;
        }
        if yes {
            add.push_str("<pdfuaid:part>1</pdfuaid:part>");
        } else {
            // The declaration is gone; so is its namespace, which would look like one.
            for q in ['"', '\''] {
                let ns = format!("xmlns:pdfuaid={q}http://www.aiim.org/pdfua/ns/id/{q}");
                s = s.replace(&ns, "");
            }
        }
    }
    if !add.is_empty() {
        let end = s.rfind("</rdf:RDF>")?;
        // Every description in a packet must name the same resource.
        let about = s
            .find("rdf:about=\"")
            .map(|i| i + "rdf:about=\"".len())
            .and_then(|i| s[i..].find('"').map(|e| s[i..i + e].to_string()))
            .unwrap_or_default();
        let ua = if add.contains("<pdfuaid:") {
            " xmlns:pdfuaid=\"http://www.aiim.org/pdfua/ns/id/\""
        } else {
            ""
        };
        s.insert_str(
            end,
            &format!(
                "<rdf:Description rdf:about=\"{about}\" \
                 xmlns:dc=\"http://purl.org/dc/elements/1.1/\"{ua}>{add}</rdf:Description>\n"
            ),
        );
    }
    pagetree_verify::metadata::xml_well_formed(&s).then_some(s)
}

/// Remove a simple property in element or attribute form. `None` when the markup is broken.
fn remove_property(s: &mut String, name: &str) -> Option<()> {
    let boundary = |s: &str, at: usize| {
        s[at..]
            .chars()
            .next()
            .is_some_and(|c| c == '>' || c == '/' || c == '=' || c.is_ascii_whitespace())
    };
    let open = format!("<{name}");
    let close = format!("</{name}>");
    let mut from = 0;
    while let Some(i) = s[from..].find(&open).map(|i| i + from) {
        if !boundary(s, i + open.len()) {
            from = i + open.len();
            continue;
        }
        let gt = s[i..].find('>')? + i;
        let end = if s[..gt].ends_with('/') {
            gt + 1
        } else {
            s[gt..].find(&close)? + gt + close.len()
        };
        s.replace_range(i..end, "");
        from = i;
    }
    let mut from = 0;
    while let Some(i) = s[from..].find(name).map(|i| i + from) {
        let end = i + name.len();
        let starts = s[..i].ends_with(|c: char| c.is_ascii_whitespace());
        let after = s[end..].trim_start();
        // Text can mention the name; an attribute is inside a tag and followed by `="…"`.
        let in_tag = s[..i].rfind('<') > s[..i].rfind('>');
        if !(starts && in_tag && after.starts_with('=')) {
            from = end;
            continue;
        }
        let value = s.len() - after.len() + 1;
        let q = s[value..].trim_start();
        let quote = q.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let start = s.len() - q.len() + 1;
        let stop = s[start..].find(quote)? + start + 1;
        s.replace_range(i..stop, "");
        from = i;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const XMP: &str = r#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description rdf:about="uuid:7" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:pdfuaid="http://www.aiim.org/pdfua/ns/id/" pdfuaid:part="1">
<dc:creator><rdf:Seq><rdf:li>City Clerk</rdf:li></rdf:Seq></dc:creator>
<dc:title><rdf:Alt><rdf:li xml:lang="x-default">Old</rdf:li></rdf:Alt></dc:title>
</rdf:Description></rdf:RDF></x:xmpmeta><?xpacket end="w"?>"#;

    #[test]
    fn metadata_edit_keeps_other_properties() {
        let s = edit_packet(XMP, Some("Parks & <Trails>"), Some(false)).unwrap();
        assert!(s.contains("City Clerk") && !s.contains("Old"));
        assert!(!s.contains("pdfuaid") && !s.contains("aiim.org/pdfua"));
        assert_eq!(s.matches("rdf:about=\"uuid:7\"").count(), 2);
        assert_eq!(
            pagetree_verify::metadata::dc_title(&s).as_deref(),
            Some("Parks & <Trails>")
        );
        let yes = edit_packet(&s, None, Some(true)).unwrap();
        assert_eq!(yes.matches("<pdfuaid:part>1<").count(), 1);
        assert!(edit_packet("<a><dc:title>x</a>", Some("t"), None).is_none());
    }

    #[test]
    fn titles_that_say_nothing_are_not_used() {
        for t in [
            "",
            "Microsoft Word - agenda.doc",
            "Budget.PDF",
            "untitled",
            "Untitled-1",
        ] {
            assert!(!usable_title(t), "{t}");
        }
        assert!(usable_title("2026 Street Overlay Plans"));
    }

    #[test]
    fn placeholder_descriptions_are_not_descriptions() {
        assert!(is_placeholder_alt("Figure on page 12"));
        assert!(!is_placeholder_alt("Figure on page 12: sales"));
    }

    fn image_page(content: &[u8]) -> Vec<u8> {
        crate::tests::minimal_pdf_with_image(content)
    }

    #[test]
    fn answers_reach_the_file_and_only_a_checked_file_declares_itself() {
        let raw = image_page(
            b"BT /F1 18 Tf 72 720 Td (Quarterly Report) Tj ET \
              q 240 0 0 140 72 420 cm /Im0 Do Q BT /F1 10 Tf 72 100 Td (Body text here.) Tj ET",
        );
        pagetree_pdfobj::fonts::subst::supply(
            "LiberationSans-Regular",
            pagetree_pdfobj::fonts::subst::bundled().data.to_vec(),
        );
        let Outcome::Ready(p) = prepare(&raw, false).unwrap() else {
            panic!("blocked")
        };
        assert!(!p.kept_tags && !p.declared);
        assert_eq!(p.title, None);
        assert_eq!(p.figures.len(), 1);
        assert_eq!(p.figures[0].alt, "", "a placeholder is reported as missing");
        assert_eq!(
            p.missing_fonts[0].substitute,
            Some("LiberationSans-Regular")
        );
        let mut edits = Edits {
            title: Some("Quarterly Report".into()),
            language: Some("en-GB".into()),
            alt: vec![(p.figures[0].id, "Café takings – 2026".into())],
            declare: Declare::Never,
            ..Default::default()
        };
        let never = apply(&p.pdf, &edits).unwrap();
        assert!(!never.declared && !never.report.passed());
        edits.declare = Declare::IfPassing;
        let done = apply(&p.pdf, &edits).unwrap();
        assert!(done.report.passed() && done.declared, "{:#?}", done.report);

        // The finished file's tags are its own now: a second pass keeps them and the answers.
        let Outcome::Ready(again) = prepare(&done.pdf, false).unwrap() else {
            panic!("blocked")
        };
        assert!(again.kept_tags && again.declared);
        assert_eq!(again.title.as_deref(), Some("Quarterly Report"));
        assert_eq!(again.language.as_deref(), Some("en-GB"));
        assert_eq!(again.figures[0].alt, "Café takings – 2026");
    }

    /// Two pictures with a paragraph between them, tagged by the engine.
    fn two_pictures() -> Box<Prepared> {
        pagetree_pdfobj::fonts::subst::supply(
            "LiberationSans-Regular",
            pagetree_pdfobj::fonts::subst::bundled().data.to_vec(),
        );
        let raw = image_page(
            b"BT /F1 18 Tf 72 720 Td (Quarterly Report) Tj ET \
              q 240 0 0 140 72 520 cm /Im0 Do Q BT /F1 10 Tf 72 400 Td (Body text here.) Tj ET \
              q 240 0 0 140 72 120 cm /Im0 Do Q",
        );
        let Outcome::Ready(p) = prepare(&raw, false).unwrap() else {
            panic!("blocked")
        };
        assert_eq!(p.figures.len(), 2);
        p
    }

    #[test]
    fn a_decorative_picture_loses_its_tag_and_keeps_its_drawing() {
        let p = two_pictures();
        assert!(p.figures.iter().all(|f| f.can_hide && f.marks.len() == 1));
        let edits = Edits {
            title: Some("Quarterly Report".into()),
            language: Some("en-GB".into()),
            alt: vec![(p.figures[1].id, "Sales by month".into())],
            hidden: vec![p.figures[0].id],
            declare: Declare::IfPassing,
            ..Default::default()
        };
        let done = apply(&p.pdf, &edits).unwrap();
        assert!(done.report.passed() && done.declared, "{:#?}", done.report);
        let doc = load(&done.pdf).unwrap();
        let content = edit::page_content(&doc, 0).unwrap();
        let count = |what: &[u8]| content.windows(what.len()).filter(|w| *w == what).count();
        assert_eq!(count(b"/Im0 Do"), 2, "both pictures are still drawn");
        let Outcome::Ready(again) = prepare(&done.pdf, false).unwrap() else {
            panic!("blocked")
        };
        assert_eq!(again.figures.len(), 1);
        assert_eq!(again.figures[0].alt, "Sales by month");
        assert_eq!(again.headings.len(), p.headings.len());
    }

    #[test]
    fn a_picture_that_shares_its_tag_or_sits_in_a_link_cannot_be_hidden() {
        let p = two_pictures();
        let mut doc = load(&p.pdf).unwrap();
        let (a, b) = (p.figures[0].id, p.figures[1].id);
        doc.get_mut(a)
            .and_then(|o| o.as_dict_mut())
            .unwrap()
            .set("K", Object::Int(p.figures[1].marks[0].into()));
        let tree = read_tree(&doc);
        assert!(tree.hideable(&doc).is_empty(), "both claim one sequence");

        let mut doc = load(&p.pdf).unwrap();
        let up = read_tree(&doc)
            .elems
            .iter()
            .find(|e| e.id == b)
            .and_then(|e| e.parent)
            .unwrap();
        let mut link = Dict::new();
        link.set("Type", Object::name("StructElem"));
        link.set("S", Object::name("Link"));
        link.set("P", Object::Ref(up));
        link.set("K", Object::Ref(b));
        let link = doc.add(Object::Dict(link));
        marks::remove_children(&mut doc, up, &HashSet::from([b]));
        let d = doc.get_mut(up).and_then(|o| o.as_dict_mut()).unwrap();
        d.get_mut("K")
            .and_then(|k| k.as_array_mut())
            .unwrap()
            .push(Object::Ref(link));
        assert_eq!(read_tree(&doc).hideable(&doc), HashSet::from([a]));
        let before = save(&doc);
        hide_figures(&mut doc, &[b]).unwrap();
        assert_eq!(save(&doc), before, "a refused picture changes nothing");
    }

    #[test]
    fn a_paragraph_that_held_only_a_decoration_goes_with_it() {
        let p = two_pictures();
        let mut doc = load(&p.pdf).unwrap();
        let id = p.figures[0].id;
        let up = read_tree(&doc)
            .elems
            .iter()
            .find(|e| e.id == id)
            .and_then(|e| e.parent)
            .unwrap();
        let mut wrap = Dict::new();
        wrap.set("Type", Object::name("StructElem"));
        wrap.set("S", Object::name("P"));
        wrap.set("P", Object::Ref(up));
        wrap.set("K", Object::Array(vec![Object::Ref(id)]));
        let wrap = doc.add(Object::Dict(wrap));
        let d = doc.get_mut(up).and_then(|o| o.as_dict_mut()).unwrap();
        for o in d.get_mut("K").and_then(|k| k.as_array_mut()).unwrap() {
            if *o == Object::Ref(id) {
                *o = Object::Ref(wrap);
            }
        }
        let elems = read_tree(&doc).elems.len();
        hide_figures(&mut doc, &[id]).unwrap();
        let doc = load(&save(&doc)).unwrap();
        assert_eq!(read_tree(&doc).elems.len(), elems - 2);
    }

    #[test]
    fn a_missing_font_without_a_match_is_left_alone() {
        let raw = image_page(b"BT /F1 18 Tf 72 720 Td (Quarterly Report) Tj ET");
        let mut doc = load(&raw).unwrap();
        for o in doc.objects.values_mut() {
            if let Some(d) = o.as_dict_mut()
                && d.name("BaseFont").is_some()
            {
                d.set("BaseFont", Object::name("CenturyGothic"));
            }
        }
        let Outcome::Ready(p) = prepare(&save(&doc), false).unwrap() else {
            panic!("blocked")
        };
        assert_eq!(p.missing_fonts.len(), 1);
        assert_eq!(p.missing_fonts[0].substitute, None);
        assert!(p.after.findings.iter().any(|f| f.rule.0 == "ua-font-embed"));
    }

    #[test]
    fn scans_and_signed_files_are_left_alone() {
        let scan = image_page(b"q 612 0 0 792 0 0 cm /Im0 Do Q");
        assert!(matches!(
            prepare(&scan, false).unwrap(),
            Outcome::Blocked(Blocked::Scan)
        ));
        let mut doc = load(&image_page(b"BT /F1 18 Tf 72 720 Td (Order) Tj ET")).unwrap();
        let mut sig = Dict::new();
        sig.set("Type", Object::name("Sig"));
        sig.set("ByteRange", Object::Array(vec![Object::Int(0)]));
        sig.set("Contents", Object::String(vec![0]));
        let n = doc.add(Object::Dict(sig));
        doc.catalog_mut().set("Perms", Object::Ref(n));
        assert!(matches!(
            prepare(&save(&doc), false).unwrap(),
            Outcome::Blocked(Blocked::Signed)
        ));
    }
}

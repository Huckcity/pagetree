//! Font tables, encodings, and PDF/UA-1 font repair (ISO 14289-1 clause 7.21).
//!
//! Adapted from aspic (https://github.com/Huckcity/aspic, AGPL-3.0-only, same copyright holder):
//! embeds unembedded fonts used for rendering, removes stale `/CIDSet` and `/CharSet`,
//! fixes `.notdef` glyph references and mismatched widths, and completes `/ToUnicode` maps.

pub mod cff;
pub mod cmap;
pub mod data;
pub mod encoding;
pub mod subst;
mod textfix;
pub mod tounicode;
pub mod truetype;
pub mod type1;

use crate::content;
use crate::document::Document;
use crate::filters;
use crate::object::{Dict, ObjNum, Object, Stream};
use cmap::CMap;
use encoding::{
    SimpleEncoding, glyph_unicode, is_agl_name, simple_encoding, std14, std14_name, std14_width,
};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use subst::{Family, FontProgram};
use textfix::DropSet;
use truetype::{TtFont, Want};

const FLAG_FIXED: i64 = 1;
const FLAG_SERIF: i64 = 2;
const FLAG_SYMBOLIC: i64 = 4;
const FLAG_ITALIC: i64 = 64;
const FLAG_NONSYMBOLIC: i64 = 32;
const FLAG_FORCEBOLD: i64 = 1 << 18;

pub(crate) struct FontCtx<'a> {
    pub doc: &'a mut Document,
    pub font_usage: HashMap<ObjNum, HashSet<Vec<u8>>>,
    pub content_streams: Vec<(ObjNum, Option<Object>)>,
    pub resource_dicts: HashSet<ObjNum>,
    pub claimed_descriptors: HashSet<ObjNum>,
    pub drops: HashMap<ObjNum, DropSet>,
    pub unicode_hints: HashMap<ObjNum, HashMap<u32, String>>,
    pub part: u8,
    pub font_dirs: Vec<PathBuf>,
    pub system_fonts: bool,
    pub fixes: Vec<String>,
    pub warnings: Vec<String>,
}

impl<'a> FontCtx<'a> {
    fn new(doc: &'a mut Document) -> Self {
        Self {
            doc,
            font_usage: HashMap::new(),
            content_streams: Vec::new(),
            resource_dicts: HashSet::new(),
            claimed_descriptors: HashSet::new(),
            drops: HashMap::new(),
            unicode_hints: HashMap::new(),
            part: 2, // PDF/UA-1 matches PDF/A-2u font rules (drop stale CIDSet/CharSet, complete ToUnicode)
            font_dirs: Vec::new(),
            system_fonts: true,
            fixes: Vec::new(),
            warnings: Vec::new(),
        }
    }

    pub(crate) fn fix(&mut self, msg: &str) {
        self.fixes.push(msg.to_string());
    }

    pub(crate) fn warn(&mut self, msg: String) {
        self.warnings.push(msg);
    }
}

/// What happened to a font whose program isn't in the file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MissingFont {
    /// Name in the PDF, without a subset prefix.
    pub name: String,
    /// Font file with the same widths, if one exists.
    pub substitute: Option<&'static str>,
    pub embedded: bool,
}

thread_local! {
    static MATCHING: std::cell::RefCell<Option<BTreeSet<MissingFont>>> =
        const { std::cell::RefCell::new(None) };
}

/// Run `f` so that a missing font is only replaced by a supplied one with the same widths
/// ([`subst::supply`]) and is otherwise left alone, and report every missing font met.
pub fn matching_only<T>(f: impl FnOnce() -> T) -> (T, Vec<MissingFont>) {
    MATCHING.with(|m| *m.borrow_mut() = Some(BTreeSet::new()));
    let out = f();
    let met = MATCHING.with(|m| m.borrow_mut().take()).unwrap_or_default();
    (out, met.into_iter().collect())
}

/// Repair all font issues required by ISO 14289-1 (PDF/UA-1 clause 7.21):
///
/// - Walks page contents, Form XObjects, tiling patterns, Type 3 CharProcs, and
///   annotation appearance (`/AP`) streams to collect all fonts and character codes used.
/// - Embeds metric-compatible substitutes for unembedded fonts used for rendering (`7.21.4.1-1`).
/// - Drops stale `/CIDSet` and `/CharSet` entries (`7.21.4.2-1`, `7.21.4.2-2`).
/// - Fixes `.notdef` glyph references (`7.21.8-1`) and width/encoding mismatches (`7.21.5`, `7.21.6`).
/// - Completes `/ToUnicode` maps for all used character codes without U+0000/U+FEFF/U+FFFE (`7.21.7`).
pub fn repair_fonts(doc: &mut Document) {
    truetype::SINGLE_CMAP.with(|c| c.set(false));
    let mut ctx = FontCtx::new(doc);
    collect_usage(&mut ctx);
    fix_fonts(&mut ctx);
    textfix::drop_codes(&mut ctx);
    tounicode::complete(&mut ctx);
}

// --------------------------------------------------------------- usage walker

fn resources_of(doc: &Document, res: &Object) -> Option<Dict> {
    doc.resolve_dict(res).cloned()
}

/// Resolve a page's `/Resources`, walking up the `/Pages` `/Parent` chain if inherited.
fn page_resources(doc: &Document, page: ObjNum) -> Option<Object> {
    let mut cur = Some(page);
    let mut depth = 0;
    while let Some(n) = cur {
        depth += 1;
        if depth > 64 {
            break;
        }
        let d = doc.get(n).and_then(|o| o.as_dict())?;
        if let Some(r) = d.get("Resources") {
            return Some(r.clone());
        }
        cur = d.get("Parent").and_then(|o| o.as_ref());
    }
    None
}

fn collect_usage(ctx: &mut FontCtx<'_>) {
    let pages = ctx.doc.pages();
    let mut visited: HashSet<ObjNum> = HashSet::new();
    for p in pages {
        let Some(pd) = ctx.doc.get(p).and_then(|o| o.as_dict()).cloned() else {
            continue;
        };
        let res = page_resources(ctx.doc, p);
        let streams: Vec<ObjNum> = match pd.get("Contents") {
            Some(Object::Ref(r)) => match ctx.doc.get(*r) {
                Some(Object::Stream(_)) => vec![*r],
                Some(Object::Array(a)) => a.iter().filter_map(|o| o.as_ref()).collect(),
                _ => vec![],
            },
            Some(Object::Array(a)) => a.iter().filter_map(|o| o.as_ref()).collect(),
            _ => vec![],
        };
        // Carry font state across split page content streams.
        let mut cur_font: Option<ObjNum> = None;
        let mut q_stack: Vec<Option<ObjNum>> = Vec::new();
        for s in streams {
            walk_stream(
                ctx,
                s,
                res.clone(),
                &mut visited,
                &mut cur_font,
                &mut q_stack,
            );
        }
        if let Some(r) = &res {
            walk_resources(ctx, r.clone(), &mut visited, 0);
        }
        // Annotation appearance streams (/AP -> /N, /R, /D).
        if let Some(Object::Array(annots)) = pd.get("Annots").map(|o| ctx.doc.resolve(o).clone()) {
            for a in annots {
                let Some(ad) = ctx.doc.resolve_dict(&a).cloned() else {
                    continue;
                };
                let Some(ap) = ad.get("AP").and_then(|o| ctx.doc.resolve_dict(o)).cloned() else {
                    continue;
                };
                for (_, v) in ap.iter() {
                    match v {
                        Object::Ref(r) if matches!(ctx.doc.get(*r), Some(Object::Stream(_))) => {
                            walk_form(ctx, *r, None, &mut visited, 0);
                        }
                        o => {
                            if let Some(states) = ctx.doc.resolve(o).as_dict().cloned() {
                                for (_, sv) in states.iter() {
                                    if let Object::Ref(r) = sv
                                        && matches!(ctx.doc.get(*r), Some(Object::Stream(_)))
                                    {
                                        walk_form(ctx, *r, None, &mut visited, 0);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn walk_form(
    ctx: &mut FontCtx<'_>,
    n: ObjNum,
    parent_res: Option<Object>,
    visited: &mut HashSet<ObjNum>,
    depth: usize,
) {
    if depth > 40 || visited.contains(&n) {
        return;
    }
    let Some(Object::Stream(s)) = ctx.doc.get(n) else {
        return;
    };
    let res = s.dict.get("Resources").cloned().or(parent_res);
    let mut cur_font = None;
    let mut q_stack = Vec::new();
    walk_stream(ctx, n, res.clone(), visited, &mut cur_font, &mut q_stack);
    if let Some(r) = res {
        walk_resources(ctx, r, visited, depth + 1);
    }
}

fn walk_resources(ctx: &mut FontCtx<'_>, res: Object, visited: &mut HashSet<ObjNum>, depth: usize) {
    if depth > 40 {
        return;
    }
    if let Object::Ref(r) = res {
        if !ctx.resource_dicts.insert(r) {
            return;
        }
    } else if depth > 12 {
        return;
    }
    let Some(rd) = resources_of(ctx.doc, &res) else {
        return;
    };
    if let Some(xo) = rd
        .get("XObject")
        .and_then(|o| ctx.doc.resolve_dict(o))
        .cloned()
    {
        for (_, v) in xo.iter() {
            if let Object::Ref(r) = v {
                let is_form = matches!(
                    ctx.doc.get(*r),
                    Some(Object::Stream(s)) if s.dict.name("Subtype") == Some(b"Form")
                );
                if is_form {
                    walk_form(ctx, *r, Some(res.clone()), visited, depth + 1);
                }
            }
        }
    }
    if let Some(pat) = rd
        .get("Pattern")
        .and_then(|o| ctx.doc.resolve_dict(o))
        .cloned()
    {
        for (_, v) in pat.iter() {
            if let Object::Ref(r) = v {
                let tiling = matches!(
                    ctx.doc.get(*r),
                    Some(Object::Stream(s))
                        if s.dict.get("PatternType").and_then(|o| o.as_i64()) == Some(1)
                );
                if tiling {
                    walk_form(ctx, *r, Some(res.clone()), visited, depth + 1);
                }
            }
        }
    }
    if let Some(fonts) = rd
        .get("Font")
        .and_then(|o| ctx.doc.resolve_dict(o))
        .cloned()
    {
        for (_, v) in fonts.iter() {
            let Some(fd) = ctx.doc.resolve_dict(v).cloned() else {
                continue;
            };
            if fd.name("Subtype") != Some(b"Type3") {
                continue;
            }
            let fres = fd.get("Resources").cloned().unwrap_or_else(|| res.clone());
            if let Some(cp) = fd
                .get("CharProcs")
                .and_then(|o| ctx.doc.resolve_dict(o))
                .cloned()
            {
                for (_, c) in cp.iter() {
                    if let Object::Ref(r) = c {
                        let mut cur_font = None;
                        let mut q_stack = Vec::new();
                        walk_stream(
                            ctx,
                            *r,
                            Some(fres.clone()),
                            visited,
                            &mut cur_font,
                            &mut q_stack,
                        );
                    }
                }
            }
            if fd.has("Resources") {
                walk_resources(ctx, fres, visited, depth + 1);
            }
        }
    }
    if let Some(gs) = rd
        .get("ExtGState")
        .and_then(|o| ctx.doc.resolve_dict(o))
        .cloned()
    {
        for (_, v) in gs.iter() {
            let Some(g) = ctx.doc.resolve_dict(v).cloned() else {
                continue;
            };
            if let Some(sm) = g
                .get("SMask")
                .and_then(|o| ctx.doc.resolve_dict(o))
                .cloned()
                && let Some(Object::Ref(gr)) = sm.get("G")
            {
                walk_form(ctx, *gr, Some(res.clone()), visited, depth + 1);
            }
        }
    }
}

fn walk_stream(
    ctx: &mut FontCtx<'_>,
    n: ObjNum,
    res: Option<Object>,
    visited: &mut HashSet<ObjNum>,
    cur_font: &mut Option<ObjNum>,
    q_stack: &mut Vec<Option<ObjNum>>,
) {
    if !visited.insert(n) {
        return;
    }
    ctx.content_streams.push((n, res.clone()));
    let Some(Object::Stream(s)) = ctx.doc.get(n) else {
        return;
    };
    let Some(data) = filters::decode_full(s) else {
        return;
    };
    let font_map: HashMap<Vec<u8>, ObjNum> = res
        .as_ref()
        .and_then(|r| resources_of(ctx.doc, r))
        .and_then(|r| r.get("Font").and_then(|f| ctx.doc.resolve_dict(f)).cloned())
        .map(|f| {
            f.iter()
                .filter_map(|(k, v)| v.as_ref().map(|r| (k.clone(), r)))
                .collect()
        })
        .unwrap_or_default();

    let ops = content::parse(&data);
    let mut usage: Vec<(ObjNum, Vec<u8>)> = Vec::new();
    for op in ops {
        match op.op.as_slice() {
            b"q" => q_stack.push(*cur_font),
            b"Q" => {
                if let Some(prev) = q_stack.pop() {
                    *cur_font = prev;
                }
            }
            b"Tf" => {
                *cur_font = op
                    .args
                    .first()
                    .and_then(|o| o.as_name())
                    .and_then(|nm| font_map.get(nm).copied());
            }
            b"Tj" | b"'" => {
                if let (Some(f), Some(Object::String(s))) = (*cur_font, op.args.first()) {
                    usage.push((f, s.clone()));
                }
            }
            b"\"" => {
                if let (Some(f), Some(Object::String(s))) = (*cur_font, op.args.get(2)) {
                    usage.push((f, s.clone()));
                }
            }
            b"TJ" => {
                if let (Some(f), Some(Object::Array(arr))) = (*cur_font, op.args.first()) {
                    for x in arr {
                        if let Object::String(s) = x {
                            usage.push((f, s.clone()));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    for (f, s) in usage {
        if s.contains(&b'\n') {
            let alt: Vec<u8> = s
                .iter()
                .map(|&b| if b == b'\n' { b'\r' } else { b })
                .collect();
            ctx.font_usage.entry(f).or_default().insert(alt);
        }
        ctx.font_usage.entry(f).or_default().insert(s);
    }
}

// --------------------------------------------------------------- font repair

fn fix_fonts(ctx: &mut FontCtx<'_>) {
    let mut fonts: Vec<ObjNum> = Vec::new();
    for (n, o) in ctx.doc.objects.iter() {
        if let Some(d) = o.as_dict() {
            let st = d.name("Subtype").unwrap_or(b"");
            let is_font = d.is_type("Font")
                || (matches!(
                    st,
                    b"Type1" | b"TrueType" | b"Type3" | b"Type0" | b"MMType1"
                ) && (d.has("BaseFont") || d.has("FontDescriptor") || d.has("CharProcs")));
            if is_font && !matches!(st, b"CIDFontType0" | b"CIDFontType2") {
                fonts.push(*n);
            }
        }
    }
    unshare(ctx, &fonts);
    for n in fonts {
        let used: BTreeSet<Vec<u8>> = ctx
            .font_usage
            .get(&n)
            .map(|s| s.iter().cloned().collect())
            .unwrap_or_default();
        if let Some(d) = ctx.doc.get(n).and_then(|o| o.as_dict()).cloned()
            && !used.is_empty()
        {
            if !d.is_type("Font") {
                set_key(ctx, n, "Type", Object::name("Font"));
            }
            if d.name("Subtype") != Some(b"Type3") && d.name("BaseFont").is_none() {
                let fname = resolve_dict_owned(ctx, d.get("FontDescriptor"))
                    .and_then(|f| f.name("FontName").map(|x| x.to_vec()))
                    .unwrap_or_else(|| format!("Font{n}").into_bytes());
                set_key(ctx, n, "BaseFont", Object::Name(fname));
            }
        }
        let Some(d) = ctx.doc.get(n).and_then(|o| o.as_dict()).cloned() else {
            continue;
        };
        match d.name("Subtype").unwrap_or(b"") {
            b"Type3" => {
                if !used.is_empty() {
                    fix_type3(ctx, n, d, &used);
                }
            }
            b"Type0" => fix_type0(ctx, n, d, &used),
            _ => fix_simple(ctx, n, d, &used),
        }
    }
}

/// Fonts that share a descriptor or a descendant font get their own copies,
/// so each can be rebuilt independently.
fn unshare(ctx: &mut FontCtx<'_>, fonts: &[ObjNum]) {
    let mut seen_desc: HashSet<ObjNum> = HashSet::new();
    let mut seen_fd: HashSet<ObjNum> = HashSet::new();
    for &n in fonts {
        let Some(d) = ctx.doc.get(n).and_then(|o| o.as_dict()).cloned() else {
            continue;
        };
        let mut targets = vec![n];
        if d.name("Subtype") == Some(b"Type0")
            && let Some(Object::Array(a)) =
                d.get("DescendantFonts").map(|o| ctx.doc.resolve(o).clone())
            && let Some(Object::Ref(r)) = a.first()
        {
            let r = *r;
            if !seen_desc.insert(r) {
                if let Some(copy) = ctx.doc.get(r).cloned() {
                    let c = ctx.doc.add(copy);
                    set_key(
                        ctx,
                        n,
                        "DescendantFonts",
                        Object::Array(vec![Object::Ref(c)]),
                    );
                    targets.push(c);
                }
            } else {
                targets.push(r);
            }
        }
        for t in targets {
            let fd = ctx
                .doc
                .get(t)
                .and_then(|o| o.as_dict())
                .and_then(|x| x.get("FontDescriptor"))
                .cloned();
            if let Some(Object::Ref(r)) = fd
                && !seen_fd.insert(r)
                && let Some(copy) = ctx.doc.get(r).cloned()
            {
                let c = ctx.doc.add(copy);
                set_key(ctx, t, "FontDescriptor", Object::Ref(c));
            }
        }
    }
}

pub(crate) fn resolve_dict_owned(ctx: &FontCtx<'_>, o: Option<&Object>) -> Option<Dict> {
    o.and_then(|o| ctx.doc.resolve_dict(o)).cloned()
}

pub(crate) fn stream_bytes(ctx: &FontCtx<'_>, o: Option<&Object>) -> Option<Vec<u8>> {
    let o = ctx.doc.resolve(o?);
    filters::decode_full(o.as_stream()?)
}

/// Make the FontDescriptor an indirect object and return its number.
pub(crate) fn descriptor_num(ctx: &mut FontCtx<'_>, font: ObjNum) -> ObjNum {
    let fd = ctx
        .doc
        .get(font)
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("FontDescriptor"))
        .cloned();
    match fd {
        Some(Object::Ref(r)) if ctx.doc.get(r).and_then(|o| o.as_dict()).is_some() => {
            ctx.claimed_descriptors.insert(r);
            r
        }
        Some(Object::Dict(d)) => {
            let r = ctx.doc.add(Object::Dict(d));
            ctx.claimed_descriptors.insert(r);
            set_key(ctx, font, "FontDescriptor", Object::Ref(r));
            r
        }
        _ => {
            let r = ctx.doc.add(Object::Dict(
                crate::dict! { "Type" => Object::name("FontDescriptor") },
            ));
            set_key(ctx, font, "FontDescriptor", Object::Ref(r));
            r
        }
    }
}

pub(crate) fn set_key(ctx: &mut FontCtx<'_>, n: ObjNum, k: &str, v: Object) {
    if let Some(d) = ctx.doc.get_mut(n).and_then(|o| o.as_dict_mut()) {
        d.set(k, v);
    }
}

pub(crate) fn remove_key(ctx: &mut FontCtx<'_>, n: ObjNum, k: &str) -> bool {
    ctx.doc
        .get_mut(n)
        .and_then(|o| o.as_dict_mut())
        .and_then(|d| d.remove(k))
        .is_some()
}

pub(crate) fn font_name(d: &Dict) -> String {
    d.name("BaseFont")
        .map(|n| String::from_utf8_lossy(n).into_owned())
        .unwrap_or_else(|| "Unnamed".into())
}

fn flags_of(fd: Option<&Dict>) -> i64 {
    fd.and_then(|d| d.get("Flags"))
        .and_then(|o| o.as_i64())
        .unwrap_or(0)
}

/// Widths array lookup.
pub(crate) fn pdf_width(ctx: &FontCtx<'_>, d: &Dict, fd: Option<&Dict>, code: u8) -> Option<f64> {
    let first = d
        .get("FirstChar")
        .map(|o| ctx.doc.resolve(o))
        .and_then(|o| o.as_i64())?;
    let w = d
        .get("Widths")
        .map(|o| ctx.doc.resolve(o))
        .and_then(|o| o.as_array())?;
    let i = code as i64 - first;
    if i >= 0 && (i as usize) < w.len() {
        return ctx.doc.resolve(&w[i as usize]).as_f64();
    }
    fd.and_then(|f| f.get("MissingWidth"))
        .and_then(|o| ctx.doc.resolve(o).as_f64())
        .or(Some(0.0))
}

pub(crate) fn has_widths(ctx: &FontCtx<'_>, d: &Dict) -> bool {
    d.get("Widths")
        .map(|o| ctx.doc.resolve(o))
        .and_then(|o| o.as_array())
        .is_some_and(|a| !a.is_empty())
        && d.has("FirstChar")
}

fn pick_family(name: &str, flags: i64) -> (Family, bool, bool) {
    let lname = name.to_ascii_lowercase();
    let bold = ["bold", "black", "heavy", "semibold", "demi"]
        .iter()
        .any(|k| lname.contains(k))
        || flags & FLAG_FORCEBOLD != 0;
    let italic = lname.contains("italic") || lname.contains("oblique") || flags & FLAG_ITALIC != 0;
    let fam = if lname.contains("symbol") {
        Family::Symbol
    } else if lname.contains("dingbat") || lname.contains("wingding") || lname.contains("webding") {
        Family::Dingbats
    } else if flags & FLAG_FIXED != 0
        || ["courier", "mono", "consol", "typewriter", "lucidaconsole"]
            .iter()
            .any(|k| lname.contains(k))
    {
        Family::Mono
    } else if flags & FLAG_SERIF != 0
        || [
            "times", "roman", "serif", "georgia", "garamond", "book", "century", "cambria",
            "palatino", "minion", "bodoni",
        ]
        .iter()
        .any(|k| lname.contains(k))
            && !lname.contains("sans")
    {
        Family::Serif
    } else {
        Family::Sans
    };
    (fam, bold, italic)
}

/// The program to embed for a missing font, or `None` to leave it missing.
fn substitute(ctx: &FontCtx<'_>, name: &str, fd: Option<&Dict>) -> Option<FontProgram> {
    let matching = MATCHING.with(|m| m.borrow().is_some());
    if !matching {
        return Some(substitute_any(ctx, name, flags_of(fd)));
    }
    let stem = std14_name(name)
        .map(|s| refine_std14_style(s, fd))
        .and_then(subst::width_match);
    let found = stem
        .and_then(subst::supplied)
        .filter(|p| p.tt().is_some_and(|t| t.has_glyf()));
    MATCHING.with(|m| {
        if let Some(met) = m.borrow_mut().as_mut() {
            met.insert(MissingFont {
                name: encoding::strip_subset(name).to_string(),
                substitute: stem,
                embedded: found.is_some(),
            });
        }
    });
    found
}

fn substitute_any(ctx: &FontCtx<'_>, name: &str, flags: i64) -> FontProgram {
    if let Some(p) = subst::find_named(name, &ctx.font_dirs, ctx.system_fonts)
        && p.tt().is_some_and(|t| t.has_glyf())
    {
        return p;
    }
    let (fam, bold, italic) = match std14_name(name) {
        Some(s) => {
            let b = s.contains("Bold");
            let i = s.contains("Oblique") || s.contains("Italic");
            let f = if s.starts_with("Courier") {
                Family::Mono
            } else if s.starts_with("Times") {
                Family::Serif
            } else if s == "Symbol" {
                Family::Symbol
            } else if s == "ZapfDingbats" {
                Family::Dingbats
            } else {
                Family::Sans
            };
            (f, b, i)
        }
        None => pick_family(name, flags),
    };
    subst::find_family(name, fam, bold, italic, &ctx.font_dirs, ctx.system_fonts)
}

/// The better reading of a glyph that two code points share. Some fonts map their quotes and
/// dashes from the Windows-1252 control range as well, where they mean nothing.
fn plainer(a: u32, b: u32) -> u32 {
    let key = |u: u32| (tounicode::is_control(u), u);
    if key(a) <= key(b) { a } else { b }
}

fn unicode_cmap(tt: &TtFont) -> Option<HashMap<u32, u16>> {
    let cm = tt.cmaps();
    cm.iter()
        .find(|c| c.platform == 3 && c.encoding == 10)
        .or_else(|| cm.iter().find(|c| c.platform == 3 && c.encoding == 1))
        .or_else(|| cm.iter().find(|c| c.platform == 0))
        .map(|c| c.map.clone())
}

/// Codes used with a simple font.
fn simple_codes(used: &BTreeSet<Vec<u8>>) -> BTreeSet<u8> {
    used.iter().flat_map(|s| s.iter().copied()).collect()
}

fn existing_tounicode(ctx: &FontCtx<'_>, d: &Dict) -> Option<CMap> {
    let data = stream_bytes(ctx, d.get("ToUnicode"))?;
    Some(CMap::parse(&data))
}

// --------------------------------------------------------------- simple

/// Returns true if an already-embedded simple TrueType font already satisfies PDF/UA-1
/// clauses 7.21.5, 7.21.6, and 7.21.8 for all used codes, so its original program bytes
/// can be preserved untouched for exact visual fidelity.
fn embedded_tt_is_clean(
    ctx: &mut FontCtx<'_>,
    n: ObjNum,
    d: &Dict,
    fd: Option<&Dict>,
    tt: &TtFont<'_>,
    codes: &BTreeSet<u8>,
    name: &str,
) -> bool {
    let flags = flags_of(fd);
    let symbolic = flags & FLAG_SYMBOLIC != 0 && flags & FLAG_NONSYMBOLIC == 0;
    let std = std14_name(name);
    let enc = simple_encoding(ctx.doc, d, None, symbolic, std);
    let has_enc = d.has("Encoding");
    let cms = tt.cmaps();
    let post = tt.post_names();
    let widths_known = has_widths(ctx, d);

    // Clause 7.21.6 encoding and cmap checks
    let has_30 = cms.iter().any(|c| c.platform == 3 && c.encoding == 0);
    if symbolic {
        if has_enc {
            return false;
        }
        if cms.len() != 1 && !has_30 {
            return false;
        }
    } else {
        let non_sym_cmaps = cms
            .iter()
            .filter(|c| !(c.platform == 3 && c.encoding == 0))
            .count();
        if non_sym_cmaps == 0 {
            return false;
        }
        let base_ok = matches!(
            enc.base.as_deref(),
            Some(b"WinAnsiEncoding" | b"MacRomanEncoding")
        );
        if !base_ok {
            return false;
        }
        if enc.has_differences {
            for &c in codes {
                if let Some(gname) = enc.get(c)
                    && !is_agl_name(gname)
                    && glyph_unicode(gname).is_none()
                {
                    return false;
                }
            }
        }
    }

    // Reverse Unicode cmap hints for tounicode::complete even when untouched.
    let rev: HashMap<u16, u32> = {
        let mut m = HashMap::new();
        if let Some(c) = cms
            .iter()
            .find(|c| c.platform == 3 && (c.encoding == 1 || c.encoding == 10))
        {
            for (&u, &g) in &c.map {
                m.entry(g)
                    .and_modify(|x: &mut u32| *x = (*x).min(u))
                    .or_insert(u);
            }
        }
        m
    };

    for &c in codes {
        let Some(g) = tt_glyph(tt, &cms, &post, &enc, symbolic, has_enc, c) else {
            return false;
        };
        if widths_known {
            let pw = pdf_width(ctx, d, fd, c).unwrap_or(0.0);
            if (tt.width1000(g) - pw).abs() > 1.0 {
                return false;
            }
        }
        if let Some(&u) = rev.get(&g)
            && let Some(ch) = char::from_u32(u)
        {
            ctx.unicode_hints
                .entry(n)
                .or_default()
                .entry(c as u32)
                .or_insert_with(|| ch.to_string());
        }
    }
    true
}

fn fix_simple(ctx: &mut FontCtx<'_>, n: ObjNum, d: Dict, used: &BTreeSet<Vec<u8>>) {
    let fd = resolve_dict_owned(ctx, d.get("FontDescriptor"));
    let name = font_name(&d);
    let codes = simple_codes(used);
    if codes.is_empty() {
        // Unused font: still drop any stale CharSet on its descriptor if present.
        if let Some(Object::Ref(fdn)) = d.get("FontDescriptor").cloned()
            && remove_key(ctx, fdn, "CharSet")
        {
            ctx.fix("removed CharSet");
        }
        return;
    }
    let ff2 = fd
        .as_ref()
        .and_then(|f| stream_bytes(ctx, f.get("FontFile2")));
    let ff1 = fd.as_ref().is_some_and(|f| f.has("FontFile"));
    let ff3 = fd.as_ref().is_some_and(|f| f.has("FontFile3"));
    if let Some(prog) = ff2 {
        if let Some(tt) = TtFont::parse(&prog).filter(|t| t.has_glyf()) {
            if let Some(Object::Ref(fdn)) = d.get("FontDescriptor").cloned()
                && remove_key(ctx, fdn, "CharSet")
            {
                ctx.fix("removed CharSet");
            }
            if embedded_tt_is_clean(ctx, n, &d, fd.as_ref(), &tt, &codes, &name) {
                return;
            }
            rebuild_truetype(ctx, n, &d, fd.as_ref(), &prog, &codes, &name, false);
            return;
        }
        ctx.warn(format!(
            "font {name}: embedded TrueType program unusable, substituted"
        ));
    } else if ff1 || ff3 {
        type1::fix_embedded_simple(ctx, n, &d, fd.as_ref(), &codes);
        return;
    }
    // Not embedded: prefer URW Base-35 CFF when the descriptor lacks /FontFamily and the
    // BaseFont is a Standard-14 alias (matching poppler's Base-14 substitution for ~1.0 SSIM).
    let has_font_family = fd.as_ref().is_some_and(|f| f.get("FontFamily").is_some());
    let matching = MATCHING.with(|m| m.borrow().is_some());
    if !matching
        && !has_font_family
        && let Some(std_raw) = std14_name(&name)
    {
        let std = refine_std14_style(std_raw, fd.as_ref());
        if let Some((cff_data, origin)) = subst::find_urw_base14_cff(std) {
            embed_cff_simple(ctx, n, &d, fd.as_ref(), &cff_data, &codes, &name, std);
            ctx.fix("embedded missing font (URW CFF substitute)");
            ctx.warn(format!(
                "font {name} was not embedded; embedded {origin} in its place"
            ));
            return;
        }
    }
    // Otherwise substitute with metric-compatible system or bundled TrueType font.
    let Some(prog) = substitute(ctx, &name, fd.as_ref()) else {
        return;
    };
    let data = prog.data.clone();
    rebuild_truetype(ctx, n, &d, fd.as_ref(), &data, &codes, &name, true);
    ctx.fix("embedded missing font (substitute)");
    ctx.warn(format!(
        "font {name} was not embedded; embedded {} in its place",
        prog.origin
    ));
}

fn refine_std14_style(std: &'static str, fd: Option<&Dict>) -> &'static str {
    let Some(fd) = fd else {
        return std;
    };
    let flags = flags_of(Some(fd));
    let bold = flags & FLAG_FORCEBOLD != 0
        || fd
            .get("FontWeight")
            .and_then(|o| o.as_f64())
            .is_some_and(|w| w >= 600.0);
    let italic = flags & FLAG_ITALIC != 0
        || fd
            .get("ItalicAngle")
            .and_then(|o| o.as_f64())
            .is_some_and(|a| a.abs() > 0.5);
    match std {
        "Times-Roman" => match (bold, italic) {
            (true, true) => "Times-BoldItalic",
            (true, false) => "Times-Bold",
            (false, true) => "Times-Italic",
            (false, false) => "Times-Roman",
        },
        "Helvetica" => match (bold, italic) {
            (true, true) => "Helvetica-BoldOblique",
            (true, false) => "Helvetica-Bold",
            (false, true) => "Helvetica-Oblique",
            (false, false) => "Helvetica",
        },
        "Courier" => match (bold, italic) {
            (true, true) => "Courier-BoldOblique",
            (true, false) => "Courier-Bold",
            (false, true) => "Courier-Oblique",
            (false, false) => "Courier",
        },
        other => other,
    }
}

#[allow(clippy::too_many_arguments)]
fn embed_cff_simple(
    ctx: &mut FontCtx<'_>,
    n: ObjNum,
    d: &Dict,
    fd: Option<&Dict>,
    cff_data: &[u8],
    codes: &BTreeSet<u8>,
    name: &str,
    std_name: &str,
) {
    let fdn = descriptor_num(ctx, n);
    let mut s = Stream::default();
    filters::set_stream_data(&mut s, cff_data, &[]);
    s.dict.set("Subtype", Object::name("Type1C"));
    let ffn = ctx.doc.add(Object::Stream(s));

    // Ensure font dictionary has Subtype /Type1 and Widths if missing.
    let need_widths = !has_widths(ctx, d);
    let std_metrics = std14(std_name);
    let flags = flags_of(fd);
    let symbolic = flags & FLAG_SYMBOLIC != 0 && flags & FLAG_NONSYMBOLIC == 0;
    let enc = simple_encoding(ctx.doc, d, None, symbolic, Some(std_name));
    if let Some(fdict) = ctx.doc.get_mut(n).and_then(|o| o.as_dict_mut()) {
        fdict.set("Subtype", Object::name("Type1"));
        if !fdict.has("BaseFont") {
            fdict.set("BaseFont", Object::Name(name.as_bytes().to_vec()));
        }
        if need_widths && let (Some(&first), Some(&last)) = (codes.first(), codes.last()) {
            let mut warr = Vec::with_capacity((last - first) as usize + 1);
            for c in first..=last {
                let w = enc
                    .get(c)
                    .and_then(|nm| std_metrics.and_then(|m| std14_width(m, nm)))
                    .unwrap_or(0);
                warr.push(Object::Int(i64::from(w)));
            }
            fdict.set("FirstChar", i64::from(first));
            fdict.set("LastChar", i64::from(last));
            fdict.set("Widths", Object::Array(warr));
        }
    }
    if let Some(fdd) = ctx.doc.get_mut(fdn).and_then(|o| o.as_dict_mut()) {
        fdd.set("Type", Object::name("FontDescriptor"));
        if !fdd.has("FontName") {
            fdd.set("FontName", Object::Name(name.as_bytes().to_vec()));
        }
        if !fdd.has("Flags") {
            let default_flags = if matches!(std_name, "Symbol" | "ZapfDingbats") {
                FLAG_SYMBOLIC
            } else {
                FLAG_NONSYMBOLIC
            };
            fdd.set("Flags", default_flags);
        }
        if !fdd.has("FontBBox") {
            fdd.set(
                "FontBBox",
                Object::Array(vec![(-200).into(), (-250).into(), 1200.into(), 950.into()]),
            );
        }
        for (k, v) in [
            ("Ascent", 800i64),
            ("Descent", -200),
            ("CapHeight", 700),
            ("ItalicAngle", 0),
            ("StemV", 80),
        ] {
            if !fdd.has(k) {
                fdd.set(k, v);
            }
        }
        fdd.remove("FontFile");
        fdd.remove("FontFile2");
        fdd.remove("CharSet");
        fdd.set("FontFile3", Object::Ref(ffn));
    }
    // Now run Type1/CFF width matching and missing-glyph repair on the newly embedded CFF.
    let updated_d = ctx
        .doc
        .get(n)
        .and_then(|o| o.as_dict())
        .cloned()
        .unwrap_or_else(|| d.clone());
    let updated_fd = resolve_dict_owned(ctx, updated_d.get("FontDescriptor"));
    type1::fix_embedded_simple(ctx, n, &updated_d, updated_fd.as_ref(), codes);
}

/// Glyph for a code in an embedded TrueType program (viewer resolution rules).
fn tt_glyph(
    tt: &TtFont,
    cms: &[truetype::CmapSub],
    post: &HashMap<String, u16>,
    enc: &SimpleEncoding,
    symbolic: bool,
    has_enc: bool,
    code: u8,
) -> Option<u16> {
    let get = |p: u16, e: u16| cms.iter().find(|c| c.platform == p && c.encoding == e);
    let valid = |g: u16| g != 0 && g < tt.num_glyphs;
    let c31 = get(3, 1).or_else(|| get(3, 10));
    let c30 = get(3, 0);
    let c10 = get(1, 0);
    let name = enc.get(code);
    // "g123" / "glyph123" / "gid123": glyph index written as a name
    if let Some(nm) = name {
        let digits = nm
            .strip_prefix("glyph")
            .or_else(|| nm.strip_prefix("gid"))
            .or_else(|| nm.strip_prefix('g'));
        if let Some(dg) = digits
            && !dg.is_empty()
            && dg.bytes().all(|b| b.is_ascii_digit())
            && post.get(nm).is_none()
            && let Ok(g) = dg.parse::<u16>()
            && valid(g)
        {
            return Some(g);
        }
    }
    if !symbolic || (has_enc && c31.is_some() && c30.is_none()) {
        if let (Some(c), Some(nm)) = (c31, name)
            && let Some(u) = glyph_unicode(nm)
            && let Some(&g) = c.map.get(&u)
            && valid(g)
        {
            return Some(g);
        }
        if let (Some(c), Some(nm)) = (c10, name)
            && let Some(mc) = encoding::mac_roman_code(nm)
            && let Some(&g) = c.map.get(&(mc as u32))
            && valid(g)
        {
            return Some(g);
        }
        if let Some(nm) = name
            && let Some(&g) = post.get(nm)
            && valid(g)
        {
            return Some(g);
        }
    }
    if let Some(c) = c30 {
        for base in [0u32, 0xF000, 0xF100, 0xF200] {
            if let Some(&g) = c.map.get(&(base + code as u32))
                && valid(g)
            {
                return Some(g);
            }
        }
    }
    if let Some(c) = c10
        && let Some(&g) = c.map.get(&(code as u32))
        && valid(g)
    {
        return Some(g);
    }
    if let Some(c) = c31 {
        if let Some(u) = name.and_then(glyph_unicode)
            && let Some(&g) = c.map.get(&u)
            && valid(g)
        {
            return Some(g);
        }
        if let Some(&g) = c.map.get(&(code as u32))
            && valid(g)
        {
            return Some(g);
        }
    }
    if let Some(c) = cms.first()
        && let Some(&g) = c.map.get(&(code as u32))
        && valid(g)
    {
        return Some(g);
    }
    if let Some(nm) = name
        && let Some(&g) = post.get(nm)
        && valid(g)
    {
        return Some(g);
    }
    if cms.is_empty() && valid(code as u16) {
        return Some(code as u16);
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn rebuild_truetype(
    ctx: &mut FontCtx<'_>,
    n: ObjNum,
    d: &Dict,
    fd: Option<&Dict>,
    prog: &[u8],
    codes: &BTreeSet<u8>,
    name: &str,
    substituted: bool,
) {
    let Some(tt) = TtFont::parse(prog) else {
        return;
    };
    let flags = flags_of(fd);
    let symbolic = flags & FLAG_SYMBOLIC != 0 && flags & FLAG_NONSYMBOLIC == 0;
    let std = std14_name(name);
    let std_metrics = std.and_then(std14);
    let builtin: Option<[Option<String>; 256]> = None;
    let enc = simple_encoding(ctx.doc, d, builtin.as_ref(), symbolic, std);
    let has_enc = d.has("Encoding");
    let tounicode = existing_tounicode(ctx, d);
    let cms = tt.cmaps();
    let post = tt.post_names();
    let ucmap = if substituted { unicode_cmap(&tt) } else { None };
    let widths_known = has_widths(ctx, d);
    // Codes to carry: used codes plus every code in the Widths range.
    let mut all: BTreeSet<u8> = codes.clone();
    if let (Some(first), Some(w)) = (
        d.get("FirstChar")
            .map(|o| ctx.doc.resolve(o))
            .and_then(|o| o.as_i64()),
        d.get("Widths")
            .map(|o| ctx.doc.resolve(o))
            .and_then(|o| o.as_array()),
    ) {
        for i in 0..w.len() {
            let c = first + i as i64;
            if (0..256).contains(&c) {
                all.insert(c as u8);
            }
        }
    }
    // Reverse Unicode cmap of the source program: glyph -> character.
    let rev: HashMap<u16, u32> = {
        let mut m = HashMap::new();
        if let Some(c) = cms
            .iter()
            .find(|c| c.platform == 3 && (c.encoding == 1 || c.encoding == 10))
        {
            for (&u, &g) in &c.map {
                m.entry(g)
                    .and_modify(|x: &mut u32| *x = (*x).min(u))
                    .or_insert(u);
            }
        }
        m
    };
    let mut wants = Vec::new();
    let mut uni: Vec<(u32, usize, String)> = Vec::new();
    let mut missing = 0;
    for &c in &all {
        let text: Option<String> = tounicode
            .as_ref()
            .and_then(|t| t.bf.get(&(c as u32)).cloned())
            .or_else(|| enc.get(c).and_then(encoding::glyph_text));
        let gid = if substituted {
            let u = text
                .as_ref()
                .and_then(|t| t.chars().next())
                .map(|ch| ch as u32)
                .or_else(|| {
                    if std == Some("Symbol") || std == Some("ZapfDingbats") {
                        None
                    } else if symbolic && !has_enc {
                        Some(c as u32)
                    } else {
                        None
                    }
                });
            u.and_then(|u| ucmap.as_ref().and_then(|m| m.get(&u).copied()))
                .filter(|&g| g != 0)
        } else {
            tt_glyph(&tt, &cms, &post, &enc, symbolic, has_enc, c)
        };
        if gid.is_none() && codes.contains(&c) {
            missing += 1;
        }
        let width = if widths_known {
            pdf_width(ctx, d, fd, c).unwrap_or(0.0)
        } else if let (Some(m), Some(nm)) = (std_metrics, enc.get(c)) {
            std14_width(m, nm).map(|w| w as f64).unwrap_or(0.0)
        } else if let Some(g) = gid {
            tt.width1000(g)
        } else {
            fd.and_then(|f| f.get("MissingWidth"))
                .and_then(|o| ctx.doc.resolve(o).as_f64())
                .unwrap_or(0.0)
        };
        let text = text.or_else(|| {
            gid.and_then(|g| rev.get(&g))
                .and_then(|&u| char::from_u32(u))
                .map(|ch| ch.to_string())
        });
        if let Some(t) = &text {
            uni.push((c as u32, 1, t.clone()));
            ctx.unicode_hints
                .entry(n)
                .or_default()
                .insert(c as u32, t.clone());
        }
        wants.push(Want {
            key: c as u32,
            gid,
            width,
        });
    }
    if missing > 0 {
        ctx.fix("mapped missing glyphs to blank glyphs");
    }
    let Some(rb) = truetype::rebuild(&tt, &wants, substituted, true) else {
        ctx.warn(format!("font {name}: could not rebuild TrueType program"));
        return;
    };
    let fdn = descriptor_num(ctx, n);
    let (first, last) = match (wants.first(), wants.last()) {
        (Some(a), Some(b)) => (a.key as i64, b.key as i64),
        _ => (32, 32),
    };
    let mut warr = Vec::new();
    for c in first..=last {
        let w = wants
            .iter()
            .find(|x| x.key == c as u32)
            .map(|x| x.width)
            .unwrap_or(0.0);
        warr.push(if w.fract() == 0.0 {
            Object::Int(w as i64)
        } else {
            Object::Real(w)
        });
    }
    let mut s = Stream::default();
    filters::set_stream_data(&mut s, &rb.font, &[]);
    s.dict.set("Length1", rb.font.len() as i64);
    let ffn = ctx.doc.add(Object::Stream(s));
    let had_tounicode = d.has("ToUnicode");
    {
        let fdict = ctx.doc.get_mut(n).and_then(|o| o.as_dict_mut()).unwrap();
        fdict.set("Subtype", Object::name("TrueType"));
        fdict.set("FirstChar", first);
        fdict.set("LastChar", last);
        fdict.set("Widths", Object::Array(warr));
        fdict.remove("Encoding");
        if !fdict.has("BaseFont") {
            fdict.set("BaseFont", Object::Name(name.as_bytes().to_vec()));
        }
    }
    if !had_tounicode && !uni.is_empty() {
        let tu = cmap::write_tounicode(&uni);
        let mut ts = Stream::default();
        filters::set_stream_data(&mut ts, &tu, &[]);
        let tn = ctx.doc.add(Object::Stream(ts));
        set_key(ctx, n, "ToUnicode", Object::Ref(tn));
    }
    let base = font_name(ctx.doc.get(n).and_then(|o| o.as_dict()).unwrap());
    let upem = tt.upem as f64;
    let head = tt.table(b"head").unwrap_or(&[]);
    let sc = |v: i16| (v as f64 * 1000.0 / upem).round() as i64;
    let bbox: Vec<Object> = (0..4)
        .map(|i| Object::Int(sc(truetype::i16_at(head, 36 + i * 2).unwrap_or(0))))
        .collect();
    let os2 = tt.table(b"OS/2");
    let hhea = tt.table(b"hhea");
    let ascent = os2
        .and_then(|t| truetype::i16_at(t, 68))
        .or_else(|| hhea.and_then(|h| truetype::i16_at(h, 4)))
        .map(sc)
        .unwrap_or(800);
    let descent = os2
        .and_then(|t| truetype::i16_at(t, 70))
        .or_else(|| hhea.and_then(|h| truetype::i16_at(h, 6)))
        .map(sc)
        .unwrap_or(-200);
    let cap = os2
        .filter(|t| t.len() >= 90)
        .and_then(|t| truetype::i16_at(t, 88))
        .map(sc)
        .unwrap_or(700);
    let italic_angle = tt
        .table(b"post")
        .and_then(|p| truetype::u32_at(p, 4))
        .map(|v| (v as i32) as f64 / 65536.0)
        .unwrap_or(0.0);
    let fdd = ctx.doc.get_mut(fdn).and_then(|o| o.as_dict_mut()).unwrap();
    fdd.set("Type", Object::name("FontDescriptor"));
    fdd.set("FontName", Object::Name(base.into_bytes()));
    let mut fl = fdd.get("Flags").and_then(|o| o.as_i64()).unwrap_or(0);
    fl = (fl | FLAG_SYMBOLIC) & !FLAG_NONSYMBOLIC;
    fdd.set("Flags", fl);
    if substituted || !fdd.has("FontBBox") {
        fdd.set("FontBBox", Object::Array(bbox));
    }
    for (k, v) in [("Ascent", ascent), ("Descent", descent), ("CapHeight", cap)] {
        if substituted || !fdd.has(k) {
            fdd.set(k, v);
        }
    }
    if !fdd.has("ItalicAngle") {
        fdd.set("ItalicAngle", Object::Real(italic_angle));
    }
    if !fdd.has("StemV") {
        fdd.set("StemV", 80);
    }
    fdd.remove("FontFile");
    fdd.remove("FontFile3");
    fdd.remove("CharSet");
    fdd.set("FontFile2", Object::Ref(ffn));
    if !substituted {
        ctx.fix("normalised embedded TrueType font");
    }
}

// --------------------------------------------------------------- Type 3

fn fix_type3(ctx: &mut FontCtx<'_>, n: ObjNum, d: Dict, used: &BTreeSet<Vec<u8>>) {
    let codes = simple_codes(used);
    let enc = resolve_dict_owned(ctx, d.get("Encoding")).unwrap_or_default();
    let mut names: [Option<Vec<u8>>; 256] = std::array::from_fn(|_| None);
    if let Some(diffs) = enc
        .get("Differences")
        .map(|o| ctx.doc.resolve(o).clone())
        .and_then(|o| o.as_array().cloned())
    {
        let mut code = 0i64;
        for o in diffs {
            match ctx.doc.resolve(&o) {
                Object::Int(i) => code = *i,
                Object::Name(nm) => {
                    if (0..256).contains(&code) {
                        names[code as usize] = Some(nm.clone());
                    }
                    code += 1;
                }
                _ => {}
            }
        }
    }
    let cp_obj = d.get("CharProcs").cloned();
    let mut cp = resolve_dict_owned(ctx, cp_obj.as_ref()).unwrap_or_default();
    let mut new_diffs: Vec<(u8, Vec<u8>)> = Vec::new();
    let mut changed = false;
    for c in codes {
        let nm = names[c as usize].clone();
        let present = nm
            .as_ref()
            .is_some_and(|nm| cp.get(std::str::from_utf8(nm).unwrap_or("")).is_some());
        if present {
            continue;
        }
        let nm = nm.unwrap_or_else(|| format!("g{c}").into_bytes());
        if names[c as usize].is_none() {
            new_diffs.push((c, nm.clone()));
        }
        let w = pdf_width(ctx, &d, None, c).unwrap_or(0.0);
        let mut s = Stream::default();
        let body = format!("{} 0 d0\n", crate::lexer_fmt(w));
        filters::set_stream_data(&mut s, body.as_bytes(), &[]);
        let sn = ctx.doc.add(Object::Stream(s));
        cp.set_raw(nm, Object::Ref(sn));
        changed = true;
    }
    if !changed {
        return;
    }
    ctx.fix("added blank Type 3 glyphs for undefined codes");
    match cp_obj {
        Some(Object::Ref(r)) => {
            ctx.doc.objects.insert(r, Object::Dict(cp));
        }
        _ => set_key(ctx, n, "CharProcs", Object::Dict(cp)),
    }
    if !new_diffs.is_empty() {
        let mut enc2 = enc.clone();
        let mut diffs = enc2
            .get("Differences")
            .map(|o| ctx.doc.resolve(o).clone())
            .and_then(|o| o.as_array().cloned())
            .unwrap_or_default();
        for (c, nm) in new_diffs {
            diffs.push(Object::Int(c as i64));
            diffs.push(Object::Name(nm));
        }
        enc2.set("Differences", Object::Array(diffs));
        enc2.set("Type", Object::name("Encoding"));
        match d.get("Encoding") {
            Some(Object::Ref(r)) => {
                ctx.doc.objects.insert(*r, Object::Dict(enc2));
            }
            _ => set_key(ctx, n, "Encoding", Object::Dict(enc2)),
        }
    }
}

// --------------------------------------------------------------- Type 0

fn cid_widths(ctx: &FontCtx<'_>, desc: &Dict) -> (f64, BTreeMap<u32, f64>) {
    let dw = desc
        .get("DW")
        .and_then(|o| ctx.doc.resolve(o).as_f64())
        .unwrap_or(1000.0);
    let mut m = BTreeMap::new();
    if let Some(Object::Array(w)) = desc.get("W").map(|o| ctx.doc.resolve(o).clone()) {
        let mut i = 0;
        while i < w.len() {
            let first = ctx.doc.resolve(&w[i]).as_i64().unwrap_or(0);
            match w.get(i + 1).map(|o| ctx.doc.resolve(o).clone()) {
                Some(Object::Array(list)) => {
                    for (k, x) in list.iter().enumerate() {
                        if let Some(v) = ctx.doc.resolve(x).as_f64() {
                            m.insert((first + k as i64).max(0) as u32, v);
                        }
                    }
                    i += 2;
                }
                Some(o) => {
                    let last = o.as_i64().unwrap_or(first);
                    let v = w
                        .get(i + 2)
                        .and_then(|x| ctx.doc.resolve(x).as_f64())
                        .unwrap_or(dw);
                    if last >= first && last - first < 70000 {
                        for c in first..=last {
                            m.insert(c.max(0) as u32, v);
                        }
                    }
                    i += 3;
                }
                None => break,
            }
        }
    }
    (dw, m)
}

fn fix_type0(ctx: &mut FontCtx<'_>, n: ObjNum, d: Dict, used: &BTreeSet<Vec<u8>>) {
    let name = font_name(&d);
    let desc_obj = d
        .get("DescendantFonts")
        .map(|o| ctx.doc.resolve(o).clone())
        .and_then(|o| o.as_array().and_then(|a| a.first().cloned()));
    let desc_num = match desc_obj {
        Some(Object::Ref(r)) => r,
        Some(Object::Dict(dd)) => {
            let r = ctx.doc.add(Object::Dict(dd));
            set_key(
                ctx,
                n,
                "DescendantFonts",
                Object::Array(vec![Object::Ref(r)]),
            );
            r
        }
        _ => {
            ctx.warn(format!("font {name}: Type 0 font without descendant"));
            return;
        }
    };
    if !matches!(
        ctx.doc
            .get(n)
            .and_then(|o| o.as_dict())
            .and_then(|x| x.get("DescendantFonts")),
        Some(Object::Array(_))
    ) {
        set_key(
            ctx,
            n,
            "DescendantFonts",
            Object::Array(vec![Object::Ref(desc_num)]),
        );
    }
    let Some(desc) = ctx.doc.get(desc_num).and_then(|o| o.as_dict()).cloned() else {
        return;
    };
    let fdn = descriptor_num(ctx, desc_num);
    if ctx.part != 1 && remove_key(ctx, fdn, "CIDSet") {
        ctx.fix("removed CIDSet");
    }
    if used.is_empty() {
        return;
    }
    // CMap
    let cmap = match d.get("Encoding").map(|o| ctx.doc.resolve(o).clone()) {
        Some(Object::Name(nm)) if nm.starts_with(b"Identity") => CMap::identity(),
        Some(Object::Stream(s)) => filters::decode_full(&s)
            .map(|b| CMap::parse(&b))
            .unwrap_or_else(CMap::identity),
        Some(Object::Name(_)) => {
            let mut c = CMap::identity();
            c.identity = false;
            c.cid_ranges.clear();
            c
        }
        _ => CMap::identity(),
    };
    let mut cids: BTreeSet<u32> = BTreeSet::new();
    let mut cid_text: BTreeMap<u32, String> = BTreeMap::new();
    let tounicode = existing_tounicode(ctx, &d);
    let (dw0, wmap0) = cid_widths(ctx, &desc);
    let mut drop = DropSet {
        codes: Default::default(),
        cmap: Some(cmap.clone()),
    };
    for s in used {
        for (code, nb) in cmap.codes(s) {
            if cmap.cid(code, nb) == Some(0) {
                // CID 0 is .notdef by definition: remove it and keep its advance.
                drop.codes
                    .insert((code, nb), wmap0.get(&0).copied().unwrap_or(dw0));
                continue;
            }
            if let Some(cid) = cmap.cid(code, nb) {
                cids.insert(cid);
                if let Some(t) = tounicode.as_ref().and_then(|t| t.bf.get(&code)) {
                    cid_text.insert(cid, t.clone());
                }
            }
        }
    }
    if !drop.codes.is_empty() {
        ctx.drops.insert(n, drop);
    }
    // CIDSystemInfo must agree with the CMap (unless Identity).
    let cmap_ro: Option<(Vec<u8>, Vec<u8>)> =
        match d.get("Encoding").map(|o| ctx.doc.resolve(o).clone()) {
            Some(Object::Stream(s)) => s
                .dict
                .get("CIDSystemInfo")
                .and_then(|o| ctx.doc.resolve_dict(o))
                .and_then(|c| {
                    Some((
                        c.get("Registry")?.as_string()?.to_vec(),
                        c.get("Ordering")?.as_string()?.to_vec(),
                    ))
                }),
            Some(Object::Name(nm)) if !nm.starts_with(b"Identity") => {
                let s = String::from_utf8_lossy(&nm).into_owned();
                let ord = if s.starts_with("UniJIS")
                    || s.contains("RKSJ")
                    || s.starts_with("90")
                    || s.starts_with("83pv")
                    || s.starts_with("Add")
                    || s.starts_with("EUC")
                    || s.starts_with("Ext")
                    || s == "H"
                    || s == "V"
                {
                    "Japan1"
                } else if s.starts_with("UniGB") || s.starts_with("GB") {
                    "GB1"
                } else if s.starts_with("UniCNS")
                    || s.starts_with("B5")
                    || s.starts_with("ETen")
                    || s.starts_with("HKscs")
                    || s.starts_with("CNS")
                {
                    "CNS1"
                } else if s.starts_with("UniKS") || s.starts_with("KSC") {
                    "Korea1"
                } else {
                    ""
                };
                if ord.is_empty() {
                    None
                } else {
                    Some((b"Adobe".to_vec(), ord.as_bytes().to_vec()))
                }
            }
            _ => None,
        };
    if let Some((reg, ord)) = cmap_ro {
        let cur = desc
            .get("CIDSystemInfo")
            .and_then(|o| ctx.doc.resolve_dict(o))
            .cloned()
            .unwrap_or_default();
        let same = cur.get("Registry").and_then(|o| o.as_string()) == Some(&reg[..])
            && cur.get("Ordering").and_then(|o| o.as_string()) == Some(&ord[..]);
        if !same {
            let sup = cur.get("Supplement").and_then(|o| o.as_i64()).unwrap_or(0);
            set_key(
                ctx,
                desc_num,
                "CIDSystemInfo",
                Object::Dict(crate::dict! {
                    "Registry" => Object::String(reg),
                    "Ordering" => Object::String(ord),
                    "Supplement" => sup
                }),
            );
            ctx.fix("matched CIDSystemInfo to the CMap");
        }
    }
    let fd = ctx
        .doc
        .get(fdn)
        .and_then(|o| o.as_dict())
        .cloned()
        .unwrap_or_default();
    let sub = desc.name("Subtype").unwrap_or(b"").to_vec();
    let (dw, wmap) = cid_widths(ctx, &desc);
    let width_of = |cid: u32| wmap.get(&cid).copied().unwrap_or(dw);
    if sub == b"CIDFontType2" {
        if !desc.has("CIDToGIDMap") {
            set_key(ctx, desc_num, "CIDToGIDMap", Object::name("Identity"));
            ctx.fix("added CIDToGIDMap Identity");
        }
        let c2g: Option<Vec<u8>> = match desc.get("CIDToGIDMap").map(|o| ctx.doc.resolve(o).clone())
        {
            Some(Object::Stream(s)) => filters::decode_full(&s),
            _ => None,
        };
        let gid_of = |cid: u32| -> u16 {
            match &c2g {
                Some(m) => truetype::u16_at(m, cid as usize * 2).unwrap_or(0),
                None => cid.min(65535) as u16,
            }
        };
        let prog = stream_bytes(ctx, fd.get("FontFile2"));
        let parsed = prog
            .as_deref()
            .and_then(TtFont::parse)
            .filter(|t| t.has_glyf());
        if let Some(tt) = parsed {
            // Collect reverse Unicode cmap hints for tounicode::complete.
            if let Some(ucm) = unicode_cmap(&tt) {
                let mut rev: HashMap<u16, u32> = HashMap::new();
                for (&u, &g) in &ucm {
                    rev.entry(g)
                        .and_modify(|x| *x = plainer(*x, u))
                        .or_insert(u);
                }
                for s in used {
                    for (code, nb) in cmap.codes(s) {
                        if let Some(cid) = cmap.cid(code, nb)
                            && cid != 0
                        {
                            let g = gid_of(cid);
                            if let Some(&u) = rev.get(&g)
                                && let Some(ch) = char::from_u32(u)
                            {
                                ctx.unicode_hints
                                    .entry(n)
                                    .or_default()
                                    .entry(code)
                                    .or_insert_with(|| ch.to_string());
                            }
                        }
                    }
                }
            }
            // Check widths and missing glyphs for used CIDs.
            let mut bad = false;
            for &cid in &cids {
                let g = gid_of(cid);
                if g == 0 || g >= tt.num_glyphs || (tt.width1000(g) - width_of(cid)).abs() > 1.0 {
                    bad = true;
                    break;
                }
            }
            if !bad {
                return;
            }
            let wants: Vec<Want> = cids
                .iter()
                .map(|&cid| {
                    let g = gid_of(cid);
                    Want {
                        key: cid,
                        gid: if g != 0 && g < tt.num_glyphs {
                            Some(g)
                        } else {
                            None
                        },
                        width: width_of(cid),
                    }
                })
                .collect();
            let Some(rb) = truetype::rebuild(&tt, &wants, false, false) else {
                return;
            };
            let maxcid = cids.iter().copied().max().unwrap_or(0).max(match &c2g {
                Some(m) => (m.len() / 2) as u32,
                None => tt.num_glyphs as u32,
            });
            let mut map = Vec::with_capacity((maxcid as usize + 1) * 2);
            for cid in 0..=maxcid {
                map.extend_from_slice(
                    &gid_of(cid)
                        .min(tt.num_glyphs.saturating_sub(1))
                        .to_be_bytes(),
                );
            }
            for (cid, g) in &rb.map {
                let i = *cid as usize * 2;
                if i + 2 <= map.len() {
                    map[i..i + 2].copy_from_slice(&g.to_be_bytes());
                }
            }
            write_cid_font(ctx, desc_num, fdn, &rb.font, &map, &name);
            ctx.fix("normalised embedded CID TrueType font");
        } else {
            embed_cid_substitute(ctx, n, desc_num, fdn, &name, &cids, &cid_text, &width_of);
        }
    } else if sub == b"CIDFontType0" {
        if fd.has("FontFile3") {
            cff::fix_cid_cff(ctx, desc_num, fdn, &cids, &width_of);
        } else if fd.has("FontFile2") || fd.has("FontFile") {
            // mislabelled: leave
        } else {
            embed_cid_substitute(ctx, n, desc_num, fdn, &name, &cids, &cid_text, &width_of);
        }
    }
}

fn write_cid_font(
    ctx: &mut FontCtx<'_>,
    desc_num: ObjNum,
    fdn: ObjNum,
    font: &[u8],
    map: &[u8],
    name: &str,
) {
    let mut s = Stream::default();
    filters::set_stream_data(&mut s, font, &[]);
    s.dict.set("Length1", font.len() as i64);
    let ffn = ctx.doc.add(Object::Stream(s));
    let mut ms = Stream::default();
    filters::set_stream_data(&mut ms, map, &[]);
    let mn = ctx.doc.add(Object::Stream(ms));
    set_key(ctx, desc_num, "Subtype", Object::name("CIDFontType2"));
    set_key(ctx, desc_num, "CIDToGIDMap", Object::Ref(mn));
    if let Some(fdd) = ctx.doc.get_mut(fdn).and_then(|o| o.as_dict_mut()) {
        fdd.set("Type", Object::name("FontDescriptor"));
        if !fdd.has("FontName") {
            fdd.set("FontName", Object::Name(name.as_bytes().to_vec()));
        }
        fdd.remove("FontFile");
        fdd.remove("FontFile3");
        fdd.remove("CIDSet");
        fdd.set("FontFile2", Object::Ref(ffn));
        for (k, v) in [
            ("Flags", 4i64),
            ("ItalicAngle", 0),
            ("Ascent", 800),
            ("Descent", -200),
            ("CapHeight", 700),
            ("StemV", 80),
        ] {
            if !fdd.has(k) {
                fdd.set(k, v);
            }
        }
        if !fdd.has("FontBBox") {
            fdd.set(
                "FontBBox",
                vec![
                    Object::Int(0),
                    Object::Int(-200),
                    Object::Int(1000),
                    Object::Int(800),
                ],
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn embed_cid_substitute(
    ctx: &mut FontCtx<'_>,
    _font: ObjNum,
    desc_num: ObjNum,
    fdn: ObjNum,
    name: &str,
    cids: &BTreeSet<u32>,
    cid_text: &BTreeMap<u32, String>,
    width_of: &dyn Fn(u32) -> f64,
) {
    let fd = ctx
        .doc
        .get(fdn)
        .and_then(|o| o.as_dict())
        .cloned()
        .unwrap_or_default();
    let Some(prog) = substitute(ctx, name, Some(&fd)) else {
        return;
    };
    let Some(tt) = prog.tt() else { return };
    let ucm = unicode_cmap(&tt).unwrap_or_default();
    let mut missing = 0;
    let wants: Vec<Want> = cids
        .iter()
        .map(|&cid| {
            let g = cid_text
                .get(&cid)
                .and_then(|t| t.chars().next())
                .and_then(|ch| ucm.get(&(ch as u32)).copied());
            if g.is_none() {
                missing += 1;
            }
            Want {
                key: cid,
                gid: g,
                width: width_of(cid),
            }
        })
        .collect();
    if missing > 0 && cid_text.is_empty() {
        ctx.warn(format!(
            "font {name}: CID font not embedded and has no ToUnicode map; glyphs left blank"
        ));
    }
    let Some(rb) = truetype::rebuild(&tt, &wants, true, false) else {
        return;
    };
    let maxcid = cids.iter().copied().max().unwrap_or(0);
    let mut map = vec![0u8; (maxcid as usize + 1) * 2];
    for (cid, g) in &rb.map {
        let i = *cid as usize * 2;
        map[i..i + 2].copy_from_slice(&g.to_be_bytes());
    }
    write_cid_font(ctx, desc_num, fdn, &rb.font, &map, name);
    ctx.fix("embedded missing CID font (substitute)");
    ctx.warn(format!(
        "font {name} was not embedded; embedded {} in its place",
        prog.origin
    ));
}

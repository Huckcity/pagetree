//! Annotations, form fields, optional content, security, XObjects and embedded files
//! (ISO 14289-1 7.10, 7.11, 7.16, 7.18, 7.20).

use crate::structure::{ParentTree, load_role_map, resolve_role};
use crate::{add, add_at, array_of, int_of, name_of, text_of};
use pagetree_core::report::Finding;
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::object::{Dict, Object};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy)]
struct Rect {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

impl Rect {
    fn parse(doc: &Document, o: &Object) -> Option<Self> {
        let a = array_of(doc, o)?;
        if a.len() != 4 {
            return None;
        }
        let mut v = [0.0f64; 4];
        for (i, slot) in v.iter_mut().enumerate() {
            *slot = doc.resolve(&a[i]).as_f64()?;
        }
        Some(Self {
            x0: v[0].min(v[2]),
            y0: v[1].min(v[3]),
            x1: v[0].max(v[2]),
            y1: v[1].max(v[3]),
        })
    }

    fn intersects(&self, other: &Self) -> bool {
        self.x0 < other.x1 && other.x0 < self.x1 && self.y0 < other.y1 && other.y0 < self.y1
    }
}

fn inherited_rect(doc: &Document, page: u32, key: &str) -> Option<Rect> {
    let mut cur = page;
    for _ in 0..16 {
        let d = doc.get(cur)?.as_dict()?;
        if let Some(r) = d.get(key).and_then(|o| Rect::parse(doc, o)) {
            return Some(r);
        }
        cur = d.get("Parent")?.as_ref()?;
    }
    None
}

fn page_crop(doc: &Document, page: u32) -> Option<Rect> {
    inherited_rect(doc, page, "CropBox").or_else(|| inherited_rect(doc, page, "MediaBox"))
}

fn hidden(doc: &Document, d: &Dict) -> bool {
    d.get("F")
        .and_then(|o| int_of(doc, o))
        .is_some_and(|f| f & 2 != 0)
}

/// Widgets that are hidden or outside the page's crop box are exempt from the TU requirement.
fn widget_relevant(doc: &Document, w: &Dict) -> bool {
    if hidden(doc, w) {
        return false;
    }
    let rect = w.get("Rect").and_then(|o| Rect::parse(doc, o));
    let crop = w
        .get("P")
        .and_then(|o| o.as_ref())
        .and_then(|page| page_crop(doc, page));
    !rect.zip(crop).is_some_and(|(r, c)| !r.intersects(&c))
}

fn contents_ok(doc: &Document, d: &Dict) -> bool {
    d.get("Contents")
        .and_then(|o| text_of(doc, o))
        .is_some_and(|s| !s.trim().is_empty())
}

fn alt_ok(doc: &Document, d: &Dict) -> bool {
    d.get("Alt")
        .and_then(|o| text_of(doc, o))
        .is_some_and(|s| !s.trim().is_empty())
}

fn elem_role_ok(
    doc: &Document,
    pt: &ParentTree,
    roles: &BTreeMap<String, String>,
    key: i64,
    role: &str,
) -> bool {
    pt.single_elem(key)
        .and_then(|e| e.get("S").and_then(|o| name_of(doc, o)))
        .is_some_and(|raw| resolve_role(roles, &raw).0 == role)
}

fn widget_has_alt(pt: Option<&ParentTree>, doc: &Document, widget: &Dict) -> bool {
    let Some(pt) = pt else {
        return false;
    };
    let Some(key) = widget.get("StructParent").and_then(|o| int_of(doc, o)) else {
        return false;
    };
    pt.single_elem(key).is_some_and(|e| alt_ok(doc, e))
}

fn check_annotations(
    doc: &Document,
    pages: &[u32],
    pt: Option<&ParentTree>,
    roles: &BTreeMap<String, String>,
    out: &mut Vec<Finding>,
) {
    for (index, page) in pages.iter().copied().enumerate() {
        let Some(pd) = doc.get(page).and_then(|o| o.as_dict()) else {
            continue;
        };
        let Some(annots) = pd
            .get("Annots")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_array())
        else {
            continue;
        };
        // 7.18.3: every page with annotations shall have /Tabs /S.
        let has_annot_dict = annots.iter().any(|a| doc.resolve(a).as_dict().is_some());
        if has_annot_dict && pd.get("Tabs").and_then(|o| name_of(doc, o)).as_deref() != Some("S") {
            add_at(
                out,
                "ua-page-tabs",
                "ISO 14289-1 7.18.3",
                "page with annotation(s) does not set /Tabs /S",
                true,
                Some(index as u32),
                Some(page),
            );
        }
        let crop = page_crop(doc, page);
        for a in annots {
            let Some(d) = doc.resolve(a).as_dict() else {
                continue;
            };
            let subtype =
                name_of(doc, d.get("Subtype").unwrap_or(&Object::Null)).unwrap_or_default();
            if subtype.is_empty() {
                continue;
            }
            let hidden = hidden(doc, d);
            let outside = d
                .get("Rect")
                .and_then(|o| Rect::parse(doc, o))
                .zip(crop)
                .is_some_and(|(r, c)| !r.intersects(&c));
            let excluded = hidden || outside;
            let is_widget = subtype == "Widget";
            let is_link = subtype == "Link";
            let is_printer_mark = subtype == "PrinterMark";
            let struct_parent = d.get("StructParent").and_then(|o| int_of(doc, o));

            if !excluded {
                // 7.18.2: TrapNet annotations are not permitted.
                if subtype == "TrapNet" {
                    add_at(
                        out,
                        "ua-annot-trapnet",
                        "ISO 14289-1 7.18.2",
                        "TrapNet annotation is not permitted in PDF/UA",
                        false,
                        Some(index as u32),
                        a.as_ref(),
                    );
                }

                // 7.18.8: PrinterMark annotations must be artifacts, not in logical structure.
                if is_printer_mark {
                    let in_struct = struct_parent
                        .is_some_and(|key| pt.is_some_and(|pt| pt.single_elem(key).is_some()));
                    if in_struct {
                        add_at(
                            out,
                            "ua-annot-printermark",
                            "ISO 14289-1 7.18.8",
                            "PrinterMark annotation is included in logical structure instead of being an artifact",
                            false,
                            Some(index as u32),
                            a.as_ref(),
                        );
                    }
                }

                // 7.18.1.1: other annotations are nested in an Annot structure element.
                if !is_widget && !is_printer_mark && !is_link && subtype != "TrapNet" {
                    let ok = struct_parent
                        .is_some_and(|key| elem_role_ok_pt(doc, pt, roles, key, "Annot"));
                    if !ok {
                        add_at(
                            out,
                            "ua-annot-structure",
                            "ISO 14289-1 7.18.1",
                            format!(
                                "{subtype} annotation is not nested in an /Annot structure element"
                            ),
                            false,
                            Some(index as u32),
                            a.as_ref(),
                        );
                    }
                }

                // 7.18.1.2: Contents or alternative text on the enclosing element.
                if !is_widget && !is_printer_mark {
                    let alt = struct_parent
                        .and_then(|key| pt.and_then(|pt| pt.single_elem(key)))
                        .is_some_and(|e| alt_ok(doc, e));
                    if !contents_ok(doc, d) && !alt {
                        add_at(
                            out,
                            "ua-annot-contents",
                            "ISO 14289-1 7.18.1",
                            format!(
                                "{subtype} annotation has neither /Contents nor an /Alt on its structure element"
                            ),
                            false,
                            Some(index as u32),
                            a.as_ref(),
                        );
                    }
                }

                // 7.18.5.1: Links are nested in a Link structure element.
                if is_link {
                    let ok = struct_parent
                        .is_some_and(|key| elem_role_ok_pt(doc, pt, roles, key, "Link"));
                    if !ok {
                        add_at(
                            out,
                            "ua-link-structure",
                            "ISO 14289-1 7.18.5",
                            "Link annotation is not nested in a /Link structure element",
                            false,
                            Some(index as u32),
                            a.as_ref(),
                        );
                    }
                }

                // 7.18.5.2: links describe their destination in /Contents.
                if is_link && !contents_ok(doc, d) {
                    add_at(
                        out,
                        "ua-link-contents",
                        "ISO 14289-1 7.18.5",
                        "Link annotation has no /Contents alternative description",
                        false,
                        Some(index as u32),
                        a.as_ref(),
                    );
                }

                // 7.18.4: a Widget is nested in a Form structure element.
                if is_widget {
                    let ok = struct_parent
                        .is_some_and(|key| elem_role_ok_pt(doc, pt, roles, key, "Form"));
                    if !ok {
                        add_at(
                            out,
                            "ua-widget-form",
                            "ISO 14289-1 7.18.4",
                            "Widget annotation is not nested in a /Form structure element",
                            false,
                            Some(index as u32),
                            a.as_ref(),
                        );
                    }
                }
            }

            // Link and Widget annotations still need a ParentTree entry even when they are hidden.
            if is_widget || is_link {
                let ok = struct_parent
                    .is_some_and(|key| pt.is_some_and(|pt| pt.single_elem(key).is_some()));
                if !ok {
                    add_at(
                        out,
                        "ua-annot-structparent",
                        "ISO 14289-1 7.18.1",
                        format!("{subtype} annotation has no valid /StructParent"),
                        false,
                        Some(index as u32),
                        a.as_ref(),
                    );
                }
            }
        }
    }
}

fn elem_role_ok_pt(
    doc: &Document,
    pt: Option<&ParentTree>,
    roles: &BTreeMap<String, String>,
    key: i64,
    role: &str,
) -> bool {
    pt.is_some_and(|pt| elem_role_ok(doc, pt, roles, key, role))
}

fn check_fields(doc: &Document, pt: Option<&ParentTree>, out: &mut Vec<Finding>) {
    let Some(acro) = doc
        .catalog()
        .get("AcroForm")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    else {
        return;
    };
    let Some(fields) = acro
        .get("Fields")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
    else {
        return;
    };
    let mut visited = HashSet::new();
    for f in fields {
        walk_field(doc, pt, f, None, None, out, &mut visited, 0);
    }
}

#[allow(clippy::too_many_arguments)]
fn walk_field(
    doc: &Document,
    pt: Option<&ParentTree>,
    field: &Object,
    inherited_tu: Option<&str>,
    inherited_ft: Option<&str>,
    out: &mut Vec<Finding>,
    visited: &mut HashSet<u32>,
    depth: usize,
) {
    if depth > 16 {
        return;
    }
    if let Some(r) = field.as_ref()
        && !visited.insert(r)
    {
        return;
    }
    let Some(d) = doc.resolve(field).as_dict() else {
        return;
    };
    let tu_own = d.get("TU").and_then(|o| text_of(doc, o));
    let tu = tu_own
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or(inherited_tu);
    let ft_own = name_of(doc, d.get("FT").unwrap_or(&Object::Null));
    let ft = ft_own.as_deref().or(inherited_ft);
    let subtype = name_of(doc, d.get("Subtype").unwrap_or(&Object::Null)).unwrap_or_default();
    let obj = field.as_ref();

    let mut widgets: Vec<&Dict> = Vec::new();
    if subtype == "Widget" {
        widgets.push(d);
    }
    let mut child_fields: Vec<&Object> = Vec::new();
    if let Some(kids) = d
        .get("Kids")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
    {
        for k in kids {
            let Some(kd) = doc.resolve(k).as_dict() else {
                continue;
            };
            let ks = name_of(doc, kd.get("Subtype").unwrap_or(&Object::Null)).unwrap_or_default();
            // A kid with its own partial name is a field, even when its widget is merged into it
            // (ISO 32000-1 12.7.3.1). XFA-made forms nest those under groups that have no /FT.
            if ks == "Widget" && !kd.has("T") {
                widgets.push(kd);
            } else if kd.has("FT") || kd.has("T") || kd.has("Kids") {
                child_fields.push(k);
            }
        }
    }

    if ft.is_some() {
        let relevant: Vec<&Dict> = widgets
            .iter()
            .copied()
            .filter(|w| widget_relevant(doc, w))
            .collect();
        if !relevant.is_empty() && tu.is_none() {
            let all_described = relevant.iter().all(|w| widget_has_alt(pt, doc, w));
            if !all_described {
                add_at(
                    out,
                    "ua-form-tu",
                    "ISO 14289-1 7.18.1",
                    "form field has no /TU and its Widget annotations have no /Alt on the enclosing structure element",
                    false,
                    None,
                    obj,
                );
            }
        }
    }

    for k in child_fields {
        walk_field(doc, pt, k, tu, ft, out, visited, depth + 1);
    }
}

fn check_embedded_files(doc: &Document, out: &mut Vec<Finding>) {
    for (num, obj) in doc.objects.iter() {
        let Some(d) = obj.as_dict() else {
            continue;
        };
        if !d.has("EF") {
            continue;
        }
        let f = d.get("F").and_then(|o| text_of(doc, o));
        let uf = d.get("UF").and_then(|o| text_of(doc, o));
        if f.as_deref().is_none_or(|s| s.trim().is_empty())
            || uf.as_deref().is_none_or(|s| s.trim().is_empty())
        {
            add_at(
                out,
                "ua-embedded-file",
                "ISO 14289-1 7.11.1",
                "embedded file specification is missing a non-empty /F and /UF",
                false,
                None,
                Some(*num),
            );
        }
    }
}

fn check_optional_content(doc: &Document, out: &mut Vec<Finding>) {
    let Some(oc) = doc
        .catalog()
        .get("OCProperties")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
    else {
        return;
    };
    let mut configs: Vec<(&Dict, Option<u32>)> = Vec::new();
    if let Some(d_obj) = oc.get("D")
        && let Some(d) = doc.resolve(d_obj).as_dict()
    {
        configs.push((d, d_obj.as_ref()));
    }
    if let Some(cfgs) = oc.get("Configs").and_then(|o| array_of(doc, o)) {
        for c_obj in cfgs {
            if let Some(d) = doc.resolve(c_obj).as_dict() {
                configs.push((d, c_obj.as_ref()));
            }
        }
    }
    for (cfg, obj_num) in configs {
        // 7.10 t1: each optional content configuration dictionary must have a non-empty /Name.
        let name_ok = cfg
            .get("Name")
            .and_then(|o| text_of(doc, o))
            .is_some_and(|s| !s.is_empty());
        if !name_ok {
            add_at(
                out,
                "ua-oc-name",
                "ISO 14289-1 7.10",
                "optional content configuration dictionary has a missing or empty /Name",
                false,
                None,
                obj_num,
            );
        }
        // 7.10 t2: /AS key shall not appear in any optional content configuration dictionary.
        if cfg
            .get("AS")
            .map(|o| doc.resolve(o))
            .is_some_and(|o| !matches!(o, Object::Null))
        {
            add_at(
                out,
                "ua-oc-as",
                "ISO 14289-1 7.10",
                "optional content configuration dictionary contains a forbidden /AS key",
                false,
                None,
                obj_num,
            );
        }
    }
}

fn check_security(doc: &Document, out: &mut Vec<Finding>) {
    let Some(enc_obj) = doc.trailer.get("Encrypt") else {
        return;
    };
    let Some(enc) = doc.resolve(enc_obj).as_dict() else {
        return;
    };
    let p_ok = enc
        .get("P")
        .and_then(|o| int_of(doc, o))
        .is_some_and(|p| (p & 512) == 512);
    if !p_ok {
        add(
            out,
            "ua-encrypt-permissions",
            "ISO 14289-1 7.16",
            "encrypted file lacks /P with bit 10 (accessibility text/graphics extraction) set",
            false,
        );
    }
}

fn valid_multilang_alt(doc: &Document, o: &Object) -> bool {
    let Some(items) = array_of(doc, o) else {
        return false;
    };
    if items.len() < 2 || !items.len().is_multiple_of(2) {
        return false;
    }
    for pair in items.as_chunks::<2>().0 {
        if doc.resolve(&pair[0]).as_string().is_none() {
            return false;
        }
        let Some(txt) = text_of(doc, &pair[1]) else {
            return false;
        };
        if txt.is_empty() {
            return false;
        }
    }
    true
}

fn check_media_clip_dict(doc: &Document, d: &Dict, obj_num: Option<u32>, out: &mut Vec<Finding>) {
    // 7.18.6.2 t1: /CT key is required in media clip data dictionary.
    let has_ct = d
        .get("CT")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_string())
        .is_some();
    if !has_ct {
        add_at(
            out,
            "ua-mediaclip-ct",
            "ISO 14289-1 7.18.6.2",
            "media clip data dictionary is missing required /CT key",
            false,
            None,
            obj_num,
        );
    }
    // 7.18.6.2 t2: /Alt key (multi-language text array) is required and must be valid.
    let alt_ok = d.get("Alt").is_some_and(|o| valid_multilang_alt(doc, o));
    if !alt_ok {
        add_at(
            out,
            "ua-mediaclip-alt",
            "ISO 14289-1 7.18.6.2",
            "media clip data dictionary has missing or invalid /Alt multi-language text array",
            false,
            None,
            obj_num,
        );
    }
}

fn check_media_clips(doc: &Document, out: &mut Vec<Finding>) {
    fn scan_obj(
        doc: &Document,
        obj: &Object,
        owner: Option<u32>,
        seen_objs: &mut HashSet<u32>,
        checked_ptrs: &mut HashSet<*const Dict>,
        out: &mut Vec<Finding>,
        depth: usize,
    ) {
        if depth > 24 {
            return;
        }
        match obj {
            Object::Ref(r) => {
                if !seen_objs.insert(*r) {
                    return;
                }
                if let Some(target) = doc.get(*r) {
                    scan_obj(
                        doc,
                        target,
                        Some(*r),
                        seen_objs,
                        checked_ptrs,
                        out,
                        depth + 1,
                    );
                }
            }
            Object::Dict(d) => {
                let is_mcd = d.name("S") == Some(b"MCD")
                    && (d.name("Type") == Some(b"MediaClip") || d.has("D"));
                if is_mcd && checked_ptrs.insert(d as *const Dict) {
                    check_media_clip_dict(doc, d, owner, out);
                }
                for (k, v) in d.iter() {
                    if matches!(
                        k.as_slice(),
                        b"A" | b"AA"
                            | b"R"
                            | b"C"
                            | b"D"
                            | b"Next"
                            | b"Names"
                            | b"Kids"
                            | b"Renditions"
                    ) {
                        scan_obj(doc, v, owner, seen_objs, checked_ptrs, out, depth + 1);
                    }
                }
            }
            Object::Array(items) => {
                for it in items {
                    scan_obj(doc, it, owner, seen_objs, checked_ptrs, out, depth + 1);
                }
            }
            _ => {}
        }
    }

    let mut seen_objs = HashSet::new();
    let mut checked_ptrs = HashSet::new();
    for (num, obj) in doc.objects.iter() {
        if let Some(d) = obj.as_dict() {
            let is_mcd =
                d.name("S") == Some(b"MCD") && (d.name("Type") == Some(b"MediaClip") || d.has("D"));
            let is_screen_or_rendition = d.name("Subtype") == Some(b"Screen")
                || d.name("Type") == Some(b"Rendition")
                || d.name("S") == Some(b"Rendition")
                || d.name("Type") == Some(b"MediaClip");
            if is_mcd || is_screen_or_rendition {
                seen_objs.insert(*num);
                scan_obj(
                    doc,
                    obj,
                    Some(*num),
                    &mut seen_objs,
                    &mut checked_ptrs,
                    out,
                    0,
                );
            }
        }
    }
    // Also check inline dicts under Catalog /Names /Renditions.
    if let Some(names) = doc.catalog().get("Names") {
        scan_obj(doc, names, None, &mut seen_objs, &mut checked_ptrs, out, 0);
    }
}

fn check_reference_xobjects(doc: &Document, out: &mut Vec<Finding>) {
    for (num, obj) in doc.objects.iter() {
        let Some(s) = obj.as_stream() else {
            continue;
        };
        if s.dict.name("Subtype") != Some(b"Form") {
            continue;
        }
        if s.dict
            .get("Ref")
            .map(|o| doc.resolve(o))
            .is_some_and(|o| !matches!(o, Object::Null))
        {
            add_at(
                out,
                "ua-xobject-ref",
                "ISO 14289-1 7.20",
                "Form XObject contains a forbidden /Ref entry (reference XObject)",
                false,
                None,
                Some(*num),
            );
        }
    }
}

pub(crate) fn check(doc: &Document, root: Option<&Dict>, out: &mut Vec<Finding>, checks: &mut u32) {
    let parent_tree = root.and_then(|r| ParentTree::load(doc, r));
    let roles = root.map(|r| load_role_map(doc, r)).unwrap_or_default();
    let pages = doc.pages();
    *checks += 5;
    check_annotations(doc, &pages, parent_tree.as_ref(), &roles, out);
    *checks += 2;
    check_fields(doc, parent_tree.as_ref(), out);
    *checks += 1;
    check_embedded_files(doc, out);
    *checks += 2;
    check_optional_content(doc, out);
    *checks += 1;
    check_security(doc, out);
    *checks += 2;
    check_media_clips(doc, out);
    *checks += 1;
    check_reference_xobjects(doc, out);
}

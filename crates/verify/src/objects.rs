//! Annotations, form fields and embedded files (ISO 14289-1 7.11, 7.18).

use crate::structure::ParentTree;
use crate::{add_at, array_of, int_of, name_of, text_of};
use pagetree_core::report::Finding;
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::object::{Dict, Object};
use std::collections::HashSet;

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

fn elem_role_ok(pt: &ParentTree, key: i64, role: &str) -> bool {
    pt.single_elem(key)
        .and_then(|e| e.name("S"))
        .is_some_and(|n| n == role.as_bytes())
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
            let struct_parent = d.get("StructParent").and_then(|o| int_of(doc, o));

            if !excluded {
                // 7.18.1.1: other annotations are nested in an Annot structure element.
                if !is_widget && subtype != "PrinterMark" && !is_link {
                    let ok = struct_parent.is_some_and(|key| elem_role_ok_pt(pt, key, "Annot"));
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
                if !is_widget {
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
                    let ok = struct_parent.is_some_and(|key| elem_role_ok_pt(pt, key, "Form"));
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

fn elem_role_ok_pt(pt: Option<&ParentTree>, key: i64, role: &str) -> bool {
    pt.is_some_and(|pt| elem_role_ok(pt, key, role))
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
            if ks == "Widget" {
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

pub(crate) fn check(doc: &Document, root: Option<&Dict>, out: &mut Vec<Finding>, checks: &mut u32) {
    let parent_tree = root.and_then(|r| ParentTree::load(doc, r));
    let pages = doc.pages();
    *checks += 1;
    check_annotations(doc, &pages, parent_tree.as_ref(), out);
    *checks += 2;
    check_fields(doc, parent_tree.as_ref(), out);
    *checks += 1;
    check_embedded_files(doc, out);
}

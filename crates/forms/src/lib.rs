//! Form accessibility repair (ISO 14289-1 7.18.4, 7.18.1):
//!
//! - Infer human-readable tooltips (`/TU`) from nearby page text labels or cleaned field names.
//! - Implement the contract's [`FormEngine`] trait.
//! - Repair AcroForm fields and Widget annotations directly on a [`Document`].

use pagetree_core::Result;
use pagetree_core::api::{DocumentEditor, FormEngine};
use pagetree_core::ir::{FormField, Rect, TextRun};
use pagetree_core::report::Change;
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::object::{Dict, ObjNum, Object};
use pagetree_pdfobj::text::decode_text_string;
use std::collections::{HashMap, HashSet};

/// Default [`FormEngine`] implementation.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultFormEngine;

impl FormEngine for DefaultFormEngine {
    fn repair(&self, doc: &mut dyn DocumentEditor, fields: &[FormField]) -> Result<Vec<Change>> {
        let mut page_cache: HashMap<u32, Vec<TextRun>> = HashMap::new();
        let mut changes = Vec::new();
        for field in fields {
            if field
                .tooltip
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
            {
                continue;
            }
            let runs = field.page.map(|p| {
                page_cache
                    .entry(p)
                    .or_insert_with(|| doc.text_runs(p).unwrap_or_default())
                    .as_slice()
            });
            let label = infer_label(field.bbox, &field.name, runs.unwrap_or(&[]));
            doc.set_form_label(field.object, &label)?;
            changes.push(Change::FormLabel {
                object: field.object,
            });
        }
        Ok(changes)
    }
}

/// Clean an AcroForm `/T` name (e.g. `topmostSubform[0].Page1[0].first_name[0]`) into a readable
/// label, or return `None` if it is purely synthetic (like `Text1` or `f1_01`).
pub fn humanize_field_name(raw: &str) -> Option<String> {
    let leaf = raw.rsplit('.').next().unwrap_or(raw).trim();
    // Strip trailing XFA-style array index `[0]`.
    let leaf = match leaf.find('[') {
        Some(idx) => &leaf[..idx],
        None => leaf,
    }
    .trim();
    if leaf.is_empty() {
        return None;
    }
    // Split snake_case / kebab-case / camelCase into words.
    let mut words = String::with_capacity(leaf.len() + 4);
    let mut prev_lower = false;
    for ch in leaf.chars() {
        if matches!(ch, '_' | '-' | '/' | ':') {
            if !words.ends_with(' ') && !words.is_empty() {
                words.push(' ');
            }
            prev_lower = false;
        } else if ch.is_uppercase() && prev_lower {
            words.push(' ');
            words.push(ch);
            prev_lower = false;
        } else {
            words.push(ch);
            prev_lower = ch.is_lowercase();
        }
    }
    let cleaned = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() || !cleaned.chars().any(|c| c.is_alphabetic()) {
        return None;
    }
    Some(cleaned)
}

/// Find the closest text run visually labeling a form widget (to its immediate left on the same
/// row, or immediately above it).
pub fn nearby_label(bbox: Rect, runs: &[TextRun]) -> Option<String> {
    let cy = (bbox.y0 + bbox.y1) / 2.0;
    let h = bbox.height().max(8.0);
    let mut best: Option<(f64, String)> = None;
    for run in runs {
        let t = run.text.trim().trim_end_matches([':', '*', ' ']).trim();
        if t.len() < 2 || t.len() > 80 || !t.chars().any(|c| c.is_alphabetic()) {
            continue;
        }
        let rcy = (run.bbox.y0 + run.bbox.y1) / 2.0;
        // Case 1: immediately to the left on roughly the same baseline/row.
        if (rcy - cy).abs() <= h.max(run.font_size * 1.2) && run.bbox.x1 <= bbox.x0 + 6.0 {
            let dx = (bbox.x0 - run.bbox.x1).max(0.0);
            if dx <= 160.0 {
                let score = dx + (rcy - cy).abs() * 2.0;
                if best.as_ref().is_none_or(|(s, _)| score < *s) {
                    best = Some((score, t.to_string()));
                }
            }
        }
        // Case 2: immediately above with horizontal overlap or aligned left edge.
        if run.bbox.y0 >= bbox.y1 - 4.0 && run.bbox.y0 <= bbox.y1 + 28.0 {
            let x_overlap = (run.bbox.x1.min(bbox.x1) - run.bbox.x0.max(bbox.x0)).max(0.0);
            let left_close = (run.bbox.x0 - bbox.x0).abs() <= 24.0;
            if x_overlap > 0.0 || left_close {
                let dy = (run.bbox.y0 - bbox.y1).max(0.0);
                let score = 20.0 + dy * 2.0 + (run.bbox.x0 - bbox.x0).abs() * 0.5;
                if best.as_ref().is_none_or(|(s, _)| score < *s) {
                    best = Some((score, t.to_string()));
                }
            }
        }
    }
    best.map(|(_, s)| s)
}

/// Infer a non-empty accessible tooltip for a form field.
pub fn infer_label(bbox: Option<Rect>, name: &str, runs: &[TextRun]) -> String {
    if let Some(rect) = bbox
        && let Some(lbl) = nearby_label(rect, runs)
    {
        return lbl;
    }
    if let Some(human) = humanize_field_name(name) {
        return human;
    }
    "Form field".to_string()
}

fn parse_rect(doc: &Document, o: &Object) -> Option<Rect> {
    let a = doc.resolve(o).as_array()?;
    if a.len() != 4 {
        return None;
    }
    let mut v = [0.0f64; 4];
    for (i, slot) in v.iter_mut().enumerate() {
        *slot = doc.resolve(&a[i]).as_f64()?;
    }
    Some(Rect::new(
        v[0].min(v[2]),
        v[1].min(v[3]),
        v[0].max(v[2]),
        v[1].max(v[3]),
    ))
}

fn dict_text(doc: &Document, d: &Dict, key: &str) -> Option<String> {
    d.get(key)
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_string())
        .map(decode_text_string)
        .filter(|s| !s.trim().is_empty())
}

/// Repair AcroForm fields and Widget annotations directly on `doc`:
/// - Ensures every form field and visible Widget has a non-empty `/TU` tooltip (using nearby page
///   text runs when available, falling back to humanized `/T` or `"Form field"`).
/// - Returns the list of [`Change`]s applied.
pub fn repair_document_forms(doc: &mut Document, page_runs: &[Vec<TextRun>]) -> Vec<Change> {
    let pages = doc.pages();
    let page_index_by_obj: HashMap<ObjNum, usize> =
        pages.iter().enumerate().map(|(i, &p)| (p, i)).collect();

    // Map widget object -> page index from each page's /Annots array (some widgets omit /P).
    let mut widget_page: HashMap<ObjNum, usize> = HashMap::new();
    for (pi, &page_num) in pages.iter().enumerate() {
        if let Some(annots) = doc
            .get(page_num)
            .and_then(|o| o.as_dict())
            .and_then(|d| d.get("Annots"))
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_array())
        {
            for a in annots {
                if let Some(r) = a.as_ref() {
                    widget_page.insert(r, pi);
                }
            }
        }
    }

    // Collect (obj_num, field_name, rect, page_index) for every field/widget lacking /TU.
    let mut todo: Vec<(ObjNum, String, Option<Rect>, Option<usize>)> = Vec::new();
    let mut visited: HashSet<ObjNum> = HashSet::new();

    #[allow(clippy::too_many_arguments)]
    fn collect_field(
        doc: &Document,
        obj_ref: ObjNum,
        inherited_tu: bool,
        inherited_name: &str,
        page_index_by_obj: &HashMap<ObjNum, usize>,
        widget_page: &HashMap<ObjNum, usize>,
        visited: &mut HashSet<ObjNum>,
        todo: &mut Vec<(ObjNum, String, Option<Rect>, Option<usize>)>,
        depth: usize,
    ) {
        if depth > 16 || !visited.insert(obj_ref) {
            return;
        }
        let Some(d) = doc.get(obj_ref).and_then(|o| o.as_dict()) else {
            return;
        };
        let own_tu = dict_text(doc, d, "TU").is_some();
        let has_tu = own_tu || inherited_tu;
        let own_name = dict_text(doc, d, "T").unwrap_or_default();
        let full_name = if inherited_name.is_empty() {
            own_name
        } else if own_name.is_empty() {
            inherited_name.to_string()
        } else {
            format!("{inherited_name}.{own_name}")
        };
        let kids: Vec<ObjNum> = d
            .get("Kids")
            .map(|o| doc.resolve(o))
            .and_then(|o| o.as_array())
            .map(|arr| arr.iter().filter_map(|o| o.as_ref()).collect())
            .unwrap_or_default();

        let is_widget = d.name("Subtype") == Some(b"Widget");
        let is_terminal = d.has("FT") || is_widget || kids.is_empty();
        if is_terminal && !has_tu {
            let rect = d.get("Rect").and_then(|o| parse_rect(doc, o)).or_else(|| {
                kids.first()
                    .and_then(|&k| doc.get(k))
                    .and_then(|o| o.as_dict())
                    .and_then(|kd| kd.get("Rect"))
                    .and_then(|o| parse_rect(doc, o))
            });
            let page = d
                .get("P")
                .and_then(|o| o.as_ref())
                .and_then(|p| page_index_by_obj.get(&p).copied())
                .or_else(|| widget_page.get(&obj_ref).copied())
                .or_else(|| kids.iter().find_map(|k| widget_page.get(k).copied()));
            todo.push((obj_ref, full_name.clone(), rect, page));
        }
        for k in kids {
            collect_field(
                doc,
                k,
                has_tu || is_terminal,
                &full_name,
                page_index_by_obj,
                widget_page,
                visited,
                todo,
                depth + 1,
            );
        }
    }

    let root_fields: Vec<ObjNum> = doc
        .catalog()
        .get("AcroForm")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
        .and_then(|af| af.get("Fields"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_array())
        .map(|arr| arr.iter().filter_map(|o| o.as_ref()).collect())
        .unwrap_or_default();

    for f in root_fields {
        collect_field(
            doc,
            f,
            false,
            "",
            &page_index_by_obj,
            &widget_page,
            &mut visited,
            &mut todo,
            0,
        );
    }

    // Also catch orphan Widget annotations on pages not listed in AcroForm /Fields.
    for (&w, &pi) in &widget_page {
        if visited.contains(&w) {
            continue;
        }
        let Some(d) = doc.get(w).and_then(|o| o.as_dict()) else {
            continue;
        };
        if d.name("Subtype") != Some(b"Widget") {
            continue;
        }
        if dict_text(doc, d, "TU").is_some() {
            continue;
        }
        let name = dict_text(doc, d, "T").unwrap_or_default();
        let rect = d.get("Rect").and_then(|o| parse_rect(doc, o));
        todo.push((w, name, rect, Some(pi)));
    }

    let mut changes = Vec::new();
    for (obj_num, name, rect, page) in todo {
        let runs = page
            .and_then(|pi| page_runs.get(pi))
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let label = infer_label(rect, &name, runs);
        if let Some(d) = doc.get_mut(obj_num).and_then(|o| o.as_dict_mut()) {
            d.set(
                "TU",
                Object::String(pagetree_pdfobj::xmp::encode_text(&label)),
            );
            changes.push(Change::FormLabel { object: obj_num });
        }
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;
    use pagetree_core::ir::Point;

    fn run(text: &str, x0: f64, y0: f64, x1: f64, y1: f64) -> TextRun {
        TextRun {
            text: text.to_string(),
            bbox: Rect::new(x0, y0, x1, y1),
            origin: Point { x: x0, y: y0 },
            font_name: "F1".to_string(),
            font_size: 10.0,
            bold: false,
            italic: false,
            color: [0.0; 3],
            mcid: Some(0),
            advance: x1 - x0,
            source_index: 0,
            source_count: 1,
            link: None,
        }
    }

    #[test]
    fn humanizes_structured_field_names() {
        assert_eq!(
            humanize_field_name("topmostSubform[0].Page1[0].first_name[0]").as_deref(),
            Some("first name")
        );
        assert_eq!(
            humanize_field_name("applicantEmail").as_deref(),
            Some("applicant Email")
        );
        assert_eq!(humanize_field_name("12345"), None);
    }

    #[test]
    fn prefers_nearby_left_label_over_field_name() {
        let runs = vec![
            run("Case Number:", 72.0, 700.0, 140.0, 712.0),
            run("Unrelated footer", 72.0, 50.0, 180.0, 62.0),
        ];
        let widget = Rect::new(150.0, 698.0, 300.0, 714.0);
        assert_eq!(infer_label(Some(widget), "f1_01", &runs), "Case Number");
    }

    #[test]
    fn falls_back_to_above_label() {
        let runs = vec![run("Date of Birth", 72.0, 720.0, 150.0, 732.0)];
        let widget = Rect::new(72.0, 698.0, 220.0, 714.0);
        assert_eq!(infer_label(Some(widget), "dob_box", &runs), "Date of Birth");
    }
}

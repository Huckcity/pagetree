//! The only crate that wires engines together. Surfaces (CLI, WASM, API) call this.

pub mod assist;

use pagetree_core::Error;
use pagetree_core::api::DocumentReader;
use pagetree_core::ir::{
    AltText, BlockKind, FormField, ImageBlock, Mcid, ObjectId, Options, Page, PageAnalysis,
    PageIndex, Profile, Rect, Role, Rotation, StructChild, StructNode, StructureTree, TextRun,
};
use pagetree_core::report::{Change, FixOutput, FixStats};
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::edit::{self, McidSpec};
use pagetree_pdfobj::object::{Dict, Object};
use pagetree_pdfobj::read::read_structure;
use pagetree_pdfobj::writer;
use std::collections::{HashMap, HashSet};

/// A loaded document plus the contract-facing read API.
pub struct PdfDoc {
    pub doc: Document,
}

impl PdfDoc {
    pub fn load(bytes: &[u8]) -> Result<Self, Error> {
        Document::load(bytes)
            .map(|doc| Self { doc })
            .map_err(|e| Error::Parse {
                offset: 0,
                message: format!("{e:?}"),
            })
    }

    pub fn save(&self) -> Vec<u8> {
        let v = self.doc.version.clone();
        writer::write(&self.doc, &v)
    }

    pub fn check(&self, profile: Profile) -> pagetree_core::report::ValidationReport {
        pagetree_verify::validate(&self.doc, profile)
    }
}

impl pagetree_core::api::DocumentReader for PdfDoc {
    fn page_count(&self) -> usize {
        self.doc.pages().len()
    }

    fn page(&self, index: PageIndex) -> Option<Page> {
        let n = self.doc.pages().get(index as usize).copied()?;
        let d = self.doc.get(n)?.as_dict()?;
        let media = d
            .get("MediaBox")
            .map(|o| self.doc.resolve(o))
            .and_then(|o| o.as_array())
            .and_then(|a| {
                let v: Vec<f64> = a
                    .iter()
                    .filter_map(|o| match o {
                        Object::Int(i) => Some(*i as f64),
                        Object::Real(r) => Some(*r),
                        _ => None,
                    })
                    .collect();
                (v.len() == 4).then(|| pagetree_core::ir::Rect::new(v[0], v[1], v[2], v[3]))
            })
            .unwrap_or(pagetree_core::ir::Rect::new(0.0, 0.0, 612.0, 792.0));
        let rot = d
            .get("Rotate")
            .map(|o| self.doc.resolve(o))
            .and_then(|o| o.as_i64())
            .unwrap_or(0);
        let rotation = match rot.rem_euclid(360) {
            90 => Rotation::Clockwise90,
            180 => Rotation::Clockwise180,
            270 => Rotation::Clockwise270,
            _ => Rotation::None,
        };
        Some(Page {
            index,
            media_box: media,
            crop_box: media,
            rotation,
        })
    }

    fn text_runs(&self, page: PageIndex) -> Result<Vec<TextRun>, Error> {
        pagetree_pdftext::extract(&self.doc, page)
    }

    fn images(&self, page: PageIndex) -> Result<Vec<ImageBlock>, Error> {
        pagetree_pdftext::extract_images(&self.doc, page)
    }

    fn form_fields(&self) -> Result<Vec<FormField>, Error> {
        Ok(pagetree_pdftext::form_fields(&self.doc))
    }

    fn structure(&self) -> Result<Option<StructureTree>, Error> {
        Ok(read_structure(&self.doc))
    }

    fn catalog_lang(&self) -> Option<String> {
        self.doc
            .catalog()
            .get("Lang")
            .map(|o| self.doc.resolve(o))
            .and_then(|o| o.as_string())
            .map(|s| String::from_utf8_lossy(s).into_owned())
    }

    fn is_marked(&self) -> bool {
        self.doc
            .catalog()
            .get("MarkInfo")
            .map(|o| self.doc.resolve(o))
            .and_then(|o| o.as_dict())
            .and_then(|d| d.get("Marked"))
            .map(|o| self.doc.resolve(o).as_bool().unwrap_or(false))
            .unwrap_or(false)
    }

    fn display_doc_title(&self) -> bool {
        self.doc
            .catalog()
            .get("ViewerPreferences")
            .map(|o| self.doc.resolve(o))
            .and_then(|o| o.as_dict())
            .and_then(|d| d.get("DisplayDocTitle"))
            .map(|o| self.doc.resolve(o).as_bool().unwrap_or(false))
            .unwrap_or(false)
    }
}

fn is_pua(c: char) -> bool {
    ('\u{E000}'..='\u{F8FF}').contains(&c)
        || ('\u{F0000}'..='\u{FFFFD}').contains(&c)
        || ('\u{100000}'..='\u{10FFFD}').contains(&c)
}

fn sanitize_pua_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if is_pua(c) {
            // Common Wingdings / Symbol bullet and checkbox PUA codepoints -> standard Unicode.
            match c {
                '\u{F0B7}' | '\u{F0A7}' | '\u{F076}' | '\u{F0D8}' | '\u{F0FC}' | '\u{F06E}'
                | '\u{F06F}' | '\u{F071}' | '\u{F0A8}' => out.push('\u{2022}'),
                _ => out.push(' '),
            }
        } else {
            out.push(c);
        }
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        "\u{2022}".to_string()
    } else {
        trimmed.to_string()
    }
}

/// For PDF/UA-2 (ISO 14289-2 clause 8.4.3), any real content that maps to Unicode PUA codepoints
/// must be covered by a non-PUA `/ActualText` or `/Alt` on an enclosing structure element.
fn add_pua_actual_text(
    node: &mut StructNode,
    page: usize,
    run_text: &[std::collections::HashMap<Mcid, &str>],
) {
    let mut has_direct_mcid = false;
    let mut has_pua = false;
    let mut combined = String::new();
    for child in &mut node.children {
        match child {
            StructChild::Mcid(m) => {
                has_direct_mcid = true;
                if let Some(txt) = run_text.get(page).and_then(|map| map.get(m)) {
                    if txt.chars().any(is_pua) {
                        has_pua = true;
                    }
                    if !combined.is_empty() && !combined.ends_with(' ') && !txt.starts_with(' ') {
                        combined.push(' ');
                    }
                    combined.push_str(txt);
                }
            }
            StructChild::Node(n) => add_pua_actual_text(n, page, run_text),
            StructChild::Object(_) => {}
        }
    }
    if has_direct_mcid && has_pua && node.actual_text.is_none() {
        node.actual_text = Some(sanitize_pua_text(&combined));
    }
}

/// Largest `NodeId` currently used in `node`'s subtree.
fn max_node_id(node: &StructNode) -> u32 {
    let mut best = node.id;
    for child in &node.children {
        if let StructChild::Node(n) = child {
            best = best.max(max_node_id(n));
        }
    }
    best
}

/// Replace each maximal sequence of a node's MCID children that sit under one link annotation
/// with a `Link` child holding those MCIDs and the annotation. Whitespace-only runs between two
/// runs of the same link join it. An annotation can have only one structure parent, so a link
/// whose text is split across blocks is wrapped where it first appears; the rest stays in place.
fn wrap_links(
    node: &mut StructNode,
    link_of: &HashMap<Mcid, ObjectId>,
    blank: &HashSet<Mcid>,
    placed: &mut HashSet<ObjectId>,
    next_id: &mut u32,
) {
    if matches!(
        node.role,
        Role::Link | Role::Figure | Role::Artifact | Role::Form
    ) {
        return;
    }
    let link = |c: &StructChild| match c {
        StructChild::Mcid(m) => link_of.get(m).copied(),
        _ => None,
    };
    let is_blank = |c: &StructChild| matches!(c, StructChild::Mcid(m) if blank.contains(m));
    let mut children = std::mem::take(&mut node.children);
    let mut out: Vec<StructChild> = Vec::with_capacity(children.len());
    let mut i = 0;
    while i < children.len() {
        if let StructChild::Node(n) = &mut children[i] {
            wrap_links(n, link_of, blank, placed, next_id);
            out.push(std::mem::replace(&mut children[i], StructChild::Mcid(0)));
            i += 1;
            continue;
        }
        let Some(annot) = link(&children[i]).filter(|a| !placed.contains(a)) else {
            out.push(children[i].clone());
            i += 1;
            continue;
        };
        // Extend over runs of this link and blanks, then give trailing blanks back.
        let mut end = i + 1;
        let mut last = i;
        while end < children.len() {
            if link(&children[end]) == Some(annot) {
                last = end;
            } else if !is_blank(&children[end]) {
                break;
            }
            end += 1;
        }
        let mut wrapper = StructNode::new(*next_id, Role::Link);
        *next_id += 1;
        wrapper.children.extend(children[i..=last].iter().cloned());
        wrapper.children.push(StructChild::Object(annot));
        placed.insert(annot);
        out.push(StructChild::Node(wrapper));
        i = last + 1;
    }
    node.children = out;
}

/// Pull Artifact nodes out of the tree and return their MCIDs. Artifacts are content-level in
/// PDF/UA: they must be marked in the content stream, not represented as structure elements.
fn prune_artifacts(node: &mut StructNode, page: usize, out: &mut [HashSet<Mcid>]) {
    let mut keep = Vec::with_capacity(node.children.len());
    for child in node.children.drain(..) {
        match child {
            StructChild::Node(mut n) => {
                if n.role == Role::Artifact {
                    if let Some(slot) = out.get_mut(page) {
                        slot.extend(n.mcids());
                    }
                } else {
                    prune_artifacts(&mut n, page, out);
                    keep.push(StructChild::Node(n));
                }
            }
            other => keep.push(other),
        }
    }
    node.children = keep;
}

/// Validate a PDF without changing it.
pub fn check(pdf: &[u8], opts: &Options) -> Result<pagetree_core::report::ValidationReport, Error> {
    if let Some(report) = pagetree_verify::validate_bytes(pdf, opts.profile) {
        return Ok(report);
    }
    let d = PdfDoc::load(pdf)?;
    Ok(pagetree_verify::validate(&d.doc, opts.profile))
}

/// Repair a PDF. The output is validated by the native engine; the release gate is veraPDF.
pub fn fix(pdf: &[u8], opts: &Options) -> Result<FixOutput, Error> {
    let before_doc = PdfDoc::load(pdf)?;
    let before = pagetree_verify::validate(&before_doc.doc, opts.profile);
    let page_count = before_doc.doc.pages().len() as u32;
    // Do no harm: a document that already carries a structure tree is left untouched unless the
    // caller explicitly asks for a rebuild. Rebuilding a conformant file can only regress it.
    if before_doc.structure()?.is_some() && !opts.rebuild_existing_structure {
        return Ok(FixOutput {
            pdf: pdf.to_vec(),
            before: before.clone(),
            after: before,
            changes: Vec::new(),
            stats: FixStats {
                pages: page_count,
                ..Default::default()
            },
        });
    }
    let mut doc = before_doc.doc;

    let limit = opts.max_pages.unwrap_or(page_count).min(page_count);
    let mut analyses: Vec<PageAnalysis> = Vec::with_capacity(limit as usize);
    let mut page_runs: Vec<Vec<TextRun>> = Vec::with_capacity(limit as usize);
    let mut page_images: Vec<Vec<ImageBlock>> = Vec::with_capacity(limit as usize);
    let mut page_boxes: Vec<Rect> = Vec::with_capacity(limit as usize);
    let mut text_mcid_counts: Vec<u32> = Vec::with_capacity(limit as usize);
    let mut mcid_counts: Vec<u32> = Vec::with_capacity(limit as usize);
    let mut run_lengths: Vec<Vec<u32>> = Vec::with_capacity(limit as usize);
    for i in 0..limit {
        let mut runs = pagetree_pdftext::extract(&doc, i)?;
        let n_runs = runs.len() as u32;
        text_mcid_counts.push(n_runs);
        mcid_counts.push(n_runs);
        run_lengths.push(runs.iter().map(|r| r.source_count).collect());
        // One MCID covers every run, including a run whose glyphs decode to no text; layout
        // only sees runs that carry text.
        runs.retain(|r| !r.text.is_empty());
        let crop_box = pagetree_pdftext::page_crop_box(&doc, i);
        analyses.push(pagetree_layout::analyze_page(i, &runs, crop_box));
        page_boxes.push(crop_box.unwrap_or(Rect::new(0.0, 0.0, 612.0, 792.0)));
        page_images.push(pagetree_pdftext::extract_images(&doc, i)?);
        page_runs.push(runs);
    }
    let mut tree = pagetree_structgen::synthesize(&analyses);
    // MCIDs are page-local: keep one artifact set per page, in page order.
    let mut artifact_sets: Vec<HashSet<Mcid>> = vec![HashSet::new(); limit as usize];
    for (page, child) in tree.root.children.iter_mut().enumerate() {
        if let StructChild::Node(n) = child {
            prune_artifacts(n, page, &mut artifact_sets);
        }
    }

    // Text under a link annotation goes in a `Link` element inside its block, with the
    // annotation as an OBJR, so assistive technology reads the link with its own words.
    let mut next_node_id = max_node_id(&tree.root) + 1;
    for (page, child) in tree.root.children.iter_mut().enumerate() {
        let (Some(runs), StructChild::Node(n)) = (page_runs.get(page), child) else {
            continue;
        };
        let mut link_of: HashMap<Mcid, ObjectId> = HashMap::new();
        let mut blank: HashSet<Mcid> = HashSet::new();
        for r in runs {
            let Some(m) = r.mcid else { continue };
            if let Some(l) = r.link {
                link_of.insert(m, l);
            } else if r.text.trim().is_empty() {
                blank.insert(m);
            }
        }
        if !link_of.is_empty() {
            let mut placed = HashSet::new();
            wrap_links(n, &link_of, &blank, &mut placed, &mut next_node_id);
        }
    }

    // Classify page images into content Figures (with caption/fallback /Alt + CTM /BBox) vs
    // decorative Artifacts, allocating Figure MCIDs after each page's text MCIDs.
    let image_decisions =
        pagetree_alttext::classify_document_images(&page_images, &analyses, &page_boxes, opts);
    let mut image_specs_per_page: Vec<Vec<McidSpec>> = Vec::with_capacity(limit as usize);
    let mut figure_changes: Vec<Change> = Vec::new();
    let mut figures_tagged = 0u32;
    let mut alt_texts_added = 0u32;
    let mut image_artifacts = 0u32;
    for page in 0..limit as usize {
        let imgs = &page_images[page];
        let decisions = &image_decisions[page];
        let mut specs = Vec::with_capacity(imgs.len());
        for (img, dec) in imgs.iter().zip(decisions.iter()) {
            let valid_alt = dec
                .alt
                .as_ref()
                .filter(|a| !a.decorative && !a.text.trim().is_empty());
            if dec.decorative || valid_alt.is_none() {
                specs.push(McidSpec::Artifact);
                image_artifacts += 1;
                if let Some(obj) = img.object {
                    figure_changes.push(Change::AltText {
                        object: obj,
                        decorative: true,
                    });
                }
            } else {
                let mcid = mcid_counts[page];
                mcid_counts[page] += 1;
                specs.push(McidSpec::Tagged(mcid));
                let mut fig = StructNode::new(next_node_id, Role::Figure);
                next_node_id += 1;
                fig.alt = valid_alt.map(|a| a.text.clone());
                if img.bbox.x0.is_finite()
                    && img.bbox.y0.is_finite()
                    && img.bbox.x1.is_finite()
                    && img.bbox.y1.is_finite()
                    && img.bbox.area() > 0.0
                {
                    fig.bbox = Some(img.bbox);
                }
                fig.children.push(StructChild::Mcid(mcid));
                if let Some(StructChild::Node(sect)) = tree.root.children.get_mut(page) {
                    sect.children.push(StructChild::Node(fig));
                }
                figures_tagged += 1;
                alt_texts_added += 1;
                figure_changes.push(Change::Figure {
                    page: page as PageIndex,
                    object: img.object,
                });
                if let Some(obj) = img.object {
                    figure_changes.push(Change::AltText {
                        object: obj,
                        decorative: false,
                    });
                }
            }
        }
        image_specs_per_page.push(specs);
    }

    let form_changes = pagetree_forms::repair_document_forms(&mut doc, &page_runs);

    for i in 0..limit {
        let n = text_mcid_counts[i as usize];
        let artifacts = &artifact_sets[i as usize];
        let specs: Vec<McidSpec> = (0..n)
            .map(|m| {
                if artifacts.contains(&(m as Mcid)) {
                    McidSpec::Artifact
                } else {
                    McidSpec::Tagged(m as Mcid)
                }
            })
            .collect();
        edit::inject_marked_content_with_images(
            &mut doc,
            i,
            &specs,
            &run_lengths[i as usize],
            &image_specs_per_page[i as usize],
        )
        .map_err(|e| Error::Internal(e.to_string()))?;
    }
    let part = match opts.profile {
        Profile::Ua1 => 1,
        Profile::Ua2 => 2,
    };
    if part == 2 {
        let run_text: Vec<std::collections::HashMap<Mcid, &str>> = page_runs
            .iter()
            .map(|runs| {
                runs.iter()
                    .map(|r| (r.source_index, r.text.as_str()))
                    .collect()
            })
            .collect();
        for (page, child) in tree.root.children.iter_mut().enumerate() {
            if let StructChild::Node(n) = child {
                add_pua_actual_text(n, page, &run_text);
            }
        }
    }
    edit::build_structure_tree_for_profile(&mut doc, &tree, &mcid_counts, part)
        .map_err(|e| Error::Internal(e.to_string()))?;
    edit::repair_document_ua1(&mut doc);
    if part == 2 {
        edit::set_pdfua2_namespaces(&mut doc);
    }
    edit::set_marked(&mut doc);
    let lang = opts
        .language
        .clone()
        .or_else(|| {
            doc.catalog()
                .get("Lang")
                .map(|o| doc.resolve(o))
                .and_then(|o| o.as_string())
                .map(pagetree_pdfobj::text::decode_text_string)
        })
        .unwrap_or_else(|| "en".to_string());
    edit::set_lang(&mut doc, &lang);
    edit::set_display_doc_title(&mut doc);
    let title = doc
        .trailer
        .get("Info")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("Title"))
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_string())
        .map(pagetree_pdfobj::text::decode_text_string)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "Untitled document".to_string());
    edit::set_pdfua_metadata(&mut doc, part, &title);
    if doc
        .trailer
        .get("Info")
        .map(|o| doc.resolve(o))
        .and_then(|o| o.as_dict())
        .and_then(|d| d.get("Title"))
        .is_none()
    {
        let mut info = Dict::new();
        info.set(
            "Title",
            Object::String(pagetree_pdfobj::xmp::encode_text(&title)),
        );
        let n = doc.add(Object::Dict(info));
        doc.trailer.set("Info", Object::Ref(n));
    }

    let out = writer::write(&doc, &doc.version.clone());
    let after_doc = PdfDoc::load(&out)?;
    let after = pagetree_verify::validate(&after_doc.doc, opts.profile);

    let mut changes = vec![
        Change::StructureCreated,
        Change::Language { value: lang },
        Change::Metadata {
            key: "pdfuaid:part",
        },
        Change::DisplayDocTitle,
    ];
    changes.extend(form_changes);
    changes.extend(figure_changes);
    let mut stats = FixStats {
        pages: limit,
        duration_ms: 0,
        figures: figures_tagged,
        alt_texts: alt_texts_added,
        artifacts: artifact_sets.iter().map(|s| s.len() as u32).sum::<u32>() + image_artifacts,
        ..Default::default()
    };
    for a in &analyses {
        for b in &a.blocks {
            match b.kind {
                BlockKind::Heading { level } => {
                    stats.headings += 1;
                    changes.push(Change::Heading {
                        page: a.page,
                        level,
                    });
                }
                BlockKind::ListItem => {
                    stats.lists += 1;
                }
                BlockKind::Table => {
                    stats.tables += 1;
                    changes.push(Change::Table {
                        page: a.page,
                        rows: 0,
                        cols: 0,
                    });
                }
                _ => {}
            }
            stats.runs += b.lines.iter().map(|l| l.runs.len() as u64).sum::<u64>();
        }
    }
    Ok(FixOutput {
        pdf: out,
        before,
        after,
        changes,
        stats,
    })
}

/// Alt-text helper used by surfaces that want to display the decision.
pub fn is_decorative(
    image: &ImageBlock,
    page_box: pagetree_core::ir::Rect,
    opts: &Options,
) -> bool {
    let empty = PageAnalysis {
        page: 0,
        blocks: Vec::new(),
        tables: Vec::new(),
        reading_order: Vec::new(),
    };
    pagetree_alttext::is_decorative_image(image, &empty, page_box, false, opts)
}

/// Return form fields missing accessible tooltips.
pub fn fields_to_repair(doc: &PdfDoc) -> Vec<FormField> {
    pagetree_pdftext::form_fields(&doc.doc)
        .into_iter()
        .filter(|f| f.tooltip.as_deref().unwrap_or("").trim().is_empty())
        .collect()
}

/// Alt-text classification decision for one image against a default page frame.
pub fn alt_text_decision(image: &ImageBlock, opts: &Options) -> Option<AltText> {
    let empty = PageAnalysis {
        page: 0,
        blocks: Vec::new(),
        tables: Vec::new(),
        reading_order: Vec::new(),
    };
    pagetree_alttext::classify_image(
        image,
        &empty,
        Rect::new(0.0, 0.0, 612.0, 792.0),
        false,
        opts,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use pagetree_pdfobj::object::Stream;

    pub(crate) fn minimal_pdf_with_image(content: &[u8]) -> Vec<u8> {
        let mut doc = Document {
            version: "1.7".to_string(),
            ..Default::default()
        };
        let mut font = Dict::new();
        font.set("Type", Object::name("Font"));
        font.set("Subtype", Object::name("Type1"));
        font.set("BaseFont", Object::name("Helvetica"));
        let font_id = doc.add(Object::Dict(font));

        let mut img_dict = Dict::new();
        img_dict.set("Type", Object::name("XObject"));
        img_dict.set("Subtype", Object::name("Image"));
        img_dict.set("Width", Object::Int(1));
        img_dict.set("Height", Object::Int(1));
        img_dict.set("ColorSpace", Object::name("DeviceRGB"));
        img_dict.set("BitsPerComponent", Object::Int(8));
        img_dict.set("Length", Object::Int(3));
        let img_id = doc.add(Object::Stream(Stream {
            dict: img_dict,
            data: vec![0, 128, 255],
        }));

        let mut fonts = Dict::new();
        fonts.set("F1", Object::Ref(font_id));
        let mut xobjs = Dict::new();
        xobjs.set("Im0", Object::Ref(img_id));
        let mut res = Dict::new();
        res.set("Font", Object::Dict(fonts));
        res.set("XObject", Object::Dict(xobjs));

        let mut cdict = Dict::new();
        cdict.set("Length", Object::Int(content.len() as i64));
        let cid = doc.add(Object::Stream(Stream {
            dict: cdict,
            data: content.to_vec(),
        }));

        let mut page = Dict::new();
        page.set("Type", Object::name("Page"));
        page.set("Parent", Object::Ref(100));
        page.set(
            "MediaBox",
            Object::Array(vec![
                Object::Int(0),
                Object::Int(0),
                Object::Int(612),
                Object::Int(792),
            ]),
        );
        page.set("Resources", Object::Dict(res));
        page.set("Contents", Object::Ref(cid));
        let page_id = doc.add(Object::Dict(page));

        let mut pages = Dict::new();
        pages.set("Type", Object::name("Pages"));
        pages.set("Kids", Object::Array(vec![Object::Ref(page_id)]));
        pages.set("Count", Object::Int(1));
        doc.objects.insert(100, Object::Dict(pages));

        let mut cat = Dict::new();
        cat.set("Type", Object::name("Catalog"));
        cat.set("Pages", Object::Ref(100));
        let cat_id = doc.add(Object::Dict(cat));
        doc.trailer.set("Root", Object::Ref(cat_id));
        writer::write(&doc, "1.7")
    }

    #[test]
    fn tags_content_image_as_figure_with_caption_alt_and_bbox() {
        let content = b"BT /F1 18 Tf 72 720 Td (Quarterly Report) Tj ET \
            q 240 0 0 140 72 520 cm /Im0 Do Q \
            BT /F1 10 Tf 72 500 Td (Figure 1: Revenue by quarter) Tj ET";
        let raw = minimal_pdf_with_image(content);
        let out = fix(&raw, &Options::default()).expect("fix should succeed");
        assert_eq!(out.stats.figures, 1);
        assert_eq!(out.stats.alt_texts, 1);
        let parsed = PdfDoc::load(&out.pdf).expect("reparse");
        for d in parsed.doc.objects.values().filter_map(|o| o.as_dict()) {
            if matches!(d.get("K"), Some(Object::Int(_))) {
                assert!(d.has("Pg"), "an MCID kid needs the page it is on: {d:?}");
            }
        }
        let tree = parsed.structure().unwrap().expect("structure tree");
        let mut found_alt = None;
        fn walk(n: &StructNode, out: &mut Option<String>) {
            if n.role == Role::Figure {
                *out = n.alt.clone();
            }
            for c in &n.children {
                if let StructChild::Node(ch) = c {
                    walk(ch, out);
                }
            }
        }
        walk(&tree.root, &mut found_alt);
        assert_eq!(found_alt.as_deref(), Some("Figure 1: Revenue by quarter"));
    }

    /// The fixture's page with one `/Link` annotation over `rect` added to it.
    fn with_link(raw: &[u8], rect: [f64; 4]) -> (Vec<u8>, u32) {
        let mut doc = PdfDoc::load(raw).expect("load").doc;
        let page = doc.pages()[0];
        let mut action = Dict::new();
        action.set("S", Object::name("URI"));
        action.set(
            "URI",
            Object::String(b"https://example.com/report".to_vec()),
        );
        let mut annot = Dict::new();
        annot.set("Type", Object::name("Annot"));
        annot.set("Subtype", Object::name("Link"));
        annot.set(
            "Rect",
            Object::Array(rect.iter().map(|v| Object::Real(*v)).collect()),
        );
        annot.set("A", Object::Dict(action));
        let annot_id = doc.add(Object::Dict(annot));
        if let Some(d) = doc.get_mut(page).and_then(|o| o.as_dict_mut()) {
            d.set("Annots", Object::Array(vec![Object::Ref(annot_id)]));
        }
        (writer::write(&doc, "1.7"), annot_id)
    }

    #[test]
    fn link_text_is_tagged_inside_a_link_element_in_its_paragraph() {
        // Helvetica 12: "Read the " is 52.0 pt wide and "full report" 50.0 pt, so the link
        // covers x 124..174 on the baseline at y 700.
        let content = b"BT /F1 12 Tf 72 700 Td (Read the ) Tj (full report) Tj \
            ( for details.) Tj ET";
        let (raw, _) = with_link(
            &minimal_pdf_with_image(content),
            [123.0, 695.0, 175.0, 712.0],
        );
        let out = fix(&raw, &Options::default()).expect("fix should succeed");
        let parsed = PdfDoc::load(&out.pdf).expect("reparse");
        let tree = parsed.structure().unwrap().expect("structure tree");
        // The writer may renumber objects: find the annotation through the page.
        let page = parsed.doc.pages()[0];
        let annot = parsed
            .doc
            .get(page)
            .and_then(|o| o.as_dict())
            .and_then(|d| d.get("Annots"))
            .and_then(|o| parsed.doc.resolve(o).as_array())
            .and_then(|a| a.first())
            .and_then(|o| o.as_ref())
            .expect("page keeps its link");
        fn find<'a>(n: &'a StructNode, role: &Role, out: &mut Vec<&'a StructNode>) {
            if &n.role == role {
                out.push(n);
            }
            for c in &n.children {
                if let StructChild::Node(ch) = c {
                    find(ch, role, out);
                }
            }
        }
        let mut links = Vec::new();
        find(&tree.root, &Role::Link, &mut links);
        assert_eq!(links.len(), 1, "one Link element: {tree:#?}");
        let link = links[0];
        assert!(
            link.children
                .iter()
                .any(|c| matches!(c, StructChild::Mcid(_)))
        );
        // The structure reader skips OBJR kids, so read the written Link element directly.
        let link_elem = parsed
            .doc
            .objects
            .values()
            .filter_map(|o| o.as_dict())
            .find(|d| d.name("S") == Some(b"Link".as_slice()))
            .expect("Link element written");
        let kids = match link_elem.get("K") {
            Some(Object::Array(a)) => a.clone(),
            Some(other) => vec![other.clone()],
            None => Vec::new(),
        };
        assert!(
            kids.iter().any(|k| matches!(k, Object::Dict(d)
                if d.name("Type") == Some(b"OBJR".as_slice())
                    && d.get("Obj").and_then(|o| o.as_ref()) == Some(annot))),
            "{kids:?}"
        );
        // The Link sits inside the paragraph that also holds the surrounding words.
        let mut paras = Vec::new();
        find(&tree.root, &Role::P, &mut paras);
        let para = paras
            .iter()
            .find(|p| {
                p.children
                    .iter()
                    .any(|c| matches!(c, StructChild::Node(n) if n.role == Role::Link))
            })
            .expect("a P holds the Link");
        assert!(
            para.children
                .iter()
                .filter(|c| matches!(c, StructChild::Mcid(_)))
                .count()
                >= 2
        );
        // The annotation points back into the ParentTree at the Link element.
        let a = parsed
            .doc
            .get(annot)
            .and_then(|o| o.as_dict())
            .expect("annot kept");
        assert!(a.get("StructParent").and_then(|o| o.as_i64()).is_some());
        assert_eq!(out.after.errors().count(), 0, "{:#?}", out.after);
    }
}

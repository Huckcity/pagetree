//! The only crate that wires engines together. Surfaces (CLI, WASM, API) call this.

use pagetree_core::Error;
use pagetree_core::api::DocumentReader;
use pagetree_core::ir::{
    AltText, BlockKind, FormField, ImageBlock, Mcid, Options, Page, PageAnalysis, PageIndex,
    Profile, Role, Rotation, StructChild, StructNode, StructureTree, TextRun,
};
use pagetree_core::report::{Change, FixOutput, FixStats};
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::edit::{self, McidSpec};
use pagetree_pdfobj::object::{Dict, Object};
use pagetree_pdfobj::read::read_structure;
use pagetree_pdfobj::writer;
use std::collections::HashSet;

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
    let mut mcid_counts: Vec<u32> = Vec::with_capacity(limit as usize);
    let mut run_lengths: Vec<Vec<u32>> = Vec::with_capacity(limit as usize);
    for i in 0..limit {
        let mut runs = pagetree_pdftext::extract(&doc, i)?;
        mcid_counts.push(runs.len() as u32);
        run_lengths.push(runs.iter().map(|r| r.source_count).collect());
        // One MCID covers every run, including a run whose glyphs decode to no text; layout
        // only sees runs that carry text.
        runs.retain(|r| !r.text.is_empty());
        analyses.push(pagetree_layout::analyze(i, &runs));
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

    let form_changes = pagetree_forms::repair_document_forms(&mut doc, &page_runs);

    for i in 0..limit {
        let n = mcid_counts[i as usize];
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
        edit::inject_marked_content(&mut doc, i, &specs, &run_lengths[i as usize])
            .map_err(|e| Error::Internal(e.to_string()))?;
    }
    let part = match opts.profile {
        Profile::Ua1 => 1,
        Profile::Ua2 => 2,
    };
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
        info.set("Title", Object::String(title.as_bytes().to_vec()));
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
    let mut stats = FixStats {
        pages: limit,
        duration_ms: 0,
        artifacts: artifact_sets.iter().map(|s| s.len() as u32).sum(),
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
    let area = image.bbox.area();
    let page_area = page_box.area().max(1.0);
    area / page_area < opts.decorative_area_threshold
}

/// Placeholder for the M2 form engine: returns the fields it would repair.
pub fn fields_to_repair(doc: &PdfDoc) -> Vec<FormField> {
    pagetree_pdftext::form_fields(&doc.doc)
        .into_iter()
        .filter(|f| f.tooltip.as_deref().unwrap_or("").trim().is_empty())
        .collect()
}

/// Stand-in for the M2 alt-text engine so surfaces can render the decision today.
pub fn alt_text_decision(image: &ImageBlock, opts: &Options) -> Option<AltText> {
    if image.object.is_none() && image.bbox.area() <= 0.0 {
        return None;
    }
    if opts.generate_alt_text {
        None
    } else {
        Some(AltText {
            text: String::new(),
            decorative: true,
            source: pagetree_core::ir::AltSource::Decorative,
        })
    }
}

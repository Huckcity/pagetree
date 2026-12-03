//! Figure/decorative classification and rule-conformant alternative text (`C5`).
//!
//! Per `docs/CHARTER.md` D5, alt-text *semantic quality* is unjudged and is never claimed. This
//! engine enforces the PDF/UA rule contract: every image is either classified as decorative
//! (marked as an `Artifact` in content) or tagged as a `Figure` with a non-empty `/Alt` derived
//! from an adjacent caption when present, or a rule-conformant fallback label.

use pagetree_core::Result;
use pagetree_core::api::AltTextEngine;
use pagetree_core::ir::{
    AltSource, AltText, Block, BlockKind, ImageBlock, Options, PageAnalysis, Rect,
};
use std::collections::{HashMap, HashSet};

/// Minimum width or height (in PDF points) below which an image is treated as a decorative rule.
const MIN_CONTENT_DIM_PT: f64 = 6.0;
/// Aspect ratio beyond which an image is treated as a hairline/divider rule.
const MAX_ASPECT_RATIO: f64 = 18.0;
/// Maximum vertical gap (in PDF points) between a figure and an adjacent caption block.
const CAPTION_MAX_GAP_PT: f64 = 56.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultAltTextEngine;

impl AltTextEngine for DefaultAltTextEngine {
    fn describe(
        &self,
        image: &ImageBlock,
        page: &PageAnalysis,
        opts: &Options,
    ) -> Result<Option<AltText>> {
        let page_box = page_extent(page).unwrap_or(Rect::new(0.0, 0.0, 612.0, 792.0));
        Ok(classify_image(image, page, page_box, false, opts))
    }
}

/// Decision for one image on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageDecision {
    pub decorative: bool,
    pub alt: Option<AltText>,
}

/// Quantized position key (2pt grid) for detecting repeated header/footer logos across pages.
fn geom_key(r: &Rect) -> (i32, i32, i32, i32) {
    (
        (r.x0 / 2.0).round() as i32,
        (r.y0 / 2.0).round() as i32,
        (r.x1 / 2.0).round() as i32,
        (r.y1 / 2.0).round() as i32,
    )
}

fn page_extent(page: &PageAnalysis) -> Option<Rect> {
    page.blocks
        .iter()
        .map(|b| b.bbox)
        .reduce(|a, b| a.union(&b))
}

fn looks_like_caption(block: &Block) -> bool {
    if matches!(block.kind, BlockKind::Caption) {
        return true;
    }
    let text = block.text();
    let t = text.trim();
    if t.is_empty() || t.len() > 260 {
        return false;
    }
    let lower = t.to_ascii_lowercase();
    const PREFIXES: &[&str] = &[
        "figure ",
        "fig. ",
        "fig ",
        "chart ",
        "diagram ",
        "graph ",
        "photo ",
        "image ",
        "map ",
        "exhibit ",
        "plate ",
        "illustration ",
    ];
    PREFIXES.iter().any(|p| lower.starts_with(p))
}

/// Find the closest caption block above or below `bbox` on the same page.
pub fn find_caption(bbox: Rect, page: &PageAnalysis) -> Option<String> {
    let mut best: Option<(f64, String)> = None;
    for block in &page.blocks {
        if !looks_like_caption(block) {
            continue;
        }
        let x_overlap = (block.bbox.x1.min(bbox.x1) - block.bbox.x0.max(bbox.x0)).max(0.0);
        let left_close = (block.bbox.x0 - bbox.x0).abs() <= 36.0;
        if x_overlap <= 0.0 && !left_close {
            continue;
        }
        let dy = if block.bbox.y1 <= bbox.y0 {
            bbox.y0 - block.bbox.y1
        } else if block.bbox.y0 >= bbox.y1 {
            block.bbox.y0 - bbox.y1
        } else {
            0.0
        };
        if dy > CAPTION_MAX_GAP_PT {
            continue;
        }
        let cleaned = block
            .text()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if cleaned.is_empty() {
            continue;
        }
        let score = dy
            + if matches!(block.kind, BlockKind::Caption) {
                0.0
            } else {
                4.0
            };
        if best.as_ref().is_none_or(|(s, _)| score < *s) {
            best = Some((score, cleaned));
        }
    }
    best.map(|(_, s)| s)
}

/// True when an image is visually decorative (tiny, hairline/rule, repeated page chrome, or
/// full-page background behind substantial text).
pub fn is_decorative_image(
    image: &ImageBlock,
    page: &PageAnalysis,
    page_box: Rect,
    repeated_across_pages: bool,
    opts: &Options,
) -> bool {
    let w = image.bbox.width();
    let h = image.bbox.height();
    let area = image.bbox.area();
    let page_area = page_box.area().max(1.0);
    if w < MIN_CONTENT_DIM_PT || h < MIN_CONTENT_DIM_PT || area <= 0.0 {
        return true;
    }
    let ratio = w.max(h) / w.min(h).max(0.001);
    if ratio > MAX_ASPECT_RATIO {
        return true;
    }
    if area / page_area < opts.decorative_area_threshold {
        return true;
    }
    // Full-page background / watermark image behind real prose.
    let text_chars: usize = page
        .blocks
        .iter()
        .map(|b| b.text().chars().filter(|c| !c.is_whitespace()).count())
        .sum();
    if area / page_area > 0.85 && text_chars >= 40 {
        return true;
    }
    // Repeated small logo/header/footer image in identical position across >=2 pages.
    if repeated_across_pages && area / page_area < 0.15 {
        return true;
    }
    false
}

/// Classify a single image against `page`, `page_box`, and `opts`.
pub fn classify_image(
    image: &ImageBlock,
    page: &PageAnalysis,
    page_box: Rect,
    repeated_across_pages: bool,
    opts: &Options,
) -> Option<AltText> {
    if is_decorative_image(image, page, page_box, repeated_across_pages, opts) {
        return Some(AltText {
            text: String::new(),
            decorative: true,
            source: AltSource::Decorative,
        });
    }
    if let Some(caption) = find_caption(image.bbox, page) {
        return Some(AltText {
            text: caption,
            decorative: false,
            source: AltSource::Generated,
        });
    }
    if opts.generate_alt_text {
        Some(AltText {
            text: format!("Figure on page {}", page.page + 1),
            decorative: false,
            source: AltSource::Generated,
        })
    } else {
        None
    }
}

/// Classify every image across all pages, detecting repeated logos/chrome across pages.
pub fn classify_document_images(
    page_images: &[Vec<ImageBlock>],
    analyses: &[PageAnalysis],
    page_boxes: &[Rect],
    opts: &Options,
) -> Vec<Vec<ImageDecision>> {
    // Track which quantized image rectangles appear on >=2 distinct pages.
    let mut pages_by_geom: HashMap<(i32, i32, i32, i32), HashSet<usize>> = HashMap::new();
    for (pi, imgs) in page_images.iter().enumerate() {
        for img in imgs {
            pages_by_geom
                .entry(geom_key(&img.bbox))
                .or_default()
                .insert(pi);
        }
    }
    page_images
        .iter()
        .enumerate()
        .map(|(pi, imgs)| {
            let analysis = analyses.get(pi);
            let page_box = page_boxes
                .get(pi)
                .copied()
                .unwrap_or(Rect::new(0.0, 0.0, 612.0, 792.0));
            let empty = PageAnalysis {
                page: pi as u32,
                blocks: Vec::new(),
                tables: Vec::new(),
                reading_order: Vec::new(),
            };
            let analysis = analysis.unwrap_or(&empty);
            imgs.iter()
                .map(|img| {
                    let repeated = pages_by_geom
                        .get(&geom_key(&img.bbox))
                        .is_some_and(|s| s.len() >= 2);
                    let alt = classify_image(img, analysis, page_box, repeated, opts);
                    let decorative = alt.as_ref().is_some_and(|a| a.decorative);
                    ImageDecision { decorative, alt }
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pagetree_core::ir::{BlockId, Line, Point, TextRun};

    fn block(id: u32, kind: BlockKind, text: &str, bbox: Rect) -> Block {
        Block {
            id: BlockId(id),
            kind,
            bbox,
            lines: vec![Line {
                bbox,
                baseline: bbox.y0,
                runs: vec![TextRun {
                    text: text.to_string(),
                    bbox,
                    origin: Point {
                        x: bbox.x0,
                        y: bbox.y0,
                    },
                    font_name: "F1".to_string(),
                    font_size: 10.0,
                    bold: false,
                    italic: false,
                    color: [0.0; 3],
                    mcid: Some(id),
                    advance: bbox.width(),
                    source_index: id,
                    source_count: 1,
                    link: None,
                }],
            }],
            images: Vec::new(),
            column: 0,
        }
    }

    #[test]
    fn classifies_hairline_and_tiny_images_as_decorative() {
        let page = PageAnalysis {
            page: 0,
            blocks: Vec::new(),
            tables: Vec::new(),
            reading_order: Vec::new(),
        };
        let page_box = Rect::new(0.0, 0.0, 612.0, 792.0);
        let opts = Options::default();
        let hairline = ImageBlock {
            bbox: Rect::new(72.0, 700.0, 540.0, 702.0),
            object: Some(10),
            mcid: None,
        };
        assert!(is_decorative_image(
            &hairline, &page, page_box, false, &opts
        ));

        let tiny = ImageBlock {
            bbox: Rect::new(72.0, 700.0, 76.0, 704.0),
            object: Some(11),
            mcid: None,
        };
        assert!(is_decorative_image(&tiny, &page, page_box, false, &opts));
    }

    #[test]
    fn attaches_adjacent_caption_to_content_figure() {
        let cap = block(
            0,
            BlockKind::Paragraph,
            "Figure 1: Quarterly revenue growth",
            Rect::new(72.0, 380.0, 320.0, 394.0),
        );
        let page = PageAnalysis {
            page: 0,
            blocks: vec![cap],
            tables: Vec::new(),
            reading_order: vec![BlockId(0)],
        };
        let img = ImageBlock {
            bbox: Rect::new(72.0, 410.0, 400.0, 620.0),
            object: Some(20),
            mcid: None,
        };
        let alt = classify_image(
            &img,
            &page,
            Rect::new(0.0, 0.0, 612.0, 792.0),
            false,
            &Options::default(),
        )
        .unwrap();
        assert!(!alt.decorative);
        assert_eq!(alt.text, "Figure 1: Quarterly revenue growth");
    }

    #[test]
    fn marks_repeated_header_logo_as_decorative() {
        let logo = ImageBlock {
            bbox: Rect::new(72.0, 740.0, 152.0, 770.0),
            object: Some(30),
            mcid: None,
        };
        let p0 = PageAnalysis {
            page: 0,
            blocks: Vec::new(),
            tables: Vec::new(),
            reading_order: Vec::new(),
        };
        let p1 = PageAnalysis {
            page: 1,
            blocks: Vec::new(),
            tables: Vec::new(),
            reading_order: Vec::new(),
        };
        let boxes = [
            Rect::new(0.0, 0.0, 612.0, 792.0),
            Rect::new(0.0, 0.0, 612.0, 792.0),
        ];
        let decisions = classify_document_images(
            &[vec![logo.clone()], vec![logo]],
            &[p0, p1],
            &boxes,
            &Options::default(),
        );
        assert!(decisions[0][0].decorative);
        assert!(decisions[1][0].decorative);
    }
}

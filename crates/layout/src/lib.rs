//! Crude but real page segmentation: lines by baseline, blocks by vertical gap and size,
//! reading order top-to-bottom then left-to-right. Tables and columns are M2.

use pagetree_core::ir::{Block, BlockId, BlockKind, Line, PageAnalysis, PageIndex, Rect, TextRun};

const LINE_TOLERANCE: f64 = 0.45;

fn median_size(runs: &[TextRun]) -> f64 {
    let mut sizes: Vec<f64> = runs.iter().map(|r| r.font_size).collect();
    sizes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    sizes.get(sizes.len() / 2).copied().unwrap_or(12.0)
}

fn heading_level(size: f64, median: f64, distinct: &[f64]) -> Option<u8> {
    if size <= median * 1.15 {
        return None;
    }
    let rank = distinct
        .iter()
        .filter(|s| **s > median * 1.15)
        .position(|s| (s - size).abs() < 0.25)
        .unwrap_or(0);
    Some((rank as u8 + 1).min(6))
}

fn is_list_marker(text: &str) -> Option<bool> {
    let t = text.trim_start();
    if t.starts_with('•') || t.starts_with('-') || t.starts_with('·') || t.starts_with('*') {
        return Some(false);
    }
    let mut chars = t.chars();
    let mut digits = 0usize;
    while let Some(c) = chars.clone().next() {
        if c.is_ascii_digit() {
            digits += 1;
            chars.next();
        } else {
            break;
        }
    }
    if digits > 0 {
        let rest = chars.as_str();
        if rest.starts_with('.') || rest.starts_with(')') {
            return Some(true);
        }
    }
    None
}

/// Analyse one page's runs. The runs must be in content order; reading order is computed here.
pub fn analyze(page: PageIndex, runs: &[TextRun]) -> PageAnalysis {
    if runs.is_empty() {
        return PageAnalysis {
            page,
            blocks: Vec::new(),
            tables: Vec::new(),
            reading_order: Vec::new(),
        };
    }
    let median = median_size(runs);
    let mut distinct: Vec<f64> = runs
        .iter()
        .map(|r| (r.font_size * 2.0).round() / 2.0)
        .collect();
    distinct.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    distinct.dedup_by(|a, b| (*a - *b).abs() < 0.25);

    // Group runs into lines by baseline.
    let mut lines: Vec<Line> = Vec::new();
    for run in runs {
        let y = run.origin.y;
        let tol = (run.font_size * LINE_TOLERANCE).max(1.0);
        if let Some(line) = lines.iter_mut().find(|l| (l.baseline - y).abs() <= tol) {
            line.bbox = line.bbox.union(&run.bbox);
            line.baseline = (line.baseline + y) / 2.0;
            line.runs.push(run.clone());
        } else {
            lines.push(Line {
                bbox: run.bbox,
                baseline: y,
                runs: vec![run.clone()],
            });
        }
    }
    for line in &mut lines {
        line.runs.sort_by(|a, b| {
            a.origin
                .x
                .partial_cmp(&b.origin.x)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }
    // Reading order for a single column: top to bottom, then left to right.
    lines.sort_by(|a, b| {
        b.baseline
            .partial_cmp(&a.baseline)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                a.bbox
                    .x0
                    .partial_cmp(&b.bbox.x0)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });

    let mut blocks: Vec<Block> = Vec::new();
    for line in lines {
        let text: String = line.runs.iter().map(|r| r.text.as_str()).collect();
        let size = line.runs.first().map(|r| r.font_size).unwrap_or(median);
        let kind = if let Some(level) = heading_level((size * 2.0).round() / 2.0, median, &distinct)
        {
            BlockKind::Heading { level }
        } else if let Some(ordered) = is_list_marker(&text) {
            let _ = ordered;
            BlockKind::ListItem
        } else {
            BlockKind::Paragraph
        };
        let merge = blocks.last().is_some_and(|b| {
            matches!(b.kind, BlockKind::Paragraph)
                && matches!(kind, BlockKind::Paragraph)
                && (b.bbox.y0 - line.bbox.y1).abs() <= line.bbox.height().max(size) * 0.9
        });
        if merge {
            let b = blocks.last_mut().unwrap();
            b.bbox = b.bbox.union(&line.bbox);
            b.lines.push(line);
        } else {
            let id = BlockId(blocks.len() as u32);
            blocks.push(Block {
                id,
                kind,
                bbox: line.bbox,
                lines: vec![line],
                images: Vec::new(),
                column: 0,
            });
        }
    }
    // Consecutive list items become one list block for structure building.
    let mut merged: Vec<Block> = Vec::new();
    for b in blocks {
        let prev_is_item = merged
            .last()
            .is_some_and(|p| matches!(p.kind, BlockKind::ListItem));
        if matches!(b.kind, BlockKind::ListItem) && prev_is_item {
            let p = merged.last_mut().unwrap();
            p.bbox = p.bbox.union(&b.bbox);
            p.lines.extend(b.lines);
            p.kind = BlockKind::ListItem;
        } else {
            merged.push(b);
        }
    }
    let reading_order: Vec<BlockId> = merged.iter().map(|b| b.id).collect();
    PageAnalysis {
        page,
        blocks: merged,
        tables: Vec::new(),
        reading_order,
    }
}

/// Union of all block boxes, for reporting.
pub fn page_content_box(analysis: &PageAnalysis) -> Option<Rect> {
    analysis
        .blocks
        .iter()
        .map(|b| b.bbox)
        .reduce(|a, b| a.union(&b))
}

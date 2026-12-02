//! Test-only dump of layout analysis for judge scripting.
//!
//! Set `PAGETREE_DUMP_PDF` to a PDF path and run:
//! `cargo test -p pagetree-layout --test dump_analysis -- --nocapture`
//!
//! The JSON line starts with `@@ANALYSIS@@` so a caller can separate it from harness output.

use pagetree_core::ir::{BlockKind, PageAnalysis};

fn kind_name(kind: &BlockKind) -> (&'static str, Option<u8>) {
    match kind {
        BlockKind::Heading { level } => ("heading", Some(*level)),
        BlockKind::Paragraph => ("paragraph", None),
        BlockKind::ListItem => ("list_item", None),
        BlockKind::Table => ("table", None),
        BlockKind::Figure => ("figure", None),
        BlockKind::Caption => ("caption", None),
        BlockKind::Artifact => ("artifact", None),
        BlockKind::Unknown => ("unknown", None),
        BlockKind::List { .. } => ("list", None),
    }
}

fn analysis_json(analysis: &PageAnalysis) -> serde_json::Value {
    let blocks: Vec<serde_json::Value> = analysis
        .blocks
        .iter()
        .map(|block| {
            let (kind, level) = kind_name(&block.kind);
            serde_json::json!({
                "id": block.id.0,
                "kind": kind,
                "level": level,
                "column": block.column,
                "text": block.text(),
                "lines": block.lines.len(),
                "bbox": [block.bbox.x0, block.bbox.y0, block.bbox.x1, block.bbox.y1],
            })
        })
        .collect();
    let tables: Vec<serde_json::Value> = analysis
        .tables
        .iter()
        .map(|table| {
            serde_json::json!({
                "bbox": [table.bbox.x0, table.bbox.y0, table.bbox.x1, table.bbox.y1],
                "rows": table.rows,
                "cols": table.cols,
                "header_rows": table.header_rows,
                "cells": table.cells.iter().map(|cell| serde_json::json!({
                    "row": cell.row,
                    "col": cell.col,
                    "row_span": cell.row_span,
                    "col_span": cell.col_span,
                    "text": cell.text,
                    "header": cell.header,
                    "bbox": [cell.bbox.x0, cell.bbox.y0, cell.bbox.x1, cell.bbox.y1],
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    serde_json::json!({
        "page": analysis.page,
        "blocks": blocks,
        "tables": tables,
        "reading_order": analysis.reading_order.iter().map(|id| id.0).collect::<Vec<_>>(),
    })
}

#[test]
fn dump_analysis() {
    let Ok(path) = std::env::var("PAGETREE_DUMP_PDF") else {
        return;
    };
    let bytes = std::fs::read(&path).expect("read pdf");
    let doc = pagetree_pdfobj::document::Document::load(&bytes).expect("parse pdf");
    let mut pages = Vec::new();
    for page in 0..doc.pages().len() as u32 {
        let runs = pagetree_pdftext::extract(&doc, page).expect("extract runs");
        let analysis = pagetree_layout::analyze(page, &runs);
        let mut value = analysis_json(&analysis);
        let run_json: Vec<serde_json::Value> = runs
            .iter()
            .map(|run| {
                serde_json::json!({
                    "text": run.text,
                    "font_size": run.font_size,
                    "bbox": [run.bbox.x0, run.bbox.y0, run.bbox.x1, run.bbox.y1],
                    "origin": [run.origin.x, run.origin.y],
                    "source_index": run.source_index,
                })
            })
            .collect();
        value["runs"] = serde_json::Value::Array(run_json);
        pages.push(value);
    }
    println!("@@ANALYSIS@@{}", serde_json::json!({"pages": pages}));
}

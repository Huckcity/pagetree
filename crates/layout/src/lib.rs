//! Page segmentation: lines by baseline, blocks by vertical gap and horizontal span, tables from
//! aligned short-run grids, and column-major reading order when blocks form columns.

use pagetree_core::ir::{
    Block, BlockId, BlockKind, Line, PageAnalysis, PageIndex, Rect, TableCell, TableModel, TextRun,
};

/// Two runs belong to one line when their baselines are within this fraction of the font size.
const LINE_TOLERANCE: f64 = 0.45;
/// Adjacent runs closer than this fraction of an em are one cell: a word split across text
/// operators, not a table column boundary.
const CELL_MERGE_FACTOR: f64 = 0.3;
/// A table column may drift this many em in its left edge between rows.
const COLUMN_X_TOLERANCE: f64 = 0.55;
/// ...or this many em in its centre, for centre-aligned cells.
const COLUMN_CENTRE_TOLERANCE: f64 = 1.0;
/// Longest cell text still considered table content.
const MAX_CELL_CHARS: usize = 120;
/// Median cell text length of a table; prose lines are longer than this.
const MAX_MEDIAN_CELL_CHARS: usize = 40;
/// More than this fraction of cells with prose-length text means the grid is not a table.
const MAX_LONG_WORD_CELL_FRACTION: f64 = 0.25;
/// A cell with more words than this is prose, not tabular data.
const PROSE_WORD_LIMIT: usize = 6;
/// A cell with more words than this counts towards a grid reading as ordinary text.
const PROSE_CELL_WORDS: usize = 3;
/// A grid that covers more than this fraction of the page and reads as text is prose.
const MAX_PROSE_PAGE_FRACTION: f64 = 0.6;
const MAX_TABLE_COLS: usize = 6;
const MIN_TABLE_ROWS: usize = 2;
/// A vertical strip with no block inside it is a gutter when it is at least this fraction of the
/// page's content width.
const GUTTER_FRACTION: f64 = 0.02;
/// Only blocks narrower than this fraction of the content width define columns.
const COLUMN_WIDTH_FRACTION: f64 = 0.6;
/// A column must span at least this fraction of the page's content height.
const COLUMN_HEIGHT_FRACTION: f64 = 0.2;
/// A run must exceed the page median by this ratio to be a heading.
const HEADING_RATIO: f64 = 1.15;
/// Font sizes are compared in half-point steps.
const SIZE_QUANTUM: f64 = 0.5;

/// Runs grouped by baseline before table and line segmentation.
struct Row<'a> {
    baseline: f64,
    runs: Vec<&'a TextRun>,
}

/// One table cell candidate: adjacent runs on one baseline.
struct Cell<'a> {
    runs: Vec<&'a TextRun>,
    bbox: Rect,
}

impl Cell<'_> {
    fn size(&self) -> f64 {
        self.runs
            .iter()
            .map(|r| r.font_size)
            .fold(0.0_f64, f64::max)
    }

    fn char_len(&self) -> usize {
        self.runs.iter().map(|r| r.text.chars().count()).sum()
    }

    fn text(&self) -> String {
        join_runs(&self.runs)
    }

    fn is_list_marker(&self) -> bool {
        is_list_marker(self.text().trim_start()).is_some()
    }

    /// A marker on its own, such as "•", "1.", or "2.1.", rather than a line that merely starts with one.
    fn is_bare_marker(&self) -> bool {
        let t = self.text();
        let t = t.trim();
        if t.is_empty() {
            return false;
        }
        if t.chars().count() <= 1 {
            return is_list_marker(t).is_some();
        }
        is_numbered_token(t)
    }
}

struct TableRegion {
    start: usize,
    end: usize,
    model: TableModel,
}

fn round_size(size: f64) -> f64 {
    (size / SIZE_QUANTUM).round() * SIZE_QUANTUM
}

/// Median font size weighted by characters. Headings are short and body text is long, so this
/// finds the reading size even on a page that is mostly headings.
fn median_size(runs: &[TextRun]) -> f64 {
    let mut weighted: Vec<(f64, usize)> = runs
        .iter()
        .map(|r| (r.font_size, r.text.chars().count().max(1)))
        .collect();
    weighted.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let total: usize = weighted.iter().map(|(_, weight)| *weight).sum();
    let mut seen = 0usize;
    for (size, weight) in weighted {
        seen += weight;
        if seen * 2 >= total {
            return size;
        }
    }
    12.0
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    values.get(values.len() / 2).copied().unwrap_or(0.0)
}

fn spread(values: &[f64]) -> f64 {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for v in values {
        lo = lo.min(*v);
        hi = hi.max(*v);
    }
    (hi - lo).max(0.0)
}

/// Distinct heading sizes on the page, largest first. Only sizes above the median threshold rank.
fn heading_sizes(runs: &[TextRun], median: f64) -> Vec<f64> {
    let mut sizes: Vec<f64> = runs
        .iter()
        .map(|r| round_size(r.font_size))
        .filter(|s| *s > median * HEADING_RATIO)
        .collect();
    sizes.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    sizes.dedup_by(|a, b| (*a - *b).abs() < SIZE_QUANTUM);
    sizes.truncate(6);
    sizes
}

fn heading_level(size: f64, median: f64, distinct: &[f64]) -> Option<u8> {
    let size = round_size(size);
    if size <= median * HEADING_RATIO {
        return None;
    }
    let rank = distinct
        .iter()
        .position(|s| (s - size).abs() < SIZE_QUANTUM)
        .unwrap_or_else(|| distinct.iter().filter(|s| **s > size).count());
    Some((rank as u8 + 1).min(6))
}

fn is_bullet_char(c: char) -> bool {
    matches!(
        c,
        '•' | '·'
            | '▪'
            | '▫'
            | '▸'
            | '▹'
            | '►'
            | '◦'
            | '○'
            | '●'
            | '■'
            | '□'
            | '◆'
            | '◇'
            | '❖'
            | '➢'
            | '➤'
            | '✓'
            | '✔'
            | '\u{f0b7}'
            | '\u{f0a7}'
            | '\u{f096}'
            | '\u{f0b4}'
            | '\u{f071}'
            | '\u{f0d8}'
            | '\u{f0fc}'
            | '\u{f0a8}'
            | '\u{f076}'
            | '\u{f075}'
            | '\u{f06e}'
            | '\u{f06f}'
    )
}

fn is_dash_or_star_bullet(c: char) -> bool {
    matches!(c, '-' | '*' | '–' | '—')
}

fn is_numbered_token(tok: &str) -> bool {
    let Some(body) = tok.strip_suffix('.').or_else(|| tok.strip_suffix(')')) else {
        return false;
    };
    if body.is_empty() || body.len() > 11 {
        return false;
    }
    let mut parts = 0usize;
    for part in body.split('.') {
        if part.is_empty() || part.len() > 3 || !part.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
        parts += 1;
    }
    (1..=4).contains(&parts)
}

fn is_list_marker(text: &str) -> Option<bool> {
    let t = text.trim_start();
    let mut chars = t.chars();
    let first = chars.next()?;
    if is_bullet_char(first) {
        return Some(false);
    }
    if is_dash_or_star_bullet(first) {
        // Avoid treating negative numbers (`-5%`) or hyphenated words as list markers.
        return match chars.next() {
            None => Some(false),
            Some(next) if next.is_whitespace() => Some(false),
            _ => None,
        };
    }
    let first_tok = t.split_whitespace().next()?;
    if is_numbered_token(first_tok) {
        return Some(true);
    }
    None
}

fn segment_font_size(runs: &[&TextRun]) -> f64 {
    let mut weighted: Vec<(f64, usize)> = runs
        .iter()
        .filter(|r| !r.text.trim().is_empty())
        .map(|r| (r.font_size, r.text.trim().chars().count().max(1)))
        .collect();
    if weighted.is_empty() {
        return runs.iter().map(|r| r.font_size).fold(0.0_f64, f64::max);
    }
    weighted.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let total: usize = weighted.iter().map(|(_, w)| *w).sum();
    let mut seen = 0usize;
    for (size, weight) in weighted {
        seen += weight;
        if seen * 2 >= total {
            return size;
        }
    }
    runs[0].font_size
}

fn segment_is_bold(runs: &[&TextRun]) -> bool {
    let mut bold_chars = 0usize;
    let mut total_chars = 0usize;
    for r in runs {
        let n = r.text.trim().chars().count();
        total_chars += n;
        if r.bold {
            bold_chars += n;
        }
    }
    total_chars > 0 && bold_chars * 2 >= total_chars
}

fn is_heading_candidate(text: &str, size: f64, is_bold: bool) -> bool {
    let t = text.trim();
    if t.is_empty() {
        return false;
    }
    // Pure punctuation, dingbats, or page numbers are never headings.
    if !t.chars().any(char::is_alphanumeric) {
        return false;
    }
    if t.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    // Table-of-contents dot leaders are TOC entries, not headings.
    if t.contains("....") || t.contains(". . . .") {
        return false;
    }
    let char_count = t.chars().count();
    let word_count = t.split_whitespace().count();
    // Long body-sized sentences are prose, not headings (even on pages with small-print tables).
    if !is_bold && size < 13.5 && (char_count > 120 || (word_count > 14 && t.ends_with('.'))) {
        return false;
    }
    if char_count > 220 {
        return false;
    }
    true
}

fn join_runs(runs: &[&TextRun]) -> String {
    let mut s = String::new();
    for run in runs {
        let t = run.text.as_str();
        if !s.is_empty() && !s.ends_with(char::is_whitespace) && !t.starts_with(char::is_whitespace)
        {
            s.push(' ');
        }
        s.push_str(t);
    }
    s
}

fn build_rows(runs: &[TextRun]) -> Vec<Row<'_>> {
    let mut rows: Vec<Row<'_>> = Vec::new();
    for run in runs {
        if let Some(row) = rows.iter_mut().find(|row| {
            let row_size = segment_font_size(&row.runs);
            // Allow small superscripts/subscripts (<= 60% of line font size) to attach to their
            // parent line, while using the smaller font size otherwise so headings and drop caps
            // never swallow adjacent body lines.
            let is_script =
                run.font_size <= row_size * 0.60 && run.text.trim().chars().count() <= 8;
            let ref_size = if is_script {
                row_size
            } else {
                row_size.min(run.font_size)
            };
            let tol = (ref_size * LINE_TOLERANCE).max(1.0);
            (row.baseline - run.origin.y).abs() <= tol
        }) {
            let row_size = segment_font_size(&row.runs);
            // Do not let small superscripts/subscripts drag the line's baseline upward/downward.
            if run.font_size >= row_size * 0.75 {
                let n = row
                    .runs
                    .iter()
                    .filter(|r| r.font_size >= row_size * 0.75)
                    .count() as f64;
                row.baseline = (row.baseline * n + run.origin.y) / (n + 1.0);
            }
            row.runs.push(run);
        } else {
            rows.push(Row {
                baseline: run.origin.y,
                runs: vec![run],
            });
        }
    }
    for row in &mut rows {
        row.runs.sort_by(|a, b| {
            a.bbox
                .x0
                .partial_cmp(&b.bbox.x0)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }
    rows.sort_by(|a, b| {
        b.baseline
            .partial_cmp(&a.baseline)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    rows
}

/// Merge runs that are parts of one visual cell, then return the cells left to right.
fn row_cells<'a>(row: &Row<'a>) -> Vec<Cell<'a>> {
    let mut cells: Vec<Cell<'a>> = Vec::new();
    for run in &row.runs {
        let joins = cells.last().is_some_and(|cell| {
            let gap = run.bbox.x0 - cell.bbox.x1;
            gap <= CELL_MERGE_FACTOR * cell.size().max(run.font_size)
        });
        if joins {
            let cell = cells.last_mut().expect("cell exists");
            cell.bbox = cell.bbox.union(&run.bbox);
            cell.runs.push(run);
        } else {
            cells.push(Cell {
                runs: vec![run],
                bbox: run.bbox,
            });
        }
    }
    cells
}

fn table_row(cells: &[Cell<'_>]) -> bool {
    if !(2..=MAX_TABLE_COLS).contains(&cells.len()) {
        return false;
    }
    if cells[0].is_list_marker() {
        return false;
    }
    cells.iter().all(|c| {
        let n = c.char_len();
        (1..=MAX_CELL_CHARS).contains(&n)
    }) && cells.windows(2).all(|w| w[1].bbox.x0 > w[0].bbox.x0 + 0.5)
}

/// True when most cells read as sentences rather than table labels or values.
fn prose_like(grid: &[Vec<Cell<'_>>]) -> bool {
    let total = grid.iter().map(Vec::len).sum::<usize>();
    let prose = grid
        .iter()
        .flatten()
        .filter(|cell| cell.text().split_whitespace().count() > PROSE_CELL_WORDS)
        .count();
    prose * 2 > total
}

/// A grid of rows of equal width is a table when its columns are aligned and its cells are short.
fn validate_table(
    grid: &[Vec<Cell<'_>>],
    page_median: f64,
    content_width: f64,
    page_box: &Rect,
) -> Option<TableModel> {
    let cols = grid.first()?.len();
    if grid.len() < MIN_TABLE_ROWS || !(2..=MAX_TABLE_COLS).contains(&cols) {
        return None;
    }
    if grid.iter().any(|row| row.len() != cols) {
        return None;
    }
    let char_lens: Vec<f64> = grid
        .iter()
        .flat_map(|row| row.iter().map(|c| c.char_len() as f64))
        .collect();
    if median(char_lens) > MAX_MEDIAN_CELL_CHARS as f64 {
        return None;
    }
    let total_cells = grid.len() * cols;
    let long_word_cells = grid
        .iter()
        .flatten()
        .filter(|cell| cell.text().split_whitespace().count() > PROSE_WORD_LIMIT)
        .count();
    if long_word_cells as f64 / total_cells as f64 > MAX_LONG_WORD_CELL_FRACTION {
        return None;
    }
    let widths: Vec<f64> = grid
        .iter()
        .flat_map(|row| row.iter().map(|c| c.bbox.width()))
        .collect();
    if median(widths) > content_width * 0.5 {
        return None;
    }
    let mut bbox = grid[0][0].bbox;
    for row in grid {
        for cell in row {
            bbox = bbox.union(&cell.bbox);
        }
    }
    if bbox.area() / page_box.area().max(1.0) > MAX_PROSE_PAGE_FRACTION && prose_like(grid) {
        return None;
    }
    // Multi-column wrapped prose (e.g., 3- or 4-column marketing callouts) has body cells that
    // continue sentences mid-clause (starting with lowercase letters) and almost no numeric data.
    let body_cells: Vec<&Cell<'_>> = grid[1..].iter().flatten().collect();
    if body_cells.len() >= 2 {
        let lowercase_starts = body_cells
            .iter()
            .filter(|c| {
                c.text()
                    .trim_start()
                    .chars()
                    .next()
                    .is_some_and(|ch| ch.is_ascii_lowercase())
            })
            .count();
        let digit_cells = grid
            .iter()
            .flatten()
            .filter(|c| c.text().chars().any(|ch| ch.is_ascii_digit()))
            .count();
        if lowercase_starts as f64 / body_cells.len() as f64 >= 0.35
            && (digit_cells as f64 / total_cells as f64) < 0.15
        {
            return None;
        }
    }
    // Reject 2-row key-value blocks like "Contact: foo" / "c.c.: bar".
    if grid.len() == 2 && cols == 2 {
        let col0_colons = grid
            .iter()
            .filter(|row| row[0].text().trim_end().ends_with(':'))
            .count();
        if col0_colons == 2 {
            return None;
        }
    }
    let tol_x = (page_median * COLUMN_X_TOLERANCE).max(2.5);
    let tol_c = (page_median * COLUMN_CENTRE_TOLERANCE).max(5.0);
    for col in 0..cols {
        let x0s: Vec<f64> = grid.iter().map(|row| row[col].bbox.x0).collect();
        let centres: Vec<f64> = grid
            .iter()
            .map(|row| (row[col].bbox.x0 + row[col].bbox.x1) / 2.0)
            .collect();
        if spread(&x0s) > tol_x && spread(&centres) > tol_c {
            return None;
        }
    }
    let mut cells = Vec::with_capacity(grid.len() * cols);
    for (r, row) in grid.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            cells.push(TableCell {
                row: r as u32,
                col: c as u32,
                row_span: 1,
                col_span: 1,
                bbox: cell.bbox,
                text: cell.text().trim().to_string(),
                header: r == 0,
            });
        }
    }
    Some(TableModel {
        bbox,
        rows: grid.len() as u32,
        cols: cols as u32,
        header_rows: 1,
        cells,
    })
}

fn detect_tables(
    rows: &[Row<'_>],
    page_median: f64,
    content_width: f64,
    page_box: &Rect,
) -> Vec<TableRegion> {
    let mut regions = Vec::new();
    let mut i = 0;
    while i < rows.len() {
        let first = row_cells(&rows[i]);
        if !table_row(&first) {
            i += 1;
            continue;
        }
        let cols = first.len();
        let mut grid = vec![first];
        let mut j = i + 1;
        while j < rows.len() {
            let cells = row_cells(&rows[j]);
            if cells.len() != cols || !table_row(&cells) {
                break;
            }
            grid.push(cells);
            j += 1;
        }
        // The longest prefix that passes validation wins; a short stray row must not discard a
        // real table that precedes it.
        let mut best: Option<(usize, TableModel)> = None;
        for end in MIN_TABLE_ROWS..=grid.len() {
            if let Some(model) = validate_table(&grid[..end], page_median, content_width, page_box)
            {
                best = Some((i + end, model));
            }
        }
        match best {
            Some((end, model)) => {
                regions.push(TableRegion {
                    start: i,
                    end,
                    model,
                });
                i = end;
            }
            None => i += 1,
        }
    }
    regions
}

fn line_from_runs(runs: &[&TextRun], baseline: f64) -> Line {
    let mut bbox = runs[0].bbox;
    for run in &runs[1..] {
        bbox = bbox.union(&run.bbox);
    }
    Line {
        bbox,
        baseline,
        runs: runs.iter().map(|r| (*r).clone()).collect(),
    }
}

/// A standalone hyphen at the end of a prose line is a typesetting break, not content. Removing
/// it lets the two halves of the word join as the tagged original does; the caller keeps it in
/// an artifact block so its glyph is still painted but is not tagged as text.
fn drop_line_end_hyphen(runs: &mut Vec<&TextRun>) -> Option<TextRun> {
    if runs.len() < 2 {
        return None;
    }
    let index = runs.iter().rposition(|run| !run.text.trim().is_empty())?;
    if index == 0 || !matches!(runs[index].text.trim(), "-" | "‐") {
        return None;
    }
    let joins_word = runs[..index]
        .iter()
        .rev()
        .find(|run| !run.text.trim().is_empty())
        .is_some_and(|run| run.text.chars().last().is_some_and(char::is_alphanumeric));
    if joins_word {
        Some(runs.remove(index).clone())
    } else {
        None
    }
}

fn push_block(blocks: &mut Vec<Block>, kind: BlockKind, line: Line) {
    let id = BlockId(blocks.len() as u32);
    blocks.push(Block {
        id,
        bbox: line.bbox,
        lines: vec![line],
        kind,
        images: Vec::new(),
        column: 0,
    });
}

fn block_size(block: &Block) -> f64 {
    block
        .lines
        .iter()
        .flat_map(|line| line.runs.iter())
        .map(|run| run.font_size)
        .fold(0.0_f64, f64::max)
}

fn percentile(mut values: Vec<f64>, pct: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = ((values.len() - 1) as f64 * pct).round() as usize;
    values[idx.min(values.len() - 1)]
}

struct ColumnMetrics {
    typical_gap: f64,
    col_left: f64,
    col_right: f64,
    para_lines: usize,
}

fn compute_column_metrics(blocks: &[&Block]) -> ColumnMetrics {
    let mut gaps = Vec::new();
    let mut lefts = Vec::new();
    let mut rights = Vec::new();
    let mut sizes = Vec::new();
    let mut prev_p: Option<&Block> = None;
    for &b in blocks {
        if matches!(b.kind, BlockKind::Paragraph | BlockKind::ListItem) {
            let sz = block_size(b);
            sizes.push(sz);
            if matches!(b.kind, BlockKind::Paragraph) {
                lefts.push(b.bbox.x0);
                rights.push(b.bbox.x1);
            }
            if let Some(prev) = prev_p {
                let gap = prev.bbox.y0 - b.bbox.y1;
                let ref_sz = sz.max(block_size(prev)).max(1.0);
                let overlap = (prev.bbox.x1.min(b.bbox.x1) - prev.bbox.x0.max(b.bbox.x0)).max(0.0);
                let narrow = prev.bbox.width().min(b.bbox.width()).max(1.0);
                if gap >= -0.2 * ref_sz
                    && gap <= 1.25 * ref_sz
                    && (sz - block_size(prev)).abs() <= 1.2
                    && overlap / narrow >= 0.3
                {
                    gaps.push(gap.max(0.0));
                }
            }
            prev_p = Some(b);
        } else {
            prev_p = None;
        }
    }
    let med_size = if sizes.is_empty() {
        12.0
    } else {
        median(sizes)
    };
    let typical_gap = if gaps.len() >= 3 {
        percentile(gaps, 0.25).clamp(0.15 * med_size, 1.25 * med_size)
    } else {
        0.35 * med_size
    };
    let col_left = if lefts.is_empty() {
        0.0
    } else {
        percentile(lefts, 0.15)
    };
    let col_right = if rights.is_empty() {
        0.0
    } else {
        percentile(rights, 0.85)
    };
    ColumnMetrics {
        typical_gap,
        col_left,
        col_right,
        para_lines: blocks
            .iter()
            .filter(|b| matches!(b.kind, BlockKind::Paragraph))
            .count(),
    }
}

fn line_text_trimmed(line: &Line) -> String {
    let mut s = String::new();
    for run in &line.runs {
        if !s.is_empty()
            && !s.ends_with(char::is_whitespace)
            && !run.text.starts_with(char::is_whitespace)
        {
            s.push(' ');
        }
        s.push_str(&run.text);
    }
    s.trim().to_string()
}

fn ends_sentence(text: &str) -> bool {
    let t = text.trim_end();
    let Some(last) = t.chars().last() else {
        return false;
    };
    matches!(last, '.' | '?' | '!' | ':' | '”' | '"' | '’' | ')' | ']')
}

fn first_word_width_est(line: &Line, size: f64) -> f64 {
    let text = line_text_trimmed(line);
    let chars = text
        .split_whitespace()
        .next()
        .map_or(0, |w| w.chars().count());
    chars as f64 * size * 0.55
}

fn block_is_bold(block: &Block) -> bool {
    let runs: Vec<&TextRun> = block.lines.iter().flat_map(|l| l.runs.iter()).collect();
    segment_is_bold(&runs)
}

fn is_short_numeric_cell(block: &Block, size: f64) -> bool {
    if block.lines.len() != 1 || block.bbox.width() > 6.5 * size {
        return false;
    }
    let t = line_text_trimmed(&block.lines[0]);
    if t.is_empty() || t.split_whitespace().count() > 2 {
        return false;
    }
    let has_digit = t.chars().any(|c| c.is_ascii_digit());
    let has_alpha = t.chars().any(char::is_alphabetic);
    has_digit && !has_alpha
}

/// Decide whether `next` continues `prev` within one column (paragraphs, wrapped list items, or
/// multi-line headings of the same level).
fn merges_block(prev: &Block, next: &Block, metrics: &ColumnMetrics) -> bool {
    let prev_size = block_size(prev).max(1.0);
    let next_size = block_size(next).max(1.0);
    let gap = prev.bbox.y0 - next.bbox.y1;

    // 1. Multi-line headings of the same level and style.
    if let (BlockKind::Heading { level: l1 }, BlockKind::Heading { level: l2 }) =
        (&prev.kind, &next.kind)
    {
        if l1 != l2
            || (prev_size - next_size).abs() > 0.5
            || block_is_bold(prev) != block_is_bold(next)
        {
            return false;
        }
        if gap < -next_size || gap > next_size * 0.7 {
            return false;
        }
        let overlap = (prev.bbox.x1.min(next.bbox.x1) - prev.bbox.x0.max(next.bbox.x0)).max(0.0);
        let narrow = prev.bbox.width().min(next.bbox.width()).max(1.0);
        let prev_cx = (prev.bbox.x0 + prev.bbox.x1) / 2.0;
        let next_cx = (next.bbox.x0 + next.bbox.x1) / 2.0;
        return overlap / narrow >= 0.2 || (prev_cx - next_cx).abs() <= 2.0 * next_size;
    }

    // 2. Wrapped continuation line of a list item.
    if matches!(prev.kind, BlockKind::ListItem) && matches!(next.kind, BlockKind::Paragraph) {
        if (prev_size - next_size).abs() > 1.2 {
            return false;
        }
        let max_gap = (metrics.typical_gap * 1.35 + 1.5)
            .max(0.35 * next_size)
            .min(1.45 * next_size);
        if gap < -next_size || gap > max_gap {
            return false;
        }
        let overlap = (prev.bbox.x1.min(next.bbox.x1) - prev.bbox.x0.max(next.bbox.x0)).max(0.0);
        let narrow = prev.bbox.width().min(next.bbox.width()).max(1.0);
        if overlap / narrow < 0.25 {
            return false;
        }
        // Continuation lines stay aligned with the list item (not outdented back to body margin).
        if next.bbox.x0 < prev.bbox.x0 - 0.5 * next_size {
            return false;
        }
        // If the previous list line was clearly short and ended a sentence, and `next` jumps
        // left to the list marker's x0 (or column margin), it's a new paragraph after the list.
        if let (Some(prev_line), Some(next_line)) = (prev.lines.last(), next.lines.first()) {
            let col_w = metrics.col_right - metrics.col_left;
            if metrics.para_lines >= 3 && col_w >= 12.0 * next_size {
                let prev_text = line_text_trimmed(prev_line);
                let first_w = first_word_width_est(next_line, next_size);
                if ends_sentence(&prev_text)
                    && prev_line.bbox.x1 + first_w + 2.5 * next_size < metrics.col_right
                    && next.bbox.x0 <= metrics.col_left + 0.6 * next_size
                {
                    return false;
                }
            }
        }
        return true;
    }

    // 3. Consecutive paragraph lines.
    if !matches!(prev.kind, BlockKind::Paragraph) || !matches!(next.kind, BlockKind::Paragraph) {
        return false;
    }
    if (prev_size - next_size).abs() > 1.2 {
        return false;
    }
    // Never merge vertical stacks of standalone numeric table/form cells.
    if is_short_numeric_cell(prev, prev_size) && is_short_numeric_cell(next, next_size) {
        return false;
    }
    let max_gap = (metrics.typical_gap * 1.35 + 1.5)
        .max(0.35 * next_size)
        .min(1.45 * next_size);
    let overlap = (prev.bbox.x1.min(next.bbox.x1) - prev.bbox.x0.max(next.bbox.x0)).max(0.0);
    let narrow = prev.bbox.width().min(next.bbox.width()).max(1.0);
    if gap < -next_size || gap > max_gap || overlap / narrow < 0.3 {
        return false;
    }
    // Check typographic paragraph break cues (first-line indent or short last line).
    let col_w = metrics.col_right - metrics.col_left;
    if metrics.para_lines >= 3
        && col_w >= 12.0 * next_size
        && let (Some(prev_line), Some(next_line)) = (prev.lines.last(), next.lines.first())
    {
        // First-line indent (including 1-em indents) on `next` when `prev_line` started at the
        // column left margin.
        if next_line.bbox.x0 > metrics.col_left + 0.75 * next_size
            && (prev_line.bbox.x0 - metrics.col_left).abs() <= 0.45 * next_size
        {
            return false;
        }
        // Word-wrap test: if the first word of `next` would easily have fit on `prev_line`,
        // `prev_line` had a hard line/paragraph break.
        let prev_text = line_text_trimmed(prev_line);
        let ends_hyphen = prev_text.ends_with('-') || prev_text.ends_with('‐');
        if !ends_hyphen && (prev_line.bbox.x0 - metrics.col_left).abs() <= 2.5 * next_size {
            let first_w = first_word_width_est(next_line, next_size);
            if prev_line.bbox.x1 + first_w + 2.0 * next_size < metrics.col_right
                && (ends_sentence(&prev_text)
                    || prev_line.bbox.x1 < metrics.col_left + col_w * 0.65)
            {
                return false;
            }
        }
    }
    true
}

fn push_merged(blocks: &mut Vec<Block>, block: Block, metrics: &ColumnMetrics) {
    if let Some(prev) = blocks.last_mut()
        && merges_block(prev, &block, metrics)
    {
        prev.bbox = prev.bbox.union(&block.bbox);
        prev.lines.extend(block.lines);
        return;
    }
    blocks.push(block);
}

fn merge_sequence(blocks: Vec<Block>) -> Vec<Block> {
    let refs: Vec<&Block> = blocks.iter().collect();
    let metrics = compute_column_metrics(&refs);
    let mut merged = Vec::with_capacity(blocks.len());
    for block in blocks {
        push_merged(&mut merged, block, &metrics);
    }
    merged
}

/// Find column clusters from narrow blocks, tolerating header/footer blocks that cross the gutter.
fn detect_columns(
    blocks: &[Block],
    content: &Rect,
    content_width: f64,
    content_height: f64,
    gutter: f64,
) -> Vec<Vec<usize>> {
    let max_width = content_width * COLUMN_WIDTH_FRACTION;
    let all_narrow: Vec<usize> = (0..blocks.len())
        .filter(|&i| {
            blocks[i].bbox.width() <= max_width && !matches!(blocks[i].kind, BlockKind::Artifact)
        })
        .collect();
    if all_narrow.len() < 4 {
        return Vec::new();
    }
    // Exclude top/bottom 8% running headers/footers when searching for vertical gutters so a
    // centered page header or draft stamp does not bridge two columns.
    let top_cut = content.y1 - 0.08 * content_height;
    let bot_cut = content.y0 + 0.08 * content_height;
    let body_narrow: Vec<usize> = all_narrow
        .iter()
        .copied()
        .filter(|&i| {
            let cy = (blocks[i].bbox.y0 + blocks[i].bbox.y1) / 2.0;
            cy <= top_cut && cy >= bot_cut
        })
        .collect();
    let candidates = if body_narrow.len() >= 4 {
        &body_narrow
    } else {
        &all_narrow
    };

    // Sweep sorted X intervals to find zero-crossing vertical gutters.
    let mut ordered = candidates.clone();
    ordered.sort_by(|&a, &b| {
        blocks[a]
            .bbox
            .x0
            .partial_cmp(&blocks[b].bbox.x0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut splits: Vec<f64> = Vec::new();
    let mut right = blocks[ordered[0]].bbox.x1;
    for &i in &ordered[1..] {
        if blocks[i].bbox.x0 - right >= gutter {
            splits.push((right + blocks[i].bbox.x0) / 2.0);
            right = blocks[i].bbox.x1;
        } else {
            right = right.max(blocks[i].bbox.x1);
        }
    }
    // Fallback: if 1 stray body block bridges a clean gutter, try X-valley search across
    // candidate right-edges allowing at most 1 crossing block when both sides have >= 3 blocks.
    if splits.is_empty() && candidates.len() >= 8 {
        let mut xs: Vec<f64> = candidates
            .iter()
            .flat_map(|&i| [blocks[i].bbox.x0, blocks[i].bbox.x1])
            .collect();
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut best_valley: Option<(usize, f64)> = None;
        for w in xs.windows(2) {
            let mid = (w[0] + w[1]) / 2.0;
            if w[1] - w[0] < 0.5 {
                continue;
            }
            let left_n = candidates
                .iter()
                .filter(|&&i| blocks[i].bbox.x1 <= mid - gutter * 0.25)
                .count();
            let right_n = candidates
                .iter()
                .filter(|&&i| blocks[i].bbox.x0 >= mid + gutter * 0.25)
                .count();
            let cross_n = candidates.len() - left_n - right_n;
            if left_n >= 3 && right_n >= 3 && cross_n <= 1 {
                let score = left_n.min(right_n);
                if best_valley.is_none_or(|(best_s, _)| score > best_s) {
                    best_valley = Some((score, mid));
                }
            }
        }
        if let Some((_, mid)) = best_valley {
            splits.push(mid);
        }
    }
    if splits.is_empty() {
        return Vec::new();
    }

    // Assign each narrow block to the column it lies strictly inside; blocks crossing a split
    // stay unassigned (spanning).
    let mut clusters: Vec<Vec<usize>> = vec![Vec::new(); splits.len() + 1];
    for &i in &all_narrow {
        let b = &blocks[i].bbox;
        let crosses = splits.iter().any(|&sx| b.x0 < sx && b.x1 > sx);
        if crosses {
            continue;
        }
        let col = splits.iter().filter(|&&sx| b.x0 >= sx).count();
        clusters[col].push(i);
    }
    clusters.retain(|c| !c.is_empty());
    // Prose layouts have 2–4 columns; 5+ narrow vertical strips are wide tables/schedules whose
    // cells should remain in row-major order rather than merging vertically down each column.
    if !(2..=4).contains(&clusters.len()) {
        return Vec::new();
    }
    // A column is a real band of text, not a stray footer or page number.
    let band = |cluster: &[usize]| {
        let top = cluster
            .iter()
            .map(|&i| blocks[i].bbox.y1)
            .fold(f64::NEG_INFINITY, f64::max);
        let bottom = cluster
            .iter()
            .map(|&i| blocks[i].bbox.y0)
            .fold(f64::INFINITY, f64::min);
        (top - bottom).max(0.0)
    };
    let min_band = content_height.max(1.0) * COLUMN_HEIGHT_FRACTION;
    if clusters
        .iter()
        .any(|cluster| cluster.len() < 2 || band(cluster) < min_band)
    {
        return Vec::new();
    }
    // Column-major order needs the clusters to occupy the same vertical band; otherwise the page
    // is a single stream (for example a title followed by one column of prose).
    let tops = clusters
        .iter()
        .map(|c| {
            c.iter()
                .map(|&i| blocks[i].bbox.y1)
                .fold(f64::NEG_INFINITY, f64::max)
        })
        .fold(f64::INFINITY, f64::min);
    let bottoms = clusters
        .iter()
        .map(|c| {
            c.iter()
                .map(|&i| blocks[i].bbox.y0)
                .fold(f64::INFINITY, f64::min)
        })
        .fold(f64::NEG_INFINITY, f64::max);
    if tops <= bottoms {
        return Vec::new();
    }
    clusters
}

fn sort_top_down(slots: &[Option<Block>], list: &mut [usize]) {
    list.sort_by(|&a, &b| {
        let a = slots[a].as_ref().expect("block exists");
        let b = slots[b].as_ref().expect("block exists");
        b.bbox
            .y1
            .partial_cmp(&a.bbox.y1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                a.bbox
                    .x0
                    .partial_cmp(&b.bbox.x0)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });
}

fn horizontal_distance(range: &Rect, x: f64) -> f64 {
    if x < range.x0 {
        range.x0 - x
    } else if x > range.x1 {
        x - range.x1
    } else {
        0.0
    }
}

/// Merge paragraph lines within each column, then emit blocks column-major.
fn merge_and_order(blocks: Vec<Block>, clusters: &[Vec<usize>]) -> (Vec<Block>, Vec<BlockId>) {
    if clusters.is_empty() {
        let ordered = merge_sequence(blocks);
        let reading_order = ordered.iter().map(|block| block.id).collect();
        return (ordered, reading_order);
    }
    let mut slots: Vec<Option<Block>> = blocks.into_iter().map(Some).collect();
    let ranges: Vec<Rect> = clusters
        .iter()
        .map(|cluster| {
            cluster
                .iter()
                .map(|&i| slots[i].as_ref().expect("block exists").bbox)
                .reduce(|a, b| a.union(&b))
                .expect("cluster is not empty")
        })
        .collect();
    let mut owner: Vec<Option<usize>> = vec![None; slots.len()];
    for (column, cluster) in clusters.iter().enumerate() {
        for &i in cluster {
            owner[i] = Some(column);
        }
    }
    for i in 0..slots.len() {
        if owner[i].is_some() {
            continue;
        }
        let bbox = slots[i].as_ref().expect("block exists").bbox;
        let hits: Vec<(f64, usize)> = ranges
            .iter()
            .enumerate()
            .filter_map(|(column, range)| {
                let overlap = (bbox.x1.min(range.x1) - bbox.x0.max(range.x0)).max(0.0);
                (overlap > 0.0).then_some((overlap, column))
            })
            .collect();
        owner[i] = match hits.as_slice() {
            [(_, column)] => Some(*column),
            [] => {
                let centre = (bbox.x0 + bbox.x1) / 2.0;
                ranges
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        horizontal_distance(a, centre)
                            .partial_cmp(&horizontal_distance(b, centre))
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|(column, _)| column)
            }
            // A block crossing the gutter spans the columns; it is not part of either one.
            _ => None,
        };
    }
    let mut column_indices: Vec<Vec<usize>> = vec![Vec::new(); clusters.len()];
    let mut spanning: Vec<usize> = Vec::new();
    for (i, column) in owner.into_iter().enumerate() {
        match column {
            Some(column) => column_indices[column].push(i),
            None => spanning.push(i),
        }
    }
    let mut columns: Vec<Vec<Block>> = Vec::with_capacity(clusters.len());
    for mut list in column_indices {
        sort_top_down(&slots, &mut list);
        let seq: Vec<Block> = list
            .into_iter()
            .map(|i| slots[i].take().expect("block exists"))
            .collect();
        columns.push(merge_sequence(seq));
    }
    sort_top_down(&slots, &mut spanning);
    let wide_seq: Vec<Block> = spanning
        .into_iter()
        .map(|i| slots[i].take().expect("block exists"))
        .collect();
    let wide = merge_sequence(wide_seq);
    // Spanning blocks above the columns belong at their vertical position in column 0; spanning
    // blocks strictly below all columns belong at the end of the last column.
    let cols_bottom = columns
        .iter()
        .flatten()
        .map(|b| b.bbox.y0)
        .fold(f64::INFINITY, f64::min);
    let mut top_wide = Vec::new();
    let mut bottom_wide = Vec::new();
    for b in wide {
        if b.bbox.y1 <= cols_bottom {
            bottom_wide.push(b);
        } else {
            top_wide.push(b);
        }
    }
    if let Some(first) = columns.first_mut() {
        first.extend(top_wide);
        first.sort_by(|a, b| {
            b.bbox
                .y1
                .partial_cmp(&a.bbox.y1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    a.bbox
                        .x0
                        .partial_cmp(&b.bbox.x0)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        });
    }
    if let Some(last) = columns.last_mut() {
        last.extend(bottom_wide);
    }
    let mut ordered = Vec::with_capacity(slots.len());
    let mut reading_order = Vec::with_capacity(slots.len());
    for (column, mut blocks) in columns.into_iter().enumerate() {
        for mut block in blocks.drain(..) {
            block.column = column as u16;
            reading_order.push(block.id);
            ordered.push(block);
        }
    }
    (ordered, reading_order)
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
    let distinct = heading_sizes(runs, median);
    let rows = build_rows(runs);
    let left = rows
        .iter()
        .flat_map(|row| row.runs.iter())
        .map(|run| run.bbox.x0)
        .fold(f64::INFINITY, f64::min);
    let right = rows
        .iter()
        .flat_map(|row| row.runs.iter())
        .map(|run| run.bbox.x1)
        .fold(f64::NEG_INFINITY, f64::max);
    let bottom = rows
        .iter()
        .flat_map(|row| row.runs.iter())
        .map(|run| run.bbox.y0)
        .fold(f64::INFINITY, f64::min);
    let top = rows
        .iter()
        .flat_map(|row| row.runs.iter())
        .map(|run| run.bbox.y1)
        .fold(f64::NEG_INFINITY, f64::max);
    let content = Rect {
        x0: left,
        y0: bottom,
        x1: right,
        y1: top,
    };
    let content_width = (right - left).max(1.0);
    let gutter = (content_width * GUTTER_FRACTION).max(4.0);
    let regions = detect_tables(&rows, median, content_width, &content);

    let mut blocks: Vec<Block> = Vec::new();
    let mut artifacts: Vec<TextRun> = Vec::new();
    let mut next_region = 0usize;
    let mut r = 0usize;
    while r < rows.len() {
        if let Some(region) = regions.get(next_region)
            && region.start == r
        {
            let lines: Vec<Line> = rows[region.start..region.end]
                .iter()
                .map(|row| {
                    let runs: Vec<&TextRun> = row.runs.to_vec();
                    line_from_runs(&runs, row.baseline)
                })
                .collect();
            let id = BlockId(blocks.len() as u32);
            blocks.push(Block {
                id,
                kind: BlockKind::Table,
                bbox: region.model.bbox,
                lines,
                images: Vec::new(),
                column: 0,
            });
            r = region.end;
            next_region += 1;
            continue;
        }
        if regions
            .get(next_region)
            .is_some_and(|region| r >= region.end)
        {
            next_region += 1;
            continue;
        }
        let cells = row_cells(&rows[r]);
        let mut segments: Vec<Vec<&TextRun>> = Vec::new();
        let mut current: Vec<&TextRun> = Vec::new();
        let mut previous_right: Option<f64> = None;
        let mut previous_size: f64 = median;
        let mut previous_marker = false;
        for cell in &cells {
            let cell_sz = cell.size().max(1.0);
            let line_sz = previous_size.max(cell_sz);
            let seg_gap = (line_sz * 1.1).clamp(4.0, gutter.max(line_sz * 0.9));
            if let Some(prev_right) = previous_right
                && cell.bbox.x0 - prev_right > seg_gap
                && !previous_marker
            {
                segments.push(std::mem::take(&mut current));
            }
            current.extend(cell.runs.iter().copied());
            previous_right = Some(cell.bbox.x1);
            previous_size = cell_sz;
            previous_marker = cell.is_bare_marker();
        }
        if !current.is_empty() {
            segments.push(current);
        }
        for mut segment in segments {
            if let Some(run) = drop_line_end_hyphen(&mut segment) {
                artifacts.push(run);
            }
            if segment.is_empty() {
                continue;
            }
            let size = segment_font_size(&segment);
            let is_bold = segment_is_bold(&segment);
            let text = join_runs(&segment);
            let is_toc = text.contains("....") || text.contains(". . . .");
            let kind = if is_toc {
                BlockKind::Paragraph
            } else if is_heading_candidate(&text, size, is_bold)
                && let Some(level) = heading_level(size, median, &distinct)
            {
                BlockKind::Heading { level }
            } else if is_list_marker(&text).is_some() {
                BlockKind::ListItem
            } else {
                BlockKind::Paragraph
            };
            let line = line_from_runs(&segment, rows[r].baseline);
            push_block(&mut blocks, kind, line);
        }
        r += 1;
    }

    if !artifacts.is_empty() {
        let mut bbox = artifacts[0].bbox;
        for run in &artifacts[1..] {
            bbox = bbox.union(&run.bbox);
        }
        let lines: Vec<Line> = artifacts
            .iter()
            .map(|run| line_from_runs(&[run], run.origin.y))
            .collect();
        let id = BlockId(blocks.len() as u32);
        blocks.push(Block {
            id,
            kind: BlockKind::Artifact,
            bbox,
            lines,
            images: Vec::new(),
            column: 0,
        });
    }

    let clusters = detect_columns(&blocks, &content, content_width, content.height(), gutter);
    let (blocks, reading_order) = merge_and_order(blocks, &clusters);
    let tables = regions.into_iter().map(|region| region.model).collect();
    PageAnalysis {
        page,
        blocks,
        tables,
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

#[cfg(test)]
mod tests {
    use super::*;
    use pagetree_core::ir::Point;

    fn run(text: &str, x: f64, y: f64, size: f64, source: u32) -> TextRun {
        let width = text.chars().count() as f64 * size * 0.5;
        TextRun {
            text: text.to_string(),
            bbox: Rect::new(x, y - size * 0.2, x + width, y + size * 0.8),
            origin: Point { x, y },
            font_name: "F1".to_string(),
            font_size: size,
            bold: false,
            italic: false,
            color: [0.0, 0.0, 0.0],
            mcid: Some(source),
            advance: width,
            source_index: source,
            source_count: 1,
        }
    }

    fn wide_run(text: &str, x: f64, y: f64, width: f64, size: f64, source: u32) -> TextRun {
        let mut r = run(text, x, y, size, source);
        r.bbox.x1 = x + width;
        r.advance = width;
        r
    }

    #[test]
    fn rejects_prose_grid_and_merges_columns() {
        let text = "alpha beta gamma delta epsilon zeta eta theta";
        let mut runs = Vec::new();
        for (row, y) in [600.0, 585.84, 571.68].into_iter().enumerate() {
            for (col, x) in [72.0, 300.0].into_iter().enumerate() {
                runs.push(wide_run(text, x, y, 100.0, 12.0, (row * 2 + col) as u32));
            }
        }
        let analysis = analyze(0, &runs);
        assert!(analysis.tables.is_empty());
        assert_eq!(analysis.blocks.len(), 2);
        for block in &analysis.blocks {
            assert!(matches!(block.kind, BlockKind::Paragraph));
            assert_eq!(block.lines.len(), 3);
        }
        assert_eq!(analysis.blocks[0].column, 0);
        assert_eq!(analysis.blocks[1].column, 1);
        assert_eq!(
            analysis
                .reading_order
                .iter()
                .map(|id| id.0)
                .collect::<Vec<_>>(),
            vec![0, 1]
        );
    }

    #[test]
    fn rejects_page_sized_prose_grid() {
        let text = "alpha beta gamma delta";
        let mut runs = Vec::new();
        for (row, y) in [600.0, 585.84, 571.68].into_iter().enumerate() {
            for (col, x) in [72.0, 200.0, 330.0].into_iter().enumerate() {
                runs.push(wide_run(text, x, y, 80.0, 12.0, (row * 3 + col) as u32));
            }
        }
        let analysis = analyze(0, &runs);
        assert!(analysis.tables.is_empty());
    }

    #[test]
    fn drops_line_end_hyphen() {
        let runs = vec![
            wide_run("Califor", 72.0, 600.0, 48.0, 12.0, 0),
            wide_run("-", 120.0, 600.0, 5.0, 12.0, 1),
            wide_run("nia’s diminished funding", 72.0, 585.84, 150.0, 12.0, 2),
        ];
        let analysis = analyze(0, &runs);
        assert_eq!(analysis.blocks.len(), 2);
        let paragraph = analysis
            .blocks
            .iter()
            .find(|block| matches!(block.kind, BlockKind::Paragraph))
            .expect("paragraph");
        let text = paragraph.text();
        assert!(!text.contains('-'), "{text:?}");
        assert!(text.contains("Califor"));
        assert!(text.contains("nia’s"));
        assert!(
            paragraph
                .lines
                .iter()
                .flat_map(|line| line.runs.iter())
                .all(|run| run.text != "-")
        );
        assert!(analysis.blocks.iter().any(|block| {
            matches!(block.kind, BlockKind::Artifact) && block.text().contains('-')
        }));
    }

    #[test]
    fn detects_three_by_three_grid() {
        let header = ["Name", "Qty", "Price"];
        let body = [["Alpha", "1", "2.50"], ["Beta", "2", "3.75"]];
        let xs = [72.0, 200.0, 330.0];
        let ys = [600.0, 560.0, 520.0];
        let mut runs = Vec::new();
        let mut source = 0;
        for (col, text) in header.iter().enumerate() {
            runs.push(run(text, xs[col], ys[0], 12.0, source));
            source += 1;
        }
        for (row, cells) in body.iter().enumerate() {
            for (col, text) in cells.iter().enumerate() {
                runs.push(run(text, xs[col], ys[row + 1], 12.0, source));
                source += 1;
            }
        }
        let analysis = analyze(0, &runs);
        assert_eq!(analysis.tables.len(), 1);
        let table = &analysis.tables[0];
        assert_eq!((table.rows, table.cols, table.header_rows), (3, 3, 1));
        assert_eq!(table.cells.len(), 9);
        for (col, text) in header.iter().enumerate() {
            let cell = &table.cells[col];
            assert_eq!((cell.row, cell.col), (0, col as u32));
            assert!(cell.header);
            assert_eq!(cell.text, *text);
        }
        for (row, cells) in body.iter().enumerate() {
            for (col, text) in cells.iter().enumerate() {
                let cell = &table.cells[(row + 1) * 3 + col];
                assert_eq!((cell.row, cell.col), ((row + 1) as u32, col as u32));
                assert!(!cell.header);
                assert_eq!(cell.text, *text);
            }
        }
        assert_eq!(analysis.blocks.len(), 1);
        assert!(matches!(analysis.blocks[0].kind, BlockKind::Table));
        assert_eq!(analysis.reading_order.len(), 1);
    }

    #[test]
    fn orders_columns_column_major() {
        let long_left = "L".repeat(130);
        let long_right = "R".repeat(130);
        let mut runs = Vec::new();
        let mut source = 0;
        for (i, y) in [600.0, 570.0, 540.0].into_iter().enumerate() {
            runs.push(wide_run(
                &format!("{long_left}{i}"),
                72.0,
                y,
                100.0,
                12.0,
                source,
            ));
            source += 1;
            runs.push(wide_run(
                &format!("{long_right}{i}"),
                300.0,
                y,
                100.0,
                12.0,
                source,
            ));
            source += 1;
        }
        let analysis = analyze(0, &runs);
        assert!(analysis.tables.is_empty());
        assert_eq!(analysis.blocks.len(), 6);
        let texts: Vec<String> = analysis.blocks.iter().map(|block| block.text()).collect();
        assert_eq!(
            texts,
            vec![
                format!("{long_left}0"),
                format!("{long_left}1"),
                format!("{long_left}2"),
                format!("{long_right}0"),
                format!("{long_right}1"),
                format!("{long_right}2"),
            ]
        );
        let columns: Vec<u16> = analysis.blocks.iter().map(|b| b.column).collect();
        assert_eq!(columns, vec![0, 0, 0, 1, 1, 1]);
        let ids: Vec<u32> = analysis.reading_order.iter().map(|id| id.0).collect();
        assert_eq!(ids, vec![0, 2, 4, 1, 3, 5]);
    }

    #[test]
    fn ranks_heading_sizes() {
        let mut runs = vec![
            run("Title", 72.0, 700.0, 24.0, 0),
            run("Section", 72.0, 660.0, 18.0, 1),
            run("Body text on the", 72.0, 630.0, 12.0, 2),
            run("page continues here", 72.0, 616.0, 12.0, 3),
        ];
        for (i, r) in runs.iter_mut().enumerate() {
            r.source_index = i as u32;
            r.mcid = Some(i as u32);
        }
        let analysis = analyze(0, &runs);
        let headings: Vec<u8> = analysis
            .blocks
            .iter()
            .filter_map(|b| match b.kind {
                BlockKind::Heading { level } => Some(level),
                _ => None,
            })
            .collect();
        assert_eq!(headings, vec![1, 2]);
    }

    #[test]
    fn detects_bullet_list_items() {
        let mut runs = Vec::new();
        for (i, (marker, text)) in [("•", "First item"), ("•", "Second item")]
            .into_iter()
            .enumerate()
        {
            let y = 600.0 - i as f64 * 14.0;
            runs.push(run(marker, 78.0, y, 12.0, i as u32 * 2));
            runs.push(run(text, 92.0, y, 12.0, i as u32 * 2 + 1));
        }
        let analysis = analyze(0, &runs);
        assert!(analysis.tables.is_empty());
        assert_eq!(analysis.blocks.len(), 2);
        assert!(
            analysis
                .blocks
                .iter()
                .all(|b| matches!(b.kind, BlockKind::ListItem))
        );
        assert_eq!(analysis.blocks[0].text(), "•First item");
    }

    #[test]
    fn merges_wrapped_list_items_and_multilevel_markers() {
        let runs = vec![
            run("2.1.", 72.0, 600.0, 11.0, 0),
            wide_run(
                "First line of a wrapped list item",
                96.0,
                600.0,
                200.0,
                11.0,
                1,
            ),
            wide_run("continued onto a second line.", 96.0, 586.0, 160.0, 11.0, 2),
            run("\u{f0b7}", 72.0, 565.0, 11.0, 3),
            wide_run(
                "Second item with Wingdings bullet",
                96.0,
                565.0,
                180.0,
                11.0,
                4,
            ),
        ];
        let analysis = analyze(0, &runs);
        assert!(analysis.tables.is_empty());
        assert_eq!(analysis.blocks.len(), 2);
        assert!(matches!(analysis.blocks[0].kind, BlockKind::ListItem));
        assert_eq!(analysis.blocks[0].lines.len(), 2);
        assert!(matches!(analysis.blocks[1].kind, BlockKind::ListItem));
    }

    #[test]
    fn keeps_superscript_on_body_line_and_splits_short_last_line_paragraphs() {
        let runs = vec![
            wide_run(
                "First line fills the full column width right here.",
                72.0,
                600.0,
                400.0,
                12.0,
                0,
            ),
            wide_run("Second line ends early.", 72.0, 586.0, 140.0, 12.0, 1),
            run("1,2", 214.0, 589.5, 6.0, 2),
            wide_run(
                "New paragraph begins right below with same leading.",
                72.0,
                572.0,
                400.0,
                12.0,
                3,
            ),
            wide_run(
                "And continues onto its second wrapped line here.",
                72.0,
                558.0,
                390.0,
                12.0,
                4,
            ),
        ];
        let analysis = analyze(0, &runs);
        assert_eq!(analysis.blocks.len(), 2);
        assert_eq!(analysis.blocks[0].lines.len(), 2);
        assert_eq!(analysis.blocks[1].lines.len(), 2);
    }

    #[test]
    fn merges_multiline_headings_and_rejects_prose_callout_table() {
        let runs = vec![
            wide_run(
                "Programme Document – Report for the",
                72.0,
                700.0,
                300.0,
                18.0,
                0,
            ),
            wide_run("Planning Inspectorate", 72.0, 678.0, 180.0, 18.0, 1),
            wide_run("Digitally-led", 72.0, 620.0, 90.0, 10.0, 2),
            wide_run("Innovative", 200.0, 620.0, 90.0, 10.0, 3),
            wide_run("business that is", 72.0, 606.0, 90.0, 10.0, 4),
            wide_run("platform with", 200.0, 606.0, 90.0, 10.0, 5),
            wide_run("connected across", 72.0, 592.0, 90.0, 10.0, 6),
            wide_run("leading market", 200.0, 592.0, 90.0, 10.0, 7),
        ];
        let analysis = analyze(0, &runs);
        assert!(analysis.tables.is_empty());
        let headings: Vec<_> = analysis
            .blocks
            .iter()
            .filter(|b| matches!(b.kind, BlockKind::Heading { .. }))
            .collect();
        assert_eq!(headings.len(), 1);
        assert_eq!(headings[0].lines.len(), 2);
    }
}

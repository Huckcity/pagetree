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

    /// A marker on its own, such as "•" or "1.", rather than a line that merely starts with one.
    fn is_bare_marker(&self) -> bool {
        let t = self.text();
        let t = t.trim();
        if t.is_empty() {
            return false;
        }
        if t.chars().count() <= 1 {
            return is_list_marker(t).is_some();
        }
        let rest = t
            .strip_suffix('.')
            .or_else(|| t.strip_suffix(')'))
            .unwrap_or("");
        !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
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

fn is_list_marker(text: &str) -> Option<bool> {
    let t = text.trim_start();
    if t.starts_with('•') || t.starts_with('-') || t.starts_with('·') || t.starts_with('*') {
        return Some(false);
    }
    if t.starts_with('–') || t.starts_with('—') {
        return Some(false);
    }
    let chars = t.chars();
    let mut digits = 0usize;
    for c in chars.clone() {
        if c.is_ascii_digit() {
            digits += 1;
        } else {
            break;
        }
    }
    if digits > 0 {
        let rest = &t[digits..];
        if rest.starts_with('.') || rest.starts_with(')') {
            return Some(true);
        }
    }
    None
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
        let tol = (run.font_size * LINE_TOLERANCE).max(1.0);
        if let Some(row) = rows
            .iter_mut()
            .find(|row| (row.baseline - run.origin.y).abs() <= tol)
        {
            let n = row.runs.len() as f64;
            row.baseline = (row.baseline * n + run.origin.y) / (n + 1.0);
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

/// The vertical-gap rule, applied to two consecutive paragraph blocks in one column.
fn merges_paragraph(prev: &Block, next: &Block) -> bool {
    if !matches!(prev.kind, BlockKind::Paragraph) || !matches!(next.kind, BlockKind::Paragraph) {
        return false;
    }
    let gap = prev.bbox.y0 - next.bbox.y1;
    let overlap = (prev.bbox.x1.min(next.bbox.x1) - prev.bbox.x0.max(next.bbox.x0)).max(0.0);
    let narrow = prev.bbox.width().min(next.bbox.width()).max(1.0);
    gap >= -next.bbox.height()
        && gap <= next.bbox.height().max(block_size(next)) * 0.9
        && overlap / narrow >= 0.3
}

fn push_merged(blocks: &mut Vec<Block>, block: Block) {
    if let Some(prev) = blocks.last_mut()
        && merges_paragraph(prev, &block)
    {
        prev.bbox = prev.bbox.union(&block.bbox);
        prev.lines.extend(block.lines);
        return;
    }
    blocks.push(block);
}

/// Cluster narrow blocks into columns. An empty result means the page is a single stream.
fn detect_columns(
    blocks: &[Block],
    content_width: f64,
    content_height: f64,
    gutter: f64,
) -> Vec<Vec<usize>> {
    let max_width = content_width * COLUMN_WIDTH_FRACTION;
    let mut narrow: Vec<usize> = (0..blocks.len())
        .filter(|&i| {
            blocks[i].bbox.width() <= max_width && !matches!(blocks[i].kind, BlockKind::Artifact)
        })
        .collect();
    if narrow.len() < 2 {
        return Vec::new();
    }
    narrow.sort_by(|&a, &b| {
        blocks[a]
            .bbox
            .x0
            .partial_cmp(&blocks[b].bbox.x0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut clusters: Vec<Vec<usize>> = Vec::new();
    let mut current = vec![narrow[0]];
    let mut right = blocks[narrow[0]].bbox.x1;
    for &i in &narrow[1..] {
        if blocks[i].bbox.x0 - right >= gutter {
            clusters.push(std::mem::take(&mut current));
            right = blocks[i].bbox.x1;
        } else {
            right = right.max(blocks[i].bbox.x1);
        }
        current.push(i);
    }
    clusters.push(current);
    if clusters.len() < 2 {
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
        let mut ordered = Vec::with_capacity(blocks.len());
        for block in blocks {
            push_merged(&mut ordered, block);
        }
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
        let mut merged = Vec::new();
        for i in list {
            let block = slots[i].take().expect("block exists");
            push_merged(&mut merged, block);
        }
        columns.push(merged);
    }
    sort_top_down(&slots, &mut spanning);
    let mut wide = Vec::new();
    for i in spanning {
        let block = slots[i].take().expect("block exists");
        push_merged(&mut wide, block);
    }
    // Spanning blocks (titles, full-width headings) belong at their vertical position in the
    // first column's sequence.
    if let Some(first) = columns.first_mut() {
        first.extend(wide);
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
        let mut previous_marker = false;
        for cell in &cells {
            if let Some(prev_right) = previous_right
                && cell.bbox.x0 - prev_right > gutter
                && !previous_marker
            {
                segments.push(std::mem::take(&mut current));
            }
            current.extend(cell.runs.iter().copied());
            previous_right = Some(cell.bbox.x1);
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
            let size = segment
                .iter()
                .map(|run| run.font_size)
                .fold(0.0_f64, f64::max);
            let text = join_runs(&segment);
            let kind = if let Some(level) = heading_level(size, median, &distinct) {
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

    let clusters = detect_columns(&blocks, content_width, content.height(), gutter);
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
}

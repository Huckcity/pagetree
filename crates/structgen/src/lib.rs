//! Structure synthesis from page analyses. Every leaf references the content-order MCID of the
//! run it covers, so the tree's order (reading order) and the content stream's order can differ.
//!
//! The rules, in order of precedence:
//! - Repeated running headers/footers (same normalised text in the top/bottom 8% of the page on
//!   at least two pages) are artifacts: one `Artifact` node per page holds their MCIDs and they
//!   are never tagged as real content.
//! - Text that falls inside a table cell is emitted once under `Table > THead/TBody > TR > TH/TD`
//!   and never repeated as `P`.
//! - List lines split their leading marker into `Lbl` (its own MCID) and the remainder into
//!   `LBody`, one `LI` per line.
//! - Everything else keeps the block's role. Blocks are visited in `reading_order`; a table is
//!   emitted at the position of the first block that contains one of its cells.
//!
//! No MCID is emitted twice: a page-wide set records every identifier already placed.

use pagetree_core::ir::{
    Block, BlockId, BlockKind, Line, Mcid, PageAnalysis, Rect, Role, StructChild, StructNode,
    StructureTree, TableModel,
};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Fraction of the page's text extent treated as a running header/footer band.
const BAND_FRACTION: f64 = 0.08;

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn line_text(line: &Line) -> String {
    line.runs.iter().map(|r| r.text.as_str()).collect()
}

fn rect_center(r: &Rect) -> (f64, f64) {
    ((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0)
}

fn point_in(r: &Rect, x: f64, y: f64) -> bool {
    x >= r.x0 && x <= r.x1 && y >= r.y0 && y <= r.y1
}

fn union_rects<'a>(rects: impl Iterator<Item = &'a Rect>) -> Option<Rect> {
    rects.copied().reduce(|a, b| a.union(&b))
}

/// Extent of the page's text, used as the page box when the caller gives us no page geometry.
fn page_text_box(analysis: &PageAnalysis) -> Option<Rect> {
    union_rects(analysis.blocks.iter().map(|b| &b.bbox))
}

fn line_center_in_table(analysis: &PageAnalysis, line: &Line) -> bool {
    let (cx, cy) = rect_center(&line.bbox);
    analysis
        .tables
        .iter()
        .any(|t| point_in(&t.bbox, cx, cy) || t.cells.iter().any(|c| point_in(&c.bbox, cx, cy)))
}

/// MCIDs of text that repeats in the top or bottom band of at least two pages.
fn artifact_mcids(analyses: &[PageAnalysis]) -> Vec<HashSet<Mcid>> {
    let mut candidates: Vec<Vec<(String, Vec<Mcid>)>> = Vec::with_capacity(analyses.len());
    let mut pages_by_text: HashMap<String, HashSet<usize>> = HashMap::new();
    for (page, analysis) in analyses.iter().enumerate() {
        let mut page_candidates = Vec::new();
        if let Some(page_box) = page_text_box(analysis) {
            let height = (page_box.y1 - page_box.y0).abs().max(1.0);
            let top = page_box.y1 - BAND_FRACTION * height;
            let bottom = page_box.y0 + BAND_FRACTION * height;
            for block in &analysis.blocks {
                for line in &block.lines {
                    let text = normalized(&line_text(line));
                    if text.is_empty() {
                        continue;
                    }
                    let (_cx, cy) = rect_center(&line.bbox);
                    if cy < top && cy > bottom {
                        continue;
                    }
                    // A repeated table header row is content, not a running header.
                    if line_center_in_table(analysis, line) {
                        continue;
                    }
                    let ids: Vec<Mcid> = line.runs.iter().map(|r| r.source_index).collect();
                    page_candidates.push((text, ids));
                }
            }
        }
        for (text, _) in &page_candidates {
            pages_by_text.entry(text.clone()).or_default().insert(page);
        }
        candidates.push(page_candidates);
    }
    let mut out = vec![HashSet::new(); analyses.len()];
    for (page, page_candidates) in candidates.into_iter().enumerate() {
        for (text, ids) in page_candidates {
            if pages_by_text.get(&text).is_some_and(|p| p.len() >= 2) {
                out[page].extend(ids);
            }
        }
    }
    out
}

/// Every run on the page, keyed by MCID, keeping the first bbox seen.
fn run_rects(analysis: &PageAnalysis) -> HashMap<Mcid, Rect> {
    let mut rects = HashMap::new();
    for block in &analysis.blocks {
        for line in &block.lines {
            for run in &line.runs {
                rects.entry(run.source_index).or_insert(run.bbox);
            }
        }
    }
    rects
}

/// Block/line/run position of every run, for stable table placement.
fn run_positions(analysis: &PageAnalysis) -> HashMap<Mcid, (usize, usize, usize)> {
    let mut positions = HashMap::new();
    for (bi, block) in analysis.blocks.iter().enumerate() {
        for (li, line) in block.lines.iter().enumerate() {
            for (ri, run) in line.runs.iter().enumerate() {
                positions.entry(run.source_index).or_insert((bi, li, ri));
            }
        }
    }
    positions
}

fn block_visit_order(analysis: &PageAnalysis) -> Vec<usize> {
    let by_id: HashMap<BlockId, usize> = analysis
        .blocks
        .iter()
        .enumerate()
        .map(|(i, b)| (b.id, i))
        .collect();
    let mut seen = vec![false; analysis.blocks.len()];
    let mut order = Vec::with_capacity(analysis.blocks.len());
    for id in &analysis.reading_order {
        if let Some(&i) = by_id.get(id)
            && !seen[i]
        {
            seen[i] = true;
            order.push(i);
        }
    }
    for (i, was_seen) in seen.iter().enumerate() {
        if !was_seen {
            order.push(i);
        }
    }
    order
}

struct TablePlan {
    table: usize,
    /// One MCID list per cell of the model.
    cells: Vec<Vec<Mcid>>,
    /// (block visit position, line, run) of the first run assigned to this table.
    order: (usize, usize, usize),
}

/// Assign each run on the page to at most one table cell. Runs whose bbox overlaps several
/// cells go to the cell with the largest overlap; a run fully inside a table bbox but outside
/// every cell goes to the nearest cell so its text is not lost.
fn plan_tables(
    analysis: &PageAnalysis,
    artifacts: &HashSet<Mcid>,
    visit_position: &[usize],
) -> (Vec<TablePlan>, HashSet<Mcid>) {
    let mut assigned = HashSet::new();
    if analysis.tables.is_empty() {
        return (Vec::new(), assigned);
    }
    let rects = run_rects(analysis);
    if rects.is_empty() {
        return (Vec::new(), assigned);
    }
    let positions = run_positions(analysis);
    let mut mcids: Vec<Mcid> = rects.keys().copied().collect();
    mcids.sort_unstable();

    // MCID -> (table index, cell index).
    let mut assignment: HashMap<Mcid, (usize, usize)> = HashMap::new();
    for mcid in mcids {
        if artifacts.contains(&mcid) {
            continue;
        }
        let rect = rects[&mcid];
        let (cx, cy) = rect_center(&rect);
        let mut best: Option<(f64, usize, usize)> = None;
        let mut containing_table: Option<usize> = None;
        for (ti, table) in analysis.tables.iter().enumerate() {
            if table.cells.is_empty() {
                continue;
            }
            let center_inside = point_in(&table.bbox, cx, cy);
            if !center_inside && !table.bbox.intersects(&rect) {
                continue;
            }
            if center_inside {
                containing_table.get_or_insert(ti);
            }
            for (ci, cell) in table.cells.iter().enumerate() {
                let area = cell
                    .bbox
                    .intersection(&rect)
                    .map(|r| r.area())
                    .unwrap_or(0.0);
                if area > 0.0 && best.is_none_or(|(a, _, _)| area > a) {
                    best = Some((area, ti, ci));
                }
            }
        }
        if let Some((_, ti, ci)) = best {
            assignment.insert(mcid, (ti, ci));
        } else if let Some(ti) = containing_table {
            let table = &analysis.tables[ti];
            let nearest = table
                .cells
                .iter()
                .enumerate()
                .map(|(ci, cell)| {
                    let (x, y) = rect_center(&cell.bbox);
                    let dist = (x - cx).powi(2) + (y - cy).powi(2);
                    (dist, ci)
                })
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            if let Some((_, ci)) = nearest {
                assignment.insert(mcid, (ti, ci));
            }
        }
    }

    let mut plans = Vec::new();
    for (ti, table) in analysis.tables.iter().enumerate() {
        let mut cells: Vec<Vec<Mcid>> = vec![Vec::new(); table.cells.len()];
        let mut order: Option<(usize, usize, usize)> = None;
        for (mcid, &(ati, ci)) in &assignment {
            if ati != ti {
                continue;
            }
            cells[ci].push(*mcid);
            if let Some(pos) = positions.get(mcid)
                && let Some(&block_index) = visit_position.get(pos.0)
            {
                let key = (block_index, pos.1, pos.2);
                order = Some(match order {
                    Some(current) if current <= key => current,
                    _ => key,
                });
            }
        }
        if cells.iter().all(|c| c.is_empty()) {
            continue;
        }
        for cell in &mut cells {
            cell.sort_unstable();
        }
        for (&mcid, &(ati, _)) in &assignment {
            if ati == ti {
                assigned.insert(mcid);
            }
        }
        plans.push(TablePlan {
            table: ti,
            cells,
            order: order.unwrap_or((usize::MAX, 0, 0)),
        });
    }
    plans.sort_by_key(|p| (p.order.0, p.order.1, p.order.2, p.table));
    (plans, assigned)
}

/// Leading list marker (`• - * ·`, `1.`, `1)`), including trailing spaces. Byte offset into
/// `text` where the marker ends, or `None` when the line does not start with a marker.
fn marker_end(text: &str) -> Option<usize> {
    let mut chars = text.char_indices().peekable();
    while let Some((_, c)) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else {
            break;
        }
    }
    let (start, first) = *chars.peek()?;
    let mut end = if matches!(first, '•' | '-' | '*' | '·') {
        start + first.len_utf8()
    } else {
        let mut digits = 0usize;
        while let Some(&(_, c)) = chars.peek() {
            if c.is_ascii_digit() {
                digits += 1;
                chars.next();
            } else {
                break;
            }
        }
        if digits == 0 {
            return None;
        }
        match chars.peek() {
            Some(&(i, '.')) | Some(&(i, ')')) => i + 1,
            _ => return None,
        }
    };
    // Include the whitespace between the marker and the first word of the body.
    while end < text.len() {
        match text[end..].chars().next() {
            Some(c) if c.is_whitespace() => end += c.len_utf8(),
            _ => break,
        }
    }
    Some(end)
}

/// Split one list line's runs into (label MCIDs, body MCIDs). A run that contains both the
/// marker and body text cannot be split without changing the content stream, so it stays in
/// the body; the label is then emitted only if a whole run belongs to the marker.
fn split_list_line(line: &Line) -> (Vec<Mcid>, Vec<Mcid>) {
    let text = line_text(line);
    let Some(end) = marker_end(&text) else {
        return (
            Vec::new(),
            line.runs.iter().map(|r| r.source_index).collect(),
        );
    };
    let mut label = Vec::new();
    let mut body = Vec::new();
    let mut offset = 0usize;
    for run in &line.runs {
        let start = offset;
        let stop = start + run.text.len();
        offset = stop;
        if stop <= end {
            label.push(run.source_index);
        } else {
            body.push(run.source_index);
        }
    }
    (label, body)
}

fn push_unique(
    node: &mut StructNode,
    mcids: impl IntoIterator<Item = Mcid>,
    placed: &mut HashSet<Mcid>,
) {
    for mcid in mcids {
        if placed.insert(mcid) {
            node.children.push(StructChild::Mcid(mcid));
        }
    }
}

fn has_text(block: &Block) -> bool {
    block.lines.iter().any(|l| !l.runs.is_empty())
}

struct PageEmitter<'a> {
    analysis: &'a PageAnalysis,
    artifacts: &'a HashSet<Mcid>,
    table_assigned: HashSet<Mcid>,
    placed: HashSet<Mcid>,
    next: u32,
}

impl PageEmitter<'_> {
    fn new_id(&mut self) -> u32 {
        let id = self.next;
        self.next += 1;
        id
    }

    fn kept(&self, mcid: &Mcid) -> bool {
        !self.artifacts.contains(mcid) && !self.table_assigned.contains(mcid)
    }

    fn run_mcids(&self, line: &Line) -> Vec<Mcid> {
        line.runs
            .iter()
            .map(|r| r.source_index)
            .filter(|m| self.kept(m))
            .collect()
    }

    fn block_mcids(&self, block: &Block) -> Vec<Mcid> {
        block.lines.iter().flat_map(|l| self.run_mcids(l)).collect()
    }

    fn line_consumed(&self, line: &Line) -> bool {
        line.runs.iter().all(|r| !self.kept(&r.source_index))
    }

    fn block_consumed(&self, block: &Block) -> bool {
        has_text(block) && block.lines.iter().all(|l| self.line_consumed(l))
    }

    fn leaf(&mut self, role: Role, bbox: Option<Rect>, mcids: Vec<Mcid>) -> Option<StructNode> {
        let mut node = StructNode::new(self.new_id(), role);
        node.bbox = bbox;
        push_unique(&mut node, mcids, &mut self.placed);
        (!node.children.is_empty()).then_some(node)
    }

    fn list(&mut self, block: &Block) -> Option<StructNode> {
        let id = self.new_id();
        let mut list = StructNode::new(id, Role::L);
        list.bbox = Some(block.bbox);
        for line in &block.lines {
            if self.line_consumed(line) {
                continue;
            }
            let (label, body) = split_list_line(line);
            let mut li = StructNode::new(self.new_id(), Role::Li);
            li.bbox = Some(line.bbox);
            let label: Vec<Mcid> = label.into_iter().filter(|m| self.kept(m)).collect();
            let body: Vec<Mcid> = body.into_iter().filter(|m| self.kept(m)).collect();
            if !label.is_empty() {
                let mut lbl = StructNode::new(self.new_id(), Role::Lbl);
                let mut bbox = None;
                for run in &line.runs {
                    if label.contains(&run.source_index) {
                        bbox = Some(bbox.map_or(run.bbox, |b: Rect| b.union(&run.bbox)));
                    }
                }
                lbl.bbox = bbox;
                push_unique(&mut lbl, label, &mut self.placed);
                li.children.push(StructChild::Node(lbl));
            }
            if !body.is_empty() {
                let mut lbody = StructNode::new(self.new_id(), Role::LBody);
                let mut bbox = None;
                for run in &line.runs {
                    if body.contains(&run.source_index) {
                        bbox = Some(bbox.map_or(run.bbox, |b: Rect| b.union(&run.bbox)));
                    }
                }
                lbody.bbox = bbox;
                push_unique(&mut lbody, body, &mut self.placed);
                li.children.push(StructChild::Node(lbody));
            }
            if !li.children.is_empty() {
                list.children.push(StructChild::Node(li));
            }
        }
        (!list.children.is_empty()).then_some(list)
    }

    fn table(&mut self, plan: &TablePlan) -> Option<StructNode> {
        let model: &TableModel = &self.analysis.tables[plan.table];
        let mut table = StructNode::new(self.new_id(), Role::Table);
        table.bbox = Some(model.bbox);
        let header_rows = model.header_rows;
        let mut rows: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (ci, cell) in model.cells.iter().enumerate() {
            if plan.cells.get(ci).is_none_or(|ids| ids.is_empty()) {
                continue;
            }
            rows.entry(cell.row).or_default().push(ci);
        }
        if rows.is_empty() {
            return None;
        }
        let mut head: Option<StructNode> = None;
        let mut body: Option<StructNode> = None;
        for (row_index, mut cell_indices) in rows {
            cell_indices.sort_by_key(|&ci| (model.cells[ci].col, model.cells[ci].row));
            let mut tr = StructNode::new(self.new_id(), Role::Tr);
            let mut row_bbox = None;
            for &ci in &cell_indices {
                let cell = &model.cells[ci];
                let role = if cell.row < header_rows || cell.header {
                    Role::Th
                } else {
                    Role::Td
                };
                let ids = plan.cells[ci].clone();
                if ids.is_empty() {
                    continue;
                }
                let mut node = StructNode::new(self.new_id(), role);
                node.bbox = Some(cell.bbox);
                push_unique(&mut node, ids, &mut self.placed);
                if node.children.is_empty() {
                    continue;
                }
                row_bbox = Some(row_bbox.map_or(cell.bbox, |b: Rect| b.union(&cell.bbox)));
                tr.children.push(StructChild::Node(node));
            }
            if tr.children.is_empty() {
                continue;
            }
            tr.bbox = row_bbox;
            if row_index < header_rows {
                let thead = head.get_or_insert_with(|| {
                    let mut n = StructNode::new(self.new_id(), Role::THead);
                    n.bbox = Some(model.bbox);
                    n
                });
                thead.children.push(StructChild::Node(tr));
            } else {
                let tbody = body.get_or_insert_with(|| {
                    let mut n = StructNode::new(self.new_id(), Role::TBody);
                    n.bbox = Some(model.bbox);
                    n
                });
                tbody.children.push(StructChild::Node(tr));
            }
        }
        if let Some(thead) = head {
            table.children.push(StructChild::Node(thead));
        }
        if let Some(tbody) = body {
            table.children.push(StructChild::Node(tbody));
        }
        (!table.children.is_empty()).then_some(table)
    }

    fn artifact_node(&mut self) -> Option<StructNode> {
        let mut ids = Vec::new();
        for block in &self.analysis.blocks {
            let artifact_block = matches!(block.kind, BlockKind::Artifact);
            for line in &block.lines {
                for run in &line.runs {
                    let mcid = run.source_index;
                    let wanted = self.artifacts.contains(&mcid) || artifact_block;
                    if wanted {
                        ids.push(mcid);
                    }
                }
            }
        }
        if ids.is_empty() {
            return None;
        }
        let mut node = StructNode::new(self.new_id(), Role::Artifact);
        push_unique(&mut node, ids, &mut self.placed);
        (!node.children.is_empty()).then_some(node)
    }
}

/// Build a Document tree with one Sect per page. MCIDs are page-local.
pub fn synthesize(analyses: &[PageAnalysis]) -> StructureTree {
    let repeated = artifact_mcids(analyses);
    let mut next = 1u32;
    let mut root = StructNode::new(0, Role::Document);
    for (page, analysis) in analyses.iter().enumerate() {
        let sect_id = next;
        next += 1;
        let mut sect = StructNode::new(sect_id, Role::Sect);
        sect.bbox = page_text_box(analysis);

        // A block the layout already calls an artifact keeps that role even if it never repeats.
        let mut artifacts = repeated[page].clone();
        for block in &analysis.blocks {
            if matches!(block.kind, BlockKind::Artifact) {
                for line in &block.lines {
                    for run in &line.runs {
                        artifacts.insert(run.source_index);
                    }
                }
            }
        }

        let order = block_visit_order(analysis);
        let visit_position: HashMap<usize, usize> =
            order.iter().enumerate().map(|(p, &i)| (i, p)).collect();
        let visit_position_by_block: Vec<usize> = (0..analysis.blocks.len())
            .map(|i| visit_position.get(&i).copied().unwrap_or(usize::MAX))
            .collect();
        let (plans, table_assigned) = plan_tables(analysis, &artifacts, &visit_position_by_block);

        let mut tables_at: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (pi, plan) in plans.iter().enumerate() {
            tables_at.entry(plan.order.0).or_default().push(pi);
        }
        let mut emitted_plan = vec![false; plans.len()];

        let mut emitter = PageEmitter {
            analysis,
            artifacts: &artifacts,
            table_assigned,
            placed: HashSet::new(),
            next,
        };
        for (position, &block_index) in order.iter().enumerate() {
            if let Some(table_indices) = tables_at.get(&position) {
                for &pi in table_indices {
                    if let Some(node) = emitter.table(&plans[pi]) {
                        sect.children.push(StructChild::Node(node));
                    }
                    emitted_plan[pi] = true;
                }
            }
            let block = &analysis.blocks[block_index];
            if emitter.block_consumed(block) {
                continue;
            }
            let mcids = emitter.block_mcids(block);
            match block.kind {
                BlockKind::Heading { level } => {
                    if let Some(node) = emitter.leaf(Role::heading(level), Some(block.bbox), mcids)
                    {
                        sect.children.push(StructChild::Node(node));
                    }
                }
                BlockKind::Paragraph | BlockKind::Unknown => {
                    if let Some(node) = emitter.leaf(Role::P, Some(block.bbox), mcids) {
                        sect.children.push(StructChild::Node(node));
                    }
                }
                BlockKind::ListItem | BlockKind::List { .. } => {
                    if let Some(node) = emitter.list(block) {
                        sect.children.push(StructChild::Node(node));
                    }
                }
                BlockKind::Figure => {
                    let mut figure = StructNode::new(emitter.new_id(), Role::Figure);
                    figure.bbox = Some(block.bbox);
                    push_unique(&mut figure, mcids, &mut emitter.placed);
                    for image in &block.images {
                        if let Some(object) = image.object {
                            figure.children.push(StructChild::Object(object));
                        }
                    }
                    sect.children.push(StructChild::Node(figure));
                }
                BlockKind::Caption => {
                    if let Some(node) = emitter.leaf(Role::Caption, Some(block.bbox), mcids) {
                        sect.children.push(StructChild::Node(node));
                    }
                }
                BlockKind::Table => {
                    if let Some(node) = emitter.leaf(Role::Table, Some(block.bbox), mcids) {
                        sect.children.push(StructChild::Node(node));
                    }
                }
                BlockKind::Artifact => {}
            }
        }
        // A table whose first run was not found in the visit order still has cell content.
        for (pi, plan) in plans.iter().enumerate() {
            if !emitted_plan[pi]
                && let Some(node) = emitter.table(plan)
            {
                sect.children.push(StructChild::Node(node));
            }
        }
        if let Some(artifact) = emitter.artifact_node() {
            sect.children.push(StructChild::Node(artifact));
        }
        next = emitter.next;
        root.children.push(StructChild::Node(sect));
    }
    StructureTree { root }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pagetree_core::ir::{Point, TextRun};

    fn run(text: &str, x: f64, y: f64, mcid: u32) -> TextRun {
        TextRun {
            text: text.to_string(),
            bbox: Rect::new(x, y, x + 40.0, y + 10.0),
            origin: Point { x, y },
            font_name: "F1".to_string(),
            font_size: 10.0,
            bold: false,
            italic: false,
            color: [0.0; 3],
            mcid: Some(mcid),
            advance: 40.0,
            source_index: mcid,
            source_count: 1,
        }
    }

    fn line(y: f64, runs: Vec<TextRun>) -> Line {
        let bbox = runs
            .iter()
            .map(|r| r.bbox)
            .reduce(|a, b| a.union(&b))
            .unwrap();
        Line {
            bbox,
            baseline: y,
            runs,
        }
    }

    fn block(id: u32, kind: BlockKind, lines: Vec<Line>) -> Block {
        let bbox = lines
            .iter()
            .map(|l| l.bbox)
            .reduce(|a, b| a.union(&b))
            .unwrap();
        Block {
            id: BlockId(id),
            kind,
            bbox,
            lines,
            images: Vec::new(),
            column: 0,
        }
    }

    fn page(
        index: u32,
        blocks: Vec<Block>,
        tables: Vec<TableModel>,
        order: Vec<u32>,
    ) -> PageAnalysis {
        PageAnalysis {
            page: index,
            blocks,
            tables,
            reading_order: order.into_iter().map(BlockId).collect(),
        }
    }

    fn leaves(node: &StructNode, out: &mut Vec<(Role, Vec<Mcid>)>) {
        let mut direct = Vec::new();
        for child in &node.children {
            match child {
                StructChild::Mcid(m) => direct.push(*m),
                StructChild::Node(n) => leaves(n, out),
                StructChild::Object(_) => {}
            }
        }
        if !direct.is_empty() {
            out.push((node.role.clone(), direct));
        }
    }

    fn all_mcids(node: &StructNode) -> Vec<Mcid> {
        node.mcids()
    }

    fn cell(row: u32, col: u32, bbox: Rect) -> pagetree_core::ir::TableCell {
        pagetree_core::ir::TableCell {
            row,
            col,
            row_span: 1,
            col_span: 1,
            bbox,
            text: String::new(),
            header: row == 0,
        }
    }

    fn table_with_two_rows() -> (Block, Block, TableModel) {
        let header = block(
            2,
            BlockKind::Paragraph,
            vec![line(
                100.0,
                vec![
                    run("Measure", 0.0, 100.0, 0),
                    run("Value", 100.0, 100.0, 1),
                    run("Unit", 200.0, 100.0, 2),
                ],
            )],
        );
        let body = block(
            1,
            BlockKind::Paragraph,
            vec![line(
                80.0,
                vec![
                    run("Alpha", 0.0, 80.0, 3),
                    run("10", 100.0, 80.0, 4),
                    run("mm", 200.0, 80.0, 5),
                ],
            )],
        );
        let mut cells = Vec::new();
        for (row, y) in [(0u32, 95.0), (1u32, 75.0)] {
            for col in 0..3u32 {
                let x = f64::from(col) * 100.0;
                cells.push(cell(row, col, Rect::new(x, y, x + 90.0, y + 20.0)));
            }
        }
        let table = TableModel {
            bbox: Rect::new(0.0, 75.0, 290.0, 115.0),
            rows: 2,
            cols: 3,
            header_rows: 1,
            cells,
        };
        (header, body, table)
    }

    #[test]
    fn table_cells_get_thead_and_tbody_without_a_paragraph_duplicate() {
        let intro = block(
            0,
            BlockKind::Paragraph,
            vec![line(200.0, vec![run("Intro text", 0.0, 200.0, 6)])],
        );
        let outro = block(
            3,
            BlockKind::Paragraph,
            vec![line(40.0, vec![run("Outro text", 0.0, 40.0, 7)])],
        );
        let (header, body, table) = table_with_two_rows();
        // Array order differs from reading order: the table must follow the intro.
        let analysis = page(
            0,
            vec![intro, body, header, outro],
            vec![table],
            vec![0, 2, 1, 3],
        );
        let tree = synthesize(&[analysis]);
        let sect = match &tree.root.children[0] {
            StructChild::Node(n) => n,
            _ => panic!("no sect"),
        };
        let roles: Vec<&str> = sect
            .children
            .iter()
            .map(|c| match c {
                StructChild::Node(n) => n.role.name(),
                _ => "content",
            })
            .collect();
        assert_eq!(roles, ["P", "Table", "P"]);

        let mut found = Vec::new();
        leaves(sect, &mut found);
        let table_leaves: Vec<(Role, Vec<Mcid>)> = found
            .into_iter()
            .filter(|(r, _)| matches!(r, Role::Th | Role::Td))
            .collect();
        assert_eq!(table_leaves.len(), 6);
        assert_eq!(table_leaves[0].0, Role::Th);
        assert_eq!(table_leaves[0].1, vec![0]);
        assert_eq!(table_leaves[1].1, vec![1]);
        assert_eq!(table_leaves[2].1, vec![2]);
        assert_eq!(table_leaves[3].0, Role::Td);
        assert_eq!(table_leaves[3].1, vec![3]);
        assert_eq!(table_leaves[5].1, vec![5]);

        let table_node = sect
            .children
            .iter()
            .find_map(|c| match c {
                StructChild::Node(n) if n.role == Role::Table => Some(n),
                _ => None,
            })
            .expect("table node");
        let parts: Vec<&str> = table_node
            .children
            .iter()
            .map(|c| match c {
                StructChild::Node(n) => n.role.name(),
                _ => "content",
            })
            .collect();
        assert_eq!(parts, ["THead", "TBody"]);

        // Every run appears exactly once in the whole page.
        let mut all = all_mcids(sect);
        all.sort_unstable();
        assert_eq!(all, (0..8).collect::<Vec<Mcid>>());
    }

    #[test]
    fn list_line_splits_the_marker_into_lbl() {
        let list = block(
            0,
            BlockKind::ListItem,
            vec![
                line(
                    100.0,
                    vec![run("•", 0.0, 100.0, 0), run("First item", 20.0, 100.0, 1)],
                ),
                line(
                    80.0,
                    vec![run("2.", 0.0, 80.0, 2), run("Second item", 20.0, 80.0, 3)],
                ),
            ],
        );
        let tree = synthesize(&[page(0, vec![list], Vec::new(), vec![0])]);
        let sect = match &tree.root.children[0] {
            StructChild::Node(n) => n,
            _ => panic!("no sect"),
        };
        let l = match &sect.children[0] {
            StructChild::Node(n) => n,
            _ => panic!("no list"),
        };
        assert_eq!(l.role, Role::L);
        let items: Vec<&StructNode> = l
            .children
            .iter()
            .map(|c| match c {
                StructChild::Node(n) => n,
                _ => panic!("content in L"),
            })
            .collect();
        assert_eq!(items.len(), 2);
        for (item, (label_a, label_b)) in items.iter().zip([(0u32, 1u32), (2, 3)]) {
            assert_eq!(item.role, Role::Li);
            let parts: Vec<(Role, Vec<Mcid>)> = item
                .children
                .iter()
                .map(|c| match c {
                    StructChild::Node(n) => (n.role.clone(), n.mcids()),
                    _ => panic!("content in LI"),
                })
                .collect();
            assert_eq!(
                parts,
                vec![(Role::Lbl, vec![label_a]), (Role::LBody, vec![label_b])]
            );
        }
    }

    #[test]
    fn repeated_header_becomes_a_page_artifact() {
        let page_one = page(
            0,
            vec![
                block(
                    0,
                    BlockKind::Paragraph,
                    vec![line(
                        780.0,
                        vec![run("Company Confidential", 0.0, 780.0, 0)],
                    )],
                ),
                block(
                    1,
                    BlockKind::Paragraph,
                    vec![line(500.0, vec![run("Body page one", 0.0, 500.0, 1)])],
                ),
            ],
            Vec::new(),
            vec![0, 1],
        );
        let page_two = page(
            1,
            vec![
                block(
                    0,
                    BlockKind::Paragraph,
                    vec![line(
                        780.0,
                        vec![run("Company Confidential", 0.0, 780.0, 0)],
                    )],
                ),
                block(
                    1,
                    BlockKind::Paragraph,
                    vec![line(500.0, vec![run("Body page two", 0.0, 500.0, 1)])],
                ),
            ],
            Vec::new(),
            vec![0, 1],
        );
        let tree = synthesize(&[page_one, page_two]);
        for (page_index, child) in tree.root.children.iter().enumerate() {
            let sect = match child {
                StructChild::Node(n) => n,
                _ => panic!("no sect"),
            };
            let mut found = Vec::new();
            leaves(sect, &mut found);
            let mut body_mcids = Vec::new();
            let mut artifact_mcids = Vec::new();
            for (role, mcids) in &found {
                match role {
                    Role::Artifact => artifact_mcids.extend_from_slice(mcids),
                    Role::P => body_mcids.extend_from_slice(mcids),
                    other => panic!("unexpected {other:?} on page {page_index}"),
                }
            }
            assert_eq!(body_mcids, vec![1]);
            assert_eq!(artifact_mcids, vec![0]);
            let mut seen = all_mcids(sect);
            seen.sort_unstable();
            assert_eq!(seen, vec![0, 1]);
        }
    }
}

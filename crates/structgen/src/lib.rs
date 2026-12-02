//! Structure synthesis from page analyses. Every leaf references the content-order MCID of the
//! run it covers, so the tree's order (reading order) and the content stream's order can differ.

use pagetree_core::ir::{
    Block, BlockKind, Mcid, PageAnalysis, Role, StructChild, StructNode, StructureTree,
};

fn mcids(block: &Block) -> Vec<Mcid> {
    let mut out = Vec::new();
    for line in &block.lines {
        for run in &line.runs {
            out.push(run.source_index);
        }
    }
    out
}

fn leaf(id: u32, role: Role, block: &Block) -> StructNode {
    let mut n = StructNode::new(id, role);
    n.bbox = Some(block.bbox);
    for m in mcids(block) {
        n.children.push(StructChild::Mcid(m));
    }
    n
}

fn paragraph_children(base: u32, block: &Block) -> Vec<StructChild> {
    // One P per block: the block is the paragraph, its lines are layout, not structure.
    let mut p = StructNode::new(base, Role::P);
    p.bbox = Some(block.bbox);
    for line in &block.lines {
        for run in &line.runs {
            p.children.push(StructChild::Mcid(run.source_index));
        }
    }
    vec![StructChild::Node(p)]
}

/// Build a Document tree with one Sect per page. MCIDs are page-local.
pub fn synthesize(analyses: &[PageAnalysis]) -> StructureTree {
    let mut next = 1u32;
    let mut root = StructNode::new(0, Role::Document);
    for analysis in analyses {
        let mut sect = StructNode::new(next, Role::Sect);
        next += 1;
        for block in &analysis.blocks {
            match block.kind {
                BlockKind::Heading { level } => {
                    let n = leaf(next, Role::heading(level), block);
                    next += 1;
                    sect.children.push(StructChild::Node(n));
                }
                BlockKind::Paragraph => {
                    for child in paragraph_children(next, block) {
                        if let StructChild::Node(n) = &child {
                            next = next.max(n.id + 1);
                        }
                        sect.children.push(child);
                    }
                }
                BlockKind::ListItem => {
                    // A merged list block: one LI per line, each with an LBody.
                    let mut list = StructNode::new(next, Role::L);
                    next += 1;
                    for line in &block.lines {
                        let mut li = StructNode::new(next, Role::Li);
                        next += 1;
                        let mut body = StructNode::new(next, Role::LBody);
                        next += 1;
                        body.bbox = Some(line.bbox);
                        for run in &line.runs {
                            body.children.push(StructChild::Mcid(run.source_index));
                        }
                        li.children.push(StructChild::Node(body));
                        list.children.push(StructChild::Node(li));
                    }
                    sect.children.push(StructChild::Node(list));
                }
                BlockKind::Figure => {
                    let n = leaf(next, Role::Figure, block);
                    next += 1;
                    sect.children.push(StructChild::Node(n));
                }
                BlockKind::Caption => {
                    let n = leaf(next, Role::Caption, block);
                    next += 1;
                    sect.children.push(StructChild::Node(n));
                }
                BlockKind::Artifact | BlockKind::Unknown => {}
                BlockKind::Table => {
                    let n = leaf(next, Role::Table, block);
                    next += 1;
                    sect.children.push(StructChild::Node(n));
                }
                BlockKind::List { .. } => {}
            }
        }
        root.children.push(StructChild::Node(sect));
    }
    StructureTree { root }
}

//! Geometry, page, text, structure and layout IR.

/// Indirect object number in the PDF file.
pub type ObjectId = u32;
/// Zero-based page index.
pub type PageIndex = u32;
/// Marked-content identifier within a page's content stream.
pub type Mcid = u32;
/// Stable identifier for a node in a structure tree or a block in a page analysis.
pub type NodeId = u32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rect {
    pub const fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Self {
        Self { x0, y0, x1, y1 }
    }

    pub fn width(&self) -> f64 {
        (self.x1 - self.x0).abs()
    }

    pub fn height(&self) -> f64 {
        (self.y1 - self.y0).abs()
    }

    pub fn area(&self) -> f64 {
        self.width() * self.height()
    }

    pub fn union(&self, other: &Rect) -> Rect {
        Rect {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x0 < other.x1 && other.x0 < self.x1 && self.y0 < other.y1 && other.y0 < self.y1
    }

    pub fn intersection(&self, other: &Rect) -> Option<Rect> {
        let r = Rect {
            x0: self.x0.max(other.x0),
            y0: self.y0.max(other.y0),
            x1: self.x1.min(other.x1),
            y1: self.y1.min(other.y1),
        };
        (r.x0 < r.x1 && r.y0 < r.y1).then_some(r)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rotation {
    None,
    Clockwise90,
    Clockwise180,
    Clockwise270,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    pub index: PageIndex,
    pub media_box: Rect,
    pub crop_box: Rect,
    pub rotation: Rotation,
}

/// A run of text with its geometry and the marked-content id it sits in, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    pub text: String,
    pub bbox: Rect,
    pub origin: Point,
    pub font_name: String,
    pub font_size: f64,
    pub bold: bool,
    pub italic: bool,
    /// sRGB components in 0..=1.
    pub color: [f64; 3],
    pub mcid: Option<Mcid>,
    pub advance: f64,
    /// Index of the first text-showing operation of this run within the page content stream.
    /// Pagetree uses the run's ordinal as the MCID when it rewrites the page.
    pub source_index: u32,
    /// Number of consecutive text-showing operations coalesced into this run. One marked-content
    /// sequence (one MCID) covers all of them.
    pub source_count: u32,
    /// The `/Link` annotation whose area holds this run, when the page has one. A run never spans
    /// a link boundary, so a rebuild can place the run inside that link's `Link` element.
    pub link: Option<ObjectId>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageBlock {
    pub bbox: Rect,
    pub object: Option<ObjectId>,
    pub mcid: Option<Mcid>,
}

/// PDF/UA structure roles Pagetree reads and writes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Role {
    Document,
    Part,
    Sect,
    Div,
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
    P,
    L,
    Li,
    Lbl,
    LBody,
    Table,
    THead,
    TBody,
    TFoot,
    Tr,
    Th,
    Td,
    Figure,
    Caption,
    Form,
    Formula,
    Span,
    Quote,
    Note,
    Reference,
    Link,
    Artifact,
    Other(String),
}

impl Role {
    /// Heading level 1..=6, or `None` for every other role.
    pub fn heading_level(&self) -> Option<u8> {
        match self {
            Role::H1 => Some(1),
            Role::H2 => Some(2),
            Role::H3 => Some(3),
            Role::H4 => Some(4),
            Role::H5 => Some(5),
            Role::H6 => Some(6),
            _ => None,
        }
    }

    pub fn heading(level: u8) -> Role {
        match level {
            1 => Role::H1,
            2 => Role::H2,
            3 => Role::H3,
            4 => Role::H4,
            5 => Role::H5,
            _ => Role::H6,
        }
    }

    /// The name written to `/S` in the structure tree.
    pub fn name(&self) -> &str {
        match self {
            Role::Document => "Document",
            Role::Part => "Part",
            Role::Sect => "Sect",
            Role::Div => "Div",
            Role::H1 => "H1",
            Role::H2 => "H2",
            Role::H3 => "H3",
            Role::H4 => "H4",
            Role::H5 => "H5",
            Role::H6 => "H6",
            Role::P => "P",
            Role::L => "L",
            Role::Li => "LI",
            Role::Lbl => "Lbl",
            Role::LBody => "LBody",
            Role::Table => "Table",
            Role::THead => "THead",
            Role::TBody => "TBody",
            Role::TFoot => "TFoot",
            Role::Tr => "TR",
            Role::Th => "TH",
            Role::Td => "TD",
            Role::Figure => "Figure",
            Role::Caption => "Caption",
            Role::Form => "Form",
            Role::Formula => "Formula",
            Role::Span => "Span",
            Role::Quote => "Quote",
            Role::Note => "Note",
            Role::Reference => "Reference",
            Role::Link => "Link",
            Role::Artifact => "Artifact",
            Role::Other(name) => name,
        }
    }

    pub fn from_name(name: &str) -> Role {
        match name {
            "Document" => Role::Document,
            "Part" => Role::Part,
            "Sect" => Role::Sect,
            "Div" => Role::Div,
            "H1" => Role::H1,
            "H2" => Role::H2,
            "H3" => Role::H3,
            "H4" => Role::H4,
            "H5" => Role::H5,
            "H6" => Role::H6,
            "P" => Role::P,
            "L" => Role::L,
            "LI" => Role::Li,
            "Lbl" => Role::Lbl,
            "LBody" => Role::LBody,
            "Table" => Role::Table,
            "THead" => Role::THead,
            "TBody" => Role::TBody,
            "TFoot" => Role::TFoot,
            "TR" => Role::Tr,
            "TH" => Role::Th,
            "TD" => Role::Td,
            "Figure" => Role::Figure,
            "Caption" => Role::Caption,
            "Form" => Role::Form,
            "Formula" => Role::Formula,
            "Span" => Role::Span,
            "Quote" => Role::Quote,
            "Note" => Role::Note,
            "Reference" => Role::Reference,
            "Link" => Role::Link,
            "Artifact" => Role::Artifact,
            other => Role::Other(other.to_string()),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StructChild {
    Node(StructNode),
    Mcid(Mcid),
    Object(ObjectId),
}

#[derive(Clone, Debug, PartialEq)]
pub struct StructNode {
    pub id: NodeId,
    pub role: Role,
    pub children: Vec<StructChild>,
    /// `/Alt`, required on figures.
    pub alt: Option<String>,
    /// `/ActualText` on a node or span.
    pub actual_text: Option<String>,
    pub lang: Option<String>,
    pub bbox: Option<Rect>,
}

impl StructNode {
    pub fn new(id: NodeId, role: Role) -> Self {
        Self {
            id,
            role,
            children: Vec::new(),
            alt: None,
            actual_text: None,
            lang: None,
            bbox: None,
        }
    }

    pub fn mcids(&self) -> Vec<Mcid> {
        let mut out = Vec::new();
        self.collect_mcids(&mut out);
        out
    }

    fn collect_mcids(&self, out: &mut Vec<Mcid>) {
        for child in &self.children {
            match child {
                StructChild::Mcid(id) => out.push(*id),
                StructChild::Node(node) => node.collect_mcids(out),
                StructChild::Object(_) => {}
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StructureTree {
    pub root: StructNode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(pub u32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Heading { level: u8 },
    Paragraph,
    List { ordered: bool },
    ListItem,
    Table,
    Figure,
    Caption,
    Artifact,
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub bbox: Rect,
    /// Baseline y in user space.
    pub baseline: f64,
    pub runs: Vec<TextRun>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub id: BlockId,
    pub kind: BlockKind,
    pub bbox: Rect,
    pub lines: Vec<Line>,
    pub images: Vec<ImageBlock>,
    /// Column index in a multi-column layout, 0 for single-column.
    pub column: u16,
}

impl Block {
    pub fn text(&self) -> String {
        let mut s = String::new();
        for (i, line) in self.lines.iter().enumerate() {
            if i > 0 {
                s.push('\n');
            }
            for run in &line.runs {
                s.push_str(&run.text);
            }
        }
        s
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableCell {
    pub row: u32,
    pub col: u32,
    pub row_span: u32,
    pub col_span: u32,
    pub bbox: Rect,
    pub text: String,
    pub header: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableModel {
    pub bbox: Rect,
    pub rows: u32,
    pub cols: u32,
    pub header_rows: u32,
    pub cells: Vec<TableCell>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PageAnalysis {
    pub page: PageIndex,
    pub blocks: Vec<Block>,
    pub tables: Vec<TableModel>,
    /// Block ids in reading order.
    pub reading_order: Vec<BlockId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldType {
    Text,
    CheckBox,
    Radio,
    Choice,
    Signature,
    Button,
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FormField {
    pub object: ObjectId,
    pub name: String,
    pub field_type: FieldType,
    pub tooltip: Option<String>,
    pub label: Option<String>,
    pub required: bool,
    pub read_only: bool,
    pub tab_index: Option<u32>,
    pub page: Option<PageIndex>,
    pub bbox: Option<Rect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AltSource {
    Existing,
    Generated,
    Human,
    Decorative,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AltText {
    pub text: String,
    pub decorative: bool,
    pub source: AltSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Ua1,
    Ua2,
}

impl Profile {
    pub fn name(&self) -> &'static str {
        match self {
            Profile::Ua1 => "PDF/UA-1",
            Profile::Ua2 => "PDF/UA-2",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub profile: Profile,
    /// Ask the alt-text engine for descriptions. Off means "flag only".
    pub generate_alt_text: bool,
    /// Images below this area fraction of the page are treated as decorative candidates.
    pub decorative_area_threshold: f64,
    /// Keep the rendered pixels unchanged; a hard post-condition, not a preference.
    pub preserve_rendering: bool,
    pub max_pages: Option<u32>,
    /// Rebuild even when a structure tree is present.
    pub rebuild_existing_structure: bool,
    /// BCP-47 language written to /Lang when the document has none.
    pub language: Option<String>,
    /// Byte-for-byte reproducibility for a fixed input and version.
    pub deterministic: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            profile: Profile::Ua1,
            generate_alt_text: true,
            decorative_area_threshold: 0.001,
            preserve_rendering: true,
            max_pages: None,
            rebuild_existing_structure: false,
            language: None,
            deterministic: true,
        }
    }
}

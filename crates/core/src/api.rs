//! Component contracts.
//!
//! Each trait is implemented by exactly one crate; the orchestrator wires them. Implementations
//! must be deterministic for a fixed input and `Options`, must not mutate global state, and must
//! never panic on malformed input (return [`crate::Error`] instead).
//!
//! Owner map:
//! - [`DocumentReader`], [`DocumentEditor`] — `crates/pdfobj` (+ `crates/pdftext` for extraction)
//! - [`LayoutAnalyzer`] — `crates/layout`
//! - [`StructureSynthesizer`] — `crates/structgen`
//! - [`AltTextEngine`] — `crates/alttext`
//! - [`FormEngine`] — `crates/forms`
//! - [`Validator`], [`Checker`] — `crates/verify`
//! - [`Remediator`] — `crates/pipeline`
//! - [`Renderer`] — `crates/render` (internal only; the external judge is poppler/MuPDF)

use crate::Result;
use crate::ir::{
    AltText, FormField, ImageBlock, Mcid, NodeId, ObjectId, Options, Page, PageAnalysis, PageIndex,
    Profile, StructNode, StructureTree, TextRun,
};
use crate::report::{Change, FixOutput, ValidationReport};

/// Read side of a loaded PDF.
pub trait DocumentReader {
    /// Number of pages.
    fn page_count(&self) -> usize;

    fn page(&self, index: PageIndex) -> Option<Page>;

    /// Text runs in content-stream order, with marked-content ids where present.
    fn text_runs(&self, page: PageIndex) -> Result<Vec<TextRun>>;

    fn images(&self, page: PageIndex) -> Result<Vec<ImageBlock>>;

    /// AcroForm fields, in document order.
    fn form_fields(&self) -> Result<Vec<FormField>>;

    /// The existing structure tree, if the PDF has one.
    fn structure(&self) -> Result<Option<StructureTree>>;

    /// `/Lang` from the catalog.
    fn catalog_lang(&self) -> Option<String>;

    /// Whether `/MarkInfo /Marked` is true.
    fn is_marked(&self) -> bool;

    /// Whether `/ViewerPreferences /DisplayDocTitle` is true.
    fn display_doc_title(&self) -> bool;
}

/// Write side. All mutations are staged and become visible only in [`DocumentEditor::save`].
pub trait DocumentEditor: DocumentReader {
    fn set_structure(&mut self, tree: StructureTree) -> Result<()>;

    /// Replace or add `/Alt` on a structure node (figures) or an image XObject.
    fn set_alt(&mut self, target: AltTarget, alt: AltText) -> Result<()>;

    /// Mark the given marked-content ids on a page as artifacts.
    fn mark_artifacts(&mut self, page: PageIndex, mcids: &[Mcid]) -> Result<()>;

    /// Wrap the given marked-content ids in a role (used when no tree exists yet).
    fn set_node_role(&mut self, node: NodeId, role: crate::ir::Role) -> Result<()>;

    fn set_lang(&mut self, lang: &str) -> Result<()>;

    fn set_display_doc_title(&mut self, on: bool) -> Result<()>;

    /// `/TU` (tooltip) and the label association for a form field.
    fn set_form_label(&mut self, object: ObjectId, label: &str) -> Result<()>;

    /// Serialise the edited document. Must preserve rendering.
    fn save(&self) -> Result<Vec<u8>>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AltTarget {
    /// A node in the structure tree being built.
    Node(NodeId),
    /// An image XObject or annotation.
    Object(ObjectId),
}

pub trait LayoutAnalyzer {
    fn analyze(&self, doc: &dyn DocumentReader, page: PageIndex) -> Result<PageAnalysis>;
}

pub trait StructureSynthesizer {
    fn synthesize(
        &self,
        doc: &dyn DocumentReader,
        analyses: &[PageAnalysis],
        opts: &Options,
    ) -> Result<StructureTree>;
}

pub trait AltTextEngine {
    /// `None` means "leave it to the caller to flag"; `decorative` means "mark as artifact".
    fn describe(
        &self,
        image: &ImageBlock,
        page: &PageAnalysis,
        opts: &Options,
    ) -> Result<Option<AltText>>;
}

pub trait FormEngine {
    fn repair(&self, doc: &mut dyn DocumentEditor, fields: &[FormField]) -> Result<Vec<Change>>;
}

pub trait Validator {
    fn validate(&self, doc: &dyn DocumentReader, profile: Profile) -> Result<ValidationReport>;
}

/// Convenience entry point: load bytes and validate.
pub trait Checker {
    fn check(&self, pdf: &[u8], opts: &Options) -> Result<ValidationReport>;
}

/// End-to-end remediation. Implemented by `crates/pipeline`.
pub trait Remediator {
    fn remediate(&self, pdf: &[u8], opts: &Options) -> Result<FixOutput>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedPage {
    pub width: u32,
    pub height: u32,
    /// Tightly packed RGBA8, row-major.
    pub rgba: Vec<u8>,
}

/// Internal renderer, used for previews and for the preserve-rendering self-check. The release
/// gate is the external renderer (poppler/MuPDF), never this.
pub trait Renderer {
    fn render(&self, pdf: &[u8], page: PageIndex, dpi: u32) -> Result<RenderedPage>;
}

/// Structural diff used by the strip-and-rebuild judge and the UI.
pub trait StructureComparator {
    /// Role F1 over the tree, ignoring node ids.
    fn role_f1(&self, expected: &StructNode, actual: &StructNode) -> f64;

    /// Exact reading-order match over text-bearing leaves, in the same coordinate space.
    fn reading_order_match(&self, expected: &StructNode, actual: &StructNode) -> f64;
}

//! Validation reports: the machine-readable output every surface and judge consumes.

use crate::ir::{ObjectId, PageIndex, Profile, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// A stable rule identifier, e.g. `"ua1-7.1-3"` or `"pagetree-order-2"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RuleId(pub &'static str);

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub rule: RuleId,
    pub severity: Severity,
    /// The clause of the standard the rule implements, e.g. `"ISO 14289-1:2014 7.1"`.
    pub clause: Option<&'static str>,
    pub message: String,
    pub page: Option<PageIndex>,
    pub object: Option<ObjectId>,
    pub bbox: Option<Rect>,
    /// Whether Pagetree's remediation claims it can repair this.
    pub fixable: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportStats {
    pub pages: u32,
    pub errors: u32,
    pub warnings: u32,
    pub infos: u32,
    pub checks_run: u32,
    pub duration_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ValidationReport {
    pub profile: Profile,
    pub findings: Vec<Finding>,
    pub stats: ReportStats,
}

impl ValidationReport {
    pub fn passed(&self) -> bool {
        self.stats.errors == 0
    }

    pub fn errors(&self) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(|f| f.severity == Severity::Error)
    }

    pub fn warnings(&self) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(|f| f.severity == Severity::Warning)
    }

    pub fn count(&self, severity: Severity) -> usize {
        self.findings
            .iter()
            .filter(|f| f.severity == severity)
            .count()
    }
}

/// One thing remediation changed, for the before/after diff in the UI and the report.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    StructureCreated,
    StructureReplaced,
    Heading {
        page: PageIndex,
        level: u8,
    },
    List {
        page: PageIndex,
        items: u32,
    },
    Table {
        page: PageIndex,
        rows: u32,
        cols: u32,
    },
    Figure {
        page: PageIndex,
        object: Option<ObjectId>,
    },
    AltText {
        object: ObjectId,
        decorative: bool,
    },
    Artifact {
        page: PageIndex,
        count: u32,
    },
    FormLabel {
        object: ObjectId,
    },
    Language {
        value: String,
    },
    Metadata {
        key: &'static str,
    },
    DisplayDocTitle,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FixStats {
    pub pages: u32,
    pub runs: u64,
    pub headings: u32,
    pub lists: u32,
    pub tables: u32,
    pub figures: u32,
    pub alt_texts: u32,
    pub artifacts: u32,
    pub duration_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FixOutput {
    pub pdf: Vec<u8>,
    pub before: ValidationReport,
    pub after: ValidationReport,
    pub changes: Vec<Change>,
    pub stats: FixStats,
}

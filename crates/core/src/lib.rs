//! Frozen contracts for Pagetree.
//!
//! This crate is owned by the orchestrator. Workstreams build **against** it and do not edit
//! it. A contract change is proposed to the orchestrator, applied here once, and announced in
//! `docs/WORKSTREAMS.md`.
//!
//! Nothing in this crate performs I/O, parses a PDF or depends on another Pagetree crate: it is
//! types, traits and errors only, so every component can compile against it in parallel.

pub mod api;
pub mod error;
pub mod ir;
pub mod report;

pub use api::*;
pub use error::{Error, Result};
pub use ir::*;
pub use report::*;

/// Bumped whenever a type in this crate changes shape. The scoreboard records it.
pub const CONTRACT_VERSION: u32 = 3;

#![allow(
    clippy::while_let_loop,
    clippy::explicit_counter_loop,
    clippy::needless_range_loop,
    clippy::should_implement_trait,
    clippy::collapsible_match,
    clippy::manual_filter,
    clippy::unnecessary_fold,
    clippy::filter_map_bool_then
)]

//! PDF object model, reader, writer and structure editing.
//!
//! The parser, filters, crypt, writer and font tables are vendored from aspic
//! (https://github.com/Huckcity/aspic, AGPL-3.0-only, same copyright holder); see NOTICE.md.
//! `edit` and `strip` are new: they write marked content and a structure tree.

pub mod content;
pub mod crypt;
pub mod document;
pub mod edit;
pub mod filters;
pub mod fonts;
pub mod icc;
pub mod jpx;
pub mod lexer;
pub mod marks;
pub mod object;
pub mod read;
pub mod strip;
pub mod text;
pub mod writer;
pub mod xmp;

pub use document::Document;
pub use object::{Dict, ObjNum, Object, Stream};
pub use read::read_structure;

/// Format a real the way PDF syntax writes it.
pub fn lexer_fmt(v: f64) -> String {
    let mut out = Vec::new();
    writer::write_real(&mut out, v);
    String::from_utf8(out).unwrap_or_default()
}

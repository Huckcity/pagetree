//! Font tables and encodings used for text extraction.
//!
//! Aspic's font-embedding code (which needs the conversion context) is not vendored; only the
//! parsing and encoding tables needed to turn character codes into Unicode.

pub mod cmap;
pub mod data;
pub mod encoding;
pub mod truetype;

//! Structure stripping helpers kept separate so the judge tooling and the product share one
//! implementation of "remove the tags, keep the page".

use crate::document::Document;
use crate::edit::{EditError, strip_structure};

/// Remove the structure tree and all marked content from a document.
pub fn strip(doc: &mut Document) -> Result<usize, EditError> {
    strip_structure(doc)
}

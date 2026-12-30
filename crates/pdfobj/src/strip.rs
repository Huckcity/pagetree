//! Structure stripping helpers kept separate so the judge tooling and the product share one
//! implementation of "remove the tags, keep the page".

use crate::document::Document;
use crate::edit::{EditError, strip_structure};

/// Remove the structure tree and all marked content from a document.
pub fn strip(doc: &mut Document) -> Result<usize, EditError> {
    strip_structure(doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::{self, McidSpec, test_doc_with_content, test_heading_tree};
    use crate::read::read_structure;
    use crate::writer;

    fn contains(hay: &[u8], needle: &[u8]) -> bool {
        hay.windows(needle.len()).any(|w| w == needle)
    }

    #[test]
    fn strip_removes_structure_and_marked_content() {
        let mut doc = test_doc_with_content(b"BT /F1 12 Tf 72 700 Td (Hello) Tj ET");
        edit::inject_marked_content(&mut doc, 0, &[McidSpec::Tagged(0)], &[1]).unwrap();
        edit::build_structure_tree(&mut doc, &test_heading_tree(), &[1]).unwrap();
        edit::set_marked(&mut doc);
        let tagged = writer::write(&doc, &doc.version.clone());
        for needle in [
            &b"/StructTreeRoot"[..],
            b"/StructElem",
            b"/ParentTree",
            b"/MarkInfo",
        ] {
            assert!(contains(&tagged, needle), "tagged fixture lacks {needle:?}");
        }

        let mut doc = Document::load(&tagged).unwrap();
        assert!(contains(&edit::page_content(&doc, 0).unwrap(), b"/MCID"));
        assert!(read_structure(&doc).is_some());
        strip(&mut doc).unwrap();
        assert!(read_structure(&doc).is_none());
        let out = writer::write(&doc, &doc.version.clone());
        for needle in [
            &b"/StructTreeRoot"[..],
            b"/StructElem",
            b"/ParentTree",
            b"/MarkInfo",
            b"/H1",
        ] {
            assert!(
                !contains(&out, needle),
                "{} survived stripping",
                String::from_utf8_lossy(needle)
            );
        }
        // Page streams are compressed, so look inside.
        let doc = Document::load(&out).unwrap();
        assert!(!contains(&edit::page_content(&doc, 0).unwrap(), b"/MCID"));
    }
}

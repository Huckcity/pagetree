#![no_main]

use libfuzzer_sys::fuzz_target;
use pagetree_core::ir::Profile;
use pagetree_pdfobj::document::Document;

fuzz_target!(|data: &[u8]| {
    if let Ok(mut doc) = Document::load(data) {
        let pages = doc.pages().len();
        let runs = vec![Vec::new(); pages];
        let _ = pagetree_forms::repair_document_forms(&mut doc, &runs);
        let _ = pagetree_verify::validate(&doc, Profile::Ua1);
        let _ = pagetree_verify::validate(&doc, Profile::Ua2);
    }
});

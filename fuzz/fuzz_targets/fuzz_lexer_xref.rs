#![no_main]

use libfuzzer_sys::fuzz_target;
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::lexer::{Lexer, ObjParser};

fuzz_target!(|data: &[u8]| {
    let mut lex = Lexer::new(data, 0);
    for _ in 0..256 {
        if lex.next().is_none() {
            break;
        }
    }
    let _ = ObjParser::new(data, 0).object();
    let _ = Document::load(data);
});

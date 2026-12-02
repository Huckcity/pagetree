#![no_main]

use libfuzzer_sys::fuzz_target;
use pagetree_pdfobj::content;

fuzz_target!(|data: &[u8]| {
    let ops = content::parse(data);
    let _ = content::serialize(&ops);
});

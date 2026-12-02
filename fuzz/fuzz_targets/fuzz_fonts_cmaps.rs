#![no_main]

use libfuzzer_sys::fuzz_target;
use pagetree_pdfobj::fonts::{cff::Cff, cmap::CMap, truetype::TtFont, type1::Type1};

fuzz_target!(|data: &[u8]| {
    let _ = TtFont::parse(data);
    let _ = Cff::parse(data);
    let _ = CMap::parse(data);
    let _ = Type1::parse(data, None);
});

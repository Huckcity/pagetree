#![no_main]

use libfuzzer_sys::fuzz_target;
use pagetree_core::ir::Profile;
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::object::{Dict, Object, Stream};
use pagetree_pdfobj::xmp;

fuzz_target!(|data: &[u8]| {
    let decoded = xmp::decode_text(data);
    let _ = xmp::PdfDate::parse(&decoded);
    let _ = xmp::xml_clean(&decoded);
    let _ = xmp::xml_escape(&decoded);

    // Exercise XMP validation paths in both UA-1 and UA-2.
    let mut doc = Document::default();
    let mut cat = Dict::new();
    cat.set("Type", Object::name("Catalog"));
    cat.set("Metadata", Object::Ref(2));
    doc.objects.insert(1, Object::Dict(cat));
    let mut md = Dict::new();
    md.set("Type", Object::name("Metadata"));
    md.set("Subtype", Object::name("XML"));
    md.set("Length", Object::Int(data.len() as i64));
    doc.objects.insert(
        2,
        Object::Stream(Stream {
            dict: md,
            data: data.to_vec(),
        }),
    );
    doc.trailer.set("Root", Object::Ref(1));
    let _ = pagetree_verify::validate(&doc, Profile::Ua1);
    let _ = pagetree_verify::validate(&doc, Profile::Ua2);
});

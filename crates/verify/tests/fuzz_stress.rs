//! Deterministic parser fuzz & mutation stress test across all five Charter §7 parsers:
//! lexer/xref, content streams, fonts/CMaps, XMP, and forms/validation (UA-1 & UA-2).

use pagetree_core::ir::Profile;
use pagetree_pdfobj::content;
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::fonts::{cff::Cff, cmap::CMap, truetype::TtFont, type1::Type1};
use pagetree_pdfobj::lexer::{Lexer, ObjParser};
use pagetree_pdfobj::object::{Dict, Object, Stream};
use pagetree_pdfobj::xmp;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| (self.next() & 0xff) as u8).collect()
    }

    fn mutate(&mut self, seed: &[u8]) -> Vec<u8> {
        let mut out = seed.to_vec();
        if out.is_empty() {
            return self.bytes(16);
        }
        let ops = (self.next() % 6) + 1;
        for _ in 0..ops {
            let kind = self.next() % 4;
            match kind {
                0 if !out.is_empty() => {
                    let idx = (self.next() as usize) % out.len();
                    out[idx] ^= (1u8) << ((self.next() % 8) as u8);
                }
                1 if out.len() > 4 => {
                    let cut = (self.next() as usize) % out.len();
                    out.truncate(cut);
                }
                2 => {
                    let idx = (self.next() as usize) % (out.len() + 1);
                    let b = (self.next() & 0xff) as u8;
                    out.insert(idx, b);
                }
                _ => {
                    if !out.is_empty() {
                        let idx = (self.next() as usize) % out.len();
                        out[idx] = match self.next() % 6 {
                            0 => 0x00,
                            1 => 0xff,
                            2 => b'/',
                            3 => b'<',
                            4 => b'>',
                            _ => b'(',
                        };
                    }
                }
            }
        }
        out
    }
}

#[test]
fn parsers_never_panic_on_hostile_or_mutated_inputs() {
    let mut rng = Rng(0x5061_6765_7472_6565);

    // 1. Hand-crafted hostile edge cases (deep nesting, bad streams, malformed headers/CMaps/XMP).
    let deep_arrays: Vec<u8> = b"["
        .repeat(512)
        .into_iter()
        .chain(b"]".repeat(512))
        .collect();
    let deep_dicts: Vec<u8> = b"<< /A "
        .repeat(256)
        .into_iter()
        .chain(b" >>".repeat(256))
        .collect();
    let hostile: Vec<&[u8]> = vec![
        b"",
        b"%PDF-2.0\n%%EOF",
        b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 1 0 R >> endobj\nxref\n0 2\n0000000000 65535 f \n0000000009 00000 n \ntrailer << /Size 2 /Root 1 0 R >>\nstartxref\n58\n%%EOF",
        &deep_arrays,
        &deep_dicts,
        b"BT /F1 12 Tf (\\(((unclosed) Tj ET BI /W 1 /H 1 ID \x00\xff EI",
        b"begincmap 1 begincodespacerange <0000> <FFFF> endcodespacerange 99999 beginbfrange <0000> <FFFF> <0041> endbfrange endcmap",
        b"\x01\x00\x04\x01\xff\xff\xff\xff",
        b"OTTO\x00\x01\x00\x00\x00\x00\x00\x00CFF \x00\x00\x00\x00\x00\x00\x00\x1c\x00\x00\x00\x04",
        b"<x:xmpmeta><rdf:RDF><rdf:Description pdfuaid:part='999'/><![CDATA[",
        b"D:99999999999999+99'99'",
    ];

    for input in &hostile {
        exercise_all_parsers(input);
    }

    // 2. Random fuzz inputs across sizes 1..512 bytes.
    for i in 0..200 {
        let len = (i * 13 % 512) + 1;
        let data = rng.bytes(len);
        exercise_all_parsers(&data);
    }

    // 3. Mutated real synthetic/corpus PDFs when available.
    let synth_dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bench/corpus/synthetic");
    if synth_dir.exists()
        && let Ok(rd) = std::fs::read_dir(&synth_dir)
    {
        let mut pdfs: Vec<_> = rd
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("pdf"))
            .collect();
        pdfs.sort();
        for path in pdfs.into_iter().take(5) {
            if let Ok(seed) = std::fs::read(&path) {
                for _ in 0..20 {
                    let mutated = rng.mutate(&seed);
                    exercise_all_parsers(&mutated);
                }
            }
        }
    }
}

fn exercise_all_parsers(data: &[u8]) {
    let mut lex = Lexer::new(data, 0);
    for _ in 0..128 {
        if lex.next().is_none() {
            break;
        }
    }
    let _ = ObjParser::new(data, 0).object();

    let ops = content::parse(data);
    let _ = content::serialize(&ops);

    let _ = TtFont::parse(data);
    let _ = Cff::parse(data);
    let _ = CMap::parse(data);
    let _ = Type1::parse(data, None);

    let text = xmp::decode_text(data);
    let _ = xmp::PdfDate::parse(&text);
    let _ = xmp::xml_clean(&text);

    // XMP stream inside a minimal Document.
    let mut xmp_doc = Document::default();
    let mut cat = Dict::new();
    cat.set("Type", Object::name("Catalog"));
    cat.set("Metadata", Object::Ref(2));
    xmp_doc.objects.insert(1, Object::Dict(cat));
    let mut md = Dict::new();
    md.set("Type", Object::name("Metadata"));
    md.set("Subtype", Object::name("XML"));
    md.set("Length", Object::Int(data.len() as i64));
    xmp_doc.objects.insert(
        2,
        Object::Stream(Stream {
            dict: md,
            data: data.to_vec(),
        }),
    );
    xmp_doc.trailer.set("Root", Object::Ref(1));
    let _ = pagetree_verify::validate(&xmp_doc, Profile::Ua1);
    let _ = pagetree_verify::validate(&xmp_doc, Profile::Ua2);

    // Full PDF load + validation on both profiles.
    let _ = pagetree_verify::validate_bytes(data, Profile::Ua1);
    let _ = pagetree_verify::validate_bytes(data, Profile::Ua2);
}

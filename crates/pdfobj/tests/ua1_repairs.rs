use pagetree_core::ir::{Role, StructChild, StructNode, StructureTree};
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::edit::{
    self, McidSpec, build_structure_tree, inject_marked_content, repair_annotations_and_forms,
    repair_document_ua1, repair_optional_content, strip_structure,
};
use pagetree_pdfobj::filters;
use pagetree_pdfobj::fonts;
use pagetree_pdfobj::object::{Dict, ObjNum, Object, Stream};
use pagetree_pdfobj::writer;
use std::collections::BTreeMap;

fn base_doc(content: &[u8]) -> Document {
    let mut doc = Document {
        version: "1.7".into(),
        ..Default::default()
    };
    let mut objects = BTreeMap::new();
    let mut catalog = Dict::new();
    catalog.set("Type", Object::Name(b"Catalog".to_vec()));
    catalog.set("Pages", Object::Ref(2));
    objects.insert(1, Object::Dict(catalog));

    let mut pages = Dict::new();
    pages.set("Type", Object::Name(b"Pages".to_vec()));
    pages.set("Kids", Object::Array(vec![Object::Ref(3)]));
    pages.set("Count", Object::Int(1));
    objects.insert(2, Object::Dict(pages));

    let mut page = Dict::new();
    page.set("Type", Object::Name(b"Page".to_vec()));
    page.set("Parent", Object::Ref(2));
    page.set(
        "MediaBox",
        Object::Array(vec![0.into(), 0.into(), 612.into(), 792.into()]),
    );
    page.set("Contents", Object::Ref(4));
    let mut font_res = Dict::new();
    font_res.set("F1", Object::Ref(5));
    let mut resources = Dict::new();
    resources.set("Font", Object::Dict(font_res));
    page.set("Resources", Object::Dict(resources));
    objects.insert(3, Object::Dict(page));

    let mut content_dict = Dict::new();
    content_dict.set("Length", Object::Int(content.len() as i64));
    objects.insert(
        4,
        Object::Stream(Stream {
            dict: content_dict,
            data: content.to_vec(),
        }),
    );

    let mut font = Dict::new();
    font.set("Type", Object::Name(b"Font".to_vec()));
    font.set("Subtype", Object::Name(b"Type1".to_vec()));
    font.set("BaseFont", Object::Name(b"Helvetica".to_vec()));
    objects.insert(5, Object::Dict(font));

    doc.objects = objects;
    doc.next_num = 6;
    doc.trailer.set("Root", Object::Ref(1));
    doc
}

fn single_heading_tree() -> StructureTree {
    let mut root = StructNode::new(0, Role::Document);
    let mut heading = StructNode::new(1, Role::H1);
    heading.children.push(StructChild::Mcid(0));
    root.children.push(StructChild::Node(heading));
    StructureTree { root }
}

#[test]
fn embeds_unembedded_font_and_adds_tounicode() {
    let mut doc = base_doc(b"BT /F1 12 Tf 72 700 Td (Hello World) Tj ET");
    fonts::repair_fonts(&mut doc);

    let font = doc.get(5).and_then(|o| o.as_dict()).unwrap();
    assert!(font.has("ToUnicode"), "ToUnicode stream must be added");
    let fd_ref = font
        .get("FontDescriptor")
        .and_then(|o| o.as_ref())
        .expect("FontDescriptor ref");
    let fd = doc.get(fd_ref).and_then(|o| o.as_dict()).unwrap();
    assert!(
        fd.has("FontFile2") || fd.has("FontFile3"),
        "Unembedded Helvetica must be embedded as FontFile2 or FontFile3"
    );
    if let Some(ff2_ref) = fd.get("FontFile2").and_then(|o| o.as_ref()) {
        let ff2_stream = doc.get(ff2_ref).and_then(|o| o.as_stream()).unwrap();
        let ff2_bytes = filters::decode_full(ff2_stream).unwrap();
        assert!(
            fonts::truetype::TtFont::parse(&ff2_bytes).is_some(),
            "Embedded FontFile2 must parse as valid TrueType"
        );
    } else if let Some(ff3_ref) = fd.get("FontFile3").and_then(|o| o.as_ref()) {
        let ff3_stream = doc.get(ff3_ref).and_then(|o| o.as_stream()).unwrap();
        let ff3_bytes = filters::decode_full(ff3_stream).unwrap();
        assert!(
            fonts::cff::Cff::parse(&ff3_bytes).is_some(),
            "Embedded FontFile3 must parse as valid CFF"
        );
    }
}

#[test]
fn removes_stale_cidset_on_cid_font() {
    let mut doc = base_doc(b"BT /F1 12 Tf 72 700 Td (Hi) Tj ET");
    // Add a CIDSet stream and a Type0 -> CIDFontType2 font descriptor referencing it.
    let mut cidset = Stream::default();
    filters::set_stream_data(&mut cidset, &[0x80], &[]);
    let cidset_num = doc.add(Object::Stream(cidset));

    let mut fd = Dict::new();
    fd.set("Type", Object::name("FontDescriptor"));
    fd.set("FontName", Object::name("ABCDEF+TestCID"));
    fd.set("CIDSet", Object::Ref(cidset_num));
    let fd_num = doc.add(Object::Dict(fd));

    let mut desc = Dict::new();
    desc.set("Type", Object::name("Font"));
    desc.set("Subtype", Object::name("CIDFontType2"));
    desc.set("BaseFont", Object::name("ABCDEF+TestCID"));
    desc.set("FontDescriptor", Object::Ref(fd_num));
    let desc_num = doc.add(Object::Dict(desc));

    let mut t0 = Dict::new();
    t0.set("Type", Object::name("Font"));
    t0.set("Subtype", Object::name("Type0"));
    t0.set("BaseFont", Object::name("ABCDEF+TestCID"));
    t0.set("Encoding", Object::name("Identity-H"));
    t0.set(
        "DescendantFonts",
        Object::Array(vec![Object::Ref(desc_num)]),
    );
    doc.add(Object::Dict(t0));

    fonts::repair_fonts(&mut doc);

    let fd_after = doc.get(fd_num).and_then(|o| o.as_dict()).unwrap();
    assert!(
        !fd_after.has("CIDSet"),
        "Stale CIDSet must be removed for PDF/UA-1 (7.21.4.2-2)"
    );
}

#[test]
fn drops_cid_zero_notdef_from_type0_content() {
    let mut doc = base_doc(b"BT /F2 12 Tf 72 700 Td <00000041> Tj ET");
    let mut fd = Dict::new();
    fd.set("Type", Object::name("FontDescriptor"));
    fd.set("FontName", Object::name("ABCDEF+TestCID"));
    let fd_num = doc.add(Object::Dict(fd));

    let mut desc = Dict::new();
    desc.set("Type", Object::name("Font"));
    desc.set("Subtype", Object::name("CIDFontType2"));
    desc.set("BaseFont", Object::name("ABCDEF+TestCID"));
    desc.set("DW", Object::Int(500));
    desc.set("FontDescriptor", Object::Ref(fd_num));
    let desc_num = doc.add(Object::Dict(desc));

    let mut t0 = Dict::new();
    t0.set("Type", Object::name("Font"));
    t0.set("Subtype", Object::name("Type0"));
    t0.set("BaseFont", Object::name("ABCDEF+TestCID"));
    t0.set("Encoding", Object::name("Identity-H"));
    t0.set(
        "DescendantFonts",
        Object::Array(vec![Object::Ref(desc_num)]),
    );
    let t0_num = doc.add(Object::Dict(t0));

    // Attach /F2 to page 0 resources.
    if let Some(page) = doc.get_mut(3).and_then(|o| o.as_dict_mut())
        && let Some(res) = page.get_mut("Resources").and_then(|o| o.as_dict_mut())
        && let Some(fonts_dict) = res.get_mut("Font").and_then(|o| o.as_dict_mut())
    {
        fonts_dict.set("F2", Object::Ref(t0_num));
    }

    fonts::repair_fonts(&mut doc);

    let content = edit::page_content(&doc, 0).unwrap();
    let ops = pagetree_pdfobj::content::parse(&content);
    let tj = ops.iter().find(|op| op.is("TJ")).expect("rewritten to TJ");
    let arr = tj.args[0].as_array().unwrap();
    // Should have a negative advance for CID 0 and only <0041> remaining as a string.
    assert!(arr.iter().any(|o| o.as_f64().is_some_and(|v| v < 0.0)));
    let strings: Vec<&[u8]> = arr.iter().filter_map(|o| o.as_string()).collect();
    assert_eq!(strings, vec![&[0x00, 0x41][..]]);
}

#[test]
fn repairs_optional_content_configs() {
    let mut doc = base_doc(b"BT /F1 12 Tf 72 700 Td (Hi) Tj ET");
    let mut d_cfg = Dict::new();
    d_cfg.set("AS", Object::Array(vec![Object::Dict(Dict::new())]));
    let mut extra_cfg = Dict::new();
    extra_cfg.set("AS", Object::Array(vec![]));
    let extra_ref = doc.add(Object::Dict(extra_cfg));

    let mut oc = Dict::new();
    oc.set("D", Object::Dict(d_cfg));
    oc.set("Configs", Object::Array(vec![Object::Ref(extra_ref)]));
    let oc_ref = doc.add(Object::Dict(oc));
    doc.catalog_mut().set("OCProperties", Object::Ref(oc_ref));

    repair_optional_content(&mut doc);

    let oc_after = doc.get(oc_ref).and_then(|o| o.as_dict()).unwrap();
    let d_after = oc_after.get("D").and_then(|o| o.as_dict()).unwrap();
    assert!(!d_after.has("AS"), "7.10-2: /AS must be removed from /D");
    assert_eq!(
        d_after.get("Name").and_then(|o| o.as_string()),
        Some(b"Default".as_slice())
    );

    let extra_after = doc.get(extra_ref).and_then(|o| o.as_dict()).unwrap();
    assert!(
        !extra_after.has("AS"),
        "7.10-2: /AS must be removed from /Configs"
    );
    assert_eq!(
        extra_after.get("Name").and_then(|o| o.as_string()),
        Some(b"Configuration 1".as_slice())
    );
}

#[test]
fn repairs_widgets_links_other_annots_trapnet_and_tabs() {
    let mut doc = base_doc(b"BT /F1 12 Tf 72 700 Td (Hi) Tj ET");

    // 1. Link with URI action but no /Contents
    let mut uri_action = Dict::new();
    uri_action.set("S", Object::name("URI"));
    uri_action.set("URI", Object::String(b"https://example.com".to_vec()));
    let mut link = Dict::new();
    link.set("Type", Object::name("Annot"));
    link.set("Subtype", Object::name("Link"));
    link.set("A", Object::Dict(uri_action));
    let link_ref = doc.add(Object::Dict(link));

    // 2. Widget with /T = "form1[0].first_name[0]" and no /TU
    let mut widget = Dict::new();
    widget.set("Type", Object::name("Annot"));
    widget.set("Subtype", Object::name("Widget"));
    widget.set("FT", Object::name("Tx"));
    widget.set("T", Object::String(b"form1[0].first_name[0]".to_vec()));
    let widget_ref = doc.add(Object::Dict(widget));

    // 3. FreeText annotation with empty /Contents
    let mut freetext = Dict::new();
    freetext.set("Type", Object::name("Annot"));
    freetext.set("Subtype", Object::name("FreeText"));
    freetext.set("Contents", Object::String(b"".to_vec()));
    let freetext_ref = doc.add(Object::Dict(freetext));

    // 4. Forbidden TrapNet annotation
    let mut trapnet = Dict::new();
    trapnet.set("Type", Object::name("Annot"));
    trapnet.set("Subtype", Object::name("TrapNet"));
    let trapnet_ref = doc.add(Object::Dict(trapnet));

    if let Some(page) = doc.get_mut(3).and_then(|o| o.as_dict_mut()) {
        page.set(
            "Annots",
            Object::Array(vec![
                Object::Ref(link_ref),
                Object::Ref(widget_ref),
                Object::Ref(freetext_ref),
                Object::Ref(trapnet_ref),
            ]),
        );
    }

    build_structure_tree(&mut doc, &single_heading_tree(), &[1]).unwrap();

    // Page must have /Tabs /S
    let page = doc.get(3).and_then(|o| o.as_dict()).unwrap();
    assert_eq!(page.name("Tabs"), Some(b"S".as_slice()));

    // Link gets /Contents and /StructParent
    let link_d = doc.get(link_ref).and_then(|o| o.as_dict()).unwrap();
    assert_eq!(
        link_d.get("Contents").and_then(|o| o.as_string()),
        Some(b"Link to https://example.com".as_slice())
    );
    assert_eq!(link_d.get("StructParent").and_then(|o| o.as_i64()), Some(1));

    // Widget gets readable /TU and /StructParent wrapped in /Form
    let widget_d = doc.get(widget_ref).and_then(|o| o.as_dict()).unwrap();
    assert_eq!(
        widget_d.get("TU").and_then(|o| o.as_string()),
        Some(b"first name".as_slice())
    );
    assert_eq!(
        widget_d.get("StructParent").and_then(|o| o.as_i64()),
        Some(2)
    );

    // FreeText gets non-empty /Contents and /StructParent wrapped in /Annot
    let ft_d = doc.get(freetext_ref).and_then(|o| o.as_dict()).unwrap();
    assert_eq!(
        ft_d.get("Contents").and_then(|o| o.as_string()),
        Some(b"FreeText annotation".as_slice())
    );
    assert_eq!(ft_d.get("StructParent").and_then(|o| o.as_i64()), Some(3));

    // TrapNet gets hidden flag (F & 2 == 2) and is not wrapped
    let tn_d = doc.get(trapnet_ref).and_then(|o| o.as_dict()).unwrap();
    assert_eq!(tn_d.get("F").and_then(|o| o.as_i64()).unwrap_or(0) & 2, 2);
    assert!(!tn_d.has("StructParent"));

    // Verify ParentTree has keys 0 (page), 1 (Link), 2 (Form), 3 (Annot)
    let root_ref = doc
        .catalog()
        .get("StructTreeRoot")
        .and_then(|o| o.as_ref())
        .unwrap();
    let root = doc.get(root_ref).and_then(|o| o.as_dict()).unwrap();
    assert_eq!(
        root.get("ParentTreeNextKey").and_then(|o| o.as_i64()),
        Some(4)
    );
    let pt = root
        .get("ParentTree")
        .and_then(|o| doc.resolve_dict(o))
        .unwrap();
    let nums = pt.get("Nums").and_then(|o| o.as_array()).unwrap();
    let role_at = |idx: usize| -> &[u8] {
        let r = nums[idx].as_ref().unwrap();
        doc.get(r)
            .and_then(|o| o.as_dict())
            .unwrap()
            .name("S")
            .unwrap()
    };
    assert_eq!(role_at(3), b"Link");
    assert_eq!(role_at(5), b"Form");
    assert_eq!(role_at(7), b"Annot");
}

#[test]
fn strips_nested_form_xobject_marked_content_and_preserves_oc() {
    let mut doc = base_doc(b"/Fm0 Do BT /F1 12 Tf 72 700 Td (Page) Tj ET");

    // Inner Form XObject with structure BDC (/P <</MCID 2>>) and optional-content BDC (/OC /L0)
    let inner_data = b"/P <</MCID 2>> BDC /OC /L0 BDC BT /F1 10 Tf (Nested) Tj ET EMC EMC";
    let mut inner_dict = Dict::new();
    inner_dict.set("Type", Object::name("XObject"));
    inner_dict.set("Subtype", Object::name("Form"));
    inner_dict.set("StructParents", Object::Int(18));
    inner_dict.set(
        "BBox",
        Object::Array(vec![0.into(), 0.into(), 100.into(), 100.into()]),
    );
    let mut inner_stream = Stream {
        dict: inner_dict,
        data: Vec::new(),
    };
    filters::set_stream_data(&mut inner_stream, inner_data, &[]);
    let inner_num: ObjNum = doc.add(Object::Stream(inner_stream));

    // Outer Form XObject invoking inner Form XObject
    let mut outer_xobjs = Dict::new();
    outer_xobjs.set("FmInner", Object::Ref(inner_num));
    let mut outer_res = Dict::new();
    outer_res.set("XObject", Object::Dict(outer_xobjs));
    let mut outer_dict = Dict::new();
    outer_dict.set("Type", Object::name("XObject"));
    outer_dict.set("Subtype", Object::name("Form"));
    outer_dict.set("Resources", Object::Dict(outer_res));
    outer_dict.set(
        "BBox",
        Object::Array(vec![0.into(), 0.into(), 100.into(), 100.into()]),
    );
    let mut outer_stream = Stream {
        dict: outer_dict,
        data: Vec::new(),
    };
    filters::set_stream_data(&mut outer_stream, b"/FmInner Do", &[]);
    let outer_num = doc.add(Object::Stream(outer_stream));

    if let Some(page) = doc.get_mut(3).and_then(|o| o.as_dict_mut())
        && let Some(res) = page.get_mut("Resources").and_then(|o| o.as_dict_mut())
    {
        let mut xobjs = Dict::new();
        xobjs.set("Fm0", Object::Ref(outer_num));
        res.set("XObject", Object::Dict(xobjs));
    }

    inject_marked_content(&mut doc, 0, &[McidSpec::Tagged(0)], &[1]).unwrap();

    let inner_after = doc.get(inner_num).and_then(|o| o.as_stream()).unwrap();
    assert!(
        !inner_after.dict.has("StructParents"),
        "Form XObject /StructParents must be removed"
    );
    let decoded = filters::decode_full(inner_after).unwrap();
    let ops = pagetree_pdfobj::content::parse(&decoded);
    assert!(
        !ops.iter()
            .any(|op| op.is("BDC") && op.args.first().and_then(|o| o.as_name()) == Some(b"P")),
        "Structure /P BDC inside nested Form XObject must be stripped"
    );
    assert!(
        ops.iter()
            .any(|op| op.is("BDC") && op.args.first().and_then(|o| o.as_name()) == Some(b"OC")),
        "Non-structure /OC BDC inside Form XObject must be preserved"
    );

    // strip_structure must also succeed cleanly.
    strip_structure(&mut doc).unwrap();
}

#[test]
fn repairs_embedded_file_specs_missing_f_or_uf() {
    let mut doc = base_doc(b"BT /F1 12 Tf 72 700 Td (Hi) Tj ET");
    let mut ef = Dict::new();
    ef.set("F", Object::Ref(4));
    let mut spec = Dict::new();
    spec.set("Type", Object::name("Filespec"));
    spec.set("F", Object::String(b"report.csv".to_vec()));
    spec.set("EF", Object::Dict(ef));
    let spec_ref = doc.add(Object::Dict(spec));

    edit::repair_embedded_files(&mut doc);

    let spec_after = doc.get(spec_ref).and_then(|o| o.as_dict()).unwrap();
    assert_eq!(
        spec_after.get("F").and_then(|o| o.as_string()),
        Some(b"report.csv".as_slice())
    );
    assert_eq!(
        spec_after.get("UF").and_then(|o| o.as_string()),
        Some(b"report.csv".as_slice())
    );
}

#[test]
fn repair_document_ua1_runs_all_repairs_and_roundtrips() {
    let mut doc = base_doc(b"BT /F1 12 Tf 72 700 Td (Test) Tj ET");
    repair_annotations_and_forms(&mut doc);
    repair_document_ua1(&mut doc);
    let bytes = writer::write(&doc, &doc.version.clone());
    let reloaded = Document::load(&bytes).expect("repaired PDF must reload cleanly");
    assert_eq!(reloaded.pages().len(), 1);
}

/// Helper for end-to-end corpus verification with external judges (veraPDF, render.py, integrity.py).
/// Run with: `IN_PDF=... OUT_PDF=... cargo test -p pagetree-pdfobj --test ua1_repairs repair_file_from_env -- --ignored --nocapture`
#[test]
#[ignore]
fn repair_file_from_env() {
    let input = std::env::var("IN_PDF").expect("IN_PDF env var");
    let output = std::env::var("OUT_PDF").expect("OUT_PDF env var");
    let bytes = std::fs::read(&input).expect("read IN_PDF");
    let mut doc = Document::load(&bytes).expect("parse IN_PDF");
    repair_document_ua1(&mut doc);
    let out_bytes = writer::write(&doc, &doc.version.clone());
    std::fs::write(&output, out_bytes).expect("write OUT_PDF");
}

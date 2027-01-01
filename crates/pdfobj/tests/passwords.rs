//! Files that need a password are refused, and files locked only against changes still open.
//! Fixtures were written by pypdf: user password "abc" or none, owner password "owner".
use pagetree_pdfobj::{Document, document::LoadError};

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{name}.pdf", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn title(doc: &Document) -> Option<Vec<u8>> {
    let info = doc.resolve(doc.trailer.get("Info")?).as_dict()?.clone();
    doc.resolve(info.get("Title")?)
        .as_string()
        .map(<[u8]>::to_vec)
}

const SCHEMES: [&str; 4] = ["rc4-40", "rc4-128", "aes-128", "aes-256"];

#[test]
fn a_file_that_needs_a_password_is_refused() {
    for scheme in SCHEMES {
        let got = Document::load(&fixture(&format!("password-{scheme}")));
        assert!(
            matches!(got, Err(LoadError::Encrypted(_))),
            "{scheme}: opened without its password"
        );
    }
}

#[test]
fn a_file_locked_only_against_changes_opens() {
    for scheme in SCHEMES {
        let doc = Document::load(&fixture(&format!("open-{scheme}"))).expect(scheme);
        assert!(doc.was_encrypted, "{scheme}");
        assert_eq!(
            title(&doc).as_deref(),
            Some(b"Secret title".as_slice()),
            "{scheme}"
        );
    }
}

#[test]
fn the_user_or_owner_password_opens_it() {
    for scheme in SCHEMES {
        let data = fixture(&format!("password-{scheme}"));
        for password in ["abc", "owner"] {
            let doc = Document::load_with_password(&data, password)
                .unwrap_or_else(|e| panic!("{scheme} with {password}: {e}"));
            assert_eq!(
                title(&doc).as_deref(),
                Some(b"Secret title".as_slice()),
                "{scheme}"
            );
        }
        for wrong in ["wrong", &"long".repeat(20)] {
            assert!(
                Document::load_with_password(&data, wrong).is_err(),
                "{scheme} with {wrong}"
            );
        }
    }
}

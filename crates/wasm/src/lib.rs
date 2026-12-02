//! Browser WebAssembly entry point for Pagetree's PDF/UA-1 and PDF/UA-2 checker.
//!
//! Runs the exact same `pagetree-verify::validate_bytes` engine as the native CLI,
//! returning a JSON report with zero server round-trips.

use pagetree_core::ir::Profile;
use pagetree_core::report::ValidationReport;
use wasm_bindgen::prelude::*;

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push(' '),
            '\r' => {}
            '\t' => out.push(' '),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

/// Serialize a `ValidationReport` to the same JSON schema emitted by `pagetree check --json`.
pub fn format_report_json(report: &ValidationReport) -> String {
    let items: Vec<String> = report
        .findings
        .iter()
        .map(|f| {
            let page_field = match f.page {
                Some(p) => format!(",\"page\":{}", p + 1),
                None => String::new(),
            };
            format!(
                "{{\"rule\":\"{}\",\"severity\":\"{:?}\",\"clause\":\"{}\",\"message\":\"{}\",\"fixable\":{}{}}}",
                f.rule.0,
                f.severity,
                json_escape(f.clause.unwrap_or("")),
                json_escape(&f.message),
                f.fixable,
                page_field,
            )
        })
        .collect();
    format!(
        "{{\"profile\":\"{}\",\"passed\":{},\"errors\":{},\"warnings\":{},\"pages\":{},\"checks_run\":{},\"findings\":[{}]}}",
        report.profile.name(),
        report.passed(),
        report.stats.errors,
        report.stats.warnings,
        report.stats.pages,
        report.stats.checks_run,
        items.join(",")
    )
}

/// Native/WASM shared checker returning a JSON string.
///
/// On PDF parse errors, returns a JSON object with `"passed":false` and `"error":"..."`.
pub fn check_bytes_json(bytes: &[u8], profile: Profile) -> String {
    if let Some(report) = pagetree_verify::validate_bytes(bytes, profile) {
        return format_report_json(&report);
    }
    let err_msg = match pagetree_pdfobj::Document::load(bytes) {
        Ok(_) => "validation failed".to_string(),
        Err(e) => e.to_string(),
    };
    format!(
        "{{\"profile\":\"{}\",\"passed\":false,\"errors\":1,\"warnings\":0,\"pages\":0,\"checks_run\":0,\"error\":\"{}\",\"findings\":[]}}",
        profile.name(),
        json_escape(&err_msg)
    )
}

/// Validate PDF bytes in the browser and return a JSON report.
///
/// Pass `ua2 = false` for PDF/UA-1 (ISO 14289-1) or `ua2 = true` for PDF/UA-2 (ISO 14289-2).
#[wasm_bindgen]
pub fn check_pdf(bytes: &[u8], ua2: bool) -> String {
    let profile = if ua2 { Profile::Ua2 } else { Profile::Ua1 };
    check_bytes_json(bytes, profile)
}

/// Return the Pagetree checker version string.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_pdf_bytes_without_panic() {
        let out = check_bytes_json(b"not a pdf", Profile::Ua1);
        assert!(out.contains("\"passed\":false"));
        assert!(out.contains("\"error\":"));
    }

    #[test]
    fn matches_native_verify_on_ua1_and_ua2_corpus_fixtures() {
        let ua1_pass = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../bench/corpus/veraPDF-corpus/PDF_UA-1");
        let ua2_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../bench/corpus/veraPDF-corpus/PDF_UA-2");
        if !ua1_pass.exists() || !ua2_dir.exists() {
            return;
        }
        let mut checked = 0usize;
        for (dir, profile) in [(&ua1_pass, Profile::Ua1), (&ua2_dir, Profile::Ua2)] {
            let mut stack = vec![dir.to_path_buf()];
            let mut count = 0usize;
            while let Some(d) = stack.pop() {
                if count >= 25 {
                    break;
                }
                let Ok(rd) = std::fs::read_dir(&d) else {
                    continue;
                };
                let mut entries: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
                entries.sort();
                for p in entries {
                    if p.is_dir() {
                        stack.push(p);
                    } else if p.extension().and_then(|e| e.to_str()) == Some("pdf") {
                        let Ok(bytes) = std::fs::read(&p) else {
                            continue;
                        };
                        let Some(native) = pagetree_verify::validate_bytes(&bytes, profile) else {
                            continue;
                        };
                        let json = check_bytes_json(&bytes, profile);
                        let expected_pass = format!("\"passed\":{}", native.passed());
                        assert!(
                            json.contains(&expected_pass),
                            "mismatch on {}: expected {expected_pass}, got {json}",
                            p.display()
                        );
                        let expected_errs = format!("\"errors\":{}", native.stats.errors);
                        assert!(json.contains(&expected_errs));
                        count += 1;
                        checked += 1;
                        if count >= 25 {
                            break;
                        }
                    }
                }
            }
        }
        assert!(
            checked >= 20,
            "expected >= 20 corpus fixtures checked, got {checked}"
        );
    }
}

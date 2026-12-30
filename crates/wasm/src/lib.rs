//! Browser WebAssembly entry point for Pagetree's PDF/UA-1 and PDF/UA-2 checker and its PDF/UA-1
//! repair.
//!
//! Runs the exact same `pagetree-verify::validate_bytes` engine as the native CLI,
//! returning a JSON report with zero server round-trips.

use pagetree_core::ir::Profile;
use pagetree_core::report::ValidationReport;
use pagetree_pipeline::assist::{self, Declare, Edits, Outcome, Prepared};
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

fn json_opt(s: Option<&str>) -> String {
    s.map_or("null".to_string(), |s| format!("\"{}\"", json_escape(s)))
}

fn json_page(p: Option<u32>) -> String {
    p.map_or("null".to_string(), |p| (p + 1).to_string())
}

fn json_list<T>(items: &[T], one: impl Fn(&T) -> String) -> String {
    format!("[{}]", items.iter().map(one).collect::<Vec<_>>().join(","))
}

fn format_prepared_json(p: &Prepared) -> String {
    format!(
        "{{\"status\":\"ready\",\"kept_tags\":{},\"declared\":{},\"title\":{},\
         \"title_suggestion\":{},\"language\":{},\"scanned_pages\":{},\"unreadable_pages\":{},\"fonts\":{},\"figures\":{},\
         \"fields\":{},\"headings\":{},\"before\":{},\"after\":{}}}",
        p.kept_tags,
        p.declared,
        json_opt(p.title.as_deref()),
        json_opt(p.title_suggestion.as_deref()),
        json_opt(p.language.as_deref()),
        json_list(&p.scanned_pages, |n| (n + 1).to_string()),
        json_list(&p.unreadable_pages, |n| (n + 1).to_string()),
        json_list(&p.missing_fonts, |f| format!(
            "{{\"name\":\"{}\",\"substitute\":{},\"embedded\":{}}}",
            json_escape(&f.name),
            json_opt(f.substitute),
            f.embedded
        )),
        json_list(&p.figures, |f| format!(
            "{{\"id\":{},\"page\":{},\"alt\":\"{}\",\"suggested\":{},\"place\":{},\
             \"can_hide\":{},\"words\":\"{}\",\"marks\":{}}}",
            f.id,
            json_page(f.page),
            json_escape(&f.alt),
            f.suggested,
            json_opt(f.place),
            f.can_hide,
            json_escape(&f.words),
            json_list(&f.marks, |m| m.to_string())
        )),
        json_list(&p.fields, |f| format!(
            "{{\"id\":{},\"page\":{},\"name\":\"{}\",\"label\":\"{}\",\"suggested\":{}}}",
            f.id,
            json_page(f.page),
            json_escape(&f.name),
            json_escape(&f.label),
            f.suggested
        )),
        json_list(&p.headings, |h| format!(
            "{{\"id\":{},\"page\":{},\"level\":{},\"text\":\"{}\"}}",
            h.id,
            json_page(h.page),
            h.level,
            json_escape(&h.text)
        )),
        format_report_json(&p.before),
        format_report_json(&p.after),
    )
}

/// Hand over a font file named in a summary's `fonts` list, then repair again to embed it.
#[wasm_bindgen]
pub fn supply_font(stem: &str, data: Vec<u8>) {
    pagetree_pdfobj::fonts::subst::supply(stem, data);
}

/// A PDF with the machine's repairs done, waiting for a person's answers.
#[wasm_bindgen]
pub struct Repair {
    json: String,
    pdf: Vec<u8>,
    edits: Edits,
    report: String,
}

#[wasm_bindgen]
impl Repair {
    /// Repair `bytes`. With `rebuild`, the file's own tags are replaced by new ones.
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8], rebuild: bool) -> Repair {
        let (json, pdf) = match assist::prepare(bytes, rebuild) {
            Ok(Outcome::Ready(p)) => (format_prepared_json(&p), p.pdf),
            Ok(Outcome::Blocked(b)) => (format!("{{\"status\":\"{}\"}}", b.name()), Vec::new()),
            Err(e) => (
                format!(
                    "{{\"status\":\"error\",\"error\":\"{}\"}}",
                    json_escape(&e.to_string())
                ),
                Vec::new(),
            ),
        };
        Repair {
            json,
            pdf,
            edits: Edits::default(),
            report: String::new(),
        }
    }

    /// What was repaired and what needs a person, as JSON.
    pub fn summary(&self) -> String {
        self.json.clone()
    }

    /// The repaired file before any answers, for showing its pictures.
    pub fn draft(&self) -> Vec<u8> {
        self.pdf.clone()
    }

    pub fn clear_edits(&mut self) {
        self.edits = Edits::default();
    }

    pub fn set_title(&mut self, title: &str) {
        self.edits.title = Some(title.to_string());
    }

    pub fn set_language(&mut self, tag: &str) {
        self.edits.language = Some(tag.to_string());
    }

    pub fn set_alt(&mut self, id: u32, text: &str) {
        self.edits.alt.push((id, text.to_string()));
    }

    /// Mark a picture as decoration, so a screen reader passes over it.
    pub fn hide_figure(&mut self, id: u32) {
        self.edits.hidden.push(id);
    }

    pub fn set_label(&mut self, id: u32, text: &str) {
        self.edits.labels.push((id, text.to_string()));
    }

    pub fn set_heading(&mut self, id: u32, level: u8) {
        self.edits.headings.push((id, level));
    }

    /// Declare PDF/UA in the file if every machine check passes (`true`), or never (`false`).
    /// Without a call the file keeps the declaration it came with.
    pub fn set_declare(&mut self, if_passing: bool) {
        self.edits.declare = if if_passing {
            Declare::IfPassing
        } else {
            Declare::Never
        };
    }

    /// The finished file. Empty when the PDF could not be repaired.
    pub fn save(&mut self) -> Vec<u8> {
        if self.pdf.is_empty() {
            return Vec::new();
        }
        match assist::apply(&self.pdf, &self.edits) {
            Ok(a) => {
                self.report = format!(
                    "{{\"declared\":{},\"report\":{}}}",
                    a.declared,
                    format_report_json(&a.report)
                );
                a.pdf
            }
            Err(e) => {
                self.report = format!("{{\"error\":\"{}\"}}", json_escape(&e.to_string()));
                Vec::new()
            }
        }
    }

    /// The check of the file the last `save` returned, as JSON.
    pub fn saved_report(&self) -> String {
        self.report.clone()
    }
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

//! `pagetree check`, `pagetree fix`, `pagetree batch`, `pagetree batch-check`, and `pagetree licence`.

mod licence;

use pagetree_core::ir::{Options, Profile};
use pagetree_core::report::{Severity, ValidationReport};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use std::time::Instant;

fn usage() -> ! {
    eprintln!(
        "pagetree {}\n\nusage:\n  pagetree check <in.pdf> [--ua2|--profile ua1|ua2] [--json|--sarif]\n  pagetree fix <in.pdf> -o <out.pdf> [--ua2|--profile ua1|ua2] [--json] [--rebuild]\n  pagetree batch <in_dir> -o <out_dir> [--ua2|--profile ua1|ua2] [--rebuild] [--jobs N] [--json]\n  pagetree batch-check <in_dir> [--ua2|--profile ua1|ua2] [--jobs N] [--json|--sarif]\n  pagetree licence verify <key> [--json]\n",
        env!("CARGO_PKG_VERSION")
    );
    std::process::exit(2)
}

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

fn sarif_level(sev: Severity) -> &'static str {
    match sev {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Info => "note",
    }
}

/// Render one or more `(uri, report)` pairs as SARIF 2.1.0 JSON for CI / GitHub Code Scanning.
fn format_sarif(entries: &[(String, ValidationReport)]) -> String {
    let mut results = Vec::new();
    for (uri, report) in entries {
        for f in &report.findings {
            let clause = f.clause.unwrap_or("");
            let msg = if clause.is_empty() {
                f.message.clone()
            } else {
                format!("[{clause}] {}", f.message)
            };
            let page_prop = match f.page {
                Some(p) => format!(",\"page\":{}", p + 1),
                None => String::new(),
            };
            results.push(format!(
                "{{\"ruleId\":\"{}\",\"level\":\"{}\",\"message\":{{\"text\":\"{}\"}},\"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\"uri\":\"{}\"}}}}}}],\"properties\":{{\"profile\":\"{}\",\"fixable\":{}{}}}}}",
                json_escape(f.rule.0),
                sarif_level(f.severity),
                json_escape(&msg),
                json_escape(uri),
                report.profile.name(),
                f.fixable,
                page_prop,
            ));
        }
    }
    format!(
        "{{\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\"version\":\"2.1.0\",\"runs\":[{{\"tool\":{{\"driver\":{{\"name\":\"Pagetree\",\"version\":\"{}\",\"informationUri\":\"https://pagetree.dev\"}}}},\"results\":[{}]}}]}}",
        env!("CARGO_PKG_VERSION"),
        results.join(",")
    )
}

fn print_report(uri: &str, r: &ValidationReport, json: bool, sarif: bool) {
    if sarif {
        println!("{}", format_sarif(&[(uri.to_string(), r.clone())]));
    } else if json {
        let items: Vec<String> = r
            .findings
            .iter()
            .map(|f| {
                format!(
                    "{{\"rule\":\"{}\",\"severity\":\"{:?}\",\"clause\":\"{}\",\"message\":\"{}\",\"fixable\":{}}}",
                    f.rule.0,
                    f.severity,
                    json_escape(f.clause.unwrap_or("")),
                    json_escape(&f.message),
                    f.fixable
                )
            })
            .collect();
        println!(
            "{{\"profile\":\"{}\",\"passed\":{},\"errors\":{},\"warnings\":{},\"pages\":{},\"findings\":[{}]}}",
            r.profile.name(),
            r.passed(),
            r.stats.errors,
            r.stats.warnings,
            r.stats.pages,
            items.join(",")
        );
    } else {
        println!(
            "{}: {} ({} errors, {} warnings, {} pages)",
            r.profile.name(),
            if r.passed() { "PASS" } else { "FAIL" },
            r.stats.errors,
            r.stats.warnings,
            r.stats.pages
        );
        for f in &r.findings {
            println!(
                "  {:?} {} [{}] {}",
                f.severity,
                f.rule.0,
                f.clause.unwrap_or(""),
                f.message
            );
        }
    }
}

fn collect_pdfs(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out)?;
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
            {
                out.push(path);
            }
        }
        Ok(())
    }
    walk(dir, &mut out)?;
    out.sort();
    Ok(out)
}

struct BatchItem {
    pages: u32,
    after_errors: u32,
}

fn run_batch(in_dir: &Path, out_dir: &Path, opts: &Options, jobs: usize, json: bool) -> ExitCode {
    let files = match collect_pdfs(in_dir) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("cannot list {}: {e}", in_dir.display());
            return ExitCode::from(2);
        }
    };
    if let Err(e) = std::fs::create_dir_all(out_dir) {
        eprintln!("cannot create {}: {e}", out_dir.display());
        return ExitCode::from(2);
    }
    let start = Instant::now();
    let workers = jobs.max(1).min(files.len().max(1));
    let next_idx = Mutex::new(0usize);
    let results: Mutex<Vec<(String, Result<BatchItem, String>)>> =
        Mutex::new(Vec::with_capacity(files.len()));

    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let idx = {
                        let mut guard = next_idx.lock().unwrap();
                        let cur = *guard;
                        if cur >= files.len() {
                            break;
                        }
                        *guard += 1;
                        cur
                    };
                    let src = &files[idx];
                    let rel = src.strip_prefix(in_dir).unwrap_or(src);
                    let dst = out_dir.join(rel);
                    let label = rel.display().to_string();
                    let outcome = (|| -> Result<BatchItem, String> {
                        if let Some(parent) = dst.parent() {
                            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                        }
                        let bytes = std::fs::read(src).map_err(|e| e.to_string())?;
                        let fix =
                            pagetree_pipeline::fix(&bytes, opts).map_err(|e| e.to_string())?;
                        std::fs::write(&dst, &fix.pdf).map_err(|e| e.to_string())?;
                        Ok(BatchItem {
                            pages: fix.stats.pages,
                            after_errors: fix.after.stats.errors,
                        })
                    })();
                    results.lock().unwrap().push((label, outcome));
                }
            });
        }
    });

    let elapsed = start.elapsed();
    let mut rows = results.into_inner().unwrap();
    rows.sort_by(|a, b| a.0.cmp(&b.0));

    let mut ok = 0usize;
    let mut err = 0usize;
    let mut passed_after = 0usize;
    let mut total_pages = 0u64;
    for (label, res) in &rows {
        match res {
            Ok(item) => {
                ok += 1;
                total_pages += u64::from(item.pages);
                if item.after_errors == 0 {
                    passed_after += 1;
                }
            }
            Err(e) => {
                err += 1;
                if !json {
                    eprintln!("ERROR {label}: {e}");
                }
            }
        }
    }
    let secs = elapsed.as_secs_f64().max(0.0001);
    let pages_per_sec = total_pages as f64 / secs;
    if json {
        println!(
            "{{\"profile\":\"{}\",\"files\":{},\"ok\":{},\"errors\":{},\"passed_after\":{},\"pages\":{},\"duration_ms\":{},\"pages_per_sec\":{:.2}}}",
            opts.profile.name(),
            files.len(),
            ok,
            err,
            passed_after,
            total_pages,
            elapsed.as_millis(),
            pages_per_sec
        );
    } else {
        println!(
            "batch {}: {}/{} ok ({} pass after, {} errors), {} pages in {:.2}s ({:.1} pages/s)",
            opts.profile.name(),
            ok,
            files.len(),
            passed_after,
            err,
            total_pages,
            secs,
            pages_per_sec
        );
    }
    if err == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn run_batch_check(
    in_dir: &Path,
    opts: &Options,
    jobs: usize,
    json: bool,
    sarif: bool,
) -> ExitCode {
    let files = match collect_pdfs(in_dir) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("cannot list {}: {e}", in_dir.display());
            return ExitCode::from(2);
        }
    };
    let start = Instant::now();
    let workers = jobs.max(1).min(files.len().max(1));
    let next_idx = Mutex::new(0usize);
    let reports: Mutex<Vec<(String, Result<ValidationReport, String>)>> =
        Mutex::new(Vec::with_capacity(files.len()));

    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let idx = {
                        let mut guard = next_idx.lock().unwrap();
                        let cur = *guard;
                        if cur >= files.len() {
                            break;
                        }
                        *guard += 1;
                        cur
                    };
                    let src = &files[idx];
                    let rel = src.strip_prefix(in_dir).unwrap_or(src);
                    let label = rel.display().to_string();
                    let outcome = std::fs::read(src).map_err(|e| e.to_string()).and_then(|b| {
                        pagetree_pipeline::check(&b, opts).map_err(|e| e.to_string())
                    });
                    reports.lock().unwrap().push((label, outcome));
                }
            });
        }
    });

    let elapsed = start.elapsed();
    let mut rows = reports.into_inner().unwrap();
    rows.sort_by(|a, b| a.0.cmp(&b.0));

    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut parse_err = 0usize;
    let mut total_pages = 0u64;
    let mut sarif_entries = Vec::new();
    for (label, res) in rows {
        match res {
            Ok(rep) => {
                total_pages += u64::from(rep.stats.pages);
                if rep.passed() {
                    passed += 1;
                } else {
                    failed += 1;
                }
                sarif_entries.push((label, rep));
            }
            Err(e) => {
                parse_err += 1;
                if !json && !sarif {
                    eprintln!("ERROR {label}: {e}");
                }
            }
        }
    }
    let secs = elapsed.as_secs_f64().max(0.0001);
    if sarif {
        println!("{}", format_sarif(&sarif_entries));
    } else if json {
        println!(
            "{{\"profile\":\"{}\",\"files\":{},\"passed\":{},\"failed\":{},\"errors\":{},\"pages\":{},\"duration_ms\":{},\"pages_per_sec\":{:.2}}}",
            opts.profile.name(),
            files.len(),
            passed,
            failed,
            parse_err,
            total_pages,
            elapsed.as_millis(),
            total_pages as f64 / secs
        );
    } else {
        println!(
            "batch-check {}: {} passed, {} failed, {} errors ({} pages in {:.2}s, {:.1} pages/s)",
            opts.profile.name(),
            passed,
            failed,
            parse_err,
            total_pages,
            secs,
            total_pages as f64 / secs
        );
    }
    if failed == 0 && parse_err == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn parse_profile(s: &str) -> Option<Profile> {
    match s.to_ascii_lowercase().as_str() {
        "ua1" | "pdf/ua-1" | "1" => Some(Profile::Ua1),
        "ua2" | "pdf/ua-2" | "2" => Some(Profile::Ua2),
        _ => None,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let cmd = args[0].clone();
    if cmd == "version" || cmd == "--version" {
        println!("pagetree {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if cmd == "licence" {
        if args.get(1).map(String::as_str) != Some("verify") {
            usage();
        }
        let mut key_arg: Option<String> = None;
        let mut json = false;
        for arg in &args[2..] {
            if arg == "--json" {
                json = true;
            } else {
                key_arg = Some(arg.clone());
            }
        }
        let Some(key_str) = key_arg else { usage() };
        return match licence::verify(&key_str) {
            Ok(info) => {
                if json {
                    println!(
                        "{{\"valid\":true,\"kind\":\"{}\",\"id\":\"{}\",\"email\":\"{}\",\"iat\":{}}}",
                        json_escape(&info.kind),
                        json_escape(&info.id),
                        json_escape(&info.email_masked),
                        info.iat
                    );
                } else {
                    println!(
                        "VALID Pagetree {} licence (id={}, issued={})",
                        info.kind, info.id, info.iat
                    );
                }
                ExitCode::SUCCESS
            }
            Err(reason) => {
                if json {
                    println!(
                        "{{\"valid\":false,\"reason\":\"{}\"}}",
                        json_escape(&reason)
                    );
                } else {
                    eprintln!("INVALID licence: {reason}");
                }
                ExitCode::from(1)
            }
        };
    }
    let mut input = None;
    let mut output = None;
    let mut profile = Profile::Ua1;
    let mut json = false;
    let mut sarif = false;
    let mut rebuild = false;
    let mut jobs: usize = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                i += 1;
                output = args.get(i).cloned();
            }
            "--ua2" => profile = Profile::Ua2,
            "--profile" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| parse_profile(s)) else {
                    usage();
                };
                profile = val;
            }
            "--jobs" | "-j" => {
                i += 1;
                jobs = args
                    .get(i)
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(jobs);
            }
            "--json" => json = true,
            "--sarif" => sarif = true,
            "--rebuild" => rebuild = true,
            other => input = Some(other.to_string()),
        }
        i += 1;
    }
    let Some(input) = input else { usage() };
    let opts = Options {
        profile,
        rebuild_existing_structure: rebuild,
        ..Default::default()
    };

    if cmd == "batch" {
        let Some(output) = output else { usage() };
        return run_batch(Path::new(&input), Path::new(&output), &opts, jobs, json);
    }
    if cmd == "batch-check" {
        return run_batch_check(Path::new(&input), &opts, jobs, json, sarif);
    }

    let bytes = match std::fs::read(&input) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read {input}: {e}");
            return ExitCode::from(2);
        }
    };
    match cmd.as_str() {
        "check" => match pagetree_pipeline::check(&bytes, &opts) {
            Ok(report) => {
                print_report(&input, &report, json, sarif);
                if report.stats.errors == 0 {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                }
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(2)
            }
        },
        "fix" => {
            let Some(output) = output else { usage() };
            match pagetree_pipeline::fix(&bytes, &opts) {
                Ok(fix) => {
                    if let Err(e) = std::fs::write(&output, &fix.pdf) {
                        eprintln!("cannot write {output}: {e}");
                        return ExitCode::from(2);
                    }
                    if !json {
                        print_report(&input, &fix.before, false, false);
                        println!(
                            "fixed {} pages: {} headings, {} runs -> {}",
                            fix.stats.pages, fix.stats.headings, fix.stats.runs, output
                        );
                        print_report(&output, &fix.after, false, false);
                    } else {
                        println!(
                            "{{\"output\":\"{}\",\"before\":{{\"errors\":{},\"warnings\":{}}},\"after\":{{\"errors\":{},\"warnings\":{}}},\"headings\":{},\"runs\":{}}}",
                            json_escape(&output),
                            fix.before.stats.errors,
                            fix.before.stats.warnings,
                            fix.after.stats.errors,
                            fix.after.stats.warnings,
                            fix.stats.headings,
                            fix.stats.runs
                        );
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(2)
                }
            }
        }
        _ => usage(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pagetree_core::report::{Finding, ReportStats, RuleId};

    #[test]
    fn formats_valid_sarif_envelope() {
        let rep = ValidationReport {
            profile: Profile::Ua1,
            findings: vec![Finding {
                rule: RuleId("ua-marked"),
                severity: Severity::Error,
                clause: Some("ISO 14289-1 7.1"),
                message: "catalog has no /MarkInfo".to_string(),
                page: Some(0),
                object: None,
                bbox: None,
                fixable: true,
            }],
            stats: ReportStats {
                pages: 1,
                errors: 1,
                warnings: 0,
                infos: 0,
                checks_run: 1,
                duration_ms: 1,
            },
        };
        let sarif = format_sarif(&[("sample.pdf".to_string(), rep)]);
        assert!(sarif.contains("\"version\":\"2.1.0\""));
        assert!(sarif.contains("\"ruleId\":\"ua-marked\""));
        assert!(sarif.contains("\"uri\":\"sample.pdf\""));
        assert!(sarif.contains("\"page\":1"));
    }

    #[test]
    fn parses_profile_flags() {
        assert_eq!(parse_profile("ua1"), Some(Profile::Ua1));
        assert_eq!(parse_profile("UA2"), Some(Profile::Ua2));
        assert_eq!(parse_profile("pdf/ua-2"), Some(Profile::Ua2));
        assert_eq!(parse_profile("invalid"), None);
    }
}

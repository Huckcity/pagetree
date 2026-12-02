//! `pagetree check` and `pagetree fix`.

use pagetree_core::ir::{Options, Profile};
use pagetree_core::report::{Severity, ValidationReport};
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!(
        "pagetree {}\n\nusage:\n  pagetree check <in.pdf> [--ua2] [--json]\n  pagetree fix <in.pdf> -o <out.pdf> [--ua2] [--json] [--rebuild]\n",
        env!("CARGO_PKG_VERSION")
    );
    std::process::exit(2)
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ")
}

fn print_report(r: &ValidationReport, json: bool) {
    if json {
        let items: Vec<String> = r
            .findings
            .iter()
            .map(|f| {
                format!(
                    "{{\"rule\":\"{}\",\"severity\":\"{:?}\",\"message\":\"{}\",\"fixable\":{}}}",
                    f.rule.0,
                    f.severity,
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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let cmd = args[0].clone();
    let mut input = None;
    let mut output = None;
    let mut ua2 = false;
    let mut json = false;
    let mut rebuild = false;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                i += 1;
                output = args.get(i).cloned();
            }
            "--ua2" => ua2 = true,
            "--json" => json = true,
            "--rebuild" => rebuild = true,
            other => input = Some(other.to_string()),
        }
        i += 1;
    }
    let Some(input) = input else { usage() };
    let bytes = match std::fs::read(&input) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read {input}: {e}");
            return ExitCode::from(2);
        }
    };
    let opts = Options {
        profile: if ua2 { Profile::Ua2 } else { Profile::Ua1 },
        rebuild_existing_structure: rebuild,
        ..Default::default()
    };
    match cmd.as_str() {
        "check" => match pagetree_pipeline::check(&bytes, &opts) {
            Ok(report) => {
                print_report(&report, json);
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
                        print_report(&fix.before, false);
                        println!(
                            "fixed {} pages: {} headings, {} runs -> {}",
                            fix.stats.pages, fix.stats.headings, fix.stats.runs, output
                        );
                        print_report(&fix.after, false);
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
        "version" | "--version" => {
            println!("pagetree {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}

// Keep Severity in scope for Debug formatting above.
#[allow(dead_code)]
fn _unused(_: Severity) {}

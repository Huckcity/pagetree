# Workstreams

Owner rule: one agent per directory; that agent owns the directory, its tests and its judge
row. It does not edit `crates/core`, `bench/`, `docs/` (except its own row here) or another
stream's directory.

Last judged: from `bench/scoreboard --full` run from a fresh clone on 2026-12-03 (commit `ea2a62e`,
416 unique docs: 376 real-tagged incl. 152 strict UA-1, 20 fixtures, 20 synthetic; 297 UA-1 and
138 UA-2 checker files). The orchestrator fills these from a full scoreboard run, never from an
agent's report.

| Stream | Owns | Current work | Last judged |
|---|---|---|---|
| **WS0 orchestrator** | `crates/core`, `crates/pipeline`, `crates/bench-tools`, `bench/`, `docs/`, `fuzz/`, integration | Checkpoint 6 complete: Wave 3 merged (`alttext`, `wasm`, batch/SARIF CLI, UA-2 verify+authoring, layout/CTM, 5 fuzz targets) and fresh-clone verified | J1 regress 0, VP errors 0, J3 1.000000, J4 100%, J6 100% (416/416); fuzz 2.34M runs, 0 crashes |
| **WS1 pdfobj** | `crates/pdfobj` | Wave 3/4 merged (`11e3af0`, `ea2a62e`, `22944c6`): CJK CFF FD recovery, PDF/UA-2 authoring & namespaces, Figure MCID/`/BBox`, Popup exclusion, PUA FormXObj ActualText | J6 100% (416/416), J8 rebuilt real UA-1 PASS **100.0% (376/376)**; UA-2 synth 20/20, real-35 **35/35 (100%)** |
| **WS2 pdftext/layout** | `crates/pdftext`, `crates/layout` | Wave 3 merged (`b2d2d66`): `page_crop_box`, `analyze_page` crop/bleed artifacting, real CTM `extract_images`, tight 2-col gutters & sidebar ordering, bold subheadings | J5 100%/100% (N=20), J8 strict 41.0% (N=152), real-tagged 38.6% (N=376), universities 40.8% |
| **WS3 structgen** | `crates/structgen` | Wave 3 merged (`b2d2d66`): artifact-excluded page bounds, symmetric-indent `BlockQuote` | J8 fixtures **88.8% / 78.9% exact (N=19)**, rebuilt all UA-1 PASS **100.0% (395/395)** |
| **WS4 forms** | `crates/forms` | Wave 2 landed (`e02707d`, `ebeab7d`): `FormEngine` + nearby-label `/TU` tooltip inference wired into `pipeline` | 0 form-clause failures on 376 rebuilt real docs |
| **WS5 verify** | `crates/verify` | Wave 3 merged (`582a0aa`, `48574e8`, `eeec42d`): full ISO 14289-1 & ISO 14289-2:2024 validators, wasm32 portability, deterministic `fuzz_stress` | J1 UA-1 **100.0% (297/297; FP=0, FN=0)**; J2 UA-2 **100.0% (138/138; FP=0, FN=0)** |
| **WS6 surfaces** | `crates/cli`, `crates/wasm`, `crates/api` | Wave 4 live: CLI + Ed25519 `licence verify`, GitHub Action (`action.yml`), `crates/wasm` (384 KB gzip), `crates/api` live on Fly (`https://api.pagetree.dev`) | CLI 418 p/s (1c), 410 p/s (8c 10k p), 282 MB RSS (2000p); API 12/12 tests, p95 9.94 ms/p |
| **WS7 alttext** | `crates/alttext` | Wave 3 landed (`4327dc2`, `04beddf`): decorative/logo/background vs Figure classifier + adjacent caption `/Alt` wired into `pipeline` | 3 unit + 1 pipeline integration tests green; 376/376 rebuilt real docs pass veraPDF UA-1 |
| **WS8 app** | `web/`, `site/` | Wave 4 live at `https://pagetree.dev` (Cloudflare Worker, WASM checker, docs/reproduce/migrate/legal, live Stripe + Ed25519 `PGT1` keys) | 8/8 Worker tests, 0 copy-lint findings, 23/23 WCAG pass, sandbox 4242 E2E + live WASM PASS |

## Wave plan

- **Wave 0 (orchestrator, foreground):** workspace + CI; install and script every judge; corpus
  fetch; scoreboard; walking skeleton scored end to end. Ended at checkpoint 3.
- **Wave 1:** WS1, WS2, WS3, WS5 — engines on the skeleton. Ended at checkpoint 4.
- **Wave 2:** Reproducibility + full-set scoreboard + 5 new diverse publishers (376 real-tagged
  total); WS5 (`verify` → 100% UA-1 agreement), WS1/WS4 (`pdfobj` + `forms`), WS2/WS3 (`pdftext`
  + `layout` + `structgen`). Ended at checkpoint 5.
- **Wave 3:** CJK CFF fix (376/376 = 100% rebuilt real UA-1), full ISO 14289-2 (`J2`) checker
  (138/138 = 100%) and UA-2 authoring, J8 fixtures (88.8%) + crop-box/2-col/CTM images,
  `crates/alttext`, `crates/cli` batch + SARIF 2.1.0, `crates/wasm` (381 KB gzip), and 5
  `cargo-fuzz` parser targets (2.34M runs, 0 crashes). Ended at checkpoint 6.
- **Wave 4 (next):** 1 h/parser fuzz soak, final 2 real UA-2 remediation fixes, `crates/api`,
  Ed25519 licence + Stripe sandbox, GitHub Action, and `app/` web checker/UI.

## Machine budget

- **At most 3 agents compiling at once**; each gets its own git worktree, `CARGO_TARGET_DIR`, and
  `CARGO_BUILD_JOBS=4`.
- Long judges run under `nice -n 10`, in batches, not around the clock.
- Delete worktree target dirs after merge; disk fills at this size.

## Contract changes

| Date | Version | Change | Components affected |
|---|---|---|---|
| 2026-12-02 | 1 | Initial contracts | all |
| 2026-12-02 | 2 | `TextRun.source_index`: MCID must follow content order, not reading order | pdftext, structgen, pdfobj |
| 2026-12-02 | 3 | `TextRun.source_count`: one MCID per coalesced run, not per text op | pdftext, pdfobj, pipeline |

## Wave 3 log (2026-12-02 – 2026-12-03)

- `8e318b3`: added J2 (PDF/UA-2) checker agreement row to `bench/scoreboard`.
- `4327dc2`: added `crates/alttext` (`C5`) and upgraded `crates/cli` (`C9`: `batch`, `batch-check`,
  `--sarif`, `--profile ua1|ua2`).
- `11e3af0` / `73c7ff0` / `f91f610`: fixed CJK `CIDFontType0C` FDArray Private-DICT offset recovery
  (`f192c74489cdf84b.pdf` now passes `verapdf -f ua1`), added PDF/UA-2 authoring and Figure MCID
  support in `crates/pdfobj`, wired UA-2 profile in `crates/pipeline`.
- `582a0aa` / `6efd605`: implemented full ISO 14289-2:2024 validator in `crates/verify` (**138/138
  = 100.0%, FP=0, FN=0** on `PDF_UA-2`, holding **297/297 = 100.0%** on `PDF_UA-1`).
- `48574e8`: added `crates/wasm` (`C10`, 381 KB gzipped) with wasm32 `Instant`/`SystemTime` guards
  and native UA-1/UA-2 parity tests.
- `eeec42d`: added 5 `cargo-fuzz` targets under `fuzz/` (`fuzz_lexer_xref`, `fuzz_content`,
  `fuzz_fonts_cmaps`, `fuzz_xmp`, `fuzz_forms`) and `crates/verify/tests/fuzz_stress.rs`; 2.34M
  libFuzzer runs, 0 crashes.
- `b2d2d66` / `8c8e6bf`: `page_crop_box`, CTM `extract_images`, crop/bleed artifacting, tight
  academic 2-column gutter/sidebar ordering, short-page median, bold subheadings, `BlockQuote`
  detection (J8 fixtures **78.2% -> 88.8%**, universities **37.0% -> 40.8%**).
- `04beddf` / `ea2a62e`: wired `alttext`, CTM images, and `page_crop_box` into `crates/pipeline`;
  added PDF 2.0 `BlockQuote -> P` namespace mapping, PUA `/ActualText`, and raw `/Contents`/`/Alt`
  byte sync (UA-2 synthetic 20/20, real-35 33/35).
- Checkpoint 6 full-set scoreboard run from a fresh clone (`ea2a62e`): see `docs/SCOREBOARD.md`.

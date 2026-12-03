# Status

Updated: 2026-12-03. Resume point: **checkpoint 6 — Wave 3 complete and verified from a fresh
clone: 100.0% rebuilt real UA-1 pass (376/376), 100.0% UA-1 and UA-2 checker agreement
(297/297 and 138/138), J8 fixtures at 88.8%, `alttext`, `wasm`, batch/SARIF CLI, and 5
cargo-fuzz parser targets landed.**

## What works

- Contract v3 (`crates/core`): one MCID per coalesced text run.
- Reproducible bench & corpora: `bench/install-tools.sh` (veraPDF 1.30.4 + Python venv with
  `pypdfium2`, `pikepdf`, `pillow`, `numpy`), committed manifests in `bench/manifests/`
  (`real-tagged.jsonl`, `real-ua1.jsonl`), `bench/fetch-corpus.sh --strict` (rebuilds all sets
  with SHA-256 verification). Verified end to end from a fresh clone.
- Multi-publisher corpus: **376 real-tagged documents** across 7 publisher groups (`courts.ca.gov`
  194, `ca-partner` 11, `uk-gov.uk` 35, `eu-publications` 35, `us-federal` 35, `universities` 32,
  `corporate-reports` 34) with per-document licence recorded, of which **152 pass veraPDF UA-1 as
  published** (`real-ua1`), plus 20 conformance fixtures and 20 synthetic documents.
- `pdfobj`: parser/writer, structure editing, aspic-derived font repair (`7.21`) including CJK
  `CIDFontType0C` FDArray Private-DICT offset recovery (`f192c74489cdf84b.pdf`), annotation and
  form structure tagging (`7.18`), OCProperties (`7.10`), embedded files (`7.11`), Form XObject +
  balanced `/OC` marked-content stripping (`7.1-2`), Figure MCID + `/BBox` + `/Alt` injection, and
  PDF/UA-2 authoring (PDF 2.0 version, `pdfuaid:rev=2024`, `http://iso.org/pdf2/ssn` namespaces,
  single `Document` root, structure destinations, `/FENote`, `/ListNumbering`, `BlockQuote` -> `P`
  namespace mapping, raw `/Contents`/`/Alt` byte sync, XFA removal).
- `forms` (`crates/forms`): `FormEngine` implementation plus nearby-label `/TU` tooltip inference
  from adjacent page text runs with humanized `/T` fallback.
- `alttext` (`crates/alttext`): `AltTextEngine` implementation classifying decorative rules,
  tiny images, full-page backgrounds, and repeated header/footer logos as `Artifact`, and tagging
  content images as `Figure` with adjacent caption `/Alt` or rule-conformant fallback and CTM
  `/BBox`.
- `pdftext`: CTM (`q`/`Q`/`cm`) + `Tc`/`Tw`/`Tz` tracking, real CTM user-space image bounding
  boxes in `extract_images`, inherited `/CropBox` intersected with `/MediaBox` (`page_crop_box`),
  `TJ` and coalescing word spacing, `/Encoding /Differences` decoding, `bold`/`italic` detection.
- `layout` & `structgen`: out-of-CropBox + printer-proof bleed-slug artifacting, tight academic
  2-column gutter and marginalia sidebar ordering, short-page median fallback, bold subheading
  promotion and prose-heading demotion, symmetric-indent `BlockQuote` detection, document-wide
  heading tier clustering (`7.4.2-1` eliminated), equal-column table rows (`7.2-43` eliminated).
- `verify`: full PDF/UA-1 and PDF/UA-2 (ISO 14289-2:2024) rule engines — **297/297 (100.0%,
  FP=0, FN=0)** on `PDF_UA-1` and **138/138 (100.0%, FP=0, FN=0)** on `PDF_UA-2`.
- `cli` (`crates/cli`): `check`, `fix`, `batch`, `batch-check`, `--profile ua1|ua2` / `--ua2`,
  `--json`, `--sarif` (SARIF 2.1.0), `--jobs N`. Measured throughput: **418.1 pages/s** single-core
  on born-digital synthetic PDFs (budget: 20 pages/s) and **409.6 pages/s** across all 376 real
  documents (10,066 pages in 24.6 s on 8 cores; budget: 1,000 pages <10 min).
- `wasm` (`crates/wasm`): browser WebAssembly checker (`check_pdf(bytes, ua2)`, `version()`)
  sharing `pagetree-verify::validate_bytes` with UA-1/UA-2 parity tests. Bundle size: **1.1 MB
  raw / 381 KB gzipped** (budget: ≤6 MB gzip).
- `fuzz/`: 5 `cargo-fuzz` parser targets (`fuzz_lexer_xref`, `fuzz_content`, `fuzz_fonts_cmaps`,
  `fuzz_xmp`, `fuzz_forms`) plus deterministic `crates/verify/tests/fuzz_stress.rs`. Smoke run
  executed **2,340,504 libFuzzer runs** across all 5 targets with **0 crashes**.

## Numbers (checkpoint 6 full-set scoreboard from fresh clone, commit `ea2a62e`, 2026-12-03)

| Judge | Result | Target | Verdict |
|---|---|---|---|
| J1 pass→fail regressions | 0 (N=416) | 0 | pass |
| J1 veraPDF ERROR results | 0 before / 0 after / 0 rebuilt (N=416) | 0 | pass |
| J1 checker agreement (UA-1) | 297/297 = 100.0% (FP=0, FN=0) | ≥99.5% | pass |
| J2 checker agreement (UA-2) | 138/138 = 100.0% (FP=0, FN=0) | ≥99.0% (M2) | pass |
| J3 render SSIM mean / min | 1.000000 / 1.000000 (N=416) | ≥0.999 / ≥0.995 | pass |
| J4 text fidelity | 100.00% (N=416) | ≥99.9% | pass |
| J6 structural integrity | 416/416 = 100.0% | 100% | pass |
| J1 remediation pass (changed docs) | 20/20 = 100.0% | gate | pass |
| J1 no-harm preserved (tagged) | 376/376 = 100.0% | 100% | pass |
| J8 rebuilt real docs pass veraPDF (UA-1) | 376/376 = 100.0% (err=0) | ≥95% | pass |
| J8 rebuilt all docs pass veraPDF (UA-1) | 395/395 = 100.0% (err=0) | ≥95% | pass |
| J8 fixtures role accuracy / exact | 88.8% / 78.9% (N=19) | ≥80% | pass |
| J8 strict UA-1 role accuracy / exact | 41.0% / 0.7% (N=152) | ≥80% | fail |
| J8 real-tagged role accuracy / exact | 38.6% / 0.5% (N=376) | ≥80% | fail |
| J5 source-truth role F1 / exact | 100.0% / 100.0% (N=20) | ≥85% (M2) | pass |
| J7 end-to-end (remediated docs) | 20/20 = 100.0% | gate | pass |

Additional Wave 3 measurements (commit `ea2a62e`, fresh clone):
- **PDF/UA-2 remediation (`--ua2 --rebuild`, verified by `verapdf -f ua2`)**: 20/20 (100.0%) on
  synthetic; 33/35 (94.3%, 0 ERROR) on stratified real sample (5 per publisher; remaining 2 fails:
  `corporate-reports/31c6677632720b8f.pdf`, `us-federal/11801353ab959ee0.pdf`).
- **WASM checker size**: 390,412 bytes (381 KB) gzipped (≤6 MB budget).
- **Throughput**: 418.1 pages/s (1 core, synthetic); 409.6 pages/s (8 cores, 376 real docs /
  10,066 pages in 24.6 s; 8-worker combined peak RSS 3.01 GB).
- **Fuzzing smoke pass**: 2,340,504 libFuzzer runs across all 5 parser targets, 0 crashes.

### J8 by publisher (N=376)

| Publisher | N | Scored | Role acc | Coverage | Order tau | Exact | Rebuilt PASS | Rebuilt ERROR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ca-partner | 11 | 11 | 33.1% | 50.9% | 0.915 | 0/11 | 11/11 (100.0%) | 0 |
| corporate-reports | 34 | 34 | 33.9% | 64.8% | 0.885 | 0/34 | 34/34 (100.0%) | 0 |
| courts.ca.gov | 194 | 194 | 41.6% | 60.4% | 0.924 | 1/194 | 194/194 (100.0%) | 0 |
| eu-publications | 35 | 35 | 44.6% | 69.5% | 0.933 | 1/35 | 35/35 (100.0%) | 0 |
| uk-gov.uk | 35 | 35 | 42.3% | 69.5% | 0.939 | 0/35 | 35/35 (100.0%) | 0 |
| universities | 32 | 32 | 40.8% | 60.9% | 0.652 | 0/32 | 32/32 (100.0%) | 0 |
| us-federal | 35 | 35 | 16.5% | 44.2% | 0.893 | 0/35 | 35/35 (100.0%) | 0 |

Caveats:
- J8 real-tagged role accuracy is 38.6% (strict UA-1 41.0%) against the 80% M1 gate; under the
  charter M1 cut rule, M1 should ship as a verified PDF/UA-1 and PDF/UA-2 checker plus assisted
  remediation with the measured per-publisher J8 scores and 100.0% (376/376) rebuilt UA-1 pass
  rate stated plainly on the page.
- `universities` document-wide order tau (0.652) is dominated by ~15/32 Elsevier/Lancet journals
  whose publisher StructTree places floating tables and "Research in context" boxes after the final
  page of the article; within-page reading order tau on those articles is 0.85–0.99.
- Charter §7 requires a ≥1 h soak per parser (`fuzz_lexer_xref`, `fuzz_content`, `fuzz_fonts_cmaps`,
  `fuzz_xmp`, `fuzz_forms`) before cutting a public release; only the 15 s/target smoke run (2.34 M
  executions) has been run so far.

## Next three actions

1. **Pre-release hardening:** run the 1 h/parser `cargo-fuzz` soak on all 5 targets, fix the 2
   remaining real PDF/UA-2 remediation edge cases (`31c6677632720b8f.pdf`, `11801353ab959ee0.pdf`)
   and add a full-corpus UA-2 row to `bench/scoreboard`, and measure single-file 2,000-page RSS.
2. **M1/M3 product surfaces (local until approved):** hosted API (`crates/api`), Ed25519 offline
   licence verification + Stripe-sandbox webhook flow, GitHub Action wrapper around `pagetree
   batch-check --sarif`, and the static product/checker web app (`app/`, plain copy per
   `product-identity`) backed by `crates/wasm`.
3. **Release decision (requires Adam):** confirm repo publishing (`Huckcity/pagetree`), domain
   (`pagetree.dev`), and Stripe live/sandbox activation, then cut v0.1.0 with multi-platform
   binaries and reproduction pages.

## Open merges

None; all Wave 3 worktrees (`wt-ua2-verify`, `wt-pdfobj-w3`, `wt-layout-w3`) merged and removed.

## Approvals Adam owes (batch at the end, not now)

- GitHub repo creation / publishing (`Huckcity/pagetree`).
- Domain: **pagetree.dev** (RDAP-free on 2026-12-02) — registration and DNS.
- Live Stripe objects: Pro £249, Team £890, Site £2,490, API £99/mo + £0.01/page.
- Code-signing certificate for Windows/macOS desktop builds (M4).
- Legal review of the product page wording (conformance claims only).

## How to resume

Read `docs/CHARTER.md` §4–5, `docs/CORPUS.md` and this file, run `bench/scoreboard`, then
proceed to pre-release hardening or M1/M3 surfaces. Do not re-plan the pick; it is settled and
reviewed.

# Pagetree

Pagetree validates PDFs against PDF/UA-1 (ISO 14289-1) and PDF/UA-2 (ISO 14289-2:2024), repairs structure trees, fonts, forms, annotations, and metadata, and verifies every remediated file against veraPDF.

Every number in this README comes from a fresh-clone run of `bench/scoreboard --full` against veraPDF 1.30.4 (`docs/SCOREBOARD.md`).

## Measured results (veraPDF 1.30.4, 416 documents across 7 publishers)

| Judge | Result | Target |
|---|---|---|
| PDF/UA-1 checker agreement vs veraPDF (J1) | **100.0%** (297/297; FP=0, FN=0) | ≥99.5% |
| PDF/UA-2 checker agreement vs veraPDF (J2) | **100.0%** (138/138; FP=0, FN=0) | ≥99.0% |
| Pass→fail regressions on tagged inputs (J1) | **0** (N=416) | 0 |
| veraPDF `ERROR` results | **0** before / **0** after / **0** rebuilt (N=416) | 0 |
| Rebuilt real documents passing veraPDF UA-1 (J8) | **100.0%** (376/376 across 7 publishers) | ≥95% |
| Rebuilt real documents passing veraPDF UA-2 (five per publisher plus one link-heavy report) | **100.0%** (36/36; synthetic 20/20) | ≥95% |
| Render SSIM mean / min (J3, pdfium 150 DPI) | **1.000000 / 1.000000** (N=416) | ≥0.999 / ≥0.995 |
| Text fidelity (J4) | **100.00%** (N=416) | ≥99.9% |
| Structural integrity (J6: qpdf, pikepdf, Ghostscript) | **100.0%** (416/416) | 100% |
| Synthetic source-truth structure F1 / exact (J5) | **100.0% / 100.0%** (N=20) | ≥85% |
| Fixture structure role accuracy / exact (J8) | **90.1% / 78.9%** (N=19) | ≥80% |
| Real publisher structure role accuracy (J8, assisted remediation) | **43.3%** strict UA-1 (N=152), **40.8%** real-tagged (N=376) | ≥80% |
| Throughput & memory | **437 pages/s** (1 core, synthetic), **562 pages/s** (8 cores, 10,066 real pages in 17.9 s), **287 MB RSS** on a 2,000-page PDF | 20 p/s, <1.5 GB |
| Browser WebAssembly checker (`crates/wasm`) | **770 KB gzipped** | ≤6 MB |

Semantic remediation on complex real-world layouts is assisted: machine conformance to PDF/UA-1 passes on 376/376 real publications while preserving pixels and text, and human review of complex semantic roles remains advisable. See `docs/SCOREBOARD.md` for the per-publisher breakdown across `courts.ca.gov`, `uk-gov.uk`, `eu-publications`, `us-federal`, `universities`, `corporate-reports`, and `ca-partner`.

## Usage

To repair one file without a terminal, open https://pagetree.dev/repair/. The page runs this engine in the browser, asks for the title, picture descriptions, field labels and heading levels, and saves a repaired copy.

```bash
# Check one PDF against PDF/UA-1 or PDF/UA-2
pagetree check document.pdf
pagetree check document.pdf --ua2 --json
pagetree check document.pdf --sarif > report.sarif

# Remediate an untagged PDF (already-tagged PDFs are left untouched unless --rebuild is passed)
pagetree fix input.pdf -o output.pdf
pagetree fix input.pdf -o output-ua2.pdf --ua2 --rebuild

# Batch folder check (SARIF 2.1.0 for GitHub Code Scanning) and batch remediation
pagetree batch-check ./pdfs --profile ua1 --jobs 8 --sarif > pagetree.sarif
pagetree batch ./pdfs -o ./fixed --profile ua1 --jobs 8 --json

# Verify an offline Ed25519 commercial licence key
pagetree licence verify PGT1.<payload>.<signature>
```

## GitHub Action

```yaml
- uses: Huckcity/pagetree@v0.1.1
  with:
    path: ./pdfs
    profile: ua1
    sarif-output: pagetree.sarif
```

## Reproduce every number

```bash
bash bench/install-tools.sh
cargo build --release -p pagetree-cli -p pagetree-bench
bash bench/fetch-corpus.sh --strict
bench/scoreboard --full --workers 4
```

## Workspace layout

- `crates/core`: frozen IR, reports, traits, and error types.
- `crates/pdfobj`: PDF object model, font repair (ISO 14289-1 7.21), annotations/widgets (7.18), marked content, and PDF/UA-2 authoring.
- `crates/pdftext`: text extraction with CTM/graphics state, CTM image boxes, and inherited CropBox.
- `crates/layout`: column/gutter segmentation, crop-box/bleed artifacting, tables, lists, headings.
- `crates/structgen`: logical structure tree synthesis.
- `crates/forms`: form tooltip inference and widget structure pairing.
- `crates/alttext`: decorative vs figure classification and caption `/Alt` extraction.
- `crates/verify`: native PDF/UA-1 and PDF/UA-2 rule engines.
- `crates/pipeline`: end-to-end check and fix orchestration with the do-no-harm gate.
- `crates/cli`: `pagetree` binary (`check`, `fix`, `batch`, `batch-check`, `licence`).
- `crates/wasm`: WebAssembly checker and repair for the browser (770 KB gzipped).
- `crates/api`: zero-retention HTTP batch API (`pagetree-api`).
- `web/` and `site/`: browser checker and repair page, documentation, legal pages, and Cloudflare Worker.
- `fuzz/`: 5 `cargo-fuzz` targets (`fuzz_lexer_xref`, `fuzz_content`, `fuzz_fonts_cmaps`, `fuzz_xmp`, `fuzz_forms`).

## Licence

GNU Affero General Public License v3 (`LICENSE`). Commercial licences (Pro £249, Team £890, Site £2,490, Hosted API £99/month) are available from ALGD LTD; see `COMMERCIAL.md`.

# Status

Updated: 2026-12-02. Resume point: **checkpoint 5 — reproducibility, full-set scoring, 5 new
diverse publishers, and wave-2 engine work landed and verified from a fresh clone.**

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
- `pdfobj`: parser/writer, structure editing, aspic-derived font repair (`7.21`: embedding,
  ToUnicode completion, stale `/CIDSet`/`/CharSet` cleanup, `.notdef` drop), annotation and form
  structure tagging (`7.18`: `/Widget` → `/Form` OBJR, `/Link` → `/Link` OBJR + `/Contents`,
  other visible annotations → `/Annot` OBJR + `/Contents`, `/TrapNet` hiding, page `/Tabs /S`),
  optional content config repair (`7.10`), embedded files (`7.11`), Form XObject + balanced `/OC`
  marked-content stripping (`7.1-2`).
- `forms` (`crates/forms`): `FormEngine` implementation plus nearby-label `/TU` tooltip inference
  from adjacent page text runs with humanized `/T` fallback.
- `pdftext`: CTM (`q`/`Q`/`cm`) + `Tc`/`Tw`/`Tz` tracking, `TJ` and coalescing word spacing,
  `/Encoding /Differences` decoding, inherited `/Resources`/`/MediaBox`, `bold`/`italic` detection.
- `layout` & `structgen`: document-wide heading tier clustering and strict reading-order level
  clamping (`7.4.2-1` eliminated), equal-column table rows (`7.2-43` eliminated), adaptive
  paragraph/heading/list merging, drop-cap/superscript handling, multi-column gutter detection.
- `verify`: full PDF/UA-1 rule engine — **297/297 (100.0%, FP=0, FN=0)** agreement with veraPDF
  on the entire `veraPDF-corpus/PDF_UA-1` suite (including `7.1`, `7.2`, `7.4.4`, `7.10`, `7.16`,
  `7.18`, `7.20`, `7.21`).
- `pipeline`: no-harm gate (tagged docs untouched unless `--rebuild`), wires `forms`, `pdfobj`
  `repair_document_ua1`, and `verify::validate_bytes`.

## Numbers (checkpoint 5 full-set scoreboard from fresh clone, commit `e3b639b`, 2026-12-02)

| Judge | Result | Target | Verdict |
|---|---|---|---|
| J1 pass→fail regressions | 0 (N=416) | 0 | pass |
| J1 veraPDF ERROR results | 0 before / 0 after / 0 rebuilt (N=416) | 0 | pass |
| J1 checker agreement | 297/297 = 100.0% (FP=0, FN=0) | ≥99.5% | pass |
| J3 render SSIM mean / min | 1.000000 / 1.000000 (N=416) | ≥0.999 / ≥0.995 | pass |
| J4 text fidelity | 100.00% (N=416) | ≥99.9% | pass |
| J6 structural integrity | 416/416 = 100.0% | 100% | pass |
| J1 remediation pass (changed docs) | 20/20 = 100.0% | gate | pass |
| J1 no-harm preserved (tagged) | 376/376 = 100.0% | 100% | pass |
| J8 rebuilt real docs pass veraPDF | 375/376 = 99.7% (err=0) | ≥95% | pass |
| J8 rebuilt all docs pass veraPDF | 394/395 = 99.7% (err=0) | ≥95% | pass |
| J8 strict UA-1 role accuracy / exact | 39.8% / 0.7% (N=152) | ≥80% | fail |
| J8 real-tagged role accuracy / exact | 37.8% / 0.5% (N=376) | ≥80% | fail |
| J8 fixtures role accuracy / exact | 78.2% / 47.4% (N=19) | ≥80% | fail |
| J5 source-truth role F1 / exact | 100.0% / 100.0% (N=20) | ≥85% (M2) | pass |
| J7 end-to-end (remediated docs) | 20/20 = 100.0% | gate | pass |

### J8 by publisher (N=376)

| Publisher | N | Scored | Role acc | Coverage | Order tau | Exact | Rebuilt PASS | Rebuilt ERROR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ca-partner | 11 | 11 | 31.6% | 50.7% | 0.897 | 0/11 | 11/11 (100.0%) | 0 |
| corporate-reports | 34 | 34 | 33.1% | 63.7% | 0.874 | 0/34 | 34/34 (100.0%) | 0 |
| courts.ca.gov | 194 | 194 | 40.8% | 59.5% | 0.916 | 1/194 | 194/194 (100.0%) | 0 |
| eu-publications | 35 | 35 | 46.2% | 68.1% | 0.915 | 1/35 | 35/35 (100.0%) | 0 |
| uk-gov.uk | 35 | 35 | 42.4% | 68.9% | 0.929 | 0/35 | 35/35 (100.0%) | 0 |
| universities | 32 | 32 | 37.0% | 56.5% | 0.668 | 0/32 | 32/32 (100.0%) | 0 |
| us-federal | 35 | 35 | 15.5% | 43.2% | 0.895 | 0/35 | 34/35 (97.1%) | 0 |

Caveats:
- The single remaining rebuilt real veraPDF failure out of 376 is `us-federal/f192c74489cdf84b.pdf`
  (clause `7.21.4.1-1`: unembedded subset CJK Type0 font `NTSPGO+SourceHanSansSC-Bold`).
- J8 real role accuracy is 37.8% (coverage ~60%, order tau ~0.89 across non-academic sets) vs the
  80% M1 gate; the gap is partly genuine layout work (tight 2-column academic papers in
  `universities` at tau 0.668, IRS out-of-CropBox production slugs, bold-only body-size
  subheadings) and partly publisher tagging differences (`TD > P` vs `TD`, all-`/Span` corporate
  PDFs, all-`/Figure` slide handouts, per-glyph `/Span` in CJK IRS manuals).

## Next three actions

1. **Close J8 structure gap (Wave 3a):** filter out-of-CropBox / invisible production slugs
   (`us-federal`), improve tight 2-column + sidebar segmentation (`universities`), refine
   bold-only subheadings and `TD > P` / fixture alignment (pushing fixtures back ≥80% and real
   role accuracy higher), and handle unembedded CJK Type0 fallback (`f192c74489cdf84b.pdf`).
2. **PDF/UA-2 (`J2`) + alt-text crate (`crates/alttext`) + parser fuzzing:** expand `verify` and
   `pdfobj` for PDF/UA-2 (`veraPDF -f ua2`) and run ≥1 h fuzz targets on parsers before public
   release.
3. **M1 surfaces (after approval / M1 gate decision):** WASM checker (`crates/wasm`), CLI batch
   and CI action (`crates/cli`), product page (plain copy per `product-identity`), and Ed25519
   Pro licence proven in the Stripe sandbox (apply charter M1 cut rule if J8 real stays <80%).

## Open merges

None; all Wave 2 worktrees merged and cleaned up.

## Approvals Adam owes (batch at the end, not now)

- Domain: **pagetree.dev** (RDAP-free on 2026-12-02) — registration and DNS.
- Live Stripe objects: Pro £249, Team £890, Site £2,490, API £99/mo + £0.01/page.
- Code-signing certificate for Windows/macOS desktop builds (M4).
- Legal review of the product page wording (conformance claims only).

## How to resume

Read `docs/CHARTER.md` §4–5, `docs/CORPUS.md` and this file, run `bench/scoreboard`, then
continue Wave 3. Do not re-plan the pick; it is settled and reviewed.

# Status

Updated: 2026-12-02. Resume point: **checkpoint 4 — wave 1 merged; final scoreboard run pending
the last layout follow-up (`wave1b-ws2`).**

## What works

- Contract v3 (`crates/core`): one MCID per coalesced text run.
- `pdfobj`/`pdftext`: parser/writer, structure editing, link annotation tagging, `/Lang`
  validation, real font advances, run coalescing across glyph-level `Td`/`Tm` draws.
- `layout`: grid table detection (20/20 on synthetic), column-major reading order, heading
  ranks, list markers.
- `structgen`: tables with TH/TD and Scope/Headers, `L > LI > (Lbl, LBody)`, repeated-header
  artifacts (content-level, pruned by the pipeline).
- `pipeline`: no-harm (a document with a structure tree is left untouched unless `--rebuild`),
  content-level artifacts, per-page artifact sets.
- `verify`: PDF/UA-1 rule expansion — **40/40 on the fixed 40-file sample, 254/297 (85.5%) on
  the whole PDF/UA-1 corpus, 0 false rejects** (ws5 report; re-measured by the scoreboard on its
  own 20 pass + 20 fail sample: 77.5%).
- Judge rig: veraPDF 1.30.4, poppler, Ghostscript, pikepdf/qpdf, PDFium; `bench/scoreboard`
  writes `docs/SCOREBOARD.md` and exits non-zero on any pass→fail regression.
- Corpora: 205 real-tagged documents (California judicial branch) + fixtures + 20 synthetic.
  See `docs/CORPUS.md`; the strict as-published UA-1 set is empty, measured.

## Numbers (latest scoreboard run, 10 docs, 2026-12-02)

| Judge | Result | Target | Verdict |
|---|---|---|---|
| J1 pass→fail regressions | 0 | 0 | pass |
| J1 checker agreement | 31/40 = 77.5% | ≥99.5% | fail |
| J3 render SSIM mean / min | 1.000000 / 1.000000 | ≥0.999 / ≥0.995 | pass |
| J4 text fidelity | 100% | ≥99.9% | pass |
| J6 structural integrity | 10/10 = 100% | 100% | pass |
| J1 remediation pass (changed docs) | 4/4 = 100% | gate | pass |
| J1 no-harm preserved (tagged) | 2/2 = 100% | 100% | pass |
| J5 source-truth role F1 | 100% (4 docs) | ≥85% (M2) | pass |
| J8 fixtures role accuracy / exact | 100% / 100% (2 docs) | ≥80% | pass |
| J8 real-tagged role accuracy / exact | 12.5% / 0% (2 docs) | ≥80% | fail |
| J8 rebuilt docs pass veraPDF | 2/4 = 50% | gate | fail |
| J7 end-to-end (remediated docs) | 4/4 = 100% | gate | pass |

Caveats: the real-tagged sample is two documents; the 12.5% is a layout failure (two-column
prose classified as a table), being fixed in `wave1b-ws2`. The strict as-published corpus is
empty (0 of 103 validated real PDFs pass UA-1), so the strict row is evidence, not a rate.
Nothing here is a release number.

## Next three actions

1. Merge `wave1b-ws2` (prose-table rejection, per-column paragraph merge), rerun the full
   scoreboard on main, and record the J8 real-tagged number.
2. M1 surfaces: WASM checker, product page, Pro licence issued by a Stripe-sandbox webhook;
   tag v0.1.0 only when the gate numbers are met or explicitly cut.
3. Continue J1: fonts (7.21) and annotations (7.18) are the remaining rule families between
   85.5% and 99.5%.

## Open merges

None in git; `wave1b-ws2` is in flight.

## Approvals Adam owes (batch at the end, not now)

- Domain: **pagetree.dev** (RDAP-free on 2026-12-02) — registration and DNS.
- Live Stripe objects: Pro £249, Team £890, Site £2,490, API £99/mo + £0.01/page.
- Code-signing certificate for Windows/macOS desktop builds (M4).
- Legal review of the product page wording (conformance claims only).

## How to resume

Read `docs/CHARTER.md` §4–5, `docs/CORPUS.md` and this file, run `bench/scoreboard`, then
continue the next wave. Do not re-plan the pick; it is settled and reviewed.

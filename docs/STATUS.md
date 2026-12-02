# Status

Updated: 2026-12-02. Resume point: **checkpoint 4 — wave 1 merged and the scoreboard rerun on
main.**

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
- Corpora: 205 real-tagged documents (California judicial branch), of which **74 pass veraPDF
  UA-1 as published** and form the strict set; plus fixtures and 20 synthetic. See
  `docs/CORPUS.md`.

## Numbers (wave-1 scoreboard, 31 docs, 2026-12-02)

| Judge | Result | Target | Verdict |
|---|---|---|---|
| J1 pass→fail regressions | 0 | 0 | pass |
| J1 checker agreement | 31/40 = 77.5% | ≥99.5% | fail |
| J3 render SSIM mean / min | 1.000000 / 1.000000 | ≥0.999 / ≥0.995 | pass |
| J4 text fidelity | 100% | ≥99.9% | pass |
| J6 structural integrity | 10/10 = 100% | 100% | pass |
| J1 remediation pass (changed docs) | 10/10 = 100% | gate | pass |
| J1 no-harm preserved (tagged) | 16/16 = 100% | 100% | pass |
| J5 source-truth role F1 | 100% / 100% (10 docs) | ≥85% (M2) | pass |
| J8 fixtures role accuracy / exact | 87.5% / 75% (4 docs) | ≥80% | pass |
| J8 strict UA-1 role accuracy / exact | 11.6% / 0% (4 docs) | ≥80% | fail |
| J8 real-tagged role accuracy / exact | 6.2% / 0% (4 docs) | ≥80% | fail |
| J8 rebuilt docs pass veraPDF | 6/12 = 50% | gate | fail |
| J7 end-to-end (remediated docs) | 10/10 = 100% | gate | pass |

Caveats: J8 real is the weak row. Publisher tags in the wild are often semantically odd (text
tagged as `Figure`, headings flattened), so rebuilding them "correctly" scores low against
their own tags; the 8-page two-column report reached role_acc 0.74 after the layout fix, while
form-heavy documents remain near zero. The strict set is 74 real as-published UA-1 passes; the
sample of four is not a rate. J1 checker agreement is 77.5% on the scoreboard's 20+20 sample
and 85.5% on the whole corpus. Nothing here is a release number.

## Next three actions

1. J8 real: judge structure as coverage+order against the publisher's tags where roles differ
   legitimately, and add form/annotation preservation (the main cause of near-zero form scores).
2. M1 surfaces: WASM checker, product page, Pro licence issued by a Stripe-sandbox webhook;
   tag v0.1.0 only when the gate numbers are met or explicitly cut.
3. J1: fonts (7.21) and annotations (7.18) are the remaining families between 85.5% and 99.5%.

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

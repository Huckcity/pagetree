# Workstreams

Owner rule: one agent per directory; that agent owns the directory, its tests and its judge
row. It does not edit `crates/core`, `bench/`, `docs/` (except its own row here) or another
stream's directory.

Last judged: from `bench/scoreboard` run 2026-12-02 (12 docs, 5 strip-and-rebuild, sample only).
The orchestrator fills these from a full scoreboard run, never from an agent's report.

| Stream | Owns | Current work | Last judged |
|---|---|---|---|
| **WS0 orchestrator** | `crates/core`, `bench/`, `docs/`, integration | Spine done (checkpoint 3); wave 1 next | J1 83%, J3 1.000, J4 100%, J6 100%, J8 100% (5 docs), J5 39% (4 docs) |
| **WS1 pdfobj/text** | `crates/pdfobj`, `crates/pdftext` | Link annotations, `/Lang` validation, real font advances merged; run coalescing in progress (one MCID per run) | J4 100%, J6 100%; real-doc J8 pending |
| **WS2 layout** | `crates/layout` | Grid tables, column-major order, heading ranks, list markers merged | 20/20 tables, 100% cells, 100% list items (layout-level) |
| **WS3 structgen** | `crates/structgen` | Tables (TH/TD + Scope/Headers), lists (Lbl/LBody), repeated-header artifacts merged | J8 fixtures 100% (5 docs), J5 100% (10 docs) |
| **WS4 forms/metadata** | `crates/forms` | AcroForm labels, tooltips, tab order, XMP, `/Lang`, `/DisplayDocTitle` | — |
| **WS5 verify** | `crates/verify` | Machine-rule expansion in progress (metadata/structure/content/fonts) | J1 agreement 58% before wave |
| **WS6 surfaces** | `crates/cli`, `crates/wasm`, `crates/api` | CLI, CI action, WASM checker, hosted API | — |
| **WS7 alttext** | `crates/alttext` | Figure detection, decorative classification, description pipeline | — |
| **WS8 app** | `app/` | Report UI, structure editor, batch dashboard, billing | — |

## Wave plan

- **Wave 0 (orchestrator, foreground):** workspace + CI; install and script every judge; corpus
  fetch; scoreboard; walking skeleton scored end to end. Ends at checkpoint 3.
- **Wave 1:** WS1, WS2, WS3, WS5, WS4 — engines on the skeleton. Max 5 agents; each gets a
  worktree, `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=4`, its judge command, metric and stop rule.
- **Wave 2:** worst scoreboard row first; add WS7 if figures are the gap.
- **Wave 3:** WS6 + WS8 (surfaces and app) once the engines under them are judged.

## Machine budget

- **At most 3 agents compiling at once** (Batchmark is running 3 on the same desktop); each gets
  its own `CARGO_TARGET_DIR` and `CARGO_BUILD_JOBS=4`.
- Long judges run under `nice -n 10`, in batches, not around the clock.
- Delete worktree target dirs after merge; disk fills at this size.
- WebSearch is shared (~200 calls, ~100/h refill); research stays in the spine, not per agent.

## Contract changes

Propose here with: the type/trait, the change, the components affected, and why the frozen
version cannot work. The orchestrator applies it to `crates/core`, bumps `CONTRACT_VERSION`,
and records the change in this file's log.

| Date | Version | Change | Components affected |
|---|---|---|---|
| 2026-12-02 | 1 | Initial contracts | all |
| 2026-12-02 | 2 | `TextRun.source_index`: MCID must follow content order, not reading order | pdftext, structgen, pdfobj |
| 2026-12-02 | 3 | `TextRun.source_count`: one MCID per coalesced run, not per text op | pdftext, pdfobj, pipeline |

## Wave 1 log (2026-12-02)

- WS1 merged (`a80d09b`): Link annotation tagging (7.18.5), `/Lang` validation, real font
  advances; the two pass→fail fixtures now rebuild to PASS.
- WS3 merged (`7eb7fae`, `7362677`): tables with TH/TD and Scope/Headers, Lbl/LBody lists,
  repeated-header artifacts; synthetic docs pass again after the table attributes landed.
- WS2 merged (`6fb24e5`): grid table detection 20/20, cell text 100%, list items 100%, heading
  levels 100% on 20 synthetic docs.
- Corpus: `real-tagged` 205 real California judicial-branch documents (multi-page forms,
  benchbook material, reports). See `docs/CORPUS.md`; strict UA-1 set is empty and stays a
  separate row.
- WS1b merged (`f6f2ca0`, `a3e3fef`): one MCID per coalesced run; a real 8,690-op page
  becomes 1,383 runs and whole lines are single MCIDs.
- WS5 merged (`3ddb3c5`): PDF/UA-1 rule expansion — 40/40 on the fixed 40-file sample,
  254/297 (85.5%) on the whole PDF/UA-1 corpus, 0 false rejects.
- WS2b merged (`6652d8c`): prose-table rejection and per-column paragraph merge; the 8-page
  real document drops from 489 rebuilt leaves to 62, role accuracy 0.74, order tau 0.99,
  rebuilt file passes veraPDF.
- Final wave scoreboard: see `docs/SCOREBOARD.md`.

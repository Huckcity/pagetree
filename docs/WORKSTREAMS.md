# Workstreams

Owner rule: one agent per directory; that agent owns the directory, its tests and its judge
row. It does not edit `crates/core`, `bench/`, `docs/` (except its own row here) or another
stream's directory.

Last judged: from `bench/scoreboard` run 2026-12-02 (12 docs, 5 strip-and-rebuild, sample only).
The orchestrator fills these from a full scoreboard run, never from an agent's report.

| Stream | Owns | Current work | Last judged |
|---|---|---|---|
| **WS0 orchestrator** | `crates/core`, `bench/`, `docs/`, integration | Spine done (checkpoint 3); wave 1 next | J1 83%, J3 1.000, J4 100%, J6 100%, J8 100% (5 docs), J5 39% (4 docs) |
| **WS1 pdfobj/text** | `crates/pdfobj`, `crates/pdftext` | Vendor done; editing + extraction working. Next: link annotations, `/StructParents` edge cases, font widths | J4 100%, J6 100% |
| **WS2 layout** | `crates/layout` | Crude single-column lines/blocks/headings; tables and columns next | J5 39% |
| **WS3 structgen** | `crates/structgen` | P/H/L per page working; tables, artifacts and Alt next | J8 100% (5 docs) |
| **WS4 forms/metadata** | `crates/forms` | AcroForm labels, tooltips, tab order, XMP, `/Lang`, `/DisplayDocTitle` | — |
| **WS5 verify** | `crates/verify` | 11 native rules; rule coverage must reach veraPDF agreement | J1 agreement 58% |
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

- At most 4–5 agents compiling at once; each gets its own `CARGO_TARGET_DIR` and
  `CARGO_BUILD_JOBS=4`.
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

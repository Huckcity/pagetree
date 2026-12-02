# Status

Updated: 2026-12-02. Resume point: **checkpoint 3 complete — spine done. Wave 1 is next and must
run as parallel workstreams (huge-build §4).**

## What works

- `docs/PICK.md`, `docs/CHARTER.md`, `crates/core` contract v2 (IR, reports, traits).
- Vendored `pdfobj`/`pdftext` from aspic; new structure editing, stripping, text extraction.
- `layout` (single-column lines/blocks/headings), `structgen` (P/H/L per page), `verify`
  (11 native rules), `pipeline` (check/fix), `cli` (`check`, `fix`).
- Judge rig: veraPDF 1.30.4, poppler, Ghostscript, pikepdf/qpdf, PDFium; every judge scripted
  in `bench/judge`; corpora fetched by `bench/fetch-corpus.sh`.
- `bench/scoreboard` writes `docs/SCOREBOARD.md` with history.
- CI: fmt, clippy `-D warnings`, tests on Linux/macOS/Windows.

## Numbers (sample run, 2026-12-02, 12 docs)

| Judge | Result | Target | Verdict |
|---|---|---|---|
| J1 fixed docs pass veraPDF UA-1 | 10/12 = 83.3% | M1 gate | fail |
| J1 checker agreement (6 pass + 6 fail) | 7/12 = 58.3% | ≥99.5% | fail |
| J3 render SSIM mean / min | 1.000000 / 1.000000 | ≥0.999 / ≥0.995 | pass |
| J4 text fidelity | 100% | ≥99.9% | pass |
| J5 synthetic source-truth role F1 | 38.9% (4 docs) | ≥85% (M2) | fail |
| J6 structural integrity | 12/12 = 100% | 100% | pass |
| J8 strip-and-rebuild role accuracy | 100% (5 docs) | ≥80% | pass (small sample) |
| J7 end-to-end | 83.3% | M1 gate | fail |

Caveats: the corpus sample is small and mostly simple; J8's passing set has short structures.
Both J1 failures are the same gap: untagged Link annotations (ISO 14289-1 7.18.5); the `/Lang` decoding fix removed the earlier language failure. J5 is low
because tables, lists and multi-column layout are not implemented yet. Nothing here is a
release number.

## Next three actions

1. **Wave 1** (parallel workstreams, one owner per directory, each with its own worktree and
   `CARGO_TARGET_DIR`): WS1 pdfobj/text (link annotations, `/Lang`, widths), WS2 layout
   (tables, columns, heading ranking), WS3 structgen (tables/TH/TD, lists, artifacts),
   WS5 verify (rule coverage to match veraPDF), WS7 alttext (figure/decoration).
2. Orchestrator: merge each, rerun the full scoreboard on main, keep only non-regressions.
3. Close the M1 gate: J1 ≥99.5% checker agreement, J8 ≥80% exact on single-column, J3/J4/J6
   as above, then tag v0.1.0 and build the surfaces (WASM checker, product page, Pro licence).

## Open merges

None.

## Approvals Adam owes (batch at the end, not now)

- Domain: **pagetree.dev** (RDAP-free on 2026-12-02) — registration and DNS.
- Live Stripe objects: Pro £249, Team £890, Site £2,490, API £99/mo + £0.01/page (sandbox
  first; live only on approval).
- Code-signing certificate for Windows/macOS desktop builds (M4).
- Legal review of the product page wording (conformance claims only).

## How to resume

Read `docs/CHARTER.md` §4–5 and this file, run `bench/scoreboard`, then continue wave 1. Do not
re-plan the pick; it is settled and reviewed. Sub-agents now work: use the `task` tool with one
`git worktree` per workstream.

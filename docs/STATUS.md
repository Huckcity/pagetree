# Status

Updated: 2026-12-02. Resume point: **checkpoint 2 complete; the spine is next**.

## What works

- `docs/PICK.md` — demand (6,908 paid-intent searches/mo), sourced prices, judges J1–J8,
  duplicate check, aspic reuse decision, language choice.
- `docs/CHARTER.md` — components, owners, judges, targets, milestones M1–M4 and gates.
- `crates/core` — contract v1: IR, report model, errors, component traits.
- Workspace compiles (`cargo check --workspace`).

## Numbers

None yet. No judge has run; no performance or conformance number exists. Nothing may be quoted
publicly until `bench/scoreboard` produces it.

## Next three actions

1. Build the spine: workspace members for every component, CI (fmt/clippy/test on three OSes),
   `bench/tools` install scripts (veraPDF, poppler, mupdf, qpdf, pdfcpu), corpus fetch scripts.
2. Write `bench/judge` for J1–J8 and `bench/scoreboard` writing `docs/SCOREBOARD.md` with
   history.
3. Walking skeleton: one real PDF through pdfobj → pdftext → layout → structgen → save, scored
   by J1/J3/J4/J8 end to end. Ends at checkpoint 3.

## Open merges

None.

## Approvals Adam owes (batch at the end, not now)

- Domain: **pagetree.dev** (RDAP-free on 2026-12-02) — registration and DNS.
- Live Stripe objects: Pro £249, Team £890, Site £2,490, API £99/mo + £0.01/page (sandbox
  first; live only on approval).
- Code-signing certificate for the Windows/macOS desktop builds (M4).
- Marketplace accounts if a plugin listing is added (none planned before M4).
- Legal review of the product page wording (conformance claims only, no legal-compliance claim).

## How to resume

Read `docs/CHARTER.md` §4–5 and this file, then run `bench/scoreboard` (or build it if absent)
and continue from "Next three actions". Do not re-plan the pick; it is settled and reviewed.

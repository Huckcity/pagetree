# Workstreams

Owner rule: one agent per directory; that agent owns the directory, its tests and its judge
row. It does not edit `crates/core`, `bench/`, `docs/` (except its own row here) or another
stream's directory.

Last judged: from `bench/scoreboard --full` run from a fresh clone on 2026-12-02 (commit `e3b639b`,
416 unique docs: 376 real-tagged incl. 152 strict UA-1, 20 fixtures, 20 synthetic; 297 checker files).
The orchestrator fills these from a full scoreboard run, never from an agent's report.

| Stream | Owns | Current work | Last judged |
|---|---|---|---|
| **WS0 orchestrator** | `crates/core`, `crates/pipeline`, `crates/bench-tools`, `bench/`, `docs/`, integration | Checkpoint 5 complete: reproducibility, full-set scoreboard, 5 new publishers, wave 2 merged & fresh-clone verified | J1 regress 0, VP errors 0, J3 1.000000, J4 100%, J6 100% (416/416) |
| **WS1 pdfobj** | `crates/pdfobj` | Wave 2 merged (`5485891`, `e3b639b`): aspic font repair (7.21), annotations/widgets (7.18), OC (7.10), embedded files (7.11), Form XObject & OC BDC stack balance (7.1-2) | J6 100% (416/416), J8 rebuilt real veraPDF PASS 99.7% (375/376) |
| **WS2 pdftext/layout** | `crates/pdftext`, `crates/layout` | Wave 2 merged (`6dfd198`): CTM/cm stack, TJ/coalesce spacing, `/Differences`, bold/italic, adaptive paragraphs/columns/tables/lists | J5 100%/100% (N=20), J8 real role acc 37.8% (N=376), strict 39.8% (N=152) |
| **WS3 structgen** | `crates/structgen` | Wave 2 merged (`6dfd198`): doc-wide heading clustering & level clamp (7.4.2-1), equal-column table rows (7.2-43), wrapped lists | J8 rebuilt real veraPDF PASS 99.7% (375/376), fixtures 78.2% (N=19) |
| **WS4 forms** | `crates/forms` | Wave 2 landed (`e02707d`, `ebeab7d`): `FormEngine` + nearby-label `/TU` tooltip inference wired into `pipeline` | 0 form-clause failures on 376 rebuilt real docs |
| **WS5 verify** | `crates/verify` | Wave 2 merged (`eaa7af0`, `3ed8186`): full PDF/UA-1 rule set (7.1, 7.2, 7.4.4, 7.10, 7.16, 7.18, 7.20, 7.21) | J1 checker agreement **100.0% (297/297; FP=0, FN=0)** |
| **WS6 surfaces** | `crates/cli`, `crates/wasm`, `crates/api` | Wave 3: WASM checker, batch CLI, CI action, hosted API | — |
| **WS7 alttext** | `crates/alttext` | Wave 3: figure/decorative classification, description rules | — |
| **WS8 app** | `app/` | Wave 3/4: report UI, structure editor, batch dashboard, billing | — |

## Wave plan

- **Wave 0 (orchestrator, foreground):** workspace + CI; install and script every judge; corpus
  fetch; scoreboard; walking skeleton scored end to end. Ended at checkpoint 3.
- **Wave 1:** WS1, WS2, WS3, WS5 — engines on the skeleton. Ended at checkpoint 4.
- **Wave 2:** Reproducibility + full-set scoreboard + 5 new diverse publishers (376 real-tagged
  total); WS5 (`verify` → 100% agreement), WS1/WS4 (`pdfobj` + `forms` → 7.21/7.18/7.10/7.11/7.1-2),
  WS2/WS3 (`pdftext` + `layout` + `structgen` → 7.4.2-1, 7.2-43, CTM, layout accuracy). Ended at
  checkpoint 5.
- **Wave 3:** Close remaining J8 structure gaps (CropBox slugs, 2-column academic papers, bold
  subheadings, CJK unembedded fallback), PDF/UA-2 (`J2`), `crates/alttext`, parser fuzzing, then
  WS6 surfaces (WASM checker, CLI batch, CI action, product page, sandbox licensing).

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

## Wave 2 log (2026-12-02)

- Reproducibility & scoreboard (`476deb1`, `36cbe36`): committed `bench/install-tools.sh`,
  `bench/fetch-manifests.py`, and `bench/manifests/real-{tagged,ua1}.jsonl`; fixed `verapdf()`
  stdout-only parsing (eliminating false ERRORs from Java CMap warnings), `integrity.py` Latin-1
  decoding, `fetch-corpus.sh` pipefail SIGPIPE and relative-path fixture naming; upgraded
  `bench/scoreboard` for full-set runs, N on every row, dedicated veraPDF ERROR tracking, and
  per-publisher J8.
- Corpus diversity & `crates/forms` (`6580e56`, `e02707d`, `ea97b84`, `94da71a`): added 5 new
  publishers (`uk-gov.uk` 35, `eu-publications` 35, `us-federal` 35, `universities` 32,
  `corporate-reports` 34) with per-document licences (376 real-tagged, 152 strict UA-1); added
  `crates/forms`; fixed `pagetree-bench` `compare` to O(N log N) and `truth` ParentTree null
  indexing + `/Kids`/`MCR`/`/Pg`.
- WS5 merged (`eaa7af0`, `3ed8186`): PDF/UA-1 checker reached **297/297 (100.0%, FP=0, FN=0)**
  agreement with veraPDF on the full PDF/UA-1 corpus.
- WS1/WS4 merged (`5485891`, `ebeab7d`, `e3b639b`): aspic font repair (7.21), Widget/Form/Link/
  Annot tagging + `/Contents` + `/TU` + `/Tabs /S` (7.18), OCProperties (7.10), embedded files
  (7.11), Form XObjects & balanced `/OC` marked-content wrapping (7.1-2).
- WS2/WS3 merged (`6dfd198`): CTM/cm stack, `TJ`/coalesced spacing, `/Differences`, bold/italic,
  adaptive layout, document-wide heading normalization (`7.4.2-1`), equal-column table rows
  (`7.2-43`).
- Checkpoint 5 full-set scoreboard run from a fresh clone: see `docs/SCOREBOARD.md`.

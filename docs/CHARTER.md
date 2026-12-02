# Charter — Pagetree

Status: contract version 1, checkpoint 2. Every number quoted publicly comes from a full
`bench/scoreboard` run of the released build; this document quotes targets, not results.

## 1. Product, buyer and price

**Pagetree repairs PDF accessibility.** It loads a PDF, decides what each piece of the page is
(heading, paragraph, list, table, figure, artifact), rebuilds the logical structure tree and
reading order, repairs forms and metadata, and writes a file that an independent validator
accepts — while the rendered page stays visually identical. It runs as a CLI, a CI action, a
WASM checker in the browser, a batch API and a hosted app.

Buyers: accessibility coordinators and remediation teams in government, universities, courts,
publishers, banks and remediation agencies. They pay today for PDFix (€350–1,000/user/yr),
Accessful (€2.00–2.50/page), CommonLook/axesPDF (quoted) and Adobe's metered Auto-Tag API
(10 Document Transactions/page, no public rate). Sources: `docs/PICK.md` §2.

| Tier | Price | What is included |
|---|---|---|
| Free | £0 | Browser checker (WASM, no upload), `pagetree check` single file, rule-level report |
| Pro | **£249/seat/yr** | `pagetree fix`, unlimited single documents, CLI, offline Ed25519 licence |
| Team | **£890/yr** (5 seats) | Pro + batch folders + CI action + shared presets |
| Site | **£2,490/yr** | Unlimited seats, on-prem binary, SSO-ready admin, priority support |
| API | **£0.01/page**, £99/mo minimum | Hosted remediation API, 50k pages/mo included at Site |

Pricing rationale and sources: `docs/PICK.md` intro and §2. No legal-compliance claim is made
anywhere; the product reports PDF/UA-1/2 conformance and the validator's findings.

## 2. Non-goals

- Not a general PDF editor, converter or PDF/A tool (the estate's aspic covers PDF/A).
- No OCR of image-only PDFs before M4; scanned documents are reported as out of scope until then.
- No legal advice or "ADA/EAA compliant" claim; conformance evidence only.
- No labelling, barcode, GS1, ZPL or traceability work anywhere in the repo.
- No alt-text *quality* claim: quality is unjudged, so marketing claims stop at presence,
  decoration handling and rule conformance.

## 3. Architecture

```
bytes ──► pdfobj (parse/xref/objects/edit) ──► pdftext (runs/fonts/CMaps)
              │                                    │
              │                                    ▼
              │                              layout (blocks, columns, tables, order)
              │                                    │
              │                                    ▼
              ├────────────► structgen (roles, MCIDs, artifacts, Alt)
              │                                    │
              │              alttext ◄─────────────┤
              │              forms   ◄─────────────┤
              ▼                                    ▼
           verify ◄────────────── DocumentEditor (mutations) ──► save
              │
              ▼
       report (JSON + human) ──► cli / wasm / api / app
```

- `crates/core` is the frozen contract (types, traits, errors). Only the orchestrator edits it.
- `pdfobj`/`pdftext` are the vendored aspic subset plus new editing and extraction (PICK §5.1).
- `pipeline` is the only crate that wires the engines; surfaces call the pipeline.
- The external judges never link into the product.

## 4. Components, owners, judges, targets

Judge ids are defined in `docs/PICK.md` §3 (J1–J8).

| # | Component | Owner directory | Judge | Metric | Target | Milestone |
|---|---|---|---|---|---|---|
| C1 | `pdfobj` — object model, xref/object streams, filters, crypt, writer, structure editing | `crates/pdfobj` | J6, J1 | qpdf/mutool/pdfcpu accept; veraPDF parse agreement | 100% accept, 0 crashes | M1 |
| C2 | `pdftext` — content interpreter, fonts/CMaps/ToUnicode, text runs | `crates/pdftext` | J4 | poppler/MuPDF text equality | ≥99.9% pages | M1 |
| C3 | `layout` — blocks, columns, lines, reading order, tables, lists | `crates/layout` | J5, J8 | exact structure match | ≥85% M2, ≥90% M3 | M2 |
| C4 | `structgen` — structure tree, MCID mapping, roles, artifacts | `crates/structgen` | J1, J5, J8 | veraPDF pass + structure F1 | ≥80% exact M1; ≥85% M3 | M1 |
| C5 | `alttext` — figure/decorative classification, descriptions | `crates/alttext` | J1 rules only | rule conformance; quality unjudged | 100% figures have Alt or artifact | M2 |
| C6 | `forms` — AcroForm labels, tooltips, tab order | `crates/forms` | J1 | form clauses pass | 100% on corpus | M2 |
| C7 | `verify` — native rule engine + report | `crates/verify` | J1 | agreement with veraPDF verdicts | ≥99.5% M1; 100% UA1 subset M2 | M1 |
| C8 | `pipeline` — orchestration, before/after, limits | `crates/pipeline` | J7 | end-to-end pass rate | ≥70% M3, ≥85% M4 | M1 |
| C9 | `cli` — check/fix/batch/CI | `crates/cli` | J7 | pages/s, exit codes | 20 pages/s single core | M1 |
| C10 | `wasm` — browser checker | `crates/wasm` | J7 | bundle size, parity with CLI | ≤6 MB gzip, same verdicts | M1 |
| C11 | `api` — hosted batch API | `crates/api` | J7 | p95 latency, isolation | ≤2 s/page p95 | M3 |
| C12 | `app` — hosted UI, editor, billing | `app/` | J7 + UX | task completion, screenshots | all states, desktop+380px | M3/M4 |
| C13 | bench — corpora, judges, scoreboard | `bench/` | all | scoreboard integrity | every row reproducible | M0 |

## 5. Milestones and gates

Each gate is a go/no-go: meet it, or cut the claim and record why in `docs/STATUS.md`. A gate
is never waived by an agent's report; the orchestrator reruns it.

### M0 — contracts (checkpoint 2)
Delivered: PICK, this charter, `crates/core` (contract v1), workstreams, status.
Gate: `cargo check --workspace` green; every component has a trait and an owner.

### M1 — vertical slice, released (end of day 1)
Scope: checker + single-column remediation; CLI, WASM checker, hosted product page; Pro licence
issued by a Stripe-sandbox webhook and verified offline.
Gate:
- J1 ≥99.5% verdict agreement on the veraPDF-corpus UA1 files (checker).
- J3 mean SSIM ≥0.999, no page <0.995 on a 500-document sample.
- J4 ≥99.9% page text equality.
- J8 ≥80% exact structure on the single-column real subset.
- J6 100% accept, 0 crashes.
- One command reproduces every number; v0.1.0 tagged; product page live.
Cut rule: if J8 <80%, ship M1 as checker + "assisted" remediation with the measured pass rate
printed on the page; never round it up.

### M2 — structure depth
Scope: tables, lists, multi-column, forms, metadata, PDF/UA-2; alt-text presence rules.
Gate: J1 100% on the UA1 subset; J2 ≥99%; J5 ≥85%; J8 ≥85% overall and ≥85% on tables; J6 100%;
fuzz 1 h per parser with zero crashes. Release v0.2.0.

### M3 — batch, CI, API, hosted
Scope: batch folders, GitHub Action, hosted accounts and billing, API, per-tenant isolation.
Gate: J7 ≥70%; 1,000 pages <10 min on 8 cores; API p95 ≤2 s/page; security review closed;
tenant-isolation tests green; no document retained by default. Release v0.3.0.

### M4 — application and migration
Scope: desktop app (Tauri), structure editor, before/after, comparison and migration pages,
all tiers live.
Gate: J7 ≥85%; J8 ≥90% table association; every judged claim has a reproduction page; v1.0.0.

## 6. Release train

Every milestone is a tagged, public release with: scoreboard run on the released binary,
changelog, updated numbers on the product page, and binary artefacts (Linux x86-64/aarch64
musl, macOS arm64/x86-64, Windows x86-64). No more than one big build's worth of work stays
unreleased. The free tier ships in every release; the paid tier is gated by Ed25519 keys and,
for the hosted service, Stripe subscriptions proven in the ALGD Tests sandbox.

## 7. Quality bar

- CI on Linux, macOS and Windows: `fmt`, `clippy -D warnings`, tests. No exceptions.
- Fuzz every parser before a public release (cargo-fuzz, ≥1 h each): lexer/xref, content
  streams, fonts/CMaps, XMP, forms.
- Performance budgets checked by the scoreboard: 20 pages/s single core on born-digital text;
  2,000-page file under 1.5 GB RSS; WASM checker ≤6 MB gzip.
- Rendering is a hard post-condition: a remediation that changes pixels fails the build.
- Hosted: auth, rate limits, per-tenant isolation tests, security review, no retention by
  default, signed upload URLs.
- UX: distinctive identity, screenshots at desktop and 380 px, keyboard-only path, empty and
  error states, seeded demo document.
- Docs as a product surface: reference manual, migration guide from Acrobat/PDFix/CommonLook,
  one page per judged claim with the command that reproduces it.

## 8. Risks and mitigations

| Risk | Mitigation |
|---|---|
| veraPDF checks machine conformance, not semantic quality | J5 (synthetic source truth) and J8 (publisher tags on real files) are first-class gates |
| Alt-text quality is unjudged | Not a paid claim; only presence/decoration/rules are marketed |
| PAC is Windows-only, no CLI | Manual cross-check only; never a CI gate |
| veraPDF UA-2 profile still moving | Pin the veraPDF version; record it in every report |
| Corpus licences | Fetch scripts, gitignored corpora; never redistribute |
| AGPL | Public repo + commercial licence, the aspic model; hosted source stays public |
| Machine budget (4–5 compiles, shared desktop) | per-agent `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=4`, `nice -n 10` judges, clean worktrees |
| A run of unjudged features | Every component in §4 has a judge id before code lands |

## 9. Workstream rules

- One owner per directory. A workstream never edits `crates/core`, another component's
  directory, `bench/` or `docs/` outside its own row.
- Contract change: propose in `docs/WORKSTREAMS.md`; the orchestrator applies it in `core`,
  bumps `CONTRACT_VERSION`, and announces it.
- Each agent finishes by updating its row (last judged number) and committing in its worktree.
- The orchestrator merges, reruns the full scoreboard on main, and keeps a merge only if no
  other row regresses. Reported numbers are never trusted.
- Waves, worst row first; surfaces only after the engines under them are judged.

## 10. Decisions

| # | Decision | Why |
|---|---|---|
| D1 | Vendor aspic's object/text layer as `pdfobj`/`pdftext` | Judged on the same veraPDF + poppler stack; parser is not the differentiator (PICK §5.1) |
| D2 | Rust core, WASM checker, TypeScript app | One engine for CLI/WASM/server; byte-level parsing and batch throughput |
| D3 | No Schematron/XPath component | Estate's xmloom already owns it; e-invoicing dropped for that reason |
| D4 | Price £249/£890/£2,490 + £0.01/page | Undercuts PDFix €350 and removes Accessful's per-page meter |
| D5 | Alt-text quality out of paid claims | No independent judge exists for it |

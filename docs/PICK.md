# PICK — Pagetree

**Pagetree is a PDF accessibility remediation platform: it inspects a PDF against PDF/UA-1 and
PDF/UA-2, rebuilds the logical structure (headings, lists, tables, figures, reading order),
repairs forms and metadata, and proves the result with an independent validator — as a CLI, a
CI action, a browser checker and a batch API.**

The category leader it takes on is the paid PDF-remediation tool market: PDFix Desktop
(€350–1,000 per user per year), Accessful (€2.00–2.50 per page), CommonLook PDF and axesPDF
(quoted per seat). Those tools are GUI-first, Windows-heavy, and priced per seat or per page.
Pagetree is a judged engine that runs headless on Linux, in CI, and in a browser, at a flat
seat price below the cheapest specialist incumbent.

Buyers: accessibility coordinators and remediation teams in government, universities, courts,
publishers, banks and remediation agencies — the same buyers already paying PDFix, Accessful,
Allyant/CommonLook and axes4. Free tier: the browser checker and `pagetree check` (single file),
which is how the product gets found.

Pricing rationale: PDFix Pro is €350/user/yr (≈£300) and gates batch to €1,000/user/yr;
Accessful charges €2.00–2.50/page. Pagetree undercuts the specialist seat price and removes the
per-page meter: **Pro £249/seat/yr, Team £890 (5 seats), Site £2,490, API £0.01/page**.
Pro sits ~17% under PDFix Pro (€350 ≈ £300) and Team is £178/seat — the first draft (£199/£790)
was raised because it left no margin for the batch tier PDFix charges €1,000/user/yr for.

Sourcing note: every price and volume below is from the URL printed beside it, read on
2026-12-02. No price is estimated. Where a vendor does not publish a price, it says "quoted".

---

## 1. Demand

Source for all volumes and CPCs: AdCopilot `get_keyword_metrics`, customer `4413055045`,
2026-12-02. Volumes are average monthly searches; CPC is the average cost per click in GBP.

**Method for paid/free intent.** Each keyword is classified by the job the searcher is doing,
not by whether a free tool exists. *Paid intent* = the searcher wants software to check,
repair or batch-produce accessible PDFs at professional scale (a free tier is acquisition
traffic for these people). *Free intent* = the searcher wants a free one-off, a how-to, a
definition, or a validator they will never pay for. Ambiguous terms are discounted by the
percentage shown in the last column, which is the honest part: no term is counted at 100%
unless it names software or a paid service job.

### 1.1 The chosen cluster — PDF accessibility / remediation

| Keyword | Vol/mo | CPC £ | Paid intent | Free intent | Split note |
|---|---:|---:|---:|---:|---|
| pdf accessibility checker | 3,600 | 4.54 | 2,160 | 1,440 | 60/40: checker is a software job; free PAC/PDFix Lite absorb the rest |
| accessible pdf | 1,900 | 7.70 | 760 | 1,140 | 40/60: mostly "what is / how to" |
| tagged pdf | 1,300 | 6.87 | 910 | 390 | 70/30: professionals tagging |
| pdf remediation | 480 | 16.91 | 456 | 24 | 95/5: service/software job |
| pdf ada compliance | 390 | 8.61 | 331 | 59 | 85/15 |
| pdf ua | 1,600 | 4.14 | 800 | 800 | 50/50: standard lookup vs tool |
| wcag pdf | 260 | 6.72 | 130 | 130 | 50/50 |
| screen reader pdf | 320 | 4.80 | 112 | 208 | 35/65: testing, not buying |
| pdfua | 170 | 10.10 | 119 | 51 | 70/30 |
| pdf accessibility software | 170 | 21.52 | 162 | 8 | 95/5 |
| pdf accessibility tool | 140 | 8.22 | 126 | 14 | 90/10 |
| pdf accessibility remediation | 140 | 18.71 | 140 | 0 | 100/0 |
| pdf 508 compliance | 140 | 7.32 | 126 | 14 | 90/10 |
| accessible documents | 140 | 4.31 | 70 | 70 | 50/50 |
| accessibility remediation | 140 | 22.20 | 84 | 56 | 60/40: may be web a11y |
| pdf remediation software | 110 | 18.25 | 110 | 0 | 100/0 |
| pdf ua compliance | 90 | 1.12 | 77 | 13 | 85/15 |
| make pdf accessible | 590 | 6.73 | 88 | 502 | 15/85: DIY/free |
| section 508 compliance software | 40 | 43.68 | 36 | 4 | 90/10 |
| pdf alt text | 40 | n/a | 20 | 20 | 50/50 |
| eaa pdf | 40 | n/a | 20 | 20 | 50/50 |
| pdf tagging software | 30 | 2.90 | 30 | 0 | 100/0 |
| document accessibility software | 30 | n/a | 26 | 4 | 85/15 |
| pdf/ua validator | 20 | 2.80 | 0 | 20 | free veraPDF owns this |
| document remediation software | 10 | 38.75 | 10 | 0 | 100/0 |
| accessible document conversion | 10 | n/a | 5 | 5 | 50/50 |
| **Totals** | **11,900** | | **6,908** | **4,992** | 58% paid / 42% free |

**Bar check.** Platform bar: 2,000 monthly paid-intent searches with CPC ≥ £2 on some.
Result: **6,908 paid intent, 3.5× the bar**; CPC ≥ £2 on 21 of 26 terms, up to £43.68.
Engineering-standards bar (2× = 4,000): **cleared at 6,908** — so the PDF/A adjacency does not
need an exception. Conservative floor (only 95–100% terms): 1,631, which is why the split
above is stated term by term rather than assumed.

### 1.2 Other clusters tested and rejected

| Cluster | Headline terms (vol/mo, CPC £) | Paid intent | Verdict |
|---|---|---:|---|
| E-invoicing / Peppol | e-invoicing software 14,800 @ 6.61; zugferd 18,100 @ 3.60; factur-x 2,400 @ 5.96; peppol access point 1,300 @ 6.65; xrechnung validator 1,600 @ 1.98; peppol validator 880 @ 4.13 | ~16,000 | **Rejected by duplicate check + orchestrator:** UBL/CII validation via XPath/Schematron is the estate's `xmloom` engine; not ≥70% new. |
| Web accessibility | accessibility checker 9,900 @ 4.25; wcag compliance software 20 @ 142.12; ada compliance software 170 @ 43.00; website accessibility audit 720 @ 22.83; accessibility testing tool 1,300 @ 5.09 | ~2,500 | Rejected: crowded overlay/audit market, and axe-core is a free, near-complete judge — no defensible paid engine. |
| Photogrammetry / point cloud | photogrammetry software 6,600 @ 3.83; drone mapping software 1,300 @ 6.49; point cloud software 390 @ 4.97; lidar processing 140 @ 4.84 | ~3,000 | Rejected: free OpenDroneMap/Meshroom/PDAL cover the job; no canonical judged output. |
| Video encoding | video compression software 3,600 @ 1.19; video encoding software 390 @ 0.87; vmaf 1,900 @ n/a | ~1,500 | Rejected: CPC below bar, free ffmpeg/ab-av1. |
| Braille | braille translation software 320 @ 7.62; braille transcription 110 | ~300 | Rejected: below bar; liblouis is free. |
| Building energy | energyplus 18,100 @ 2.26; energy modeling software 480 @ 8.48; part L n/a | ~500 | Rejected: EnergyPlus is free and is the oracle. |
| Music notation | music notation software 14,800 @ 1.65; sibelius alternative 110 @ 0.93 | ~1,000 | Rejected: CPC below bar; MuseScore free. |
| Fire sprinkler / hydraulic | fire sprinkler design software 90 @ 8.36; hydraulic calculation 170 @ 3.24 | ~250 | Rejected: below bar, no scriptable oracle. |
| SCORM / xAPI | scorm compliance 590 @ 24.25; xapi lrs 90 | ~400 | Rejected: below bar. |
| Geospatial ETL | fme alternative 30; geospatial etl 20; cog validator 10 | <100 | Rejected: below bar; GDAL free. |
| Payments files | sepa xml validator 260 @ 5.11; mt940 converter 70 @ 2.56 | ~250 | Rejected: below bar; estate's Tallyrows already covers statements. |
| Transit / GTFS | gtfs validator 590; timetable software 590 @ 5.06; transit scheduling 50 @ 19.83; netex 8,100 @ 0.97 | ~1,000 | Rejected: below 2,000; neTEx is informational. |
| Solar design | solar design software 1,300 @ 4.17; pvsyst 22,200 @ 3.21; helioscope 18,100 @ 3.18 | ~1,900 | Rejected: just under bar, and OpenSolar is free. |
| Localisation | cat tool 18,100 @ 1.63; localization software 1,000 @ 15.65; TMS 720 @ 14.81; TM software 480 @ 13.75 | ~3,300 | Rejected: Weblate/OmegaT free; the value is workflow, not a judged engine. |
| German construction GAEB | gaeb 3,600 @ 3.45 | ~3,600 | Rejected: real market, but German-only buyers and no self-serve English channel; no route to the estate's audience. |
| S1000D / aerospace docs | s1000d 2,400 @ 4.66 | ~2,400 | Rejected: procurement-only buyers, not self-serve. |
| Music metadata / ONIX | ddex 2,400 @ n/a; onix 3.0 70 | ~1,000 | Rejected: below bar, integration-heavy. |
| Cinema / IMF | dcp software 320 @ 2.85 | ~300 | Rejected: below bar; DCP-o-matic free. |

The excluded domain — labelling, barcode, GS1, ZPL, traceability — was never a candidate.

---

## 2. Incumbents, prices and complaints

### 2.1 Paid incumbents

| Product | Published price | Source |
|---|---|---|
| PDFix Desktop Pro | **€350/user/yr** ($599 US) | https://pdfix.net/pricing/desktop/ |
| PDFix Desktop Enterprise (adds batch) | **€1,000/user/yr** | https://pdfix.net/pricing/desktop/ |
| Accessful Start | **€1,950 net for 780 pages (€2.50/page)**, org-wide, API included | https://accessful.de/preise/ |
| Accessful Professional | **€4,950 for 2,200 pages (€2.25/page)** | https://accessful.de/preise/ |
| Accessful Scale | **€9,900 for 4,950 pages (€2.00/page)** | https://accessful.de/preise/ |
| CommonLook PDF (Allyant) | **quoted per seat**, no public price | quoted per https://accessibilityondemand.ai/post/best-pdf-remediation-pricing-calculator-tools (secondary) |
| axesPDF (axes4) | **quoted / online configurator**, no public price | https://www.axes4.com/en/desktop-software/axespdf/buy |
| Adobe Acrobat Pro | general PDF editor with a built-in accessibility checker; seat subscription; price page is JS-rendered so not recorded here | https://www.adobe.com/uk/acrobat/plans.html |

What buyers complain about, and the evidence:

- **Labour, not tooling, is the cost.** PDFix's own page says manual tagging takes 30–60
  minutes per document (https://www.pdfix.net/).
- **Per-page service economics.** Accessful's public price is €2.00–2.50 per page; a 5,000-page
  backlog is €10,000–12,500 before any tooling (https://accessful.de/preise/).
- **Batch is the paywall.** PDFix gates batch processing to the €1,000/user/yr Enterprise tier
  (https://pdfix.net/pricing/desktop/).
- **Windows/GUI lock-in.** PAC 2026 — the free checker the market trusts — is Windows 10/11
  only, .NET, GUI (https://pac.pdf-accessibility.org/en/download). CommonLook and axesPDF are
  desktop-centric; CI use is a bolt-on.
- **Cloud-averse buyers.** PDFix markets on-premises/no-upload as a differentiator for
  government and regulated buyers (https://pdfix.net/pricing/desktop/).

### 2.2 Free tools buyers already have

| Free tool | What it does | Source | Why Pagetree still wins |
|---|---|---|---|
| PAC 2026 (axes4) | Full PDF/UA + WCAG machine check, free, Windows GUI | https://pac.pdf-accessibility.org/en/download | Checks only; no remediation, no batch, no Linux/CI. |
| veraPDF | Open-source PDF/A + PDF/UA CLI validator (GPL-3.0+/MPL-2.0) | https://verapdf.org / https://docs.verapdf.org/cli | The judge, not a fixer. We use it as the oracle, not as the product. |
| PDFix Desktop Lite | Free PDF/UA checker, watermarked saves | https://pdfix.net/pricing/desktop/ | Free tier stops at the point where remediation starts. |
| Accessful free scan | Upload-and-check web checker | https://scan.accessful.de/ | Lead capture for a per-page service; no local/CLI path. |
| Acrobat's Accessibility Checker | Bundled with paid Acrobat | https://www.adobe.com/uk/acrobat/plans.html | Reports problems; fixing is manual and seat-bound. |

**Why a free or AI-built clone does not kill it.** The free tools check; they do not rebuild a
structure tree, associate table headers, fix reading order, repair form labels and keep the
rendered page pixel-identical. An LLM wrapper cannot pass veraPDF on 3,161 atomic test files or
hold SSIM ≥ 0.999 across a 2,000-document corpus without a real PDF object model and layout
engine. The moat is the judged engine plus the batch/CI surface, not a prompt.

### 2.3 Automated and AI remediation rivals (the real competitors for batch/API)

These are the tools a buyer compares with when they are processing a backlog, not editing one
document. They are the rivals that matter for the batch and API tiers.

| Product | Published price | Source | Where Pagetree beats it |
|---|---|---|---|
| **Adobe PDF Accessibility Auto-Tag API** (PDF Services) | **10 Document Transactions per page**; 500 free transactions/month (50 pages/month of auto-tag); 200-page cap; **no published dollar rate** — paid use needs a written agreement | https://developer.adobe.com/document-services/docs/overview/pdf-accessibility-auto-tag-api/dcserviceslicensing and https://developer.adobe.com/document-services/pricing/ | Flat published price per seat and per page; no transaction meter; local/CI and browser paths; output judged by veraPDF + strip-and-rebuild, not just "tagged". |
| **Equidox** (incl. Equidox AI) | **Quoted**, custom per-volume; API delivery on the AI plan | https://equidox.co | Published self-serve price; headless CLI; no cloud upload required; judged output. |
| **Continual Engine PREP** | **Quoted** SaaS (paid per subscription; no public rate) | https://www.continualengine.com (tool description: https://uit.stanford.edu/service/prep) | Self-serve, offline-capable, flat price; CI action; judged against the same validator the buyer can run. |
| **AbleDocs** | **Quoted** (tools + remediation services; no public rate) | https://abledocs.com (unreachable from this host on 2026-12-02; listed in https://accessibilityondemand.ai/post/best-pdf-remediation-pricing-calculator-tools) | Software price, not a services quote; reproducible local runs. |
| **Allyant hosted remediation** (CommonLook cloud) | **Quoted** | https://allyant.com | No per-document services contract; batch/API at a published rate. |

**The three advantages to hold:** (1) **judged output** — every claim is reproducible with
veraPDF and the strip-and-rebuild judge below, which none of these publish; (2) **headless** —
one static binary for Linux/macOS/Windows, a CI action, a WASM checker, no GUI or cloud
dependency; (3) **flat published price** — £249/seat/yr and £0.01/page for API, against a
10-transactions-per-page meter with no public rate (Adobe) and four quote-only vendors.

### 2.4 Demand drivers (context only — no compliance claim)

- **European Accessibility Act** — Directive (EU) 2019/882, applicable from 28 June 2025,
  covers e-commerce, banking, transport, e-books and public-sector services.
  https://eur-lex.europa.eu/eli/dir/2019/882/oj
- **ADA Title II web/mobile rule** — US DOJ final rule requiring WCAG 2.1 AA for public
  entities; compliance dates 24 April 2026 (entities serving ≥50,000 people) and 26 April 2027.
  https://www.ada.gov/resources/2024-03-08-web-rule/

These explain why buyers have budget now. Pagetree makes **no legal-compliance claim**: it
reports conformance to the published PDF/UA-1 and PDF/UA-2 standards and what the validator
says; the legal determination stays with the buyer.

---

## 3. Judges (independent, scripted, local)

| # | Judge | Independence | Corpus | Metric | Target |
|---|---|---|---|---|---|
| J1 | **veraPDF PDF/UA-1** profile | Separate implementation by the Open Preservation Foundation; GPL-3.0+/MPL-2.0; CLI (`verapdf --format mrr`) | veraPDF-corpus UA1 files + Isartor/BFO PDF/A files | verdict agreement with corpus expectation | ≥ 99.5% by M2; 100% on UA1 subset at M3 |
| J2 | **veraPDF PDF/UA-2** profile | Same tool, different rule set (PDF 2.0) | veraPDF-corpus UA2 files + PDF 2.0 inputs | verdict agreement | ≥ 99% by M3 |
| J3 | **Render preservation**: poppler `pdftoppm` and MuPDF `mutool draw` | Two independent renderers, neither ours | 2,000-document real corpus + synthetic corpus | SSIM per page at 150 dpi | mean ≥ 0.999; no page < 0.995 |
| J4 | **Text fidelity and order**: poppler `pdftotext`, MuPDF `mutool draw -F txt` | Two independent extractors | same corpora | normalised text equality; order match on synthetic | ≥ 99.9% page text equality; ≥ 95% order match |
| J5 | **Synthetic ground truth** — PDFs generated from HTML/Markdown/LaTeX whose source order and roles are known | The source document is the oracle; generator is ours but the truth is not | 1,200 generated documents | heading level / list / table cell / reading-order exact match | ≥ 85% exact structure by M2 |
| J6 | **Structural integrity**: `qpdf --check`, `mutool clean`, `pdfcpu validate` | Three independent implementations | every output | accept rate, crash count | 100% accept, 0 crashes, fuzz 1 h/parser |
| J7 | **End-to-end real corpus** | Held-out public-sector PDFs (OGL/CC), scored by J1+J3+J4+J8 | 2,000 documents | % fully remediated, conformance-passing and structure-matching | ≥ 70% by M3; ≥ 85% by M4 |
| J8 | **Strip-and-rebuild structure** | The publisher's own tags are the truth: take real, well-tagged public PDFs that already pass veraPDF UA-1, extract their structure tree and MCID reading order as ground truth, strip `/StructTreeRoot`/`/MarkInfo`/MCIDs, run Pagetree, compare | 500+ real tagged documents (veraPDF-corpus UA1 passes, PDF Association corpora, OGL/CC public-sector PDFs admitted only if the original passes veraPDF) | role F1 (H1–H6, L/LI, Table/TR/TH/TD, Figure), reading-order exact match, table header-association F1 | ≥ 80% exact structure at M1; ≥ 85% by M3; ≥ 90% table association by M4 |

Notes:

- PAC 2026 is Windows-only and has no CLI, so it is a **manual cross-check**, not a CI gate.
  PDF/UA machine checking cannot prove semantic correctness, so J5 and J8 carry that weight:
  J5 judges structure and reading order against the generating source (synthetic), J8 judges it
  against the publisher's own tags on real documents (independent of us). Alt-text *quality*
  remains **unjudged** — it will not be a paid claim beyond "present, non-decorative,
  rule-conformant".
- veraPDF's licence permits benchmarking and CI use; it is invoked as a subprocess and never
  linked. Corpus is CC BY 4.0 (https://github.com/veraPDF/veraPDF-corpus).
- No regulatory-compliance claim is made anywhere. The product claims conformance to the
  published PDF/UA-1/PDF/UA-2 standards and reports what the validator says; legal
  accessibility obligations remain the buyer's determination.

---

## 4. Duplicate check

Checked against the memory index **after** the pick was stated.

| Estate product | Relationship | Verdict |
|---|---|---|
| **crossfoot** — XBRL platform, crossfoot.dev | Financial-reporting XBRL; different format, buyer and engine | Not a duplicate. **Name rejected**: "Crossfoot" is taken; Pagetree is new. |
| **xmloom** — Rust XSLT 3.0/XPath 3.1/Schematron engine | The engine that would have been 30% of an e-invoicing pick | Not used. Pagetree has no XPath/Schematron component. This is why e-invoicing was dropped. |
| **aspic** — PDF→PDF/A converter, aspic.dev | Shares only the PDF object layer and veraPDF as a validator; aspic produces archival conformance, not structure/reading order/forms | Adjacent, not duplicate. **Vendored** object/text layer (§5.1); structure editing, layout and structure synthesis are new (~6% reused). Different buyer (archives vs accessibility teams). |
| **readxps** — XPS/OXPS viewer, readxps.com | Viewer, not remediation | Not a duplicate. |
| **plumbset** — BIM/IFC checking | Different domain | Not a duplicate. |
| **tallyrows** — bank statement converter | Different domain | Not a duplicate. |

- The Stream's exclusion (labelling, barcode, GS1, ZPL, traceability) is untouched.
- Name check: `pagetree.dev` returns RDAP 404 (unregistered) at
  `https://pubapi.registry.google/rdap/domain/pagetree.dev`; no software product named
  Pagetree was found in search. Candidates rejected as registered: endpaper.dev,
  flyleaf.dev, deckle.dev, colophon.dev, quire.dev, recto.dev, gutter.dev, leading.dev,
  imprint.dev, readback.dev.
- At least 70% of the core is new: PDF object model/writer, content-stream interpreter,
  layout analysis, structure synthesis, forms, validator and app are all new code. The only
  reused *concept* is invoking veraPDF, which any entrant does.

---

## 5. Language choice

**Rust** for the engines and CLI, compiled to **WebAssembly** for the browser checker;
**TypeScript** for the hosted app's UI and API edge.

Why Rust, not TypeScript or Python:

- The hard core is a byte-level PDF parser and content-stream interpreter over malformed
  real-world files, plus layout analysis over thousands of pages per batch. Rust gives
  predictable throughput, no GC pauses in a 1,000-page batch, and one codebase for native CLI,
  WASM browser checker and server-side API.
- WASM is a product requirement: the free checker must run in the browser with no upload, which
  is also the on-prem/regulated-buyer argument the incumbents use.
- The web app is thin (upload, report, structure editor, billing); TypeScript there is the
  right tool and does not need to reimplement any engine.

Not chosen: TypeScript for the core (a 150k-line PDF/layout engine in Node is slower and harder
to keep memory-bounded); Python (packaging and WASM story weaker); Go (fine CLI, poor WASM
ergonomics for this workload).

### 5.1 Reuse decision: aspic's PDF object layer becomes `pdfobj`/`pdftext`

Cloned `Huckcity/aspic` at `d22dd42` (2026-12-02) into this Stream's `repos/aspic` and read its
object model, reader, writer, content parser and font stack.

**Decision: vendor it.** `crates/pdfobj` and `crates/pdftext` start as a vendored subset of
aspic, extended with the mutation APIs Pagetree needs. It is not a dependency on the aspic
crate; it is a fork owned by this project.

Why:

- **It is already judged on the same oracle.** Aspic's README reports veraPDF 1.28 PDF/A
  conformance over a real corpus and a poppler render-unchanged check — the same two judges
  (J1/J3) that gate Pagetree. Rewriting a parser buys no product differentiation and costs days
  of re-validating xref streams, object streams, encryption, repair and font/CMap handling.
- **The shape is right.** `Document { objects: BTreeMap, trailer, catalog }` with `get_mut`,
  `add`, `catalog_mut`, `pages`; `writer::write` over reachable objects;
  `content::parse/serialize` over operators. Marked-content injection and structure-tree
  authoring are additions, not a rewrite.
- **It is ours to relicense.** Aspic is Huckcity/ALGD code (AGPL-3.0-only in public, with a
  £490 commercial licence for third parties). The vendored subset is relicensed for Pagetree;
  provenance goes in `NOTICE.md`. Third-party font data keeps its own terms.

What is reused (≈11.2k engine lines + ≈17k lines of embedded font tables): `lexer`, `object`,
`filters`, `crypt`, `document` (read/repair), `writer`, `content` (op parse/serialize),
`fonts/*` (CMap, ToUnicode, TrueType/CFF/Type1, encodings), plus `xmp`, `icc`, `jpx`,
`appearance` where useful.

What is new: structure-tree authoring and MCID injection (`edit`), page segmentation and reading
order (`layout`), structure synthesis (`structgen`), form repair (`forms`), the native rule
engine and reports (`verify`), the strip-and-rebuild harness, CLI/CI, WASM checker, API and the
whole app.

Why not a crate dependency: aspic's public surface is `convert::{Options, Report, convert}` —
conversion, not editing — and a version bump upstream would move the product's foundation. Why
not rewrite: the parser is the least differentiated, most expensive 11k lines in the project.

**70% check:** reused ≈11.2k engine lines against a ≥170k-line target = ≈6% of core. More than
90% of Pagetree is new code.

---

## 6. Product shape (what the components are)

| Component | What it does | Judge |
|---|---|---|
| `pdfobj` | PDF lexer/parser, xref/object streams, filters, incremental writer, encryption read; **vendored from aspic, extended with structure editing** | J6, J1 |
| `pdfcontent` / `pdftext` | content-stream interpreter, graphics/text state, fonts/CMaps/ToUnicode, images; **vendored font stack from aspic, new extraction** | J4, J3 |
| `layout` | page segmentation: blocks, columns, lines, reading order, tables, lists, figures | J5 |
| `structgen` | structure-tree synthesis, MCID mapping, roles, artifacts, `/Alt`, `/Lang` | J1, J5 |
| `forms` | AcroForm/widgets, labels, tab order, tooltips, required flags | J1 |
| `alttext` | figure/decorative classification and alt-text assistance | J1 rules only (quality unjudged) |
| `verify` | native PDF/UA-1/2 + WCAG-mapped rule engine and machine-readable report | J1 agreement |
| `cli` / `wasm` / `api` | batch, CI, browser checker, hosted API | J7 |
| `app` | report, structure editor, before/after, batch dashboard, billing | J7 + UX |

Milestones and gates live in `docs/CHARTER.md`; the scoreboard is the source of every number
quoted publicly.

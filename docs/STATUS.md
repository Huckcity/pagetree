# Status

Updated: 2027-01-01. Resume point: **v0.1.1 released and live at https://pagetree.dev and
https://api.pagetree.dev (GitHub: https://github.com/Huckcity/pagetree).**

## Live deployment & IDs (no secrets)

- **Repository**: https://github.com/Huckcity/pagetree (public, AGPL-3.0-only + commercial licence, tags `v0.1.0` and `v0.1.1`).
- **Release v0.1.1** (2026-12-03, commit `6d387d5`): https://github.com/Huckcity/pagetree/releases/tag/v0.1.1 with Linux x86_64/aarch64, macOS arm64/x86_64 and Windows binaries plus `SHA256SUMS`; the Linux binary was downloaded, checksum-verified and run. The site is live from `dabf7e4` (the v0.1.1 release plus hardening items 7–8). API Fly release v6 at `543c5ff` (24 December: `/healthz` reports `0.1.1`, `mode: live` and `revocations_loaded`; the revocation list loads before the server starts listening) and Worker version `995ba1bf-9bdf-45a6-8827-e2c82d8a5ead` (WASM checker reports Pagetree 0.1.1). On 26 December both were redeployed from `b986265`: Worker `dba3faa1-f648-40c1-9dcb-fbf84edae122`, replaced on 27 December by `afb5bfdc-be07-4e2c-ae36-e3e48c05fd2b` from `0d27a55`, and on 28 December by `97d81422-2d21-402c-acb8-e349a82488bc` from `9f817ad` (rollback `afb5bfdc`). On 29 December both were redeployed from `9aa4edb`: Worker `3f015038-09ce-4b2f-a0e8-ac8edf2bee3c` (rollback `97d81422`) and API image `deployment-01MB0HSNGSP5R2472RG7DXYTKD` (rollback `deployment-01MAS666BZ8R0M75JC0S3M0GPY`). On 30 December the Worker was redeployed from `589aa3d`: `1170b2cf-7b1a-4a7c-9b8f-b7635dbcef65` (rollback `3f015038`); the API was not, so its rewritten page streams are still uncompressed. On 31 December the Worker was `67317ab2`, and on 1 January `f8e6f6ca-8c15-45d6-b0bf-6b0f16b07525` from `7247443` (rollback `67317ab2`). The release binaries are still v0.1.1 and do not have the checker fixes in items 8 and 9. The binaries and the API also still read RC4 and AES-128 files that need a password as if they were open (fixed in `16a8c17`).
- **Domain**: `pagetree.dev` (Cloudflare Registrar, zone `9c01aba6dcf47f457c008548d15ab6fc`, auto-renew on, WHOIS redaction on).
- **Cloudflare Worker (`pagetree-site`)**: live at `https://pagetree.dev`, `https://www.pagetree.dev` (301 → apex), and `https://pagetree.algd.store`; KV namespace `pagetree-licences` (`e334d13cfe5f40f3bbbca15a4e428c54`); Email Routing `support@pagetree.dev` and `hello@pagetree.dev` → `adam@algd.store`.
- **Email Sending**: onboarded 2026-12-03 on `pagetree.dev` (subdomain `a66eee7ef485483a9f8ffe614443899c`, return path `cf-bounce.pagetree.dev`) and on `mail.pagetree.dev` (subdomain `9b76776449ab467d8fdaf1e09d44c947`, return path `cf-bounce.mail.pagetree.dev`); DKIM selector `cf-bounce`, SPF `include:_spf.mx.cloudflare.net`, DMARC `v=DMARC1; p=none; rua=mailto:support@pagetree.dev` on both. MX, SPF and DKIM are published for both (checked 2026-12-03 22:30 UTC). Email preview is off for `pagetree.dev` and on for `mail.pagetree.dev`. Key email is sent from `licence@mail.pagetree.dev`; `licence@pagetree.dev` stays allowed. `licence@pagetree.algd.store` was never onboarded (it could not send) and is not listed. Delivery works: a send at 12:55:58 UTC on 4 December reached the inbox 10 s later. The 3 December deferrals and how to trace a send are in `docs/EMAIL-DELIVERY.md`.
- **Hosted Batch API (`pagetree-api`, Fly.io `iad`, 1 GB RAM)**: live at `https://api.pagetree.dev` (`https://pagetree-api.fly.dev`), Let's Encrypt TLS issued, zero-retention default (`retention: "none"`).
- **Offline Ed25519 licence public key (`PGT1`)**: `PMH7KfwNVcx-f5tavAbzZ32DUq8sKzDn8POgMaAikK8` (private key stored in encrypted secrets store as `PAGETREE_LICENCE_SIGNING_KEY` and Cloudflare Worker secret `LICENCE_SIGNING_KEY`).
- **Live Stripe objects (ALGD shared account `acct_1UKO7rISCz7PyaP9`, verified read-only `livemode: true`, `active: true`)**:
  - **Pro (£249, one-time)**: product `prod_VjrjPkRRjwT2Cn`, price `price_1UiNzqISCz7PyaP9LeNbRAgh`, link `plink_1UiNzrISCz7PyaP96xp3KMwt` (`https://buy.stripe.com/4gM14of084Bj5RLemp9fW0Y`)
  - **Team (£890, one-time)**: product `prod_Vjrjo3IOHwVi01`, price `price_1UiNzrISCz7PyaP9eBrQWr7G`, link `plink_1UiNzsISCz7PyaP9R3BPWPEv` (`https://buy.stripe.com/aFaeVe2dmc3L6VP4LP9fW0Z`)
  - **Site (£2,490, one-time)**: product `prod_Vjrj3Eth7aQaBp`, price `price_1UiNzsISCz7PyaP9OAk8i9qy`, link `plink_1UiNztISCz7PyaP9aBOgblh4` (`https://buy.stripe.com/eVqbJ27xG7Nvgwp9259fW10`)
  - **Hosted Batch API (£99/month, recurring licensed)**: product `prod_Vjrj0eqAjhir6c`, price `price_1UiNztISCz7PyaP93fFEnFwS`, link `plink_1UiNzuISCz7PyaP9PC6T3Dmu` (`https://buy.stripe.com/eVqeVe19ic3Ldkdgux9fW11`)
  - **Website PDF audit ($490, one-time)**: no live link yet. `site/tools/audit-link.sh --live` creates it; then set `AUDIT_LINK` and the `audit` entry of `PAYMENT_LINK_URLS` in `site/wrangler.jsonc`. Until then `/buy/audit` redirects to the audit page, which takes orders by email. Never add the link to `PAYMENT_LINKS`: those issue licence keys. Proven in the ALGD Tests sandbox on 27 December 2026: paid with 4242, webhook 200, `/audit-order` showed the order, `/claim` refused it (403), a full refund revoked nothing. The local mail simulator rejects the sender form, so no order email has been sent for real.
  - **Webhook endpoint**: `we_1UiO09ISCz7PyaP9fEGV7tCA` (`https://pagetree.dev/api/stripe`, `status: enabled`, `livemode: true`; secret in `PAGETREE_STRIPE_WEBHOOK_SECRET` and Worker secret `STRIPE_WEBHOOK_SECRET`).
- **Sandbox billing E2E** (re-run 2026-12-04 00:01–00:04 UTC on ALGD Tests sandbox `acct_1UKdiKRCupACf0ZE`, local Worker with the production signing key, card `4242…` in headless Playwright, webhooks via `stripe listen`):
  - Hosted Batch (`plink_1UijvHRCupACf0ZE1ZxDj9p3`, £99/month): `checkout.session.completed` → 200, `/claim` showed an `api` key (`hYqb_ito6SBhsk6o`), the local API answered it 200 and a tampered key 401; cancelling the subscription sent `customer.subscription.deleted` → 200, the id landed on `/api/licence/revoked`, and the API then answered 401.
  - Pro (`plink_1UiNtBRCupACf0ZEbjgGz9hK`, £249 one-time): `/claim` showed a `pro` key (`R_pyWkMZwJpBEO7Z`) that `pagetree licence verify` accepts and the API refuses (401, not an API subscription); a full refund sent `charge.refunded` → 200 and revoked it.
  - The local email simulator in wrangler 4.45 rejects the `{email, name}` sender form, so both sends were recorded as `email_failed` while the webhook still returned 200, which is the designed behaviour. Production's binding accepts that form.
  - Both sandbox ids are signed by the production key, so they were added to the live revocation list (now `qwl8j71lI61Eq4-B`, `hYqb_ito6SBhsk6o`, `R_pyWkMZwJpBEO7Z`).

## Measured numbers (full scoreboard 2026-12-03 19:05, 416 documents, fixed build)

The 19:05 run was produced on the working tree that carries the five fixes in the next section,
before they were committed, so `bench/scoreboard` stamped `git HEAD` (`950c010`) in
`docs/SCOREBOARD.md`. Every row below is from that run except the parser-fuzzing row, which is
from the 1 h/target soak.

| Judge | Result | Target | Verdict |
|---|---|---|---|
| J1 pass→fail regressions | 0 (N=416) | 0 | pass |
| J1 veraPDF ERROR results | 0 before / 0 after / 0 rebuilt (N=416) | 0 | pass |
| J1 checker agreement (UA-1) | 297/297 = 100.0% (FP=0, FN=0) | ≥99.5% | pass |
| J2 checker agreement (UA-2) | 138/138 = 100.0% (FP=0, FN=0) | ≥99.0% (M2) | pass |
| J3 render SSIM mean / min | 1.000000 / 1.000000 (N=416) | ≥0.999 / ≥0.995 | pass |
| J4 text fidelity | 100.00% (N=416) | ≥99.9% | pass |
| J6 structural integrity | 416/416 = 100.0% | 100% | pass |
| J1 remediation pass (changed docs) | 20/20 = 100.0% | gate | pass |
| J1 no-harm preserved (tagged) | 376/376 = 100.0% | 100% | pass |
| J8 rebuilt real docs pass veraPDF (UA-1) | 376/376 = 100.0% (err=0) | ≥95% | pass |
| J8 rebuilt all docs pass veraPDF (UA-1) | 395/395 = 100.0% (err=0) | ≥95% | pass |
| UA-2 remediation (`--ua2 --rebuild`) | 20/20 (100%) synth; 36/36 (100%) real (5 per publisher, seed 20261203, plus the link-heavy `0619c0d75772f7cd`), 0 checker errors on all 56, at `2271830` | ≥95% | pass |
| J8 fixtures role accuracy / exact | 90.1% / 78.9% (N=19) | ≥80% | pass |
| J8 strict UA-1 role accuracy / exact | 43.3% / 0.7% (N=152) | ≥80% | fail (M1 cut rule) |
| J8 real-tagged role accuracy / exact | 40.8% / 0.5% (N=376) | ≥80% | fail (M1 cut rule) |
| J5 source-truth role F1 / exact | 100.0% / 100.0% (N=20) | ≥85% (M2) | pass |
| J7 end-to-end (remediated docs) | 20/20 = 100.0% | gate | pass |
| Throughput & RSS | 437 p/s (1c, 20 synthetic pages), 562 p/s (8c, 10,066 real pages in 17.9 s), 287 MB RSS (2,000-page file built from the synthetic set) — measured 2026-12-03 23:40 UTC at `7202a4a` | 20 p/s, <1.5 GB | pass |
| Hosted API (`crates/api`) | 12/12 tests (auth, isolation, 0-retention, 429, live-key guard), p95 9.94 ms/page | ≤2 s/page p95 | pass |
| WASM browser checker (`crates/wasm`) | 386 KB gzipped (395,146 B, v0.1.1), verified live on https://pagetree.dev/ | ≤6 MB gzip | pass |
| Parser fuzzing (`fuzz/`) | 1 h/target, all five in parallel, at `2271830`: 5,583,744 runs — `fuzz_xmp` 3,636,047, `fuzz_content` 1,642,913, `fuzz_lexer_xref` 192,929, `fuzz_fonts_cmaps` 65,365, `fuzz_forms` 46,490 — 0 crashes, peak RSS 1,530 MB, slowest unit 30 s, 5 slow units (logs kept locally in the gitignored `bench/out/fuzz-soak/`) | ≥1 h/parser before M2 | pass |

### J8 by publisher (N=376)

| Publisher | N | Scored | Role acc | Coverage | Order tau | Exact | Rebuilt PASS | Rebuilt ERROR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ca-partner | 11 | 11 | 33.6% | 53.7% | 0.903 | 0/11 | 11/11 (100.0%) | 0 |
| corporate-reports | 34 | 34 | 34.0% | 65.2% | 0.885 | 0/34 | 34/34 (100.0%) | 0 |
| courts.ca.gov | 194 | 194 | 43.9% | 63.2% | 0.924 | 1/194 | 194/194 (100.0%) | 0 |
| eu-publications | 35 | 35 | 45.1% | 72.8% | 0.934 | 1/35 | 35/35 (100.0%) | 0 |
| uk-gov.uk | 35 | 35 | 45.6% | 75.2% | 0.956 | 0/35 | 35/35 (100.0%) | 0 |
| universities | 32 | 32 | 39.7% | 61.2% | 0.652 | 0/32 | 32/32 (100.0%) | 0 |
| us-federal | 35 | 35 | 24.6% | 55.5% | 0.905 | 0/35 | 35/35 (100.0%) | 0 |

## Post-v0.1.0 hardening (2026-12-03)

Defects found after v0.1.0 by the Charter §7 parser soak, by checking the live licence path, and by the J8 and UA-2 measurements, and by re-checking the live sales path. Items 1–6 ship in v0.1.1; items 7 and 8 are on `main`, and the API and the site are deployed from `main`.

1. **Content-stream parser crash (fuzz target `fuzz_content`)** — `crates/pdfobj/src/content.rs`
   computed an inline image's unfiltered length as `width * components * bpc / 8 * height` and
   sliced at `pos + n`. A crafted `/Width`, `/Height` or `/BitsPerComponent` overflowed `usize`
   (`attempt to add with overflow` at `content.rs:161`) under overflow checks and wrapped into a
   bogus length in release. Both steps are now checked (`checked_add`, `checked_mul`,
   `usize::try_from`) with a regression test over hostile dimensions; the crash artifact
   `fuzz/artifacts/fuzz_content/crash-25943a78d428d82b0823e6198199156b2b976808` executes in 4 ms.
2. **ToUnicode expansion bound (fuzz targets `fuzz_forms`, `fuzz_fonts_cmaps`)** — `CMap::parse`
   materialised every `beginbfrange <lo> <hi> <dst>` entry, so a 24 KiB PDF expanded to ~1 GiB of
   map entries and ~1 s of validation (17 s under ASan). `MAX_BF_ENTRIES = 1 << 17` bounds the
   materialised map. No corpus document exceeds 65,537 entries in a single ToUnicode stream, so the
   bound never binds on real files; a hostile map still costs ~0.4 s of validation in release. The
   deployed API image answers the two hostile `fuzz_forms` slow units (24 KiB each) in 0.49 s and
   0.68 s end to end with HTTP 200.
3. **Rebuilt files failed Pagetree's own checker** — the rebuild strips structure tags from the
   Form XObjects a page invokes (so no tagged content ends up inside the page-level artifact),
   which left their text neither tagged nor marked as an artifact: 19 of 56 rebuilt documents
   reported `ua-content-tagged` while veraPDF 1.30.4 accepted them. `edit.rs` now wraps those forms
   in `/Artifact BDC … EMC`, which changes neither rendering nor extracted text. The checker itself
   also miscounted form content; see item 8.
4. **Licence email path** — `pagetree.dev` was never onboarded to Cloudflare Email Sending, so every
   key email would have failed, and a failing send returned 500 from the Stripe webhook (Stripe
   retries, then disables the endpoint) even though the licence was already issued. The domain is
   now onboarded, the webhook issues the licence and records `email_failed:<session>` instead of
   failing, and a redelivery retries the send. Site tests 10/10 (`node --test test/site.test.mjs`);
   deployed as Worker version `e4050811-f9c6-423f-9198-1c7cc324ea75`; `/api/health` reports
   `mail: true` plus `licences_issued`, `email_accepted` and `email_failed`.
5. **Popup annotations in rebuilt files (ISO 14289-1 7.18.1)** — the rebuild skipped `Popup`
   annotations when it wrapped annotations in structure elements, so the rebuilt
   `corporate-reports/31c6677632720b8f.pdf` failed veraPDF on one check ("an annotation, excluding
   annotations of subtype Widget, PrinterMark or Link, shall be nested within an Annot tag") and
   Pagetree's own checker reported `ua-annot-structure`. Popups are now wrapped in an `Annot`
   element for PDF/UA-1 and still left out of the structure tree for PDF/UA-2, which forbids them
   (8.9.2.4.9). That document's rebuild now passes veraPDF, and its PDF/UA-2 rebuild passes
   Pagetree's UA-2 check with 0 errors.

5. **Link text outside its `Link` element (`b67e1ce`)** — a rebuild wrapped each link annotation
   in a page-level `Link` element holding only the OBJR, so a screen reader announced "link" with no
   words and J8 never matched a publisher's Link leaf. Text runs now break at link annotation
   boundaries (`/QuadPoints`, else `/Rect`) and carry the annotation; a rebuild nests a `Link`
   element holding those runs and the OBJR inside the block where the text sits, and the
   annotation's `/StructParent` points at it. J8 rose from 38.6% to 40.8% (real-tagged), 41.0% to
   43.3% (strict UA-1) and 88.8% to 90.1% (fixtures), with 0 regressions.
6. **Markup `/RC` and `/Contents` disagreeing under UA-2 (`2271830`)** — ISO 14289-2 8.9.2.3
   requires them to be textually equivalent, and veraPDF compares `/Contents` with the joined text
   nodes of the `/RC` XHTML. The repair filled an empty `/Contents` from `/Subj` beside an empty
   `/RC`, so `real-tagged/a035be0eacca0373.pdf` failed UA-2 after a rebuild (on `main` too). Non-empty
   rich text now becomes `/Contents`; empty or unreadable rich text is removed. The checker has the
   same comparison as `ua2-annot-markup-rc`.

7. **Hosted Batch subscribers could not use the API (`7202a4a`)** — `/claim` shows a Hosted Batch
   subscriber a `PGT1` key of kind `api`, but the API accepted only tokens from the
   `PAGETREE_API_KEYS` list, the docs pointed at `pagetree.dev/batch/*` (404), and an ended
   subscription never revoked anything. The API now accepts `api` keys verified offline against the
   production Ed25519 key and refreshes `https://pagetree.dev/api/licence/revoked` every 5 minutes;
   the webhook revokes a key on `customer.subscription.deleted`; the docs show
   `https://api.pagetree.dev/v1/check` and `/v1/fix`. Proven live: a production-signed test key
   (`qwl8j71lI61Eq4-B`) got 200, a tampered one 401, and after its id was put on the list the API
   refused it 210 s later. That id stays revoked.

8. **Checker disagreed with veraPDF on real documents** — the scoreboard's J1 agreement covers
   only the veraPDF-corpus fixtures. On the 376 real-tagged originals Pagetree and veraPDF 1.30.4
   disagreed on 10 files, and `pagetree batch --rebuild` (no stripping) left 18 of 376 outputs failing
   Pagetree's check while veraPDF passed them all. Three checker causes, all in `crates/verify`:
   - `ua-content-tagged` counted unmarked items inside a Form XObject even when the `Do` that draws
     it sat inside tagged or Artifact content (`walk_form` never reset its counter). A form's
     content now inherits its invocation's marking (ISO 32000-1 14.6); unmarked content in a form
     drawn from unmarked content still counts.
   - `ua-xfa` rejected every XFA form, but ISO 14289-1 7.15 forbids only dynamic XFA. It now
     fails only when the XFA config sets `<dynamicRender>required</dynamicRender>`, which is
     veraPDF's 7.15-1 test. UA-2's `ua2-xfa` still forbids all XFA (8.10.1).
   - `ua-table-columns` counted RowSpan cells from earlier rows into a row with no cells; veraPDF's
     7.2-43 counts such a row as 0 columns, so 8 tables it rejects passed here.
   Now: real-tagged originals agree on 375/376, all 376 rebuilt outputs pass Pagetree's check, and
   the scoreboard gate is unchanged (0 regressions; J1/J2 fixtures 100%; J8 40.8/43.3/90.1). The
   one remaining disagreement, `real-tagged/102957ba19388d8c.pdf`, is a real defect that veraPDF does
   not test: page 69's MCIDs 544–546 map through the ParentTree to an element whose `/K` does not
   list them, and no element references them, so a screen reader walking the tree skips that
   text. Pagetree keeps reporting it as `ua-mcid-resolve`.

9. **Unnamed form fields missed (`b986265`)**: a field merged with its widget and nested under a group
   without `/FT` was taken for the group's widget, so `ua-form-tu` never saw it. LiveCycle forms such as the
   IRS W-9 are built this way. Fixed with a regression test. On 357 PDFs from 11 city websites, Pagetree and
   veraPDF 1.30.4 now give the same answer on missing tags, missing alt text and unnamed fields.

Licence email (resolved 4 December): Fastmail rejected `pagetree.dev` as blacklisted
(`451 4.7.1`) while the domain was less than about 24 hours old. Every message was deferred and then
delivered between 00:39 and 04:03 UTC on 4 December. Cloudflare support confirmed this on case
#02468838. Details and the per-attempt lookup are in `docs/EMAIL-DELIVERY.md`.

## Browser repair (29 December 2026)

`web/repair/` runs `crates/pipeline/src/assist.rs` through the `Repair` class in `crates/wasm`, in a
Web Worker. It keeps the publisher's tags unless they tag nothing or the user asks for new ones,
leaves signed, restricted and scanned files alone, and records PDF/UA-1 in the file only when every
check passes and the user has confirmed the answers. Missing fonts are replaced only by a Liberation
font of the same widths (`web/fonts/`, fetched on demand); any other missing font is reported.

Measured on 216 PDFs from US city websites, blanks filled with test text, engine built for Node:

| Result | Files |
|---|---|
| Left alone (signed 13, scans 9, restricted 6) | 28 |
| Repaired | 188 |
| Repaired and passing veraPDF 1.30.4 UA-1 | 111 (0 of the 187 readable originals passed) |
| Our checker passes, veraPDF fails | 4 |
| Same pixels at 50 dpi, first 8 pages | 166 (the rest are font replacements) |
| Same `pdftotext` output | 179 |

Median 0.1 s a file, slowest 9.5 s. The page was run in Chromium and Firefox at 1366 and 390 px; axe
found no violations. WebKit was not run.

### Decorative pictures (30 December 2026)

Each picture has a **Decorative** box. Ticking it turns the picture's marked content into an
`/Artifact`, removes its tag and its parent-tree entries, and removes a paragraph or heading that held
nothing else (`hide_figures` in `assist.rs`, `crates/pdfobj/src/marks.rs`). The box is missing, with
the reason, when the picture is part of a link, holds other tagged content, or shares its marked
content. If words are drawn in the picture, the page lists them before they are silenced.

Previews come from pdf.js (`web/figures.js`, loaded only for files with pictures). Each picture is
drawn by itself, because cutting it out of the page also showed whatever was printed over it.
"Nothing visible" means the picture is transparent or clipped away in the file.

Every picture that allows it was hidden in the same 216 files, and compared with the same repair
without hiding:

| | Own tags kept | New tags |
|---|---|---|
| Pictures, and how many could be hidden | 2,605, 2,593 | 2,203, 2,203 |
| veraPDF passes of 188, before and after hiding | 111, 111 | 171, 171 |
| Files that went from pass to fail | 0 | 0 |
| `pdftotext -layout` output changed | 0 | 0 |
| Pixels changed at 40 dpi, first 40 pages | 1 (faint edge of one line) | 0 |

The page was run in Chromium (1366 and 390 px) and Firefox (1366 px); axe found no violations. WebKit
was not run. Rewritten page streams are now compressed.

The same work fixed defects in the command line and API: tag elements with marked content had no
`/Pg`, some ligatures and apostrophes extracted as the wrong text after a rebuild, and labels with
accents were written in the wrong encoding. The v0.1.1 binaries still have these. `pagetree fix --rebuild` on the same
216 files passes veraPDF on 214 before and after the change, and extracts the right text on 7 more
files. The 416-document scoreboard has not been rerun since.

### Folders (31 December 2026)

Several PDFs or a folder on `/repair/` open a list (`web/folder.js`). Up to four workers repair the
files, a worker that fails, takes over three minutes or grows past 600 MB is replaced, and each file
shows what it still needs. Opening one gives the single-file page, and its answers replace that file's
copy. `web/zip.js` writes the ZIP (same names and folders, stored, split at 1 GB) and the spreadsheet.

Three files are free. More than that, together, needs a Pro, Team, Site or Hosted Batch key, checked in
the browser (`restore` and `activate` in `web/licence.js`). A key saved in another tab unlocks an open
folder. The claim page and key email now link to `/repair/#key=…`, except for Hosted Batch keys.

Nothing in a folder is declared PDF/UA unless the file already was. Suggested titles, descriptions and
labels are written and listed under "please check". Tags are kept, as with one file.

216 city PDFs (375 MB) in Chromium on the 5800X took 30 s: 166 repaired copies, 22 that already passed,
28 left alone. No answers were given, so 139 needed a person. veraPDF 1.30.4 agreed on 164 of the 166
copies about whether any fault other than the missing PDF/UA statement was left. The two it failed and
we passed break rules in issue 11. Of the 22, 21 fail veraPDF only on that statement; the other is
issue 11 again (7.1-3). Checked in Chromium (1366 and 390 px) and Firefox (1366 px); axe found no
violations. WebKit was not run.

## Next actions (post-v0.1.1 / M2-M4)

1. Replace eager ToUnicode materialisation with lazy ranges. Diagnosed 2026-12-03: the
   `fuzz_fonts_cmaps` slow units are `CMap::parse` materialising 38,991–50,669 `bf` entries —
   `HashMap<u32, String>::insert` dominates 23 of 35 gdb samples, while `TtFont`, `Cff` and `Type1`
   parse in under 1 µs. One parse costs 345–430 ms in release and ~7 s under ASan. Storing
   `beginbfrange` string ranges as `(lo, hi, base)` and resolving them in a `unicode(code)` lookup
   removes both the `MAX_BF_ENTRIES` cap and the per-parse cost; about 12 call sites across
   `pdfobj`, `pdftext` and `verify` read `bf` today.
2. J8: on this corpus at most 40.2% of expected leaves can be role-correct, because Span is 59.8%
   of the mass and a layout rebuild never emits it (see the error budget in `docs/SCOREBOARD.md`).
   The block-tagged levers are letter and roman-numeral list markers (`Lbl` coverage 0.822),
   `Caption` detection (36 expected leaves, 0 correct) and heading-tier compression (6 tiers
   emitted where publishers use 2–3).
3. Add real-document checker agreement (Pagetree vs veraPDF verdicts on the tagged originals and
   on the rebuilt outputs) as a scoreboard row, so a disagreement like hardening item 8 fails the
   gate instead of waiting to be noticed.
4. Hosted Batch is sold as £99/month flat "for up to 10,000 pages a month", but the API does not
   count pages per key. Counting per licence id (in memory, reset monthly) would let support see
   heavy users; nothing is billed per page.

## Open merges

None; all worktrees removed and working tree clean on `main`.

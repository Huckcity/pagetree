# Status

Updated: 2026-12-03. Resume point: **v0.1.0 released and live at https://pagetree.dev and
https://api.pagetree.dev (GitHub: https://github.com/Huckcity/pagetree).**

## Live deployment & IDs (no secrets)

- **Repository**: https://github.com/Huckcity/pagetree (public, AGPL-3.0-only + commercial licence, tag `v0.1.0`).
- **Domain**: `pagetree.dev` (Cloudflare Registrar, zone `9c01aba6dcf47f457c008548d15ab6fc`, auto-renew on, WHOIS redaction on).
- **Cloudflare Worker (`pagetree-site`)**: live at `https://pagetree.dev`, `https://www.pagetree.dev` (301 → apex), and `https://pagetree.algd.store`; KV namespace `pagetree-licences` (`e334d13cfe5f40f3bbbca15a4e428c54`); Email Routing `support@pagetree.dev` and `hello@pagetree.dev` → `adam@algd.store`.
- **Email Sending**: onboarded 2026-12-03 on `pagetree.dev` (subdomain `a66eee7ef485483a9f8ffe614443899c`, return path `cf-bounce.pagetree.dev`) and on `mail.pagetree.dev` (subdomain `9b76776449ab467d8fdaf1e09d44c947`, return path `cf-bounce.mail.pagetree.dev`); DKIM selector `cf-bounce`, SPF `include:_spf.mx.cloudflare.net`, DMARC `v=DMARC1; p=none; rua=mailto:support@pagetree.dev` on both. Both report `status: ready` with no record errors. Key email is sent from `licence@mail.pagetree.dev`; `licence@pagetree.dev` stays allowed while the provider fault is open. `licence@pagetree.algd.store` was never onboarded (it could not send) and is not listed. Delivery is currently broken at the provider: `docs/EMAIL-DELIVERY.md`.
- **Hosted Batch API (`pagetree-api`, Fly.io `iad`, 1 GB RAM)**: live at `https://api.pagetree.dev` (`https://pagetree-api.fly.dev`), Let's Encrypt TLS issued, zero-retention default (`retention: "none"`).
- **Offline Ed25519 licence public key (`PGT1`)**: `PMH7KfwNVcx-f5tavAbzZ32DUq8sKzDn8POgMaAikK8` (private key stored in encrypted secrets store as `PAGETREE_LICENCE_SIGNING_KEY` and Cloudflare Worker secret `LICENCE_SIGNING_KEY`).
- **Live Stripe objects (ALGD shared account `acct_1UKO7rISCz7PyaP9`, verified read-only `livemode: true`, `active: true`)**:
  - **Pro (£249, one-time)**: product `prod_VjrjPkRRjwT2Cn`, price `price_1UiNzqISCz7PyaP9LeNbRAgh`, link `plink_1UiNzrISCz7PyaP96xp3KMwt` (`https://buy.stripe.com/4gM14of084Bj5RLemp9fW0Y`)
  - **Team (£890, one-time)**: product `prod_Vjrjo3IOHwVi01`, price `price_1UiNzrISCz7PyaP9eBrQWr7G`, link `plink_1UiNzsISCz7PyaP9R3BPWPEv` (`https://buy.stripe.com/aFaeVe2dmc3L6VP4LP9fW0Z`)
  - **Site (£2,490, one-time)**: product `prod_Vjrj3Eth7aQaBp`, price `price_1UiNzsISCz7PyaP9OAk8i9qy`, link `plink_1UiNztISCz7PyaP9aBOgblh4` (`https://buy.stripe.com/eVqbJ27xG7Nvgwp9259fW10`)
  - **Hosted Batch API (£99/month, recurring licensed)**: product `prod_Vjrj0eqAjhir6c`, price `price_1UiNztISCz7PyaP93fFEnFwS`, link `plink_1UiNzuISCz7PyaP9PC6T3Dmu` (`https://buy.stripe.com/eVqeVe19ic3Ldkdgux9fW11`)
  - **Webhook endpoint**: `we_1UiO09ISCz7PyaP9fEGV7tCA` (`https://pagetree.dev/api/stripe`, `status: enabled`, `livemode: true`; secret in `PAGETREE_STRIPE_WEBHOOK_SECRET` and Worker secret `STRIPE_WEBHOOK_SECRET`).
- **Sandbox billing E2E**: proven end to end on ALGD Tests sandbox (`acct_1UKdiKRCupACf0ZE`, `plink_1UiNtBRCupACf0ZEbjgGz9hK`) with card `4242…` in headless Playwright → `/claim` issued `PGT1` key → unlocked in browser WebCrypto → verified offline by Rust `pagetree licence verify`.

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
| UA-2 remediation (`--ua2 --rebuild`) | 20/20 (100%) synth; 35/35 (100%) stratified 7-pub real — re-measured 2026-12-03 on the fixed build | ≥95% | pass |
| J8 fixtures role accuracy / exact | 88.8% / 78.9% (N=19) | ≥80% | pass |
| J8 strict UA-1 role accuracy / exact | 41.0% / 0.7% (N=152) | ≥80% | fail (M1 cut rule) |
| J8 real-tagged role accuracy / exact | 38.6% / 0.5% (N=376) | ≥80% | fail (M1 cut rule) |
| J5 source-truth role F1 / exact | 100.0% / 100.0% (N=20) | ≥85% (M2) | pass |
| J7 end-to-end (remediated docs) | 20/20 = 100.0% | gate | pass |
| Throughput & RSS | 418 p/s (1c synth), 410 p/s (8c 10,066 real pages), 282 MB RSS (2,000p) | 20 p/s, <1.5 GB | pass |
| Hosted API (`crates/api`) | 12/12 tests (auth, isolation, 0-retention, 429, live-key guard), p95 9.94 ms/page | ≤2 s/page p95 | pass |
| WASM browser checker (`crates/wasm`) | 384 KB gzipped, verified live on https://pagetree.dev/ | ≤6 MB gzip | pass |
| Parser fuzzing (`fuzz/`) | 1 h/target on the fixed build with seeded corpora (1,499–1,500 seeds each): 7,052,737 runs — `fuzz_xmp` 4,975,855, `fuzz_content` 1,730,230, `fuzz_lexer_xref` 214,029, `fuzz_fonts_cmaps` 83,493, `fuzz_forms` 49,130 — 0 crashes, peak RSS 1,523 MB, slowest unit 15 s, 12 slow units kept (all ToUnicode materialisation) | ≥1 h/parser before M2 | pass |

### J8 by publisher (N=376)

| Publisher | N | Scored | Role acc | Coverage | Order tau | Exact | Rebuilt PASS | Rebuilt ERROR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ca-partner | 11 | 11 | 33.1% | 50.9% | 0.915 | 0/11 | 11/11 (100.0%) | 0 |
| corporate-reports | 34 | 34 | 33.9% | 64.8% | 0.885 | 0/34 | 34/34 (100.0%) | 0 |
| courts.ca.gov | 194 | 194 | 41.6% | 60.4% | 0.924 | 1/194 | 194/194 (100.0%) | 0 |
| eu-publications | 35 | 35 | 44.6% | 69.5% | 0.933 | 1/35 | 35/35 (100.0%) | 0 |
| uk-gov.uk | 35 | 35 | 42.3% | 69.5% | 0.939 | 0/35 | 35/35 (100.0%) | 0 |
| universities | 32 | 32 | 40.8% | 60.9% | 0.652 | 0/32 | 32/32 (100.0%) | 0 |
| us-federal | 35 | 35 | 16.5% | 44.2% | 0.893 | 0/35 | 35/35 (100.0%) | 0 |

## Post-v0.1.0 hardening (2026-12-03)

Four defects found by the Charter §7 parser soak and by checking the live licence path.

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
   in `/Artifact BDC … EMC`, which changes neither rendering nor extracted text. veraPDF does not
   check Form XObject content for this rule, so on *source* files with untagged form content
   Pagetree's checker is stricter than the reference validator; that is a checker property, not a
   fixer bug.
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

Open: licence email delivery. Every send is accepted and queued and none is delivered; eight attempts
across three transports, both sending subdomains, DMARC `p=none` and email preview off did not change
it, and a control from the estate's already-working `mail.batchmark.dev` queues the same way. The
evidence, the ruled-out causes, a reproduction and the escalation text for Cloudflare are in
`docs/EMAIL-DELIVERY.md`. No customer is affected (no licence has been sold yet) and a buyer's key is
delivered on the post-payment `/claim` page. `/api/health` now reports `licences_issued`,
`email_accepted` and `email_failed` so the gap is visible without reading logs.

## Next actions (post-v0.1.0 / M2-M4)

1. Licence email: escalate the provider fault described in `docs/EMAIL-DELIVERY.md` (account, eight
   message ids and the control test are in it) and watch `email_accepted` against `licences_issued` on
   `/api/health`. A second transport needs a provider credential Adam has to supply — the estate's
   SES keys belong to other products and Resend has no key in the secrets store.
2. Replace eager ToUnicode materialisation with lazy ranges. Diagnosed 2026-12-03: the
   `fuzz_fonts_cmaps` slow units are `CMap::parse` materialising 38,991–50,669 `bf` entries —
   `HashMap<u32, String>::insert` dominates 23 of 35 gdb samples, while `TtFont`, `Cff` and `Type1`
   parse in under 1 µs. One parse costs 345–430 ms in release and ~7 s under ASan. Storing
   `beginbfrange` string ranges as `(lo, hi, base)` and resolving them in a `unicode(code)` lookup
   removes both the `MAX_BF_ENTRIES` cap and the per-parse cost; about 12 call sites across
   `pdfobj`, `pdftext` and `verify` read `bf` today.
3. J8: on this corpus at most 37.0% of expected leaves can be role-correct, because Span and Link
   are 63.0% of the mass (see the error budget in `docs/SCOREBOARD.md`). The block-tagged levers
   are letter and roman-numeral list markers (`Lbl` coverage 0.822), `Caption` detection (36
   expected leaves, 0 correct), heading-tier compression (6 tiers emitted where publishers use
   2–3), and placing a link annotation's text inside its `Link` element (2,289 expected leaves in
   one document).
4. M4 desktop structure editor (Tauri), and a v0.1.1 release carrying these fixes to the CLI
   binaries, the WASM bundle and the API image (the API image is already deployed with them).

## Open merges

None; all worktrees removed and working tree clean on `main`.

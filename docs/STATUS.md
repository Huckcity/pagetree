# Status

Updated: 2026-12-03. Resume point: **v0.1.0 released and live at https://pagetree.dev and
https://api.pagetree.dev (GitHub: https://github.com/Huckcity/pagetree).**

## Live deployment & IDs (no secrets)

- **Repository**: https://github.com/Huckcity/pagetree (public, AGPL-3.0-only + commercial licence, tag `v0.1.0`).
- **Domain**: `pagetree.dev` (Cloudflare Registrar, zone `9c01aba6dcf47f457c008548d15ab6fc`, auto-renew on, WHOIS redaction on).
- **Cloudflare Worker (`pagetree-site`)**: live at `https://pagetree.dev`, `https://www.pagetree.dev` (301 → apex), and `https://pagetree.algd.store`; KV namespace `pagetree-licences` (`e334d13cfe5f40f3bbbca15a4e428c54`); Email Routing `support@pagetree.dev` and `hello@pagetree.dev` → `adam@algd.store`.
- **Hosted Batch API (`pagetree-api`, Fly.io `iad`, 1 GB RAM)**: live at `https://api.pagetree.dev` (`https://pagetree-api.fly.dev`), Let's Encrypt TLS issued, zero-retention default (`retention: "none"`).
- **Offline Ed25519 licence public key (`PGT1`)**: `PMH7KfwNVcx-f5tavAbzZ32DUq8sKzDn8POgMaAikK8` (private key stored in encrypted secrets store as `PAGETREE_LICENCE_SIGNING_KEY` and Cloudflare Worker secret `LICENCE_SIGNING_KEY`).
- **Live Stripe objects (ALGD shared account `acct_1UKO7rISCz7PyaP9`, verified read-only `livemode: true`, `active: true`)**:
  - **Pro (£249, one-time)**: product `prod_VjrjPkRRjwT2Cn`, price `price_1UiNzqISCz7PyaP9LeNbRAgh`, link `plink_1UiNzrISCz7PyaP96xp3KMwt` (`https://buy.stripe.com/4gM14of084Bj5RLemp9fW0Y`)
  - **Team (£890, one-time)**: product `prod_Vjrjo3IOHwVi01`, price `price_1UiNzrISCz7PyaP9eBrQWr7G`, link `plink_1UiNzsISCz7PyaP9R3BPWPEv` (`https://buy.stripe.com/aFaeVe2dmc3L6VP4LP9fW0Z`)
  - **Site (£2,490, one-time)**: product `prod_Vjrj3Eth7aQaBp`, price `price_1UiNzsISCz7PyaP9OAk8i9qy`, link `plink_1UiNztISCz7PyaP9aBOgblh4` (`https://buy.stripe.com/eVqbJ27xG7Nvgwp9259fW10`)
  - **Hosted Batch API (£99/month, recurring licensed)**: product `prod_Vjrj0eqAjhir6c`, price `price_1UiNztISCz7PyaP93fFEnFwS`, link `plink_1UiNzuISCz7PyaP9PC6T3Dmu` (`https://buy.stripe.com/eVqeVe19ic3Ldkdgux9fW11`)
  - **Webhook endpoint**: `we_1UiO09ISCz7PyaP9fEGV7tCA` (`https://pagetree.dev/api/stripe`, `status: enabled`, `livemode: true`; secret in `PAGETREE_STRIPE_WEBHOOK_SECRET` and Worker secret `STRIPE_WEBHOOK_SECRET`).
- **Sandbox billing E2E**: proven end to end on ALGD Tests sandbox (`acct_1UKdiKRCupACf0ZE`, `plink_1UiNtBRCupACf0ZEbjgGz9hK`) with card `4242…` in headless Playwright → `/claim` issued `PGT1` key → unlocked in browser WebCrypto → verified offline by Rust `pagetree licence verify`.

## Measured numbers (fresh-clone full scoreboard `ea2a62e` + Wave 4 hardening)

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
| UA-2 remediation (`--ua2 --rebuild`) | 20/20 (100%) synth; 35/35 (100%) stratified 7-pub real | ≥95% | pass |
| J8 fixtures role accuracy / exact | 88.8% / 78.9% (N=19) | ≥80% | pass |
| J8 strict UA-1 role accuracy / exact | 41.0% / 0.7% (N=152) | ≥80% | fail (M1 cut rule) |
| J8 real-tagged role accuracy / exact | 38.6% / 0.5% (N=376) | ≥80% | fail (M1 cut rule) |
| J5 source-truth role F1 / exact | 100.0% / 100.0% (N=20) | ≥85% (M2) | pass |
| J7 end-to-end (remediated docs) | 20/20 = 100.0% | gate | pass |
| Throughput & RSS | 418 p/s (1c synth), 410 p/s (8c 10,066 real pages), 282 MB RSS (2,000p) | 20 p/s, <1.5 GB | pass |
| Hosted API (`crates/api`) | 12/12 tests (auth, isolation, 0-retention, 429, live-key guard), p95 9.94 ms/page | ≤2 s/page p95 | pass |
| WASM browser checker (`crates/wasm`) | 384 KB gzipped, verified live on https://pagetree.dev/ | ≤6 MB gzip | pass |
| Parser fuzzing (`fuzz/`) | 2,340,504 libFuzzer runs across 5 targets, 0 crashes (smoke pass) | ≥1 h/parser before M2 | in progress |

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

## Next actions (post-v0.1.0 / M2-M4)

1. Run the Charter §7 1 h/parser `cargo-fuzz` soak across all 5 targets (`fuzz_lexer_xref`,
   `fuzz_content`, `fuzz_fonts_cmaps`, `fuzz_xmp`, `fuzz_forms`).
2. Add Cloudflare Email Sending DNS verification (`licence@pagetree.dev`) and monitor the first
   real customer purchase / webhook delivery in Stripe events.
3. Continue closing the J8 real-document semantic gap (41.0% strict / 38.6% real-tagged) and build
   the M4 desktop structure editor (Tauri).

## Open merges

None; all worktrees removed and working tree clean on `main`.

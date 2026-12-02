# Scoreboard

Every row is produced by `bench/scoreboard` on this machine. Numbers in the README, the product
page and the charter's release notes must come from a run of the released build, not from an
agent's report. Targets are the M1–M4 gates in `docs/CHARTER.md`.

| Run | Commit | Docs | J1 fixed pass | J3 SSIM | J4 text | J8 role F1 | J5 role F1 | J6 integrity | Checker agree |
|---|---|---|---|---|---|---|---|---|
| 2026-12-02 19:02 | 496deda | 12 | 83% | 1.0000 | 100.0% | 100.0% | 38.9% | 100% | 58% |

## Run 2026-12-02 19:02 — commit `496deda`

Contract v2; veraPDF 1.30.4; docs=12; strip-and-rebuild docs=5; checker sample=12

| Component | Judge | Result | Target | Status |
|---|---|---|---|---|
| C7 verify | J1 checker agreement | 58.3% (7/12) | ≥99.5% | FAIL |
| C2 pdftext | J4 text fidelity | 100.00% | ≥99.9% | PASS |
| C1 pdfobj | J6 structural integrity | 100% (12/12) | 100% | PASS |
| C4 structgen | J1 fixed docs pass veraPDF | 83.3% (10/12) | M1 gate | FAIL |
| C4 structgen | J8 role accuracy (strip & rebuild) | 100.0% over 5 docs | ≥80% | PASS |
| C4 structgen | J8 reading-order tau | 1.000 | ≥0.95 | PASS |
| C4 structgen | J8 exact structure | 100% | ≥80% | PASS |
| C3 layout | J5 role F1 (HTML source truth) | 38.9% over 4 docs | ≥85% (M2) | FAIL |
| C3 layout | J5 exact structure | 0% | ≥85% (M2) | FAIL |
| C1/C8 | J3 render SSIM mean / min | 1.000000 / 1.000000 | ≥0.999 / ≥0.995 | PASS |
| C8 pipeline | J7 end-to-end | 83.3% (10/12) | M1 gate | FAIL |

Per document:

| Document | Before | After | SSIM | Text | Integrity | Role acc | Tau | Exact |
|---|---|---|---|---|---|---|---|---|
| 5-t01-pass-a.pdf | PASS | PASS | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 5-t02-pass-a.pdf | PASS | PASS | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 5-t03-pass-a.pdf | PASS | PASS | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 5-t04-pass-a.pdf | PASS | PASS | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 5-t05-pass-a.pdf | PASS | PASS | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 7.1-t01-pass-a.pdf | PASS | FAIL | 1.0 | 1.0 | True | - | - | - |
| 7.1-t01-pass-b.pdf | PASS | PASS | 1.0 | 1.0 | True | - | - | - |
| 7.1-t02-pass-a.pdf | PASS | FAIL | 1.0 | 1.0 | True | - | - | - |
| doc1.pdf | FAIL | PASS | 1.0 | 1.0 | True | - | - | - |
| doc2.pdf | FAIL | PASS | 1.0 | 1.0 | True | - | - | - |
| doc3.pdf | FAIL | PASS | 1.0 | 1.0 | True | - | - | - |
| doc4.pdf | FAIL | PASS | 1.0 | 1.0 | True | - | - | - |


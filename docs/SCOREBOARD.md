# Scoreboard

Every row is produced by `bench/scoreboard` on this machine. Numbers in the README, the product
page and the release notes must come from a run of the released build, not from an agent's
report. Targets are the M1–M4 gates in `docs/CHARTER.md`.

The merge gate is the **Regress** column: any pass→fail regression fails the run. `real-ua1` is
real publications that pass veraPDF UA-1; `sample/ua1` is conformance fixtures and is reported
separately.

| Run | Commit | Docs | Regress | J1 revised | J8 tagged | J8 fixtures | J5 | J3 SSIM | J4 text | J6 | Checker |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02 20:41 | d32cfac | 31 | 0 | 81% | 6.2% | 87.5% | 100.0% | 1.0000 | 100.0% | 100% | 78% |

## Run 2026-12-02 20:41 — commit `d32cfac`

Contract v3; veraPDF 1.30.4; strict=8/74; real-tagged=8/205; fixtures=5; synthetic=10; strip-and-rebuild=12; checker sample=40

| Component | Judge | Result | Target | Status |
|---|---|---|---|---|
| C8 pipeline | J1 pass→fail regressions | 0 | 0 | PASS |
| C7 verify | J1 checker agreement | 77.5% (31/40) | ≥99.5% | FAIL |
| C2 pdftext | J4 text fidelity | 100.00% | ≥99.9% | PASS |
| C1 pdfobj | J6 structural integrity | 100% (31/31) | 100% | PASS |
| C8 pipeline | J1 remediation pass (changed docs) | 100.0% (10/10) | gate | PASS |
| C8 pipeline | J1 no-harm preserved (tagged) | 100.0% (16/16) | 100% | PASS |
| C4 structgen | J8 strict UA-1 role accuracy / exact | 11.6% / 0% (4 docs) | ≥80% | FAIL |
| C4 structgen | J8 real-tagged role accuracy / exact | 6.2% / 0% (4 docs) | ≥80% | FAIL |
| C4 structgen | J8 fixtures role accuracy / exact | 87.5% / 75% (4 docs) | ≥80% | PASS |
| C4 structgen | J8 rebuilt docs pass veraPDF | 50.0% (6/12) | gate | FAIL |
| C3 layout | J5 source-truth role F1 / exact | 100.0% / 100% (10 docs) | ≥85% (M2) | PASS |
| C1/C8 | J3 render SSIM mean / min | 1.000000 / 1.000000 | ≥0.999 / ≥0.995 | PASS |
| C8 pipeline | J7 end-to-end (remediated docs) | 100.0% (10 docs) | gate | PASS |

Per document:

| Document | Set | Before | After | Regress | SSIM | Text | Integrity | Role acc | Tau | Exact |
|---|---|---|---|---|---|---|---|---|---|---|
| 88421c0cf95b5158.pdf | real | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False |
| 375ad2ad3ee6a6b9.pdf | real | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False |
| a7a413e6894600bb.pdf | real | PASS | PASS | False | 1.0 | 1.0 | True | 0.2749 | 0.6077 | False |
| 1780cb5bc7785403.pdf | real | PASS | PASS | False | 1.0 | 1.0 | True | 0.1875 | 1.0 | False |
| 2061295b56a2227f.pdf | real | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - |
| e9a9567a51d22ef2.pdf | real | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - |
| 2820544b9a9ffd41.pdf | real | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - |
| 9c4e24a7db0256e2.pdf | real | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - |
| 643103daa8dbe826.pdf | tagged | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.25 | 1.0 | False |
| 2d30b9ad75a34e8d.pdf | tagged | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False |
| 7ac47500c3c38910.pdf | tagged | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False |
| c49f6fce042370fe.pdf | tagged | ERROR | ERROR | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False |
| 0bdb67367dc4adfe.pdf | tagged | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - |
| 1181e7db487ea57a.pdf | tagged | ERROR | ERROR | False | 1.0 | 1.0 | True | - | - | - |
| a8375d9ea694d782.pdf | tagged | ERROR | ERROR | False | 1.0 | 1.0 | True | - | - | - |
| 1c786feb2672b595.pdf | tagged | ERROR | ERROR | False | 1.0 | 1.0 | True | - | - | - |
| 8b9f616d-5-t05-pass-a.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 38c7e8a9-7.1-t03-pass-b.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 97831d41-7.1-t02-pass-b.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False |
| 12840f1f-7.1-t09-pass-a.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 17654196-7.1-t05-pass-a.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc19.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc13.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc20.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc10.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc11.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc3.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc17.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc6.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc14.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc18.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |

## Run 2026-12-02 20:32 — commit `9c12669`

Contract v3; veraPDF 1.30.4; strict=0/0; real-tagged=8/205; fixtures=5; synthetic=10; strip-and-rebuild=8; checker sample=40

| Component | Judge | Result | Target | Status |
|---|---|---|---|---|
| C8 pipeline | J1 pass→fail regressions | 0 | 0 | PASS |
| C7 verify | J1 checker agreement | 77.5% (31/40) | ≥99.5% | FAIL |
| C2 pdftext | J4 text fidelity | 100.00% | ≥99.9% | PASS |
| C1 pdfobj | J6 structural integrity | 100% (23/23) | 100% | PASS |
| C8 pipeline | J1 remediation pass (changed docs) | 100.0% (10/10) | gate | PASS |
| C8 pipeline | J1 no-harm preserved (tagged) | 100.0% (8/8) | 100% | PASS |
| C4 structgen | J8 strict UA-1 role accuracy / exact | 0.0% / 0% (0 docs) | ≥80% | FAIL |
| C4 structgen | J8 real-tagged role accuracy / exact | 6.2% / 0% (4 docs) | ≥80% | FAIL |
| C4 structgen | J8 fixtures role accuracy / exact | 87.5% / 75% (4 docs) | ≥80% | PASS |
| C4 structgen | J8 rebuilt docs pass veraPDF | 50.0% (4/8) | gate | FAIL |
| C3 layout | J5 source-truth role F1 / exact | 100.0% / 100% (10 docs) | ≥85% (M2) | PASS |
| C1/C8 | J3 render SSIM mean / min | 1.000000 / 1.000000 | ≥0.999 / ≥0.995 | PASS |
| C8 pipeline | J7 end-to-end (remediated docs) | 100.0% (10 docs) | gate | PASS |

Per document:

| Document | Set | Before | After | Regress | SSIM | Text | Integrity | Role acc | Tau | Exact |
|---|---|---|---|---|---|---|---|---|---|---|
| 643103daa8dbe826.pdf | tagged | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.25 | 1.0 | False |
| 2d30b9ad75a34e8d.pdf | tagged | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False |
| 7ac47500c3c38910.pdf | tagged | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False |
| c49f6fce042370fe.pdf | tagged | ERROR | ERROR | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False |
| 0bdb67367dc4adfe.pdf | tagged | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - |
| 1181e7db487ea57a.pdf | tagged | ERROR | ERROR | False | 1.0 | 1.0 | True | - | - | - |
| a8375d9ea694d782.pdf | tagged | ERROR | ERROR | False | 1.0 | 1.0 | True | - | - | - |
| 1c786feb2672b595.pdf | tagged | ERROR | ERROR | False | - | 1.0 | True | - | - | - |
| 8b9f616d-5-t05-pass-a.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 38c7e8a9-7.1-t03-pass-b.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 97831d41-7.1-t02-pass-b.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False |
| 12840f1f-7.1-t09-pass-a.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 17654196-7.1-t05-pass-a.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc19.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc13.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc20.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc10.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc11.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc3.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc17.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc6.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc14.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc18.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |

## Run 2026-12-02 20:23 — commit `dc0b1bc`

Contract v3; veraPDF 1.30.4; strict=0/0; real-tagged=6/205; fixtures=5; synthetic=10; strip-and-rebuild=8; checker sample=40

| Component | Judge | Result | Target | Status |
|---|---|---|---|---|
| C8 pipeline | J1 pass→fail regressions | 0 | 0 | PASS |
| C7 verify | J1 checker agreement | 77.5% (31/40) | ≥99.5% | FAIL |
| C2 pdftext | J4 text fidelity | 100.00% | ≥99.9% | PASS |
| C1 pdfobj | J6 structural integrity | 100% (21/21) | 100% | PASS |
| C8 pipeline | J1 remediation pass (changed docs) | 100.0% (10/10) | gate | PASS |
| C8 pipeline | J1 no-harm preserved (tagged) | 100.0% (6/6) | 100% | PASS |
| C4 structgen | J8 strict UA-1 role accuracy / exact | 0.0% / 0% (0 docs) | ≥80% | FAIL |
| C4 structgen | J8 real-tagged role accuracy / exact | 6.2% / 0% (4 docs) | ≥80% | FAIL |
| C4 structgen | J8 fixtures role accuracy / exact | 87.5% / 75% (4 docs) | ≥80% | PASS |
| C4 structgen | J8 rebuilt docs pass veraPDF | 50.0% (4/8) | gate | FAIL |
| C3 layout | J5 source-truth role F1 / exact | 100.0% / 100% (10 docs) | ≥85% (M2) | PASS |
| C1/C8 | J3 render SSIM mean / min | 1.000000 / 1.000000 | ≥0.999 / ≥0.995 | PASS |
| C8 pipeline | J7 end-to-end (remediated docs) | 100.0% (10 docs) | gate | PASS |

Per document:

| Document | Set | Before | After | Regress | SSIM | Text | Integrity | Role acc | Tau | Exact |
|---|---|---|---|---|---|---|---|---|---|---|
| 643103daa8dbe826.pdf | tagged | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.25 | 1.0 | False |
| 2d30b9ad75a34e8d.pdf | tagged | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False |
| 7ac47500c3c38910.pdf | tagged | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False |
| c49f6fce042370fe.pdf | tagged | ERROR | ERROR | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False |
| 0bdb67367dc4adfe.pdf | tagged | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - |
| 1181e7db487ea57a.pdf | tagged | ERROR | ERROR | False | 1.0 | 1.0 | True | - | - | - |
| 8b9f616d-5-t05-pass-a.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 38c7e8a9-7.1-t03-pass-b.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 97831d41-7.1-t02-pass-b.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False |
| 12840f1f-7.1-t09-pass-a.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True |
| 17654196-7.1-t05-pass-a.pdf | fixture | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc19.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc13.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc20.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc10.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc11.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc3.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc17.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc6.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc14.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |
| doc18.pdf | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - |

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


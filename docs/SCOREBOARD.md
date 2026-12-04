# Scoreboard

Every row is produced by `bench/scoreboard` on this machine. Numbers in the README, the product
page and the release notes must come from a run of the released build, not from an agent's
report. Targets are the M1–M4 gates in `docs/CHARTER.md`.

The merge gate is the **Regress** column: any pass→fail regression fails the run. `real-ua1` is
real publications that pass veraPDF UA-1; `sample/ua1` is conformance fixtures and is reported
separately. Full real sets are scored at every checkpoint (`bench/scoreboard --full`).

| Run | Commit | Docs | Regress | VP Err | J8 Rebuilt PASS | J8 tagged | J8 fixtures | J5 | J3 SSIM | J4 text | J6 | Checker |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-04 00:04 | b8d4a92 | 416 (FULL) | 0 | 0 | 100.0% (376/376) | 40.8% (N=376) | 90.1% (N=19) | 100.0% (N=20) | 1.0000 | 100.0% | 100% | 100.0% (297/297) |

## Run 2026-12-04 00:04 — commit `b8d4a92` (FULL)

Contract v3; veraPDF 1.30.4; strict=152/152; real-tagged=376/376; fixtures=20/20; synthetic=20/20; unique-docs=416; strip-and-rebuild=395 (real=376); checker_ua1=297/297; checker_ua2=138/138

| Component | Judge | Result | Target | Status |
|---|---|---|---|---|
| C8 pipeline | J1 pass→fail regressions | 0 (N=416) | 0 | PASS |
| C13 bench | J1 veraPDF ERROR results | 0 before / 0 after / 0 rebuilt (N=416) | 0 | PASS |
| C7 verify | J1 checker agreement (UA-1) | 100.0% (297/297; FP=0, FN=0) | ≥99.5% | PASS |
| C7 verify | J2 checker agreement (UA-2) | 100.0% (138/138; FP=0, FN=0) | ≥99.0% (M2) | PASS |
| C2 pdftext | J4 text fidelity | 100.00% (N=416) | ≥99.9% | PASS |
| C1 pdfobj | J6 structural integrity | 100.0% (416/416) | 100% | PASS |
| C8 pipeline | J1 remediation pass (changed docs) | 100.0% (20/20) | gate | PASS |
| C8 pipeline | J1 no-harm preserved (tagged) | 100.0% (376/376) | 100% | PASS |
| C4 structgen | J8 strict UA-1 role accuracy / exact | 43.3% / 0.7% (N=152) | ≥80% | FAIL |
| C4 structgen | J8 real-tagged role accuracy / exact | 40.8% / 0.5% (N=376) | ≥80% | FAIL |
| C4 structgen | J8 fixtures role accuracy / exact | 90.1% / 78.9% (N=19) | ≥80% | PASS |
| C4 structgen | J8 rebuilt real docs pass veraPDF | 100.0% (376/376; err=0) | ≥95% | PASS |
| C4 structgen | J8 rebuilt all docs pass veraPDF | 100.0% (395/395; err=0) | ≥95% | PASS |
| C3 layout | J5 source-truth role F1 / exact | 100.0% / 100.0% (N=20) | ≥85% (M2) | PASS |
| C1/C8 | J3 render SSIM mean / min | 1.000000 / 1.000000 (N=416) | ≥0.999 / ≥0.995 | PASS |
| C8 pipeline | J7 end-to-end (remediated docs) | 100.0% (20/20) | gate | PASS |

### J8 by publisher

| Publisher | N | Scored | Role acc | Coverage | Order tau | Exact | Rebuilt PASS | Rebuilt ERROR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ca-partner | 11 | 11 | 33.6% | 53.7% | 0.903 | 0/11 | 11/11 (100.0%) | 0 |
| corporate-reports | 34 | 34 | 34.0% | 65.2% | 0.885 | 0/34 | 34/34 (100.0%) | 0 |
| courts.ca.gov | 194 | 194 | 43.9% | 63.2% | 0.924 | 1/194 | 194/194 (100.0%) | 0 |
| eu-publications | 35 | 35 | 45.1% | 72.8% | 0.934 | 1/35 | 35/35 (100.0%) | 0 |
| uk-gov.uk | 35 | 35 | 45.6% | 75.2% | 0.956 | 0/35 | 35/35 (100.0%) | 0 |
| universities | 32 | 32 | 39.7% | 61.2% | 0.652 | 0/32 | 32/32 (100.0%) | 0 |
| us-federal | 35 | 35 | 24.6% | 55.5% | 0.905 | 0/35 | 35/35 (100.0%) | 0 |

### veraPDF ERROR list

None (0 files).

### Per document

| Document | Set | Publisher | Before | After | Regress | SSIM | Text | Integrity | Role acc | Tau | Exact | Rebuilt VP |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0227e92eade5f057.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3647 | 0.9102 | False | PASS |
| 02469578498fc498.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8642 | 0.9734 | False | PASS |
| 0258b5cee1fffe7c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2478 | 0.9576 | False | PASS |
| 03212f6e3208ec25.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3182 | 1.0 | False | PASS |
| 03aa0b0d28b8a119.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8621 | 0.9221 | False | PASS |
| 040084281aca1838.pdf | real/tagged | uk-gov.uk | PASS | PASS | False | 1.0 | 1.0 | True | 0.4753 | 0.9818 | False | PASS |
| 04a755ece991d9f6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7571 | 0.9476 | False | PASS |
| 09b8a3ec8cf3e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.507 | 0.9473 | False | PASS |
| 0bdb67367dc4adfe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2886 | 0.9589 | False | PASS |
| 0daf982dacd7dadf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5827 | 0.9874 | False | PASS |
| 0e5b94ac02f3ab7a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6629 | 0.9273 | False | PASS |
| 0eb6370c3b5c91c2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3333 | 0.8673 | False | PASS |
| 102957ba19388d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2193 | 0.8479 | False | PASS |
| 1181e7db487ea57a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6738 | 0.9646 | False | PASS |
| 1780cb5bc7785403.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3636 | 1.0 | False | PASS |
| 187ee7bdd6a569ab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4545 | 0.9635 | False | PASS |
| 1af722a7e90c86f7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6842 | 0.996 | False | PASS |
| 1bd962b3c5ed8714.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 1c786feb2672b595.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4535 | 0.8371 | False | PASS |
| 1cbdc2b1591f1f44.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7421 | 0.9924 | False | PASS |
| 2061295b56a2227f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.661 | 0.9938 | False | PASS |
| 209b44721652c451.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2732 | 0.9928 | False | PASS |
| 2293aa77475b3fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5777 | 0.9244 | False | PASS |
| 22d957d2153caa13.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.53 | 0.876 | False | PASS |
| 2489f841b10e4a45.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2099 | 0.971 | False | PASS |
| 2820544b9a9ffd41.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3036 | 0.5911 | False | PASS |
| 28e4a8e4742642ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 2ade137974c556e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.8966 | False | PASS |
| 2d30b9ad75a34e8d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.8667 | False | PASS |
| 302a8d8c64075919.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8244 | 0.9802 | False | PASS |
| 3099b49cbe1b4bf5.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 30d64d3bf4fc5fb8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2651 | 0.9993 | False | PASS |
| 347e398348ed5610.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2776 | 0.8086 | False | PASS |
| 350d3d6055efc597.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3217 | 0.508 | False | PASS |
| 363c51f354ae9bb2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 36b518924955a91e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7955 | 0.9817 | False | PASS |
| 375ad2ad3ee6a6b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1829 | 0.9827 | False | PASS |
| 37d45d4666925280.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4747 | 0.9979 | False | PASS |
| 3a50c81aa7f4b236.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7024 | 0.9205 | False | PASS |
| 3bbdfb20b7e5333a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 4153e7ee45976542.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.776 | 0.9736 | False | PASS |
| 48fc56cbcc5ce1a1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3891 | 0.9982 | False | PASS |
| 49cd15d2ac5802c7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5333 | 0.9368 | False | PASS |
| 4a2fb2b56dab127b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.502 | 0.9426 | False | PASS |
| 4a8b0f23a7dce7fc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1935 | 0.8947 | False | PASS |
| 4a9083959d57bb8e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.513 | 0.9366 | False | PASS |
| 4ac170a756be8fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1579 | 0.8836 | False | PASS |
| 4aeed97c95cbf9c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8142 | 1.0 | False | PASS |
| 4ce52452c732a9b4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 0.8567 | False | PASS |
| 50382bb3f655673a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2807 | 1.0 | False | PASS |
| 511ed34d12fb71f4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.9143 | 0.9944 | False | PASS |
| 53e5e2e82746e1b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7915 | 0.9783 | False | PASS |
| 54c16139ee56eab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 5adeb07965faa098.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7083 | 0.9141 | False | PASS |
| 5c88c4f2aa117e27.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3261 | 0.335 | False | PASS |
| 5fe160f4a9d2e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8286 | 1.0 | False | PASS |
| 6188f7f6456585b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6455 | 0.9301 | False | PASS |
| 61f11007cfb9847a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5025 | 0.9733 | False | PASS |
| 620bf3962d64a61e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.281 | 0.8185 | False | PASS |
| 62d868114ed67821.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1918 | 1.0 | False | PASS |
| 65536c67ad95d72f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 66c2a71927691108.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2168 | 0.8442 | False | PASS |
| 66f46736323f10a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2448 | 0.9834 | False | PASS |
| 6772dbc031ae2bbb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2258 | 0.958 | False | PASS |
| 68cffe023a0ff4cf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8732 | 1.0 | False | PASS |
| 6b3ca3ea7a8ffc31.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1407 | 0.8242 | False | PASS |
| 7112dbd75bff79fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7366 | 0.9523 | False | PASS |
| 7149b4b65e782cdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 71a6fde64489ba1c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5322 | 0.9312 | False | PASS |
| 71cff66bce04c2dc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7424652cd969a9a9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5272 | 0.9475 | False | PASS |
| 75e269f8dbb91ced.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5962 | 0.9675 | False | PASS |
| 76b1b512b398dd69.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7692 | 0.9167 | False | PASS |
| 784f30d25b8b220e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4797 | 0.9658 | False | PASS |
| 78e185b5d2d31e8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5686 | 0.9488 | False | PASS |
| 7ad0a3c095f1f88e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7401 | 1.0 | False | PASS |
| 7c55210219513a7e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1098 | 0.7223 | False | PASS |
| 7dc74d667024d524.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7ef092deed8e28de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 80d468fd841d7927.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3633 | 0.9514 | False | PASS |
| 80f3c6b652bff754.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8763a620b1da5979.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5747 | 1.0 | False | PASS |
| 88421c0cf95b5158.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.456 | 0.7965 | False | PASS |
| 8ac802a12a4250a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8f46d4313e8b0acd.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5665 | 0.9131 | False | PASS |
| 903069d3ab4191ba.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5739 | 0.9501 | False | PASS |
| 90bb54caa4a01cfa.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 92e7a34d1e194096.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5168 | 0.9477 | False | PASS |
| 935b8bb2ef98dda7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7345 | 0.9461 | False | PASS |
| 96f3bc5d0da97b77.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7385 | 0.9766 | False | PASS |
| 971f0a0c39a50b0c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5931 | 0.8965 | False | PASS |
| 97855261f8d8f28b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.25 | 0.7757 | False | PASS |
| 9915a2758ab0b323.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3493 | 0.7745 | False | PASS |
| 9adf1b577c5f10e1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4247 | 0.8804 | False | PASS |
| 9c1e94eb0020f656.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2188 | 0.8265 | False | PASS |
| 9c4e24a7db0256e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6964 | 1.0 | False | PASS |
| 9d3e7c016b5d69d8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 9f4de6d32ea64058.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2069 | 0.9539 | False | PASS |
| 9ff63b102f0e038b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4828 | 0.882 | False | PASS |
| a12610ded7899bdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4459 | 1.0 | False | PASS |
| a4d38174b262d426.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5625 | 1.0 | False | PASS |
| a7a413e6894600bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8503 | 0.4971 | False | PASS |
| a8375d9ea694d782.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5865 | 0.972 | False | PASS |
| a8c73e9e5ec0f7a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a9d32cd6acbe66bf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6829 | 1.0 | False | PASS |
| aa88c871b15ede3e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7308 | 0.9939 | False | PASS |
| aae54ab85548baab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1579 | 0.8836 | False | PASS |
| ab73991c69039503.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7697 | 0.9675 | False | PASS |
| ad32fc2d17f5446a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4255 | 1.0 | False | PASS |
| ad6d5ab371e1f730.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1444 | 0.889 | False | PASS |
| ad82cf06df16a422.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4013 | 0.9438 | False | PASS |
| adcc3a270c38cab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6742 | 0.9881 | False | PASS |
| ae23a1bcc7df591a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4167 | 0.9834 | False | PASS |
| b0017283a7131756.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1944 | 1.0 | False | PASS |
| b23c91a03aa3de99.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6417 | 0.994 | False | PASS |
| b7acb5c421094788.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8919 | 1.0 | False | PASS |
| b822acc3eb7f8a4e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4715 | 0.9566 | False | PASS |
| bafbb7458e8d4c83.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5616 | 1.0 | False | PASS |
| bd958634ab157f01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2151 | 0.9466 | False | PASS |
| c2364dd54341596a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3504 | 0.791 | False | PASS |
| c23afe22fdf6870d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4444 | 0.9404 | False | PASS |
| c2c2c9c228032d12.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6045 | 0.8114 | False | PASS |
| c2d57ed0540b61ce.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4038 | 0.9515 | False | PASS |
| c4805003b0e6339f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6452 | 0.8419 | False | PASS |
| c49f6fce042370fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5816 | 0.993 | False | PASS |
| d201de7a2bbbf7c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7569 | 0.728 | False | PASS |
| d2471b7030551253.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7304 | 0.9257 | False | PASS |
| d4e6549121fa33d2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7123 | 0.8937 | False | PASS |
| d68b31e0da8270bc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.682 | 0.9122 | False | PASS |
| da76a667da2741de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8735 | 0.9793 | False | PASS |
| dadc8f6597b1e069.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5532 | 0.9469 | False | PASS |
| dadf4fa7819e7240.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4954 | 0.9553 | False | PASS |
| daea82ebd310a76c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.575 | 0.9038 | False | PASS |
| e0114f0cd7adf234.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1957 | 0.9567 | False | PASS |
| e0845f3116d58430.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4689 | 0.8989 | False | PASS |
| e6b9e1fa35c3047f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8994 | 0.9463 | False | PASS |
| e7274a21c5f89fac.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2121 | 0.8638 | False | PASS |
| e8edf7f502f2f96f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| e9a9567a51d22ef2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4662 | 0.9807 | False | PASS |
| e9d7ab4c0e296a01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1084 | 0.6777 | False | PASS |
| eaaf68fcc4e2f210.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ece56847aee0042c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ee6a4fc5d8db44ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5495 | 0.8471 | False | PASS |
| f1813f6bd79341a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3864 | 0.878 | False | PASS |
| f30848073f05030b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5532 | 0.9848 | False | PASS |
| f531745ba1cfb288.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0196 | 0.9327 | False | PASS |
| f821eb355c7d3f14.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5581 | 0.9139 | False | PASS |
| f95670219896f0bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4444 | 0.9404 | False | PASS |
| f95e76bf946f7d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.15 | 0.9487 | False | PASS |
| fb9e177af75aeedb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0505 | 0.7916 | False | PASS |
| fc88a807a6e1bd07.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0698 | 0.9048 | False | PASS |
| fe83c4455b17aa9a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.736 | 0.9776 | False | PASS |
| 0078511ed90bd371.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5455 | 0.8519 | False | PASS |
| 00df96c253c861e4.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3544 | 0.9545 | False | PASS |
| 060f5c86885e5894.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3212 | 0.9846 | False | PASS |
| 0619c0d75772f7cd.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0591 | 0.82 | False | PASS |
| 06365638366ede99.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6667 | 0.9877 | False | PASS |
| 0638730a62701811.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5418 | 0.9596 | False | PASS |
| 066c096b061b726d.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2096 | 0.8492 | False | PASS |
| 099d910cd35521d5.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3567 | 0.9999 | False | PASS |
| 0b81b0ef20837653.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5345 | 0.9575 | False | PASS |
| 0bcc66ac014ae9a0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4243 | 0.8215 | False | PASS |
| 0c0e0f5fa179b20e.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8044 | False | PASS |
| 0d03493c5410581f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5714 | 0.8457 | False | PASS |
| 0f7d72a72daeb9eb.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8634 | False | PASS |
| 11801353ab959ee0.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2119 | 0.9267 | False | PASS |
| 1204baf733d8a2e5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3936 | 0.9478 | False | PASS |
| 1847676e819915c2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1783 | 0.9006 | False | PASS |
| 18732764e97b1b10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4167 | 0.992 | False | PASS |
| 1d028f02c0ae44da.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5833 | 0.8972 | False | PASS |
| 1ecc8c21a7fb5727.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.453 | 0.9614 | False | PASS |
| 24580d411b0a48c4.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6471 | 0.9989 | False | PASS |
| 254edbdb0495c2fe.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5114 | 0.8933 | False | PASS |
| 262f54cc3967bb42.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7143 | 0.9909 | False | PASS |
| 28097cf281713266.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5576 | 0.9684 | False | PASS |
| 288b62a4917f3bc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2183 | 0.9245 | False | PASS |
| 28bb94978a2bfcf2.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7903 | 0.9946 | False | PASS |
| 2b65008c56f1d198.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2891 | 0.8689 | False | PASS |
| 2b74634802c971bb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0196 | 1.0 | False | PASS |
| 2c61e9f529b43f90.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5517 | 0.9963 | False | PASS |
| 2d1a1c9be8b50a68.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7979 | False | PASS |
| 2d2381d62c7c77ed.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5503 | 0.9438 | False | PASS |
| 2db7aadcd3893229.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.92 | 0.9273 | False | PASS |
| 2f87749ae9ee9406.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2427 | 0.2333 | False | PASS |
| 2fb007aecb37f53f.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4066 | 0.5226 | False | PASS |
| 306c002fd1ee7228.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4161 | 0.9626 | False | PASS |
| 309576ffc34faebf.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.626 | 0.9534 | False | PASS |
| 30f6cddc115bf239.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.245 | 0.9646 | False | PASS |
| 313d6c615461c493.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.625 | 0.9993 | False | PASS |
| 31b3e2428628e8d2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9347 | 0.9659 | False | PASS |
| 31c6677632720b8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5234 | 0.9434 | False | PASS |
| 33ca48e36042cc06.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0677 | 0.8494 | False | PASS |
| 33f6a253b62efed9.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6508 | 1.0 | False | PASS |
| 3486cf0ad8340149.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1558 | 0.9288 | False | PASS |
| 34c932f5dbd0d1cc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8166 | 0.9384 | False | PASS |
| 3623e0b8b0e42be1.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1142 | 0.9143 | False | PASS |
| 37271b1f73002f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.129 | 1.0 | False | PASS |
| 377e0b3dbb2b4969.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.38 | 0.5237 | False | PASS |
| 37f7742c73ff0d1c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2355 | 0.9128 | False | PASS |
| 384194ae1351018e.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2362 | 0.9014 | False | PASS |
| 399d83209303a71a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7333 | 1.0 | False | PASS |
| 39aa43a2f4b764d0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4725 | 0.5877 | False | PASS |
| 39fbab70d30697c8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5956 | 0.7984 | False | PASS |
| 3a00d0c1a1d6d3a8.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2166 | 0.9325 | False | PASS |
| 3e6442977261ba78.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3387 | 0.9998 | False | PASS |
| 3f17196e4cb9de07.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3919 | 1.0 | False | PASS |
| 3f869fdb39459be2.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0385 | 0.9362 | False | PASS |
| 41e82099a8f520cf.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5313 | 0.9619 | False | PASS |
| 474659e3035daee5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9048 | 0.9967 | False | PASS |
| 48cc635f8996152c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3747 | 0.9302 | False | PASS |
| 4b465728240cf976.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3386 | 0.9016 | False | PASS |
| 4b65d39bba7b8b3b.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3126 | 0.3624 | False | PASS |
| 4c9497afcbec1636.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5915 | 0.9415 | False | PASS |
| 4cdae2a0638d6b7a.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4939 | 0.9496 | False | PASS |
| 4cfa79966b41d46c.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4341 | 0.9355 | False | PASS |
| 4e544783224c0def.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.75 | 1.0 | False | PASS |
| 4f156769e328ebdf.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3706 | 0.2215 | False | PASS |
| 4f15acc11376506b.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4158 | 0.9695 | False | PASS |
| 506d4b9bc4b5bc02.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5533 | 0.4471 | False | PASS |
| 527e808af0ce1b29.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4767 | 0.4002 | False | PASS |
| 54734b102a1cf069.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2615 | 0.9179 | False | PASS |
| 557de0a6e2e0dad0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0392 | 0.8697 | False | PASS |
| 569feef1b0c355d6.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1306 | 0.9074 | False | PASS |
| 57244f6422e357d7.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2454 | 0.913 | False | PASS |
| 57e4e6c6e39b49a8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.66 | 0.95 | False | PASS |
| 5816acd8427cdae6.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8008 | 0.9564 | False | PASS |
| 585046755a1154a7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4658 | 0.9875 | False | PASS |
| 5dcb5a1c97b55a7b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4 | 1.0 | False | PASS |
| 5f5ccd0c83c35b86.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7152 | 0.9991 | False | PASS |
| 61ae00aed538c28a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4091 | 1.0 | False | PASS |
| 61bb4d52fa8c218d.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2052 | 0.9305 | False | PASS |
| 61ecaec9a8d00c8d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1345 | 0.924 | False | PASS |
| 6371f87166e4b93f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5385 | 0.9842 | False | PASS |
| 643103daa8dbe826.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6375 | 0.9008 | False | PASS |
| 6489119ace4045be.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7704 | 1.0 | False | PASS |
| 66aa6f9f6cd3dd44.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3318 | 0.9682 | False | PASS |
| 66effe1663511db5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4348 | 0.9048 | False | PASS |
| 685d7b1a5b2d200a.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5246 | 1.0 | False | PASS |
| 68fdf9db386ef1c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8353 | False | PASS |
| 69cf35bd8f103a1b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7413 | 0.99 | False | PASS |
| 6ade82c46d748dc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0931 | 0.9097 | False | PASS |
| 6d42ea05f8b8b3ec.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4181 | 0.849 | False | PASS |
| 6e29e9f330a41eab.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0909 | 0.3333 | False | PASS |
| 6ef0fc48e4382c3f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4196 | 0.9824 | False | PASS |
| 7165610594367362.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0541 | 0.6907 | False | PASS |
| 72136f4ec750020c.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3177 | 0.9342 | False | PASS |
| 722639ba7bfd6f53.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2164 | 0.9189 | False | PASS |
| 737e52e24d75ea07.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1861 | 0.9105 | False | PASS |
| 73c0f79727bc1e8a.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2618 | 0.9009 | False | PASS |
| 744c96f565405c03.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5787 | 0.9445 | False | PASS |
| 74ff8a80f72a8f94.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4107 | 0.9463 | False | PASS |
| 764432bd9da00ca1.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3878 | 0.8321 | False | PASS |
| 7ac47500c3c38910.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3261 | 0.9943 | False | PASS |
| 7b4e1e80da63bc21.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.414 | 0.9668 | False | PASS |
| 7bd86186ccfca916.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5112 | 0.9562 | False | PASS |
| 7c0d952d9eea4c00.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5755 | 0.9437 | False | PASS |
| 7c8092fc07bbe5ef.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1978 | 0.9721 | False | PASS |
| 7e63f754666fc545.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5753 | 0.9604 | False | PASS |
| 7ff4518144df4997.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.155 | 0.7587 | False | PASS |
| 81acbb9eb92d4873.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4688 | 0.8933 | False | PASS |
| 84d6c87afc2dd395.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7226 | 0.9943 | False | PASS |
| 855bce5f83379f8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5421 | 0.9229 | False | PASS |
| 863800c1f949f37e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6026 | 0.8867 | False | PASS |
| 89cc34eee66c7f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6154 | 0.9503 | False | PASS |
| 8aba87a15c9fdee3.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4312 | 0.9367 | False | PASS |
| 8b0a1e26ca92d81c.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3423 | 0.9547 | False | PASS |
| 8d266d7e697fba02.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6105 | 0.9888 | False | PASS |
| 8d3311a0b65947b3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9032 | 0.9922 | False | PASS |
| 8ec4fbf172d8954d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6012 | 0.9352 | False | PASS |
| 8f22a66df79fba92.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2962 | 0.6097 | False | PASS |
| 8f3ead17eae7cf26.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.614 | 1.0 | False | PASS |
| 9192b7c8c5cf5a78.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.48 | 0.9711 | False | PASS |
| 91c16790a4b38f06.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1707 | 0.8421 | False | PASS |
| 925d77d3775a6775.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1426 | 0.9209 | False | PASS |
| 92e29d9179eaa9fe.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8838 | 0.9784 | False | PASS |
| 9451b2e2fc35ff9e.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2571 | 0.9231 | False | PASS |
| 9513d3dde0672a67.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7037 | 1.0 | False | PASS |
| 961a206268fd9c5f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7097 | False | PASS |
| 969043e1ba731919.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4644 | 0.8581 | False | PASS |
| 96d45c2d12ab9bfc.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4188 | 0.896 | False | PASS |
| 974e303e936fa8c3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8025 | False | PASS |
| 97cd27d08c17b2aa.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4462 | 0.6474 | False | PASS |
| 97fe58248ef92e33.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3954 | 0.9392 | False | PASS |
| 987cf030972a1985.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3472 | 0.7623 | False | PASS |
| 98ce495a7290c644.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2042 | 0.9756 | False | PASS |
| 99f54b88abbe990c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3758 | 0.273 | False | PASS |
| 9c3e5fee82032e03.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3371 | 0.8909 | False | PASS |
| 9ee59f0e51e4ce8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4765 | 0.9626 | False | PASS |
| 9f9a6f770d63c17e.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1643 | 0.9237 | False | PASS |
| a035be0eacca0373.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.306 | 1.0 | False | PASS |
| a0af8513d6f45e65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2057 | 0.8906 | False | PASS |
| a1320ec5395f11bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5536 | 0.9084 | False | PASS |
| a1df59ae8886fd8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a3723fc6123f1d98.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1875 | 1.0 | False | PASS |
| a404ae7b43e32f91.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7876 | False | PASS |
| a722b242a4ee2527.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7338 | 0.8666 | False | PASS |
| a773f4c1d15822fc.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6219 | 0.9815 | False | PASS |
| aab06f02cabcb6a5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3196 | 0.9924 | False | PASS |
| ac01e5b80ebdfb97.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.011 | 0.7818 | False | PASS |
| adf8cf64a21d1d02.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6125 | 0.8874 | False | PASS |
| af50c39f3955f813.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3725 | 0.8598 | False | PASS |
| af7b90f6e8dc0828.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5234 | 0.9614 | False | PASS |
| afc7589828c0af83.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3548 | 1.0 | False | PASS |
| b22fbb7617c0f315.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9921 | False | PASS |
| b46c3622439d8521.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2672 | 0.9183 | False | PASS |
| b528d431c1dfbe1c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1797 | 0.2405 | False | PASS |
| b60bffd78f5227ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2249 | 0.2722 | False | PASS |
| b6a6c3363ff7a06b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1646 | 0.9166 | False | PASS |
| b6bc3847f6598ff2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7776 | False | PASS |
| ba39598b20b9e6be.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1977 | 0.9748 | False | PASS |
| ba69b1b1e1f4a309.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6182 | 0.8869 | False | PASS |
| bcb08bcf65f1aa61.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9425 | False | PASS |
| bcc93a12b012a7cc.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2011 | 0.7664 | False | PASS |
| bce4313a9c38ae53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6536 | 0.896 | False | PASS |
| bd41f9a9a437e573.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7413 | 0.99 | False | PASS |
| bdd29b5fcc41fa1f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4649 | 0.9823 | False | PASS |
| be415af35b653948.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0345 | 0.8861 | False | PASS |
| bf7a33ae40225754.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3858 | 0.748 | False | PASS |
| c2d2ddd8a3f7a6b4.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9863 | 0.9769 | False | PASS |
| c3b64aa93f0c3ce8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3927 | 0.9355 | False | PASS |
| c4963877b480b154.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3292 | 0.9048 | False | PASS |
| c4b2bf1b7fc1e667.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5268 | 0.9509 | False | PASS |
| c5c177d2faf24cf2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.669 | False | PASS |
| c643739a511c1152.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3971 | 0.3277 | False | PASS |
| c68a7657973f3afb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0361 | 0.9156 | False | PASS |
| c69e87caa93cdefa.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2064 | 0.9127 | False | PASS |
| c8ae6ab517605cb7.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0129 | 0.837 | False | PASS |
| cd270bf028be863f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6182 | 0.8869 | False | PASS |
| cd4cef5931fe31ad.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4648 | 0.9003 | False | PASS |
| cdbed5c0f360df10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2727 | 1.0 | False | PASS |
| cf7a0574b01e671e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3309 | 0.4692 | False | PASS |
| d0678215946d10ba.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4683 | 0.9532 | False | PASS |
| d0edba86c126b9c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.561 | 0.9137 | False | PASS |
| d388821178a1cd89.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3182 | 1.0 | False | PASS |
| d3f656b27309a8fc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7012 | 0.9511 | False | PASS |
| d5294ee07424f307.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8333 | 0.9853 | False | PASS |
| d5bfab62e5f25b75.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4005 | 0.2371 | False | PASS |
| d6bf4fa8826c38c4.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| d7d7e3f816bb3e08.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2951 | 0.9757 | False | PASS |
| d82558a051bb97ba.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6136 | 0.9821 | False | PASS |
| d87305a0e1817a7f.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1671 | 0.8959 | False | PASS |
| da0b0bb690bbfe15.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4684 | 0.8346 | False | PASS |
| da1c508de9c8d86c.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| daff19c6f3f62630.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6279 | 1.0 | False | PASS |
| ddc3bb15e437bd65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4175 | 0.9099 | False | PASS |
| def94a25804e14bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7924 | False | PASS |
| e3914137d8bea222.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1724 | 0.903 | False | PASS |
| e688857fc854bba1.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4183 | 0.6978 | False | PASS |
| e6fef1e0c5651510.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.456 | 0.808 | False | PASS |
| e74b2f088f8f33ff.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1602 | 0.8449 | False | PASS |
| e7d3657887fc438b.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.6779 | False | PASS |
| e8699d4db16e1a1d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6004 | 0.978 | False | PASS |
| e924d0d63e0f94ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8265 | 0.9996 | False | PASS |
| e98c6c372bab1695.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6842 | 0.828 | False | PASS |
| e9fe487aa3d550ac.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3651 | 0.8964 | False | PASS |
| eab9aeaaa63d47c0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2465 | 0.9536 | False | PASS |
| eb66cbc16d739cfe.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1486 | 0.8509 | False | PASS |
| ec31253735169574.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0168 | 0.7981 | False | PASS |
| ed2cda702aa85487.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2101 | 0.8858 | False | PASS |
| ee22fdb53f79cc53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2 | 0.9862 | False | PASS |
| eeeefdd532935eeb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5738 | 0.9309 | False | PASS |
| ef31689ce892477d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.809 | 0.9866 | False | PASS |
| efa5eadc4df2e9de.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8 | 1.0 | False | PASS |
| efff2004f5bdada1.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9672 | False | PASS |
| f0561a749b263435.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1913 | 0.9478 | False | PASS |
| f192c74489cdf84b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0535 | 0.959 | False | PASS |
| f20fb085ce9cc01d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.402 | 0.9581 | False | PASS |
| f35f4fe068435f77.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5949 | 0.9122 | False | PASS |
| f3720a71dda9dfd5.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4529 | 0.9727 | False | PASS |
| f7a4d93b93f7bfa6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0651 | 0.9035 | False | PASS |
| f959be92163e0989.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8043 | 1.0 | False | PASS |
| f95fdf301feb8c49.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7 | 0.6111 | False | PASS |
| f9f27266f662bdd7.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6299 | 0.5437 | False | PASS |
| fa7482bd09e199af.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1569 | 0.9618 | False | PASS |
| fb7932b916b23bd7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1268 | 0.6664 | False | PASS |
| fe233663fb82f9b3.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1297 | 0.8092 | False | PASS |
| 02d738b0-7.1-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.75 | 0.9286 | False | PASS |
| 1b7ffb18-5-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 2169f3f4-7.10-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 34e6e80b-7.1-t05-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 39d0ca14-7.1-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 3a4ad807-7.1-t03-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 3ca5c995-7.1-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.75 | 0.9286 | False | PASS |
| 46937e86-7.1-t01-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| 659c9e70-5-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 6d315300-7.1-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.125 | 1.0 | False | PASS |
| 6d8bdd4b-7.1-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7a586ece-5-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7ecfb5b0-7.1-t10-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 864f0c68-5-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 8842b470-5-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 9130b586-7.1-t06-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| b6c272a9-7.1-t08-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| f3957938-7.1-t07-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| f4e8bcd4-7.1-t02-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False | PASS |
| fb05cfbc-7.1-t09-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| doc1.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc10.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc11.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc12.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc13.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc14.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc15.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc16.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc17.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc18.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc19.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc2.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc20.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc3.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc4.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc5.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc6.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc7.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc8.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc9.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |

## Run 2026-12-03 22:16 — commit `2271830` (FULL)

Contract v3; veraPDF 1.30.4; strict=152/152; real-tagged=376/376; fixtures=20/20; synthetic=20/20; unique-docs=416; strip-and-rebuild=395 (real=376); checker_ua1=297/297; checker_ua2=138/138

| Component | Judge | Result | Target | Status |
|---|---|---|---|---|
| C8 pipeline | J1 pass→fail regressions | 0 (N=416) | 0 | PASS |
| C13 bench | J1 veraPDF ERROR results | 0 before / 0 after / 0 rebuilt (N=416) | 0 | PASS |
| C7 verify | J1 checker agreement (UA-1) | 100.0% (297/297; FP=0, FN=0) | ≥99.5% | PASS |
| C7 verify | J2 checker agreement (UA-2) | 100.0% (138/138; FP=0, FN=0) | ≥99.0% (M2) | PASS |
| C2 pdftext | J4 text fidelity | 100.00% (N=416) | ≥99.9% | PASS |
| C1 pdfobj | J6 structural integrity | 100.0% (416/416) | 100% | PASS |
| C8 pipeline | J1 remediation pass (changed docs) | 100.0% (20/20) | gate | PASS |
| C8 pipeline | J1 no-harm preserved (tagged) | 100.0% (376/376) | 100% | PASS |
| C4 structgen | J8 strict UA-1 role accuracy / exact | 43.3% / 0.7% (N=152) | ≥80% | FAIL |
| C4 structgen | J8 real-tagged role accuracy / exact | 40.8% / 0.5% (N=376) | ≥80% | FAIL |
| C4 structgen | J8 fixtures role accuracy / exact | 90.1% / 78.9% (N=19) | ≥80% | PASS |
| C4 structgen | J8 rebuilt real docs pass veraPDF | 100.0% (376/376; err=0) | ≥95% | PASS |
| C4 structgen | J8 rebuilt all docs pass veraPDF | 100.0% (395/395; err=0) | ≥95% | PASS |
| C3 layout | J5 source-truth role F1 / exact | 100.0% / 100.0% (N=20) | ≥85% (M2) | PASS |
| C1/C8 | J3 render SSIM mean / min | 1.000000 / 1.000000 (N=416) | ≥0.999 / ≥0.995 | PASS |
| C8 pipeline | J7 end-to-end (remediated docs) | 100.0% (20/20) | gate | PASS |

### J8 by publisher

| Publisher | N | Scored | Role acc | Coverage | Order tau | Exact | Rebuilt PASS | Rebuilt ERROR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ca-partner | 11 | 11 | 33.6% | 53.7% | 0.903 | 0/11 | 11/11 (100.0%) | 0 |
| corporate-reports | 34 | 34 | 34.0% | 65.2% | 0.885 | 0/34 | 34/34 (100.0%) | 0 |
| courts.ca.gov | 194 | 194 | 43.9% | 63.2% | 0.924 | 1/194 | 194/194 (100.0%) | 0 |
| eu-publications | 35 | 35 | 45.1% | 72.8% | 0.934 | 1/35 | 35/35 (100.0%) | 0 |
| uk-gov.uk | 35 | 35 | 45.6% | 75.2% | 0.956 | 0/35 | 35/35 (100.0%) | 0 |
| universities | 32 | 32 | 39.7% | 61.2% | 0.652 | 0/32 | 32/32 (100.0%) | 0 |
| us-federal | 35 | 35 | 24.6% | 55.5% | 0.905 | 0/35 | 35/35 (100.0%) | 0 |

### veraPDF ERROR list

None (0 files).

### Per document

| Document | Set | Publisher | Before | After | Regress | SSIM | Text | Integrity | Role acc | Tau | Exact | Rebuilt VP |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0227e92eade5f057.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3647 | 0.9102 | False | PASS |
| 02469578498fc498.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8642 | 0.9734 | False | PASS |
| 0258b5cee1fffe7c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2478 | 0.9576 | False | PASS |
| 03212f6e3208ec25.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3182 | 1.0 | False | PASS |
| 03aa0b0d28b8a119.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8621 | 0.9221 | False | PASS |
| 040084281aca1838.pdf | real/tagged | uk-gov.uk | PASS | PASS | False | 1.0 | 1.0 | True | 0.4753 | 0.9818 | False | PASS |
| 04a755ece991d9f6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7571 | 0.9476 | False | PASS |
| 09b8a3ec8cf3e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.507 | 0.9473 | False | PASS |
| 0bdb67367dc4adfe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2886 | 0.9589 | False | PASS |
| 0daf982dacd7dadf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5827 | 0.9874 | False | PASS |
| 0e5b94ac02f3ab7a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6629 | 0.9273 | False | PASS |
| 0eb6370c3b5c91c2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3333 | 0.8673 | False | PASS |
| 102957ba19388d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2193 | 0.8479 | False | PASS |
| 1181e7db487ea57a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6738 | 0.9646 | False | PASS |
| 1780cb5bc7785403.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3636 | 1.0 | False | PASS |
| 187ee7bdd6a569ab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4545 | 0.9635 | False | PASS |
| 1af722a7e90c86f7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6842 | 0.996 | False | PASS |
| 1bd962b3c5ed8714.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 1c786feb2672b595.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4535 | 0.8371 | False | PASS |
| 1cbdc2b1591f1f44.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7421 | 0.9924 | False | PASS |
| 2061295b56a2227f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.661 | 0.9938 | False | PASS |
| 209b44721652c451.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2732 | 0.9928 | False | PASS |
| 2293aa77475b3fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5777 | 0.9244 | False | PASS |
| 22d957d2153caa13.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.53 | 0.876 | False | PASS |
| 2489f841b10e4a45.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2099 | 0.971 | False | PASS |
| 2820544b9a9ffd41.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3036 | 0.5911 | False | PASS |
| 28e4a8e4742642ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 2ade137974c556e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.8966 | False | PASS |
| 2d30b9ad75a34e8d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.8667 | False | PASS |
| 302a8d8c64075919.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8244 | 0.9802 | False | PASS |
| 3099b49cbe1b4bf5.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 30d64d3bf4fc5fb8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2651 | 0.9993 | False | PASS |
| 347e398348ed5610.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2776 | 0.8086 | False | PASS |
| 350d3d6055efc597.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3217 | 0.508 | False | PASS |
| 363c51f354ae9bb2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 36b518924955a91e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7955 | 0.9817 | False | PASS |
| 375ad2ad3ee6a6b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1829 | 0.9827 | False | PASS |
| 37d45d4666925280.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4747 | 0.9979 | False | PASS |
| 3a50c81aa7f4b236.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7024 | 0.9205 | False | PASS |
| 3bbdfb20b7e5333a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 4153e7ee45976542.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.776 | 0.9736 | False | PASS |
| 48fc56cbcc5ce1a1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3891 | 0.9982 | False | PASS |
| 49cd15d2ac5802c7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5333 | 0.9368 | False | PASS |
| 4a2fb2b56dab127b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.502 | 0.9426 | False | PASS |
| 4a8b0f23a7dce7fc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1935 | 0.8947 | False | PASS |
| 4a9083959d57bb8e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.513 | 0.9366 | False | PASS |
| 4ac170a756be8fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1579 | 0.8836 | False | PASS |
| 4aeed97c95cbf9c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8142 | 1.0 | False | PASS |
| 4ce52452c732a9b4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 0.8567 | False | PASS |
| 50382bb3f655673a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2807 | 1.0 | False | PASS |
| 511ed34d12fb71f4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.9143 | 0.9944 | False | PASS |
| 53e5e2e82746e1b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7915 | 0.9783 | False | PASS |
| 54c16139ee56eab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 5adeb07965faa098.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7083 | 0.9141 | False | PASS |
| 5c88c4f2aa117e27.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3261 | 0.335 | False | PASS |
| 5fe160f4a9d2e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8286 | 1.0 | False | PASS |
| 6188f7f6456585b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6455 | 0.9301 | False | PASS |
| 61f11007cfb9847a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5025 | 0.9733 | False | PASS |
| 620bf3962d64a61e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.281 | 0.8185 | False | PASS |
| 62d868114ed67821.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1918 | 1.0 | False | PASS |
| 65536c67ad95d72f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 66c2a71927691108.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2168 | 0.8442 | False | PASS |
| 66f46736323f10a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2448 | 0.9834 | False | PASS |
| 6772dbc031ae2bbb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2258 | 0.958 | False | PASS |
| 68cffe023a0ff4cf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8732 | 1.0 | False | PASS |
| 6b3ca3ea7a8ffc31.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1407 | 0.8242 | False | PASS |
| 7112dbd75bff79fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7366 | 0.9523 | False | PASS |
| 7149b4b65e782cdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 71a6fde64489ba1c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5322 | 0.9312 | False | PASS |
| 71cff66bce04c2dc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7424652cd969a9a9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5272 | 0.9475 | False | PASS |
| 75e269f8dbb91ced.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5962 | 0.9675 | False | PASS |
| 76b1b512b398dd69.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7692 | 0.9167 | False | PASS |
| 784f30d25b8b220e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4797 | 0.9658 | False | PASS |
| 78e185b5d2d31e8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5686 | 0.9488 | False | PASS |
| 7ad0a3c095f1f88e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7401 | 1.0 | False | PASS |
| 7c55210219513a7e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1098 | 0.7223 | False | PASS |
| 7dc74d667024d524.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7ef092deed8e28de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 80d468fd841d7927.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3633 | 0.9514 | False | PASS |
| 80f3c6b652bff754.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8763a620b1da5979.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5747 | 1.0 | False | PASS |
| 88421c0cf95b5158.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.456 | 0.7965 | False | PASS |
| 8ac802a12a4250a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8f46d4313e8b0acd.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5665 | 0.9131 | False | PASS |
| 903069d3ab4191ba.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5739 | 0.9501 | False | PASS |
| 90bb54caa4a01cfa.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 92e7a34d1e194096.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5168 | 0.9477 | False | PASS |
| 935b8bb2ef98dda7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7345 | 0.9461 | False | PASS |
| 96f3bc5d0da97b77.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7385 | 0.9766 | False | PASS |
| 971f0a0c39a50b0c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5931 | 0.8965 | False | PASS |
| 97855261f8d8f28b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.25 | 0.7757 | False | PASS |
| 9915a2758ab0b323.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3493 | 0.7745 | False | PASS |
| 9adf1b577c5f10e1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4247 | 0.8804 | False | PASS |
| 9c1e94eb0020f656.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2188 | 0.8265 | False | PASS |
| 9c4e24a7db0256e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6964 | 1.0 | False | PASS |
| 9d3e7c016b5d69d8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 9f4de6d32ea64058.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2069 | 0.9539 | False | PASS |
| 9ff63b102f0e038b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4828 | 0.882 | False | PASS |
| a12610ded7899bdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4459 | 1.0 | False | PASS |
| a4d38174b262d426.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5625 | 1.0 | False | PASS |
| a7a413e6894600bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8503 | 0.4971 | False | PASS |
| a8375d9ea694d782.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5865 | 0.972 | False | PASS |
| a8c73e9e5ec0f7a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a9d32cd6acbe66bf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6829 | 1.0 | False | PASS |
| aa88c871b15ede3e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7308 | 0.9939 | False | PASS |
| aae54ab85548baab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1579 | 0.8836 | False | PASS |
| ab73991c69039503.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7697 | 0.9675 | False | PASS |
| ad32fc2d17f5446a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4255 | 1.0 | False | PASS |
| ad6d5ab371e1f730.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1444 | 0.889 | False | PASS |
| ad82cf06df16a422.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4013 | 0.9438 | False | PASS |
| adcc3a270c38cab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6742 | 0.9881 | False | PASS |
| ae23a1bcc7df591a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4167 | 0.9834 | False | PASS |
| b0017283a7131756.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1944 | 1.0 | False | PASS |
| b23c91a03aa3de99.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6417 | 0.994 | False | PASS |
| b7acb5c421094788.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8919 | 1.0 | False | PASS |
| b822acc3eb7f8a4e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4715 | 0.9566 | False | PASS |
| bafbb7458e8d4c83.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5616 | 1.0 | False | PASS |
| bd958634ab157f01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2151 | 0.9466 | False | PASS |
| c2364dd54341596a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3504 | 0.791 | False | PASS |
| c23afe22fdf6870d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4444 | 0.9404 | False | PASS |
| c2c2c9c228032d12.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6045 | 0.8114 | False | PASS |
| c2d57ed0540b61ce.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4038 | 0.9515 | False | PASS |
| c4805003b0e6339f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6452 | 0.8419 | False | PASS |
| c49f6fce042370fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5816 | 0.993 | False | PASS |
| d201de7a2bbbf7c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7569 | 0.728 | False | PASS |
| d2471b7030551253.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7304 | 0.9257 | False | PASS |
| d4e6549121fa33d2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7123 | 0.8937 | False | PASS |
| d68b31e0da8270bc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.682 | 0.9122 | False | PASS |
| da76a667da2741de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8735 | 0.9793 | False | PASS |
| dadc8f6597b1e069.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5532 | 0.9469 | False | PASS |
| dadf4fa7819e7240.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4954 | 0.9553 | False | PASS |
| daea82ebd310a76c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.575 | 0.9038 | False | PASS |
| e0114f0cd7adf234.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1957 | 0.9567 | False | PASS |
| e0845f3116d58430.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4689 | 0.8989 | False | PASS |
| e6b9e1fa35c3047f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8994 | 0.9463 | False | PASS |
| e7274a21c5f89fac.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2121 | 0.8638 | False | PASS |
| e8edf7f502f2f96f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| e9a9567a51d22ef2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4662 | 0.9807 | False | PASS |
| e9d7ab4c0e296a01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1084 | 0.6777 | False | PASS |
| eaaf68fcc4e2f210.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ece56847aee0042c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ee6a4fc5d8db44ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5495 | 0.8471 | False | PASS |
| f1813f6bd79341a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3864 | 0.878 | False | PASS |
| f30848073f05030b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5532 | 0.9848 | False | PASS |
| f531745ba1cfb288.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0196 | 0.9327 | False | PASS |
| f821eb355c7d3f14.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5581 | 0.9139 | False | PASS |
| f95670219896f0bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4444 | 0.9404 | False | PASS |
| f95e76bf946f7d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.15 | 0.9487 | False | PASS |
| fb9e177af75aeedb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0505 | 0.7916 | False | PASS |
| fc88a807a6e1bd07.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0698 | 0.9048 | False | PASS |
| fe83c4455b17aa9a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.736 | 0.9776 | False | PASS |
| 0078511ed90bd371.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5455 | 0.8519 | False | PASS |
| 00df96c253c861e4.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3544 | 0.9545 | False | PASS |
| 060f5c86885e5894.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3212 | 0.9846 | False | PASS |
| 0619c0d75772f7cd.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0591 | 0.82 | False | PASS |
| 06365638366ede99.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6667 | 0.9877 | False | PASS |
| 0638730a62701811.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5418 | 0.9596 | False | PASS |
| 066c096b061b726d.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2096 | 0.8492 | False | PASS |
| 099d910cd35521d5.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3567 | 0.9999 | False | PASS |
| 0b81b0ef20837653.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5345 | 0.9575 | False | PASS |
| 0bcc66ac014ae9a0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4243 | 0.8215 | False | PASS |
| 0c0e0f5fa179b20e.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8044 | False | PASS |
| 0d03493c5410581f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5714 | 0.8457 | False | PASS |
| 0f7d72a72daeb9eb.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8634 | False | PASS |
| 11801353ab959ee0.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2119 | 0.9267 | False | PASS |
| 1204baf733d8a2e5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3936 | 0.9478 | False | PASS |
| 1847676e819915c2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1783 | 0.9006 | False | PASS |
| 18732764e97b1b10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4167 | 0.992 | False | PASS |
| 1d028f02c0ae44da.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5833 | 0.8972 | False | PASS |
| 1ecc8c21a7fb5727.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.453 | 0.9614 | False | PASS |
| 24580d411b0a48c4.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6471 | 0.9989 | False | PASS |
| 254edbdb0495c2fe.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5114 | 0.8933 | False | PASS |
| 262f54cc3967bb42.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7143 | 0.9909 | False | PASS |
| 28097cf281713266.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5576 | 0.9684 | False | PASS |
| 288b62a4917f3bc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2183 | 0.9245 | False | PASS |
| 28bb94978a2bfcf2.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7903 | 0.9946 | False | PASS |
| 2b65008c56f1d198.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2891 | 0.8689 | False | PASS |
| 2b74634802c971bb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0196 | 1.0 | False | PASS |
| 2c61e9f529b43f90.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5517 | 0.9963 | False | PASS |
| 2d1a1c9be8b50a68.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7979 | False | PASS |
| 2d2381d62c7c77ed.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5503 | 0.9438 | False | PASS |
| 2db7aadcd3893229.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.92 | 0.9273 | False | PASS |
| 2f87749ae9ee9406.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2427 | 0.2333 | False | PASS |
| 2fb007aecb37f53f.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4066 | 0.5226 | False | PASS |
| 306c002fd1ee7228.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4161 | 0.9626 | False | PASS |
| 309576ffc34faebf.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.626 | 0.9534 | False | PASS |
| 30f6cddc115bf239.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.245 | 0.9646 | False | PASS |
| 313d6c615461c493.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.625 | 0.9993 | False | PASS |
| 31b3e2428628e8d2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9347 | 0.9659 | False | PASS |
| 31c6677632720b8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5234 | 0.9434 | False | PASS |
| 33ca48e36042cc06.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0677 | 0.8494 | False | PASS |
| 33f6a253b62efed9.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6508 | 1.0 | False | PASS |
| 3486cf0ad8340149.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1558 | 0.9288 | False | PASS |
| 34c932f5dbd0d1cc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8166 | 0.9384 | False | PASS |
| 3623e0b8b0e42be1.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1142 | 0.9143 | False | PASS |
| 37271b1f73002f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.129 | 1.0 | False | PASS |
| 377e0b3dbb2b4969.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.38 | 0.5237 | False | PASS |
| 37f7742c73ff0d1c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2355 | 0.9128 | False | PASS |
| 384194ae1351018e.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2362 | 0.9014 | False | PASS |
| 399d83209303a71a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7333 | 1.0 | False | PASS |
| 39aa43a2f4b764d0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4725 | 0.5877 | False | PASS |
| 39fbab70d30697c8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5956 | 0.7984 | False | PASS |
| 3a00d0c1a1d6d3a8.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2166 | 0.9325 | False | PASS |
| 3e6442977261ba78.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3387 | 0.9998 | False | PASS |
| 3f17196e4cb9de07.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3919 | 1.0 | False | PASS |
| 3f869fdb39459be2.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0385 | 0.9362 | False | PASS |
| 41e82099a8f520cf.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5313 | 0.9619 | False | PASS |
| 474659e3035daee5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9048 | 0.9967 | False | PASS |
| 48cc635f8996152c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3747 | 0.9302 | False | PASS |
| 4b465728240cf976.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3386 | 0.9016 | False | PASS |
| 4b65d39bba7b8b3b.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3126 | 0.3624 | False | PASS |
| 4c9497afcbec1636.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5915 | 0.9415 | False | PASS |
| 4cdae2a0638d6b7a.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4939 | 0.9496 | False | PASS |
| 4cfa79966b41d46c.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4341 | 0.9355 | False | PASS |
| 4e544783224c0def.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.75 | 1.0 | False | PASS |
| 4f156769e328ebdf.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3706 | 0.2215 | False | PASS |
| 4f15acc11376506b.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4158 | 0.9695 | False | PASS |
| 506d4b9bc4b5bc02.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5533 | 0.4471 | False | PASS |
| 527e808af0ce1b29.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4767 | 0.4002 | False | PASS |
| 54734b102a1cf069.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2615 | 0.9179 | False | PASS |
| 557de0a6e2e0dad0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0392 | 0.8697 | False | PASS |
| 569feef1b0c355d6.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1306 | 0.9074 | False | PASS |
| 57244f6422e357d7.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2454 | 0.913 | False | PASS |
| 57e4e6c6e39b49a8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.66 | 0.95 | False | PASS |
| 5816acd8427cdae6.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8008 | 0.9564 | False | PASS |
| 585046755a1154a7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4658 | 0.9875 | False | PASS |
| 5dcb5a1c97b55a7b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4 | 1.0 | False | PASS |
| 5f5ccd0c83c35b86.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7152 | 0.9991 | False | PASS |
| 61ae00aed538c28a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4091 | 1.0 | False | PASS |
| 61bb4d52fa8c218d.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2052 | 0.9305 | False | PASS |
| 61ecaec9a8d00c8d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1345 | 0.924 | False | PASS |
| 6371f87166e4b93f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5385 | 0.9842 | False | PASS |
| 643103daa8dbe826.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6375 | 0.9008 | False | PASS |
| 6489119ace4045be.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7704 | 1.0 | False | PASS |
| 66aa6f9f6cd3dd44.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3318 | 0.9682 | False | PASS |
| 66effe1663511db5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4348 | 0.9048 | False | PASS |
| 685d7b1a5b2d200a.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5246 | 1.0 | False | PASS |
| 68fdf9db386ef1c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8353 | False | PASS |
| 69cf35bd8f103a1b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7413 | 0.99 | False | PASS |
| 6ade82c46d748dc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0931 | 0.9097 | False | PASS |
| 6d42ea05f8b8b3ec.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4181 | 0.849 | False | PASS |
| 6e29e9f330a41eab.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0909 | 0.3333 | False | PASS |
| 6ef0fc48e4382c3f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4196 | 0.9824 | False | PASS |
| 7165610594367362.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0541 | 0.6907 | False | PASS |
| 72136f4ec750020c.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3177 | 0.9342 | False | PASS |
| 722639ba7bfd6f53.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2164 | 0.9189 | False | PASS |
| 737e52e24d75ea07.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1861 | 0.9105 | False | PASS |
| 73c0f79727bc1e8a.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2618 | 0.9009 | False | PASS |
| 744c96f565405c03.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5787 | 0.9445 | False | PASS |
| 74ff8a80f72a8f94.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4107 | 0.9463 | False | PASS |
| 764432bd9da00ca1.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3878 | 0.8321 | False | PASS |
| 7ac47500c3c38910.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3261 | 0.9943 | False | PASS |
| 7b4e1e80da63bc21.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.414 | 0.9668 | False | PASS |
| 7bd86186ccfca916.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5112 | 0.9562 | False | PASS |
| 7c0d952d9eea4c00.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5755 | 0.9437 | False | PASS |
| 7c8092fc07bbe5ef.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1978 | 0.9721 | False | PASS |
| 7e63f754666fc545.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5753 | 0.9604 | False | PASS |
| 7ff4518144df4997.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.155 | 0.7587 | False | PASS |
| 81acbb9eb92d4873.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4688 | 0.8933 | False | PASS |
| 84d6c87afc2dd395.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7226 | 0.9943 | False | PASS |
| 855bce5f83379f8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5421 | 0.9229 | False | PASS |
| 863800c1f949f37e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6026 | 0.8867 | False | PASS |
| 89cc34eee66c7f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6154 | 0.9503 | False | PASS |
| 8aba87a15c9fdee3.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4312 | 0.9367 | False | PASS |
| 8b0a1e26ca92d81c.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3423 | 0.9547 | False | PASS |
| 8d266d7e697fba02.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6105 | 0.9888 | False | PASS |
| 8d3311a0b65947b3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9032 | 0.9922 | False | PASS |
| 8ec4fbf172d8954d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6012 | 0.9352 | False | PASS |
| 8f22a66df79fba92.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2962 | 0.6097 | False | PASS |
| 8f3ead17eae7cf26.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.614 | 1.0 | False | PASS |
| 9192b7c8c5cf5a78.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.48 | 0.9711 | False | PASS |
| 91c16790a4b38f06.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1707 | 0.8421 | False | PASS |
| 925d77d3775a6775.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1426 | 0.9209 | False | PASS |
| 92e29d9179eaa9fe.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8838 | 0.9784 | False | PASS |
| 9451b2e2fc35ff9e.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2571 | 0.9231 | False | PASS |
| 9513d3dde0672a67.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7037 | 1.0 | False | PASS |
| 961a206268fd9c5f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7097 | False | PASS |
| 969043e1ba731919.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4644 | 0.8581 | False | PASS |
| 96d45c2d12ab9bfc.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4188 | 0.896 | False | PASS |
| 974e303e936fa8c3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8025 | False | PASS |
| 97cd27d08c17b2aa.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4462 | 0.6474 | False | PASS |
| 97fe58248ef92e33.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3954 | 0.9392 | False | PASS |
| 987cf030972a1985.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3472 | 0.7623 | False | PASS |
| 98ce495a7290c644.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2042 | 0.9756 | False | PASS |
| 99f54b88abbe990c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3758 | 0.273 | False | PASS |
| 9c3e5fee82032e03.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3371 | 0.8909 | False | PASS |
| 9ee59f0e51e4ce8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4765 | 0.9626 | False | PASS |
| 9f9a6f770d63c17e.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1643 | 0.9237 | False | PASS |
| a035be0eacca0373.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.306 | 1.0 | False | PASS |
| a0af8513d6f45e65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2057 | 0.8906 | False | PASS |
| a1320ec5395f11bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5536 | 0.9084 | False | PASS |
| a1df59ae8886fd8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a3723fc6123f1d98.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1875 | 1.0 | False | PASS |
| a404ae7b43e32f91.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7876 | False | PASS |
| a722b242a4ee2527.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7338 | 0.8666 | False | PASS |
| a773f4c1d15822fc.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6219 | 0.9815 | False | PASS |
| aab06f02cabcb6a5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3196 | 0.9924 | False | PASS |
| ac01e5b80ebdfb97.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.011 | 0.7818 | False | PASS |
| adf8cf64a21d1d02.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6125 | 0.8874 | False | PASS |
| af50c39f3955f813.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3725 | 0.8598 | False | PASS |
| af7b90f6e8dc0828.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5234 | 0.9614 | False | PASS |
| afc7589828c0af83.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3548 | 1.0 | False | PASS |
| b22fbb7617c0f315.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9921 | False | PASS |
| b46c3622439d8521.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2672 | 0.9183 | False | PASS |
| b528d431c1dfbe1c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1797 | 0.2405 | False | PASS |
| b60bffd78f5227ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2249 | 0.2722 | False | PASS |
| b6a6c3363ff7a06b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1646 | 0.9166 | False | PASS |
| b6bc3847f6598ff2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7776 | False | PASS |
| ba39598b20b9e6be.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1977 | 0.9748 | False | PASS |
| ba69b1b1e1f4a309.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6182 | 0.8869 | False | PASS |
| bcb08bcf65f1aa61.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9425 | False | PASS |
| bcc93a12b012a7cc.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2011 | 0.7664 | False | PASS |
| bce4313a9c38ae53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6536 | 0.896 | False | PASS |
| bd41f9a9a437e573.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7413 | 0.99 | False | PASS |
| bdd29b5fcc41fa1f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4649 | 0.9823 | False | PASS |
| be415af35b653948.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0345 | 0.8861 | False | PASS |
| bf7a33ae40225754.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3858 | 0.748 | False | PASS |
| c2d2ddd8a3f7a6b4.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9863 | 0.9769 | False | PASS |
| c3b64aa93f0c3ce8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3927 | 0.9355 | False | PASS |
| c4963877b480b154.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3292 | 0.9048 | False | PASS |
| c4b2bf1b7fc1e667.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5268 | 0.9509 | False | PASS |
| c5c177d2faf24cf2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.669 | False | PASS |
| c643739a511c1152.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3971 | 0.3277 | False | PASS |
| c68a7657973f3afb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0361 | 0.9156 | False | PASS |
| c69e87caa93cdefa.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2064 | 0.9127 | False | PASS |
| c8ae6ab517605cb7.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0129 | 0.837 | False | PASS |
| cd270bf028be863f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6182 | 0.8869 | False | PASS |
| cd4cef5931fe31ad.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4648 | 0.9003 | False | PASS |
| cdbed5c0f360df10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2727 | 1.0 | False | PASS |
| cf7a0574b01e671e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3309 | 0.4692 | False | PASS |
| d0678215946d10ba.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4683 | 0.9532 | False | PASS |
| d0edba86c126b9c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.561 | 0.9137 | False | PASS |
| d388821178a1cd89.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3182 | 1.0 | False | PASS |
| d3f656b27309a8fc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7012 | 0.9511 | False | PASS |
| d5294ee07424f307.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8333 | 0.9853 | False | PASS |
| d5bfab62e5f25b75.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4005 | 0.2371 | False | PASS |
| d6bf4fa8826c38c4.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| d7d7e3f816bb3e08.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2951 | 0.9757 | False | PASS |
| d82558a051bb97ba.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6136 | 0.9821 | False | PASS |
| d87305a0e1817a7f.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1671 | 0.8959 | False | PASS |
| da0b0bb690bbfe15.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4684 | 0.8346 | False | PASS |
| da1c508de9c8d86c.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| daff19c6f3f62630.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6279 | 1.0 | False | PASS |
| ddc3bb15e437bd65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4175 | 0.9099 | False | PASS |
| def94a25804e14bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7924 | False | PASS |
| e3914137d8bea222.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1724 | 0.903 | False | PASS |
| e688857fc854bba1.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4183 | 0.6978 | False | PASS |
| e6fef1e0c5651510.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.456 | 0.808 | False | PASS |
| e74b2f088f8f33ff.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1602 | 0.8449 | False | PASS |
| e7d3657887fc438b.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.6779 | False | PASS |
| e8699d4db16e1a1d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6004 | 0.978 | False | PASS |
| e924d0d63e0f94ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8265 | 0.9996 | False | PASS |
| e98c6c372bab1695.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6842 | 0.828 | False | PASS |
| e9fe487aa3d550ac.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3651 | 0.8964 | False | PASS |
| eab9aeaaa63d47c0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2465 | 0.9536 | False | PASS |
| eb66cbc16d739cfe.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1486 | 0.8509 | False | PASS |
| ec31253735169574.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0168 | 0.7981 | False | PASS |
| ed2cda702aa85487.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2101 | 0.8858 | False | PASS |
| ee22fdb53f79cc53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2 | 0.9862 | False | PASS |
| eeeefdd532935eeb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5738 | 0.9309 | False | PASS |
| ef31689ce892477d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.809 | 0.9866 | False | PASS |
| efa5eadc4df2e9de.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8 | 1.0 | False | PASS |
| efff2004f5bdada1.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9672 | False | PASS |
| f0561a749b263435.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1913 | 0.9478 | False | PASS |
| f192c74489cdf84b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0535 | 0.959 | False | PASS |
| f20fb085ce9cc01d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.402 | 0.9581 | False | PASS |
| f35f4fe068435f77.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5949 | 0.9122 | False | PASS |
| f3720a71dda9dfd5.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4529 | 0.9727 | False | PASS |
| f7a4d93b93f7bfa6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0651 | 0.9035 | False | PASS |
| f959be92163e0989.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8043 | 1.0 | False | PASS |
| f95fdf301feb8c49.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7 | 0.6111 | False | PASS |
| f9f27266f662bdd7.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6299 | 0.5437 | False | PASS |
| fa7482bd09e199af.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1569 | 0.9618 | False | PASS |
| fb7932b916b23bd7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1268 | 0.6664 | False | PASS |
| fe233663fb82f9b3.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1297 | 0.8092 | False | PASS |
| 02d738b0-7.1-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.75 | 0.9286 | False | PASS |
| 1b7ffb18-5-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 2169f3f4-7.10-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 34e6e80b-7.1-t05-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 39d0ca14-7.1-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 3a4ad807-7.1-t03-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 3ca5c995-7.1-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.75 | 0.9286 | False | PASS |
| 46937e86-7.1-t01-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| 659c9e70-5-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 6d315300-7.1-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.125 | 1.0 | False | PASS |
| 6d8bdd4b-7.1-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7a586ece-5-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7ecfb5b0-7.1-t10-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 864f0c68-5-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 8842b470-5-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 9130b586-7.1-t06-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| b6c272a9-7.1-t08-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| f3957938-7.1-t07-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| f4e8bcd4-7.1-t02-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False | PASS |
| fb05cfbc-7.1-t09-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| doc1.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc10.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc11.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc12.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc13.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc14.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc15.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc16.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc17.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc18.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc19.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc2.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc20.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc3.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc4.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc5.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc6.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc7.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc8.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc9.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |

## Run 2026-12-03 22:02 — commit `b67e1ce` (FULL)

Contract v3; veraPDF 1.30.4; strict=152/152; real-tagged=376/376; fixtures=20/20; synthetic=20/20; unique-docs=416; strip-and-rebuild=395 (real=376); checker_ua1=297/297; checker_ua2=138/138

| Component | Judge | Result | Target | Status |
|---|---|---|---|---|
| C8 pipeline | J1 pass→fail regressions | 0 (N=416) | 0 | PASS |
| C13 bench | J1 veraPDF ERROR results | 0 before / 0 after / 0 rebuilt (N=416) | 0 | PASS |
| C7 verify | J1 checker agreement (UA-1) | 100.0% (297/297; FP=0, FN=0) | ≥99.5% | PASS |
| C7 verify | J2 checker agreement (UA-2) | 100.0% (138/138; FP=0, FN=0) | ≥99.0% (M2) | PASS |
| C2 pdftext | J4 text fidelity | 100.00% (N=416) | ≥99.9% | PASS |
| C1 pdfobj | J6 structural integrity | 100.0% (416/416) | 100% | PASS |
| C8 pipeline | J1 remediation pass (changed docs) | 100.0% (20/20) | gate | PASS |
| C8 pipeline | J1 no-harm preserved (tagged) | 100.0% (376/376) | 100% | PASS |
| C4 structgen | J8 strict UA-1 role accuracy / exact | 43.3% / 0.7% (N=152) | ≥80% | FAIL |
| C4 structgen | J8 real-tagged role accuracy / exact | 40.8% / 0.5% (N=376) | ≥80% | FAIL |
| C4 structgen | J8 fixtures role accuracy / exact | 90.1% / 78.9% (N=19) | ≥80% | PASS |
| C4 structgen | J8 rebuilt real docs pass veraPDF | 100.0% (376/376; err=0) | ≥95% | PASS |
| C4 structgen | J8 rebuilt all docs pass veraPDF | 100.0% (395/395; err=0) | ≥95% | PASS |
| C3 layout | J5 source-truth role F1 / exact | 100.0% / 100.0% (N=20) | ≥85% (M2) | PASS |
| C1/C8 | J3 render SSIM mean / min | 1.000000 / 1.000000 (N=416) | ≥0.999 / ≥0.995 | PASS |
| C8 pipeline | J7 end-to-end (remediated docs) | 100.0% (20/20) | gate | PASS |

### J8 by publisher

| Publisher | N | Scored | Role acc | Coverage | Order tau | Exact | Rebuilt PASS | Rebuilt ERROR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ca-partner | 11 | 11 | 33.6% | 53.7% | 0.903 | 0/11 | 11/11 (100.0%) | 0 |
| corporate-reports | 34 | 34 | 34.0% | 65.2% | 0.885 | 0/34 | 34/34 (100.0%) | 0 |
| courts.ca.gov | 194 | 194 | 43.9% | 63.2% | 0.924 | 1/194 | 194/194 (100.0%) | 0 |
| eu-publications | 35 | 35 | 45.1% | 72.8% | 0.934 | 1/35 | 35/35 (100.0%) | 0 |
| uk-gov.uk | 35 | 35 | 45.6% | 75.2% | 0.956 | 0/35 | 35/35 (100.0%) | 0 |
| universities | 32 | 32 | 39.7% | 61.2% | 0.652 | 0/32 | 32/32 (100.0%) | 0 |
| us-federal | 35 | 35 | 24.6% | 55.5% | 0.905 | 0/35 | 35/35 (100.0%) | 0 |

### veraPDF ERROR list

None (0 files).

### Per document

| Document | Set | Publisher | Before | After | Regress | SSIM | Text | Integrity | Role acc | Tau | Exact | Rebuilt VP |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0227e92eade5f057.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3647 | 0.9102 | False | PASS |
| 02469578498fc498.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8642 | 0.9734 | False | PASS |
| 0258b5cee1fffe7c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2478 | 0.9576 | False | PASS |
| 03212f6e3208ec25.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3182 | 1.0 | False | PASS |
| 03aa0b0d28b8a119.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8621 | 0.9221 | False | PASS |
| 040084281aca1838.pdf | real/tagged | uk-gov.uk | PASS | PASS | False | 1.0 | 1.0 | True | 0.4753 | 0.9818 | False | PASS |
| 04a755ece991d9f6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7571 | 0.9476 | False | PASS |
| 09b8a3ec8cf3e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.507 | 0.9473 | False | PASS |
| 0bdb67367dc4adfe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2886 | 0.9589 | False | PASS |
| 0daf982dacd7dadf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5827 | 0.9874 | False | PASS |
| 0e5b94ac02f3ab7a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6629 | 0.9273 | False | PASS |
| 0eb6370c3b5c91c2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3333 | 0.8673 | False | PASS |
| 102957ba19388d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2193 | 0.8479 | False | PASS |
| 1181e7db487ea57a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6738 | 0.9646 | False | PASS |
| 1780cb5bc7785403.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3636 | 1.0 | False | PASS |
| 187ee7bdd6a569ab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4545 | 0.9635 | False | PASS |
| 1af722a7e90c86f7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6842 | 0.996 | False | PASS |
| 1bd962b3c5ed8714.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 1c786feb2672b595.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4535 | 0.8371 | False | PASS |
| 1cbdc2b1591f1f44.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7421 | 0.9924 | False | PASS |
| 2061295b56a2227f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.661 | 0.9938 | False | PASS |
| 209b44721652c451.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2732 | 0.9928 | False | PASS |
| 2293aa77475b3fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5777 | 0.9244 | False | PASS |
| 22d957d2153caa13.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.53 | 0.876 | False | PASS |
| 2489f841b10e4a45.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2099 | 0.971 | False | PASS |
| 2820544b9a9ffd41.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3036 | 0.5911 | False | PASS |
| 28e4a8e4742642ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 2ade137974c556e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.8966 | False | PASS |
| 2d30b9ad75a34e8d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.8667 | False | PASS |
| 302a8d8c64075919.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8244 | 0.9802 | False | PASS |
| 3099b49cbe1b4bf5.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 30d64d3bf4fc5fb8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2651 | 0.9993 | False | PASS |
| 347e398348ed5610.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2776 | 0.8086 | False | PASS |
| 350d3d6055efc597.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3217 | 0.508 | False | PASS |
| 363c51f354ae9bb2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 36b518924955a91e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7955 | 0.9817 | False | PASS |
| 375ad2ad3ee6a6b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1829 | 0.9827 | False | PASS |
| 37d45d4666925280.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4747 | 0.9979 | False | PASS |
| 3a50c81aa7f4b236.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7024 | 0.9205 | False | PASS |
| 3bbdfb20b7e5333a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 4153e7ee45976542.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.776 | 0.9736 | False | PASS |
| 48fc56cbcc5ce1a1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3891 | 0.9982 | False | PASS |
| 49cd15d2ac5802c7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5333 | 0.9368 | False | PASS |
| 4a2fb2b56dab127b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.502 | 0.9426 | False | PASS |
| 4a8b0f23a7dce7fc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1935 | 0.8947 | False | PASS |
| 4a9083959d57bb8e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.513 | 0.9366 | False | PASS |
| 4ac170a756be8fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1579 | 0.8836 | False | PASS |
| 4aeed97c95cbf9c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8142 | 1.0 | False | PASS |
| 4ce52452c732a9b4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 0.8567 | False | PASS |
| 50382bb3f655673a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2807 | 1.0 | False | PASS |
| 511ed34d12fb71f4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.9143 | 0.9944 | False | PASS |
| 53e5e2e82746e1b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7915 | 0.9783 | False | PASS |
| 54c16139ee56eab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 5adeb07965faa098.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7083 | 0.9141 | False | PASS |
| 5c88c4f2aa117e27.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3261 | 0.335 | False | PASS |
| 5fe160f4a9d2e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8286 | 1.0 | False | PASS |
| 6188f7f6456585b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6455 | 0.9301 | False | PASS |
| 61f11007cfb9847a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5025 | 0.9733 | False | PASS |
| 620bf3962d64a61e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.281 | 0.8185 | False | PASS |
| 62d868114ed67821.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1918 | 1.0 | False | PASS |
| 65536c67ad95d72f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 66c2a71927691108.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2168 | 0.8442 | False | PASS |
| 66f46736323f10a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2448 | 0.9834 | False | PASS |
| 6772dbc031ae2bbb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2258 | 0.958 | False | PASS |
| 68cffe023a0ff4cf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8732 | 1.0 | False | PASS |
| 6b3ca3ea7a8ffc31.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1407 | 0.8242 | False | PASS |
| 7112dbd75bff79fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7366 | 0.9523 | False | PASS |
| 7149b4b65e782cdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 71a6fde64489ba1c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5322 | 0.9312 | False | PASS |
| 71cff66bce04c2dc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7424652cd969a9a9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5272 | 0.9475 | False | PASS |
| 75e269f8dbb91ced.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5962 | 0.9675 | False | PASS |
| 76b1b512b398dd69.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7692 | 0.9167 | False | PASS |
| 784f30d25b8b220e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4797 | 0.9658 | False | PASS |
| 78e185b5d2d31e8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5686 | 0.9488 | False | PASS |
| 7ad0a3c095f1f88e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7401 | 1.0 | False | PASS |
| 7c55210219513a7e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1098 | 0.7223 | False | PASS |
| 7dc74d667024d524.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7ef092deed8e28de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 80d468fd841d7927.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3633 | 0.9514 | False | PASS |
| 80f3c6b652bff754.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8763a620b1da5979.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5747 | 1.0 | False | PASS |
| 88421c0cf95b5158.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.456 | 0.7965 | False | PASS |
| 8ac802a12a4250a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8f46d4313e8b0acd.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5665 | 0.9131 | False | PASS |
| 903069d3ab4191ba.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5739 | 0.9501 | False | PASS |
| 90bb54caa4a01cfa.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 92e7a34d1e194096.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5168 | 0.9477 | False | PASS |
| 935b8bb2ef98dda7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7345 | 0.9461 | False | PASS |
| 96f3bc5d0da97b77.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7385 | 0.9766 | False | PASS |
| 971f0a0c39a50b0c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5931 | 0.8965 | False | PASS |
| 97855261f8d8f28b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.25 | 0.7757 | False | PASS |
| 9915a2758ab0b323.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3493 | 0.7745 | False | PASS |
| 9adf1b577c5f10e1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4247 | 0.8804 | False | PASS |
| 9c1e94eb0020f656.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2188 | 0.8265 | False | PASS |
| 9c4e24a7db0256e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6964 | 1.0 | False | PASS |
| 9d3e7c016b5d69d8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 9f4de6d32ea64058.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2069 | 0.9539 | False | PASS |
| 9ff63b102f0e038b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4828 | 0.882 | False | PASS |
| a12610ded7899bdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4459 | 1.0 | False | PASS |
| a4d38174b262d426.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5625 | 1.0 | False | PASS |
| a7a413e6894600bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8503 | 0.4971 | False | PASS |
| a8375d9ea694d782.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5865 | 0.972 | False | PASS |
| a8c73e9e5ec0f7a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a9d32cd6acbe66bf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6829 | 1.0 | False | PASS |
| aa88c871b15ede3e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7308 | 0.9939 | False | PASS |
| aae54ab85548baab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1579 | 0.8836 | False | PASS |
| ab73991c69039503.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7697 | 0.9675 | False | PASS |
| ad32fc2d17f5446a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4255 | 1.0 | False | PASS |
| ad6d5ab371e1f730.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1444 | 0.889 | False | PASS |
| ad82cf06df16a422.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4013 | 0.9438 | False | PASS |
| adcc3a270c38cab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6742 | 0.9881 | False | PASS |
| ae23a1bcc7df591a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4167 | 0.9834 | False | PASS |
| b0017283a7131756.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1944 | 1.0 | False | PASS |
| b23c91a03aa3de99.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6417 | 0.994 | False | PASS |
| b7acb5c421094788.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8919 | 1.0 | False | PASS |
| b822acc3eb7f8a4e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4715 | 0.9566 | False | PASS |
| bafbb7458e8d4c83.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5616 | 1.0 | False | PASS |
| bd958634ab157f01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2151 | 0.9466 | False | PASS |
| c2364dd54341596a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3504 | 0.791 | False | PASS |
| c23afe22fdf6870d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4444 | 0.9404 | False | PASS |
| c2c2c9c228032d12.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6045 | 0.8114 | False | PASS |
| c2d57ed0540b61ce.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4038 | 0.9515 | False | PASS |
| c4805003b0e6339f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6452 | 0.8419 | False | PASS |
| c49f6fce042370fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5816 | 0.993 | False | PASS |
| d201de7a2bbbf7c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7569 | 0.728 | False | PASS |
| d2471b7030551253.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7304 | 0.9257 | False | PASS |
| d4e6549121fa33d2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7123 | 0.8937 | False | PASS |
| d68b31e0da8270bc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.682 | 0.9122 | False | PASS |
| da76a667da2741de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8735 | 0.9793 | False | PASS |
| dadc8f6597b1e069.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5532 | 0.9469 | False | PASS |
| dadf4fa7819e7240.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4954 | 0.9553 | False | PASS |
| daea82ebd310a76c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.575 | 0.9038 | False | PASS |
| e0114f0cd7adf234.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1957 | 0.9567 | False | PASS |
| e0845f3116d58430.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4689 | 0.8989 | False | PASS |
| e6b9e1fa35c3047f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8994 | 0.9463 | False | PASS |
| e7274a21c5f89fac.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2121 | 0.8638 | False | PASS |
| e8edf7f502f2f96f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| e9a9567a51d22ef2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4662 | 0.9807 | False | PASS |
| e9d7ab4c0e296a01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1084 | 0.6777 | False | PASS |
| eaaf68fcc4e2f210.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ece56847aee0042c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ee6a4fc5d8db44ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5495 | 0.8471 | False | PASS |
| f1813f6bd79341a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3864 | 0.878 | False | PASS |
| f30848073f05030b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5532 | 0.9848 | False | PASS |
| f531745ba1cfb288.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0196 | 0.9327 | False | PASS |
| f821eb355c7d3f14.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5581 | 0.9139 | False | PASS |
| f95670219896f0bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4444 | 0.9404 | False | PASS |
| f95e76bf946f7d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.15 | 0.9487 | False | PASS |
| fb9e177af75aeedb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0505 | 0.7916 | False | PASS |
| fc88a807a6e1bd07.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0698 | 0.9048 | False | PASS |
| fe83c4455b17aa9a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.736 | 0.9776 | False | PASS |
| 0078511ed90bd371.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5455 | 0.8519 | False | PASS |
| 00df96c253c861e4.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3544 | 0.9545 | False | PASS |
| 060f5c86885e5894.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3212 | 0.9846 | False | PASS |
| 0619c0d75772f7cd.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0591 | 0.82 | False | PASS |
| 06365638366ede99.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6667 | 0.9877 | False | PASS |
| 0638730a62701811.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5418 | 0.9596 | False | PASS |
| 066c096b061b726d.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2096 | 0.8492 | False | PASS |
| 099d910cd35521d5.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3567 | 0.9999 | False | PASS |
| 0b81b0ef20837653.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5345 | 0.9575 | False | PASS |
| 0bcc66ac014ae9a0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4243 | 0.8215 | False | PASS |
| 0c0e0f5fa179b20e.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8044 | False | PASS |
| 0d03493c5410581f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5714 | 0.8457 | False | PASS |
| 0f7d72a72daeb9eb.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8634 | False | PASS |
| 11801353ab959ee0.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2119 | 0.9267 | False | PASS |
| 1204baf733d8a2e5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3936 | 0.9478 | False | PASS |
| 1847676e819915c2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1783 | 0.9006 | False | PASS |
| 18732764e97b1b10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4167 | 0.992 | False | PASS |
| 1d028f02c0ae44da.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5833 | 0.8972 | False | PASS |
| 1ecc8c21a7fb5727.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.453 | 0.9614 | False | PASS |
| 24580d411b0a48c4.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6471 | 0.9989 | False | PASS |
| 254edbdb0495c2fe.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5114 | 0.8933 | False | PASS |
| 262f54cc3967bb42.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7143 | 0.9909 | False | PASS |
| 28097cf281713266.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5576 | 0.9684 | False | PASS |
| 288b62a4917f3bc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2183 | 0.9245 | False | PASS |
| 28bb94978a2bfcf2.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7903 | 0.9946 | False | PASS |
| 2b65008c56f1d198.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2891 | 0.8689 | False | PASS |
| 2b74634802c971bb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0196 | 1.0 | False | PASS |
| 2c61e9f529b43f90.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5517 | 0.9963 | False | PASS |
| 2d1a1c9be8b50a68.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7979 | False | PASS |
| 2d2381d62c7c77ed.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5503 | 0.9438 | False | PASS |
| 2db7aadcd3893229.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.92 | 0.9273 | False | PASS |
| 2f87749ae9ee9406.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2427 | 0.2333 | False | PASS |
| 2fb007aecb37f53f.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4066 | 0.5226 | False | PASS |
| 306c002fd1ee7228.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4161 | 0.9626 | False | PASS |
| 309576ffc34faebf.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.626 | 0.9534 | False | PASS |
| 30f6cddc115bf239.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.245 | 0.9646 | False | PASS |
| 313d6c615461c493.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.625 | 0.9993 | False | PASS |
| 31b3e2428628e8d2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9347 | 0.9659 | False | PASS |
| 31c6677632720b8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5234 | 0.9434 | False | PASS |
| 33ca48e36042cc06.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0677 | 0.8494 | False | PASS |
| 33f6a253b62efed9.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6508 | 1.0 | False | PASS |
| 3486cf0ad8340149.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1558 | 0.9288 | False | PASS |
| 34c932f5dbd0d1cc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8166 | 0.9384 | False | PASS |
| 3623e0b8b0e42be1.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1142 | 0.9143 | False | PASS |
| 37271b1f73002f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.129 | 1.0 | False | PASS |
| 377e0b3dbb2b4969.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.38 | 0.5237 | False | PASS |
| 37f7742c73ff0d1c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2355 | 0.9128 | False | PASS |
| 384194ae1351018e.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2362 | 0.9014 | False | PASS |
| 399d83209303a71a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7333 | 1.0 | False | PASS |
| 39aa43a2f4b764d0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4725 | 0.5877 | False | PASS |
| 39fbab70d30697c8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5956 | 0.7984 | False | PASS |
| 3a00d0c1a1d6d3a8.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2166 | 0.9325 | False | PASS |
| 3e6442977261ba78.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3387 | 0.9998 | False | PASS |
| 3f17196e4cb9de07.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3919 | 1.0 | False | PASS |
| 3f869fdb39459be2.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0385 | 0.9362 | False | PASS |
| 41e82099a8f520cf.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5313 | 0.9619 | False | PASS |
| 474659e3035daee5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9048 | 0.9967 | False | PASS |
| 48cc635f8996152c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3747 | 0.9302 | False | PASS |
| 4b465728240cf976.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3386 | 0.9016 | False | PASS |
| 4b65d39bba7b8b3b.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3126 | 0.3624 | False | PASS |
| 4c9497afcbec1636.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5915 | 0.9415 | False | PASS |
| 4cdae2a0638d6b7a.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4939 | 0.9496 | False | PASS |
| 4cfa79966b41d46c.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4341 | 0.9355 | False | PASS |
| 4e544783224c0def.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.75 | 1.0 | False | PASS |
| 4f156769e328ebdf.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3706 | 0.2215 | False | PASS |
| 4f15acc11376506b.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4158 | 0.9695 | False | PASS |
| 506d4b9bc4b5bc02.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5533 | 0.4471 | False | PASS |
| 527e808af0ce1b29.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4767 | 0.4002 | False | PASS |
| 54734b102a1cf069.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2615 | 0.9179 | False | PASS |
| 557de0a6e2e0dad0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0392 | 0.8697 | False | PASS |
| 569feef1b0c355d6.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1306 | 0.9074 | False | PASS |
| 57244f6422e357d7.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2454 | 0.913 | False | PASS |
| 57e4e6c6e39b49a8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.66 | 0.95 | False | PASS |
| 5816acd8427cdae6.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8008 | 0.9564 | False | PASS |
| 585046755a1154a7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4658 | 0.9875 | False | PASS |
| 5dcb5a1c97b55a7b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4 | 1.0 | False | PASS |
| 5f5ccd0c83c35b86.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7152 | 0.9991 | False | PASS |
| 61ae00aed538c28a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4091 | 1.0 | False | PASS |
| 61bb4d52fa8c218d.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2052 | 0.9305 | False | PASS |
| 61ecaec9a8d00c8d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1345 | 0.924 | False | PASS |
| 6371f87166e4b93f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5385 | 0.9842 | False | PASS |
| 643103daa8dbe826.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6375 | 0.9008 | False | PASS |
| 6489119ace4045be.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7704 | 1.0 | False | PASS |
| 66aa6f9f6cd3dd44.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3318 | 0.9682 | False | PASS |
| 66effe1663511db5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4348 | 0.9048 | False | PASS |
| 685d7b1a5b2d200a.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5246 | 1.0 | False | PASS |
| 68fdf9db386ef1c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8353 | False | PASS |
| 69cf35bd8f103a1b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7413 | 0.99 | False | PASS |
| 6ade82c46d748dc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0931 | 0.9097 | False | PASS |
| 6d42ea05f8b8b3ec.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4181 | 0.849 | False | PASS |
| 6e29e9f330a41eab.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0909 | 0.3333 | False | PASS |
| 6ef0fc48e4382c3f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4196 | 0.9824 | False | PASS |
| 7165610594367362.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0541 | 0.6907 | False | PASS |
| 72136f4ec750020c.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3177 | 0.9342 | False | PASS |
| 722639ba7bfd6f53.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2164 | 0.9189 | False | PASS |
| 737e52e24d75ea07.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1861 | 0.9105 | False | PASS |
| 73c0f79727bc1e8a.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2618 | 0.9009 | False | PASS |
| 744c96f565405c03.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5787 | 0.9445 | False | PASS |
| 74ff8a80f72a8f94.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4107 | 0.9463 | False | PASS |
| 764432bd9da00ca1.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3878 | 0.8321 | False | PASS |
| 7ac47500c3c38910.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3261 | 0.9943 | False | PASS |
| 7b4e1e80da63bc21.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.414 | 0.9668 | False | PASS |
| 7bd86186ccfca916.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5112 | 0.9562 | False | PASS |
| 7c0d952d9eea4c00.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5755 | 0.9437 | False | PASS |
| 7c8092fc07bbe5ef.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1978 | 0.9721 | False | PASS |
| 7e63f754666fc545.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5753 | 0.9604 | False | PASS |
| 7ff4518144df4997.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.155 | 0.7587 | False | PASS |
| 81acbb9eb92d4873.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4688 | 0.8933 | False | PASS |
| 84d6c87afc2dd395.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7226 | 0.9943 | False | PASS |
| 855bce5f83379f8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5421 | 0.9229 | False | PASS |
| 863800c1f949f37e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6026 | 0.8867 | False | PASS |
| 89cc34eee66c7f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6154 | 0.9503 | False | PASS |
| 8aba87a15c9fdee3.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4312 | 0.9367 | False | PASS |
| 8b0a1e26ca92d81c.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3423 | 0.9547 | False | PASS |
| 8d266d7e697fba02.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6105 | 0.9888 | False | PASS |
| 8d3311a0b65947b3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9032 | 0.9922 | False | PASS |
| 8ec4fbf172d8954d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6012 | 0.9352 | False | PASS |
| 8f22a66df79fba92.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2962 | 0.6097 | False | PASS |
| 8f3ead17eae7cf26.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.614 | 1.0 | False | PASS |
| 9192b7c8c5cf5a78.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.48 | 0.9711 | False | PASS |
| 91c16790a4b38f06.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1707 | 0.8421 | False | PASS |
| 925d77d3775a6775.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1426 | 0.9209 | False | PASS |
| 92e29d9179eaa9fe.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8838 | 0.9784 | False | PASS |
| 9451b2e2fc35ff9e.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2571 | 0.9231 | False | PASS |
| 9513d3dde0672a67.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7037 | 1.0 | False | PASS |
| 961a206268fd9c5f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7097 | False | PASS |
| 969043e1ba731919.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4644 | 0.8581 | False | PASS |
| 96d45c2d12ab9bfc.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4188 | 0.896 | False | PASS |
| 974e303e936fa8c3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8025 | False | PASS |
| 97cd27d08c17b2aa.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4462 | 0.6474 | False | PASS |
| 97fe58248ef92e33.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3954 | 0.9392 | False | PASS |
| 987cf030972a1985.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3472 | 0.7623 | False | PASS |
| 98ce495a7290c644.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2042 | 0.9756 | False | PASS |
| 99f54b88abbe990c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3758 | 0.273 | False | PASS |
| 9c3e5fee82032e03.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3371 | 0.8909 | False | PASS |
| 9ee59f0e51e4ce8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4765 | 0.9626 | False | PASS |
| 9f9a6f770d63c17e.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1643 | 0.9237 | False | PASS |
| a035be0eacca0373.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.306 | 1.0 | False | PASS |
| a0af8513d6f45e65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2057 | 0.8906 | False | PASS |
| a1320ec5395f11bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5536 | 0.9084 | False | PASS |
| a1df59ae8886fd8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a3723fc6123f1d98.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1875 | 1.0 | False | PASS |
| a404ae7b43e32f91.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7876 | False | PASS |
| a722b242a4ee2527.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7338 | 0.8666 | False | PASS |
| a773f4c1d15822fc.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6219 | 0.9815 | False | PASS |
| aab06f02cabcb6a5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3196 | 0.9924 | False | PASS |
| ac01e5b80ebdfb97.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.011 | 0.7818 | False | PASS |
| adf8cf64a21d1d02.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6125 | 0.8874 | False | PASS |
| af50c39f3955f813.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3725 | 0.8598 | False | PASS |
| af7b90f6e8dc0828.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5234 | 0.9614 | False | PASS |
| afc7589828c0af83.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3548 | 1.0 | False | PASS |
| b22fbb7617c0f315.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9921 | False | PASS |
| b46c3622439d8521.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2672 | 0.9183 | False | PASS |
| b528d431c1dfbe1c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1797 | 0.2405 | False | PASS |
| b60bffd78f5227ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2249 | 0.2722 | False | PASS |
| b6a6c3363ff7a06b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1646 | 0.9166 | False | PASS |
| b6bc3847f6598ff2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7776 | False | PASS |
| ba39598b20b9e6be.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1977 | 0.9748 | False | PASS |
| ba69b1b1e1f4a309.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6182 | 0.8869 | False | PASS |
| bcb08bcf65f1aa61.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9425 | False | PASS |
| bcc93a12b012a7cc.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2011 | 0.7664 | False | PASS |
| bce4313a9c38ae53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6536 | 0.896 | False | PASS |
| bd41f9a9a437e573.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7413 | 0.99 | False | PASS |
| bdd29b5fcc41fa1f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4649 | 0.9823 | False | PASS |
| be415af35b653948.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0345 | 0.8861 | False | PASS |
| bf7a33ae40225754.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3858 | 0.748 | False | PASS |
| c2d2ddd8a3f7a6b4.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9863 | 0.9769 | False | PASS |
| c3b64aa93f0c3ce8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3927 | 0.9355 | False | PASS |
| c4963877b480b154.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3292 | 0.9048 | False | PASS |
| c4b2bf1b7fc1e667.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5268 | 0.9509 | False | PASS |
| c5c177d2faf24cf2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.669 | False | PASS |
| c643739a511c1152.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3971 | 0.3277 | False | PASS |
| c68a7657973f3afb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0361 | 0.9156 | False | PASS |
| c69e87caa93cdefa.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2064 | 0.9127 | False | PASS |
| c8ae6ab517605cb7.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0129 | 0.837 | False | PASS |
| cd270bf028be863f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6182 | 0.8869 | False | PASS |
| cd4cef5931fe31ad.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4648 | 0.9003 | False | PASS |
| cdbed5c0f360df10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2727 | 1.0 | False | PASS |
| cf7a0574b01e671e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3309 | 0.4692 | False | PASS |
| d0678215946d10ba.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4683 | 0.9532 | False | PASS |
| d0edba86c126b9c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.561 | 0.9137 | False | PASS |
| d388821178a1cd89.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3182 | 1.0 | False | PASS |
| d3f656b27309a8fc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7012 | 0.9511 | False | PASS |
| d5294ee07424f307.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8333 | 0.9853 | False | PASS |
| d5bfab62e5f25b75.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4005 | 0.2371 | False | PASS |
| d6bf4fa8826c38c4.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| d7d7e3f816bb3e08.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2951 | 0.9757 | False | PASS |
| d82558a051bb97ba.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6136 | 0.9821 | False | PASS |
| d87305a0e1817a7f.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1671 | 0.8959 | False | PASS |
| da0b0bb690bbfe15.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4684 | 0.8346 | False | PASS |
| da1c508de9c8d86c.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| daff19c6f3f62630.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6279 | 1.0 | False | PASS |
| ddc3bb15e437bd65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4175 | 0.9099 | False | PASS |
| def94a25804e14bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7924 | False | PASS |
| e3914137d8bea222.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1724 | 0.903 | False | PASS |
| e688857fc854bba1.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4183 | 0.6978 | False | PASS |
| e6fef1e0c5651510.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.456 | 0.808 | False | PASS |
| e74b2f088f8f33ff.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1602 | 0.8449 | False | PASS |
| e7d3657887fc438b.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.6779 | False | PASS |
| e8699d4db16e1a1d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6004 | 0.978 | False | PASS |
| e924d0d63e0f94ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8265 | 0.9996 | False | PASS |
| e98c6c372bab1695.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6842 | 0.828 | False | PASS |
| e9fe487aa3d550ac.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3651 | 0.8964 | False | PASS |
| eab9aeaaa63d47c0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2465 | 0.9536 | False | PASS |
| eb66cbc16d739cfe.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1486 | 0.8509 | False | PASS |
| ec31253735169574.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0168 | 0.7981 | False | PASS |
| ed2cda702aa85487.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2101 | 0.8858 | False | PASS |
| ee22fdb53f79cc53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2 | 0.9862 | False | PASS |
| eeeefdd532935eeb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5738 | 0.9309 | False | PASS |
| ef31689ce892477d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.809 | 0.9866 | False | PASS |
| efa5eadc4df2e9de.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8 | 1.0 | False | PASS |
| efff2004f5bdada1.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9672 | False | PASS |
| f0561a749b263435.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1913 | 0.9478 | False | PASS |
| f192c74489cdf84b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0535 | 0.959 | False | PASS |
| f20fb085ce9cc01d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.402 | 0.9581 | False | PASS |
| f35f4fe068435f77.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5949 | 0.9122 | False | PASS |
| f3720a71dda9dfd5.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4529 | 0.9727 | False | PASS |
| f7a4d93b93f7bfa6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0651 | 0.9035 | False | PASS |
| f959be92163e0989.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8043 | 1.0 | False | PASS |
| f95fdf301feb8c49.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7 | 0.6111 | False | PASS |
| f9f27266f662bdd7.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6299 | 0.5437 | False | PASS |
| fa7482bd09e199af.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1569 | 0.9618 | False | PASS |
| fb7932b916b23bd7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1268 | 0.6664 | False | PASS |
| fe233663fb82f9b3.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1297 | 0.8092 | False | PASS |
| 02d738b0-7.1-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.75 | 0.9286 | False | PASS |
| 1b7ffb18-5-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 2169f3f4-7.10-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 34e6e80b-7.1-t05-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 39d0ca14-7.1-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 3a4ad807-7.1-t03-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 3ca5c995-7.1-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.75 | 0.9286 | False | PASS |
| 46937e86-7.1-t01-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| 659c9e70-5-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 6d315300-7.1-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.125 | 1.0 | False | PASS |
| 6d8bdd4b-7.1-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7a586ece-5-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7ecfb5b0-7.1-t10-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 864f0c68-5-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 8842b470-5-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 9130b586-7.1-t06-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| b6c272a9-7.1-t08-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| f3957938-7.1-t07-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| f4e8bcd4-7.1-t02-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False | PASS |
| fb05cfbc-7.1-t09-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| doc1.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc10.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc11.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc12.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc13.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc14.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc15.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc16.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc17.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc18.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc19.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc2.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc20.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc3.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc4.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc5.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc6.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc7.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc8.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc9.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |

## Run 2026-12-03 19:05 — commit `950c010` (FULL)

Contract v3; veraPDF 1.30.4; strict=152/152; real-tagged=376/376; fixtures=20/20; synthetic=20/20; unique-docs=416; strip-and-rebuild=395 (real=376); checker_ua1=297/297; checker_ua2=138/138

| Component | Judge | Result | Target | Status |
|---|---|---|---|---|
| C8 pipeline | J1 pass→fail regressions | 0 (N=416) | 0 | PASS |
| C13 bench | J1 veraPDF ERROR results | 0 before / 0 after / 0 rebuilt (N=416) | 0 | PASS |
| C7 verify | J1 checker agreement (UA-1) | 100.0% (297/297; FP=0, FN=0) | ≥99.5% | PASS |
| C7 verify | J2 checker agreement (UA-2) | 100.0% (138/138; FP=0, FN=0) | ≥99.0% (M2) | PASS |
| C2 pdftext | J4 text fidelity | 100.00% (N=416) | ≥99.9% | PASS |
| C1 pdfobj | J6 structural integrity | 100.0% (416/416) | 100% | PASS |
| C8 pipeline | J1 remediation pass (changed docs) | 100.0% (20/20) | gate | PASS |
| C8 pipeline | J1 no-harm preserved (tagged) | 100.0% (376/376) | 100% | PASS |
| C4 structgen | J8 strict UA-1 role accuracy / exact | 41.0% / 0.7% (N=152) | ≥80% | FAIL |
| C4 structgen | J8 real-tagged role accuracy / exact | 38.6% / 0.5% (N=376) | ≥80% | FAIL |
| C4 structgen | J8 fixtures role accuracy / exact | 88.8% / 78.9% (N=19) | ≥80% | PASS |
| C4 structgen | J8 rebuilt real docs pass veraPDF | 100.0% (376/376; err=0) | ≥95% | PASS |
| C4 structgen | J8 rebuilt all docs pass veraPDF | 100.0% (395/395; err=0) | ≥95% | PASS |
| C3 layout | J5 source-truth role F1 / exact | 100.0% / 100.0% (N=20) | ≥85% (M2) | PASS |
| C1/C8 | J3 render SSIM mean / min | 1.000000 / 1.000000 (N=416) | ≥0.999 / ≥0.995 | PASS |
| C8 pipeline | J7 end-to-end (remediated docs) | 100.0% (20/20) | gate | PASS |

### J8 by publisher

| Publisher | N | Scored | Role acc | Coverage | Order tau | Exact | Rebuilt PASS | Rebuilt ERROR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ca-partner | 11 | 11 | 33.1% | 50.9% | 0.915 | 0/11 | 11/11 (100.0%) | 0 |
| corporate-reports | 34 | 34 | 33.9% | 64.8% | 0.885 | 0/34 | 34/34 (100.0%) | 0 |
| courts.ca.gov | 194 | 194 | 41.6% | 60.4% | 0.924 | 1/194 | 194/194 (100.0%) | 0 |
| eu-publications | 35 | 35 | 44.6% | 69.5% | 0.933 | 1/35 | 35/35 (100.0%) | 0 |
| uk-gov.uk | 35 | 35 | 42.3% | 69.5% | 0.939 | 0/35 | 35/35 (100.0%) | 0 |
| universities | 32 | 32 | 40.8% | 60.9% | 0.652 | 0/32 | 32/32 (100.0%) | 0 |
| us-federal | 35 | 35 | 16.5% | 44.2% | 0.893 | 0/35 | 35/35 (100.0%) | 0 |

### veraPDF ERROR list

None (0 files).

### Per document

| Document | Set | Publisher | Before | After | Regress | SSIM | Text | Integrity | Role acc | Tau | Exact | Rebuilt VP |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0227e92eade5f057.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3647 | 0.9102 | False | PASS |
| 02469578498fc498.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7778 | 0.9674 | False | PASS |
| 0258b5cee1fffe7c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2478 | 0.9576 | False | PASS |
| 03212f6e3208ec25.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3182 | 1.0 | False | PASS |
| 03aa0b0d28b8a119.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8621 | 0.9221 | False | PASS |
| 040084281aca1838.pdf | real/tagged | uk-gov.uk | PASS | PASS | False | 1.0 | 1.0 | True | 0.4568 | 0.9801 | False | PASS |
| 04a755ece991d9f6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7571 | 0.9476 | False | PASS |
| 09b8a3ec8cf3e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.507 | 0.9473 | False | PASS |
| 0bdb67367dc4adfe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2856 | 0.922 | False | PASS |
| 0daf982dacd7dadf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5669 | 0.9873 | False | PASS |
| 0e5b94ac02f3ab7a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6568 | 0.9266 | False | PASS |
| 0eb6370c3b5c91c2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3333 | 0.8673 | False | PASS |
| 102957ba19388d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2193 | 0.8479 | False | PASS |
| 1181e7db487ea57a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6738 | 0.9646 | False | PASS |
| 1780cb5bc7785403.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3636 | 1.0 | False | PASS |
| 187ee7bdd6a569ab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4545 | 0.9635 | False | PASS |
| 1af722a7e90c86f7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6842 | 0.996 | False | PASS |
| 1bd962b3c5ed8714.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 1c786feb2672b595.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4535 | 0.8371 | False | PASS |
| 1cbdc2b1591f1f44.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7296 | 0.9921 | False | PASS |
| 2061295b56a2227f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.661 | 0.9938 | False | PASS |
| 209b44721652c451.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2732 | 0.9928 | False | PASS |
| 2293aa77475b3fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5777 | 0.9244 | False | PASS |
| 22d957d2153caa13.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.53 | 0.876 | False | PASS |
| 2489f841b10e4a45.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2099 | 0.971 | False | PASS |
| 2820544b9a9ffd41.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3036 | 0.5911 | False | PASS |
| 28e4a8e4742642ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 2ade137974c556e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.8966 | False | PASS |
| 2d30b9ad75a34e8d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.8667 | False | PASS |
| 302a8d8c64075919.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7252 | 0.9771 | False | PASS |
| 3099b49cbe1b4bf5.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 30d64d3bf4fc5fb8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.259 | 0.9993 | False | PASS |
| 347e398348ed5610.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2776 | 0.8086 | False | PASS |
| 350d3d6055efc597.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3217 | 0.508 | False | PASS |
| 363c51f354ae9bb2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 36b518924955a91e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7652 | 0.9985 | False | PASS |
| 375ad2ad3ee6a6b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0366 | 0.9487 | False | PASS |
| 37d45d4666925280.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4747 | 0.9979 | False | PASS |
| 3a50c81aa7f4b236.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1903 | 0.9968 | False | PASS |
| 3bbdfb20b7e5333a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 4153e7ee45976542.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.776 | 0.9736 | False | PASS |
| 48fc56cbcc5ce1a1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2924 | 0.9926 | False | PASS |
| 49cd15d2ac5802c7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5333 | 0.9368 | False | PASS |
| 4a2fb2b56dab127b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.502 | 0.9426 | False | PASS |
| 4a8b0f23a7dce7fc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1935 | 0.8947 | False | PASS |
| 4a9083959d57bb8e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.513 | 0.9366 | False | PASS |
| 4ac170a756be8fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1579 | 1.0 | False | PASS |
| 4aeed97c95cbf9c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8142 | 1.0 | False | PASS |
| 4ce52452c732a9b4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4676 | 0.8495 | False | PASS |
| 50382bb3f655673a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2807 | 1.0 | False | PASS |
| 511ed34d12fb71f4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4032 | 0.9994 | False | PASS |
| 53e5e2e82746e1b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7574 | 0.9779 | False | PASS |
| 54c16139ee56eab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 5adeb07965faa098.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7083 | 0.9141 | False | PASS |
| 5c88c4f2aa117e27.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3261 | 0.335 | False | PASS |
| 5fe160f4a9d2e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8286 | 1.0 | False | PASS |
| 6188f7f6456585b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6455 | 0.9301 | False | PASS |
| 61f11007cfb9847a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5025 | 0.9733 | False | PASS |
| 620bf3962d64a61e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.281 | 0.8185 | False | PASS |
| 62d868114ed67821.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1918 | 1.0 | False | PASS |
| 65536c67ad95d72f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 66c2a71927691108.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2168 | 0.8442 | False | PASS |
| 66f46736323f10a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2033 | 0.9834 | False | PASS |
| 6772dbc031ae2bbb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2258 | 0.958 | False | PASS |
| 68cffe023a0ff4cf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3239 | 1.0 | False | PASS |
| 6b3ca3ea7a8ffc31.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1407 | 0.8242 | False | PASS |
| 7112dbd75bff79fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7366 | 0.9523 | False | PASS |
| 7149b4b65e782cdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 71a6fde64489ba1c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5322 | 0.9312 | False | PASS |
| 71cff66bce04c2dc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7424652cd969a9a9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5272 | 0.9475 | False | PASS |
| 75e269f8dbb91ced.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5962 | 0.9675 | False | PASS |
| 76b1b512b398dd69.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7692 | 0.9167 | False | PASS |
| 784f30d25b8b220e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4797 | 0.9658 | False | PASS |
| 78e185b5d2d31e8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5686 | 0.9488 | False | PASS |
| 7ad0a3c095f1f88e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7401 | 1.0 | False | PASS |
| 7c55210219513a7e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1005 | 0.727 | False | PASS |
| 7dc74d667024d524.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7ef092deed8e28de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 80d468fd841d7927.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3633 | 0.9514 | False | PASS |
| 80f3c6b652bff754.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8763a620b1da5979.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5747 | 1.0 | False | PASS |
| 88421c0cf95b5158.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.456 | 0.7965 | False | PASS |
| 8ac802a12a4250a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8f46d4313e8b0acd.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5665 | 0.9131 | False | PASS |
| 903069d3ab4191ba.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5739 | 0.9501 | False | PASS |
| 90bb54caa4a01cfa.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 92e7a34d1e194096.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5168 | 0.9477 | False | PASS |
| 935b8bb2ef98dda7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7345 | 0.9461 | False | PASS |
| 96f3bc5d0da97b77.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5275 | 0.9795 | False | PASS |
| 971f0a0c39a50b0c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5931 | 0.8965 | False | PASS |
| 97855261f8d8f28b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.25 | 0.7757 | False | PASS |
| 9915a2758ab0b323.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3493 | 0.7745 | False | PASS |
| 9adf1b577c5f10e1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4247 | 0.8804 | False | PASS |
| 9c1e94eb0020f656.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2188 | 0.8265 | False | PASS |
| 9c4e24a7db0256e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6607 | 1.0 | False | PASS |
| 9d3e7c016b5d69d8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 9f4de6d32ea64058.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2069 | 0.9614 | False | PASS |
| 9ff63b102f0e038b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4828 | 0.882 | False | PASS |
| a12610ded7899bdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4459 | 1.0 | False | PASS |
| a4d38174b262d426.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4 | 1.0 | False | PASS |
| a7a413e6894600bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8503 | 0.4971 | False | PASS |
| a8375d9ea694d782.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5865 | 0.972 | False | PASS |
| a8c73e9e5ec0f7a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a9d32cd6acbe66bf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6829 | 1.0 | False | PASS |
| aa88c871b15ede3e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7308 | 0.9939 | False | PASS |
| aae54ab85548baab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1579 | 1.0 | False | PASS |
| ab73991c69039503.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7697 | 0.9675 | False | PASS |
| ad32fc2d17f5446a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4255 | 1.0 | False | PASS |
| ad6d5ab371e1f730.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1444 | 0.889 | False | PASS |
| ad82cf06df16a422.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4013 | 0.9438 | False | PASS |
| adcc3a270c38cab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5455 | 0.9899 | False | PASS |
| ae23a1bcc7df591a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3854 | 0.9816 | False | PASS |
| b0017283a7131756.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1944 | 1.0 | False | PASS |
| b23c91a03aa3de99.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6417 | 0.994 | False | PASS |
| b7acb5c421094788.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8919 | 1.0 | False | PASS |
| b822acc3eb7f8a4e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4715 | 0.9566 | False | PASS |
| bafbb7458e8d4c83.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5616 | 1.0 | False | PASS |
| bd958634ab157f01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2032 | 0.8741 | False | PASS |
| c2364dd54341596a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3504 | 0.791 | False | PASS |
| c23afe22fdf6870d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4259 | 0.9361 | False | PASS |
| c2c2c9c228032d12.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1075 | 0.7627 | False | PASS |
| c2d57ed0540b61ce.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.268 | 0.926 | False | PASS |
| c4805003b0e6339f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6452 | 0.8857 | False | PASS |
| c49f6fce042370fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5816 | 0.993 | False | PASS |
| d201de7a2bbbf7c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7569 | 0.728 | False | PASS |
| d2471b7030551253.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7304 | 0.9257 | False | PASS |
| d4e6549121fa33d2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7123 | 0.8937 | False | PASS |
| d68b31e0da8270bc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6705 | 0.8973 | False | PASS |
| da76a667da2741de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8735 | 0.9793 | False | PASS |
| dadc8f6597b1e069.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5532 | 0.9469 | False | PASS |
| dadf4fa7819e7240.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4954 | 0.9553 | False | PASS |
| daea82ebd310a76c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.575 | 0.9038 | False | PASS |
| e0114f0cd7adf234.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1957 | 0.9567 | False | PASS |
| e0845f3116d58430.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4689 | 0.8989 | False | PASS |
| e6b9e1fa35c3047f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8987 | 0.9463 | False | PASS |
| e7274a21c5f89fac.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2121 | 0.8638 | False | PASS |
| e8edf7f502f2f96f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| e9a9567a51d22ef2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4662 | 0.9807 | False | PASS |
| e9d7ab4c0e296a01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1084 | 0.6777 | False | PASS |
| eaaf68fcc4e2f210.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ece56847aee0042c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ee6a4fc5d8db44ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5495 | 0.8471 | False | PASS |
| f1813f6bd79341a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3809 | 0.8745 | False | PASS |
| f30848073f05030b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5532 | 0.9848 | False | PASS |
| f531745ba1cfb288.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0196 | 0.9327 | False | PASS |
| f821eb355c7d3f14.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5581 | 0.9139 | False | PASS |
| f95670219896f0bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4259 | 0.9361 | False | PASS |
| f95e76bf946f7d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.15 | 0.9446 | False | PASS |
| fb9e177af75aeedb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0505 | 0.7916 | False | PASS |
| fc88a807a6e1bd07.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0698 | 1.0 | False | PASS |
| fe83c4455b17aa9a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.736 | 0.9776 | False | PASS |
| 0078511ed90bd371.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5455 | 1.0 | False | PASS |
| 00df96c253c861e4.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3544 | 0.9534 | False | PASS |
| 060f5c86885e5894.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3212 | 0.99 | False | PASS |
| 0619c0d75772f7cd.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0265 | 0.9165 | False | PASS |
| 06365638366ede99.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6111 | 0.8867 | False | PASS |
| 0638730a62701811.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5391 | 0.9503 | False | PASS |
| 066c096b061b726d.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2096 | 0.8492 | False | PASS |
| 099d910cd35521d5.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3457 | 0.9999 | False | PASS |
| 0b81b0ef20837653.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4368 | 0.8792 | False | PASS |
| 0bcc66ac014ae9a0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4286 | 0.8296 | False | PASS |
| 0c0e0f5fa179b20e.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.806 | False | PASS |
| 0d03493c5410581f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5403 | 0.8416 | False | PASS |
| 0f7d72a72daeb9eb.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8634 | False | PASS |
| 11801353ab959ee0.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0444 | 0.8978 | False | PASS |
| 1204baf733d8a2e5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3901 | 0.9447 | False | PASS |
| 1847676e819915c2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0549 | 0.8711 | False | PASS |
| 18732764e97b1b10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4167 | 0.992 | False | PASS |
| 1d028f02c0ae44da.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5833 | 0.8972 | False | PASS |
| 1ecc8c21a7fb5727.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3846 | 0.805 | False | PASS |
| 24580d411b0a48c4.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6471 | 0.9989 | False | PASS |
| 254edbdb0495c2fe.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4773 | 0.8929 | False | PASS |
| 262f54cc3967bb42.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7115 | 0.9901 | False | PASS |
| 28097cf281713266.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5192 | 0.9307 | False | PASS |
| 288b62a4917f3bc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.093 | 0.8934 | False | PASS |
| 28bb94978a2bfcf2.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7903 | 0.9946 | False | PASS |
| 2b65008c56f1d198.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2857 | 0.8165 | False | PASS |
| 2b74634802c971bb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0157 | 1.0 | False | PASS |
| 2c61e9f529b43f90.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5517 | 0.9963 | False | PASS |
| 2d1a1c9be8b50a68.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7995 | False | PASS |
| 2d2381d62c7c77ed.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.476 | 0.9414 | False | PASS |
| 2db7aadcd3893229.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.92 | 0.9273 | False | PASS |
| 2f87749ae9ee9406.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2343 | 0.2274 | False | PASS |
| 2fb007aecb37f53f.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4066 | 0.5226 | False | PASS |
| 306c002fd1ee7228.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.256 | 0.9542 | False | PASS |
| 309576ffc34faebf.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.626 | 0.953 | False | PASS |
| 30f6cddc115bf239.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.245 | 0.9876 | False | PASS |
| 313d6c615461c493.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6131 | 0.9993 | False | PASS |
| 31b3e2428628e8d2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9318 | 0.9653 | False | PASS |
| 31c6677632720b8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5058 | 0.9332 | False | PASS |
| 33ca48e36042cc06.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0677 | 1.0 | False | PASS |
| 33f6a253b62efed9.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6508 | 1.0 | False | PASS |
| 3486cf0ad8340149.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0445 | 0.9084 | False | PASS |
| 34c932f5dbd0d1cc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8166 | 0.9384 | False | PASS |
| 3623e0b8b0e42be1.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1003 | 0.9226 | False | PASS |
| 37271b1f73002f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.129 | 1.0 | False | PASS |
| 377e0b3dbb2b4969.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3736 | 0.5156 | False | PASS |
| 37f7742c73ff0d1c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2355 | 0.9128 | False | PASS |
| 384194ae1351018e.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0783 | 0.9251 | False | PASS |
| 399d83209303a71a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7333 | 1.0 | False | PASS |
| 39aa43a2f4b764d0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4687 | 0.5944 | False | PASS |
| 39fbab70d30697c8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4632 | 0.7543 | False | PASS |
| 3a00d0c1a1d6d3a8.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0559 | 0.92 | False | PASS |
| 3e6442977261ba78.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3271 | 0.9998 | False | PASS |
| 3f17196e4cb9de07.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3919 | 1.0 | False | PASS |
| 3f869fdb39459be2.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0393 | 0.9347 | False | PASS |
| 41e82099a8f520cf.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5313 | 0.9619 | False | PASS |
| 474659e3035daee5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9048 | 0.9967 | False | PASS |
| 48cc635f8996152c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3747 | 0.9302 | False | PASS |
| 4b465728240cf976.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3386 | 0.9016 | False | PASS |
| 4b65d39bba7b8b3b.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3086 | 0.3536 | False | PASS |
| 4c9497afcbec1636.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5869 | 0.9444 | False | PASS |
| 4cdae2a0638d6b7a.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4939 | 0.9496 | False | PASS |
| 4cfa79966b41d46c.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3566 | 0.8591 | False | PASS |
| 4e544783224c0def.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.75 | 1.0 | False | PASS |
| 4f156769e328ebdf.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3249 | 0.2125 | False | PASS |
| 4f15acc11376506b.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3663 | 0.9775 | False | PASS |
| 506d4b9bc4b5bc02.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5325 | 0.4599 | False | PASS |
| 527e808af0ce1b29.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4767 | 0.4002 | False | PASS |
| 54734b102a1cf069.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2339 | 0.8722 | False | PASS |
| 557de0a6e2e0dad0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0386 | 0.8695 | False | PASS |
| 569feef1b0c355d6.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1306 | 0.9076 | False | PASS |
| 57244f6422e357d7.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2454 | 0.9131 | False | PASS |
| 57e4e6c6e39b49a8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6533 | 0.9484 | False | PASS |
| 5816acd8427cdae6.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7918 | 0.948 | False | PASS |
| 585046755a1154a7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4521 | 0.9981 | False | PASS |
| 5dcb5a1c97b55a7b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4 | 1.0 | False | PASS |
| 5f5ccd0c83c35b86.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6689 | 1.0 | False | PASS |
| 61ae00aed538c28a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3939 | 1.0 | False | PASS |
| 61bb4d52fa8c218d.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0837 | 0.9139 | False | PASS |
| 61ecaec9a8d00c8d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1362 | 0.9206 | False | PASS |
| 6371f87166e4b93f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5385 | 0.9842 | False | PASS |
| 643103daa8dbe826.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6125 | 0.8964 | False | PASS |
| 6489119ace4045be.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7704 | 1.0 | False | PASS |
| 66aa6f9f6cd3dd44.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3318 | 0.9682 | False | PASS |
| 66effe1663511db5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3913 | 0.8901 | False | PASS |
| 685d7b1a5b2d200a.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5246 | 1.0 | False | PASS |
| 68fdf9db386ef1c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8353 | False | PASS |
| 69cf35bd8f103a1b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7173 | 0.99 | False | PASS |
| 6ade82c46d748dc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0818 | 0.9155 | False | PASS |
| 6d42ea05f8b8b3ec.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4081 | 0.84 | False | PASS |
| 6e29e9f330a41eab.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0909 | 0.3333 | False | PASS |
| 6ef0fc48e4382c3f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4 | 0.9818 | False | PASS |
| 7165610594367362.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.013 | 0.7473 | False | PASS |
| 72136f4ec750020c.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2517 | 0.9127 | False | PASS |
| 722639ba7bfd6f53.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0775 | 0.8853 | False | PASS |
| 737e52e24d75ea07.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0927 | 0.9092 | False | PASS |
| 73c0f79727bc1e8a.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1157 | 0.8987 | False | PASS |
| 744c96f565405c03.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4991 | 0.9438 | False | PASS |
| 74ff8a80f72a8f94.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4107 | 0.9463 | False | PASS |
| 764432bd9da00ca1.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3673 | 0.9073 | False | PASS |
| 7ac47500c3c38910.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3261 | 0.9943 | False | PASS |
| 7b4e1e80da63bc21.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.414 | 0.9668 | False | PASS |
| 7bd86186ccfca916.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4925 | 0.9478 | False | PASS |
| 7c0d952d9eea4c00.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5755 | 0.9437 | False | PASS |
| 7c8092fc07bbe5ef.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5275 | 0.9834 | False | PASS |
| 7e63f754666fc545.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5734 | 0.9585 | False | PASS |
| 7ff4518144df4997.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.155 | 0.7587 | False | PASS |
| 81acbb9eb92d4873.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3906 | 0.8744 | False | PASS |
| 84d6c87afc2dd395.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7226 | 0.9943 | False | PASS |
| 855bce5f83379f8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5047 | 0.9136 | False | PASS |
| 863800c1f949f37e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6026 | 0.8867 | False | PASS |
| 89cc34eee66c7f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5513 | 0.9474 | False | PASS |
| 8aba87a15c9fdee3.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3942 | 0.8628 | False | PASS |
| 8b0a1e26ca92d81c.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3333 | 0.9547 | False | PASS |
| 8d266d7e697fba02.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6105 | 0.988 | False | PASS |
| 8d3311a0b65947b3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9032 | 0.9922 | False | PASS |
| 8ec4fbf172d8954d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5936 | 0.9299 | False | PASS |
| 8f22a66df79fba92.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2962 | 0.6097 | False | PASS |
| 8f3ead17eae7cf26.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.614 | 1.0 | False | PASS |
| 9192b7c8c5cf5a78.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.48 | 0.9711 | False | PASS |
| 91c16790a4b38f06.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1707 | 0.8421 | False | PASS |
| 925d77d3775a6775.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0569 | 0.8899 | False | PASS |
| 92e29d9179eaa9fe.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8731 | 0.978 | False | PASS |
| 9451b2e2fc35ff9e.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2286 | 0.9427 | False | PASS |
| 9513d3dde0672a67.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7037 | 1.0 | False | PASS |
| 961a206268fd9c5f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.708 | False | PASS |
| 969043e1ba731919.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4644 | 0.8573 | False | PASS |
| 96d45c2d12ab9bfc.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4168 | 0.8954 | False | PASS |
| 974e303e936fa8c3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8025 | False | PASS |
| 97cd27d08c17b2aa.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4462 | 0.6474 | False | PASS |
| 97fe58248ef92e33.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3553 | 0.8509 | False | PASS |
| 987cf030972a1985.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3472 | 0.7623 | False | PASS |
| 98ce495a7290c644.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2042 | 0.9748 | False | PASS |
| 99f54b88abbe990c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3758 | 0.273 | False | PASS |
| 9c3e5fee82032e03.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3355 | 0.8903 | False | PASS |
| 9ee59f0e51e4ce8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4706 | 0.9619 | False | PASS |
| 9f9a6f770d63c17e.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1669 | 0.9262 | False | PASS |
| a035be0eacca0373.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.306 | 1.0 | False | PASS |
| a0af8513d6f45e65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1091 | 0.8723 | False | PASS |
| a1320ec5395f11bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5536 | 0.9084 | False | PASS |
| a1df59ae8886fd8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a3723fc6123f1d98.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False | PASS |
| a404ae7b43e32f91.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7876 | False | PASS |
| a722b242a4ee2527.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7337 | 0.8582 | False | PASS |
| a773f4c1d15822fc.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6219 | 0.9815 | False | PASS |
| aab06f02cabcb6a5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3196 | 1.0 | False | PASS |
| ac01e5b80ebdfb97.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.011 | 0.7818 | False | PASS |
| adf8cf64a21d1d02.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5875 | 0.8863 | False | PASS |
| af50c39f3955f813.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3725 | 0.8598 | False | PASS |
| af7b90f6e8dc0828.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5179 | 0.9607 | False | PASS |
| afc7589828c0af83.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3226 | 1.0 | False | PASS |
| b22fbb7617c0f315.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9921 | False | PASS |
| b46c3622439d8521.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1503 | 0.9025 | False | PASS |
| b528d431c1dfbe1c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1749 | 0.2385 | False | PASS |
| b60bffd78f5227ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2189 | 0.2633 | False | PASS |
| b6a6c3363ff7a06b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0527 | 0.9103 | False | PASS |
| b6bc3847f6598ff2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.779 | False | PASS |
| ba39598b20b9e6be.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0339 | 0.9557 | False | PASS |
| ba69b1b1e1f4a309.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6182 | 0.8864 | False | PASS |
| bcb08bcf65f1aa61.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9424 | False | PASS |
| bcc93a12b012a7cc.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1587 | 0.7235 | False | PASS |
| bce4313a9c38ae53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6536 | 0.896 | False | PASS |
| bd41f9a9a437e573.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7173 | 0.99 | False | PASS |
| bdd29b5fcc41fa1f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1622 | 0.9731 | False | PASS |
| be415af35b653948.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0345 | 0.8861 | False | PASS |
| bf7a33ae40225754.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3858 | 0.748 | False | PASS |
| c2d2ddd8a3f7a6b4.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9863 | 0.9768 | False | PASS |
| c3b64aa93f0c3ce8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3927 | 0.9355 | False | PASS |
| c4963877b480b154.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3292 | 0.9048 | False | PASS |
| c4b2bf1b7fc1e667.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5263 | 0.9506 | False | PASS |
| c5c177d2faf24cf2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.6668 | False | PASS |
| c643739a511c1152.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3914 | 0.3273 | False | PASS |
| c68a7657973f3afb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0361 | 0.9077 | False | PASS |
| c69e87caa93cdefa.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1243 | 0.8958 | False | PASS |
| c8ae6ab517605cb7.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0006 | 0.7596 | False | PASS |
| cd270bf028be863f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6182 | 0.8864 | False | PASS |
| cd4cef5931fe31ad.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4297 | 0.8253 | False | PASS |
| cdbed5c0f360df10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2727 | 1.0 | False | PASS |
| cf7a0574b01e671e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3309 | 0.4692 | False | PASS |
| d0678215946d10ba.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4683 | 0.9532 | False | PASS |
| d0edba86c126b9c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.561 | 0.9137 | False | PASS |
| d388821178a1cd89.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3182 | 1.0 | False | PASS |
| d3f656b27309a8fc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7012 | 0.951 | False | PASS |
| d5294ee07424f307.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8333 | 0.9853 | False | PASS |
| d5bfab62e5f25b75.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4005 | 0.2371 | False | PASS |
| d6bf4fa8826c38c4.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| d7d7e3f816bb3e08.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2302 | 0.9719 | False | PASS |
| d82558a051bb97ba.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1364 | 1.0 | False | PASS |
| d87305a0e1817a7f.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0645 | 0.8658 | False | PASS |
| da0b0bb690bbfe15.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4684 | 0.8346 | False | PASS |
| da1c508de9c8d86c.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| daff19c6f3f62630.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6279 | 1.0 | False | PASS |
| ddc3bb15e437bd65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3367 | 0.9004 | False | PASS |
| def94a25804e14bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7924 | False | PASS |
| e3914137d8bea222.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0444 | 0.8796 | False | PASS |
| e688857fc854bba1.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2091 | 0.6651 | False | PASS |
| e6fef1e0c5651510.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4474 | 0.8099 | False | PASS |
| e74b2f088f8f33ff.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0933 | 0.8664 | False | PASS |
| e7d3657887fc438b.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.6759 | False | PASS |
| e8699d4db16e1a1d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5776 | 0.9774 | False | PASS |
| e924d0d63e0f94ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8265 | 0.9996 | False | PASS |
| e98c6c372bab1695.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6842 | 0.828 | False | PASS |
| e9fe487aa3d550ac.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3564 | 0.8585 | False | PASS |
| eab9aeaaa63d47c0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2465 | 0.9049 | False | PASS |
| eb66cbc16d739cfe.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1446 | 0.8501 | False | PASS |
| ec31253735169574.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0012 | 0.6926 | False | PASS |
| ed2cda702aa85487.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2101 | 0.8858 | False | PASS |
| ee22fdb53f79cc53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2 | 0.9928 | False | PASS |
| eeeefdd532935eeb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5738 | 0.9164 | False | PASS |
| ef31689ce892477d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8062 | 0.9868 | False | PASS |
| efa5eadc4df2e9de.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8 | 1.0 | False | PASS |
| efff2004f5bdada1.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.967 | False | PASS |
| f0561a749b263435.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1913 | 0.9478 | False | PASS |
| f192c74489cdf84b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0515 | 0.9559 | False | PASS |
| f20fb085ce9cc01d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.402 | 0.9581 | False | PASS |
| f35f4fe068435f77.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5945 | 0.9117 | False | PASS |
| f3720a71dda9dfd5.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4524 | 0.9727 | False | PASS |
| f7a4d93b93f7bfa6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0651 | 0.9035 | False | PASS |
| f959be92163e0989.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8043 | 1.0 | False | PASS |
| f95fdf301feb8c49.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7 | 0.6111 | False | PASS |
| f9f27266f662bdd7.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6299 | 0.5437 | False | PASS |
| fa7482bd09e199af.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1477 | 0.9564 | False | PASS |
| fb7932b916b23bd7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1251 | 0.6759 | False | PASS |
| fe233663fb82f9b3.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1297 | 0.8092 | False | PASS |
| 02d738b0-7.1-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.625 | 0.9286 | False | PASS |
| 1b7ffb18-5-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 2169f3f4-7.10-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 34e6e80b-7.1-t05-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 39d0ca14-7.1-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 3a4ad807-7.1-t03-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 3ca5c995-7.1-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.625 | 0.9286 | False | PASS |
| 46937e86-7.1-t01-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| 659c9e70-5-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 6d315300-7.1-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.125 | 1.0 | False | PASS |
| 6d8bdd4b-7.1-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7a586ece-5-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7ecfb5b0-7.1-t10-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 864f0c68-5-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 8842b470-5-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 9130b586-7.1-t06-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| b6c272a9-7.1-t08-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| f3957938-7.1-t07-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| f4e8bcd4-7.1-t02-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False | PASS |
| fb05cfbc-7.1-t09-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| doc1.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc10.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc11.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc12.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc13.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc14.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc15.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc16.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc17.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc18.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc19.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc2.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc20.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc3.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc4.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc5.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc6.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc7.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc8.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc9.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |

## Run 2026-12-03 00:04 — commit `ea2a62e` (FULL)

Contract v3; veraPDF 1.30.4; strict=152/152; real-tagged=376/376; fixtures=20/20; synthetic=20/20; unique-docs=416; strip-and-rebuild=395 (real=376); checker_ua1=297/297; checker_ua2=138/138

| Component | Judge | Result | Target | Status |
|---|---|---|---|---|
| C8 pipeline | J1 pass→fail regressions | 0 (N=416) | 0 | PASS |
| C13 bench | J1 veraPDF ERROR results | 0 before / 0 after / 0 rebuilt (N=416) | 0 | PASS |
| C7 verify | J1 checker agreement (UA-1) | 100.0% (297/297; FP=0, FN=0) | ≥99.5% | PASS |
| C7 verify | J2 checker agreement (UA-2) | 100.0% (138/138; FP=0, FN=0) | ≥99.0% (M2) | PASS |
| C2 pdftext | J4 text fidelity | 100.00% (N=416) | ≥99.9% | PASS |
| C1 pdfobj | J6 structural integrity | 100.0% (416/416) | 100% | PASS |
| C8 pipeline | J1 remediation pass (changed docs) | 100.0% (20/20) | gate | PASS |
| C8 pipeline | J1 no-harm preserved (tagged) | 100.0% (376/376) | 100% | PASS |
| C4 structgen | J8 strict UA-1 role accuracy / exact | 41.0% / 0.7% (N=152) | ≥80% | FAIL |
| C4 structgen | J8 real-tagged role accuracy / exact | 38.6% / 0.5% (N=376) | ≥80% | FAIL |
| C4 structgen | J8 fixtures role accuracy / exact | 88.8% / 78.9% (N=19) | ≥80% | PASS |
| C4 structgen | J8 rebuilt real docs pass veraPDF | 100.0% (376/376; err=0) | ≥95% | PASS |
| C4 structgen | J8 rebuilt all docs pass veraPDF | 100.0% (395/395; err=0) | ≥95% | PASS |
| C3 layout | J5 source-truth role F1 / exact | 100.0% / 100.0% (N=20) | ≥85% (M2) | PASS |
| C1/C8 | J3 render SSIM mean / min | 1.000000 / 1.000000 (N=416) | ≥0.999 / ≥0.995 | PASS |
| C8 pipeline | J7 end-to-end (remediated docs) | 100.0% (20/20) | gate | PASS |

### J8 by publisher

| Publisher | N | Scored | Role acc | Coverage | Order tau | Exact | Rebuilt PASS | Rebuilt ERROR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ca-partner | 11 | 11 | 33.1% | 50.9% | 0.915 | 0/11 | 11/11 (100.0%) | 0 |
| corporate-reports | 34 | 34 | 33.9% | 64.8% | 0.885 | 0/34 | 34/34 (100.0%) | 0 |
| courts.ca.gov | 194 | 194 | 41.6% | 60.4% | 0.924 | 1/194 | 194/194 (100.0%) | 0 |
| eu-publications | 35 | 35 | 44.6% | 69.5% | 0.933 | 1/35 | 35/35 (100.0%) | 0 |
| uk-gov.uk | 35 | 35 | 42.3% | 69.5% | 0.939 | 0/35 | 35/35 (100.0%) | 0 |
| universities | 32 | 32 | 40.8% | 60.9% | 0.652 | 0/32 | 32/32 (100.0%) | 0 |
| us-federal | 35 | 35 | 16.5% | 44.2% | 0.893 | 0/35 | 35/35 (100.0%) | 0 |

### veraPDF ERROR list

None (0 files).

### Per document

| Document | Set | Publisher | Before | After | Regress | SSIM | Text | Integrity | Role acc | Tau | Exact | Rebuilt VP |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0227e92eade5f057.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3647 | 0.9102 | False | PASS |
| 02469578498fc498.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7778 | 0.9674 | False | PASS |
| 0258b5cee1fffe7c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2478 | 0.9576 | False | PASS |
| 03212f6e3208ec25.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3182 | 1.0 | False | PASS |
| 03aa0b0d28b8a119.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8621 | 0.9221 | False | PASS |
| 040084281aca1838.pdf | real/tagged | uk-gov.uk | PASS | PASS | False | 1.0 | 1.0 | True | 0.4568 | 0.9801 | False | PASS |
| 04a755ece991d9f6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7571 | 0.9476 | False | PASS |
| 09b8a3ec8cf3e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.507 | 0.9473 | False | PASS |
| 0bdb67367dc4adfe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2856 | 0.922 | False | PASS |
| 0daf982dacd7dadf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5669 | 0.9873 | False | PASS |
| 0e5b94ac02f3ab7a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6568 | 0.9266 | False | PASS |
| 0eb6370c3b5c91c2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3333 | 0.8673 | False | PASS |
| 102957ba19388d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2193 | 0.8479 | False | PASS |
| 1181e7db487ea57a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6738 | 0.9646 | False | PASS |
| 1780cb5bc7785403.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3636 | 1.0 | False | PASS |
| 187ee7bdd6a569ab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4545 | 0.9635 | False | PASS |
| 1af722a7e90c86f7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6842 | 0.996 | False | PASS |
| 1bd962b3c5ed8714.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 1c786feb2672b595.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4535 | 0.8371 | False | PASS |
| 1cbdc2b1591f1f44.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7296 | 0.9921 | False | PASS |
| 2061295b56a2227f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.661 | 0.9938 | False | PASS |
| 209b44721652c451.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2732 | 0.9928 | False | PASS |
| 2293aa77475b3fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5777 | 0.9244 | False | PASS |
| 22d957d2153caa13.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.53 | 0.876 | False | PASS |
| 2489f841b10e4a45.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2099 | 0.971 | False | PASS |
| 2820544b9a9ffd41.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3036 | 0.5911 | False | PASS |
| 28e4a8e4742642ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 2ade137974c556e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.8966 | False | PASS |
| 2d30b9ad75a34e8d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.8667 | False | PASS |
| 302a8d8c64075919.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7252 | 0.9771 | False | PASS |
| 3099b49cbe1b4bf5.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 30d64d3bf4fc5fb8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.259 | 0.9993 | False | PASS |
| 347e398348ed5610.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2776 | 0.8086 | False | PASS |
| 350d3d6055efc597.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3217 | 0.508 | False | PASS |
| 363c51f354ae9bb2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 36b518924955a91e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7652 | 0.9985 | False | PASS |
| 375ad2ad3ee6a6b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0366 | 0.9487 | False | PASS |
| 37d45d4666925280.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4747 | 0.9979 | False | PASS |
| 3a50c81aa7f4b236.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1903 | 0.9968 | False | PASS |
| 3bbdfb20b7e5333a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 4153e7ee45976542.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.776 | 0.9736 | False | PASS |
| 48fc56cbcc5ce1a1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2924 | 0.9926 | False | PASS |
| 49cd15d2ac5802c7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5333 | 0.9368 | False | PASS |
| 4a2fb2b56dab127b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.502 | 0.9426 | False | PASS |
| 4a8b0f23a7dce7fc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1935 | 0.8947 | False | PASS |
| 4a9083959d57bb8e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.513 | 0.9366 | False | PASS |
| 4ac170a756be8fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1579 | 1.0 | False | PASS |
| 4aeed97c95cbf9c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8142 | 1.0 | False | PASS |
| 4ce52452c732a9b4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4676 | 0.8495 | False | PASS |
| 50382bb3f655673a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2807 | 1.0 | False | PASS |
| 511ed34d12fb71f4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4032 | 0.9994 | False | PASS |
| 53e5e2e82746e1b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7574 | 0.9779 | False | PASS |
| 54c16139ee56eab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 5adeb07965faa098.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7083 | 0.9141 | False | PASS |
| 5c88c4f2aa117e27.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3261 | 0.335 | False | PASS |
| 5fe160f4a9d2e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8286 | 1.0 | False | PASS |
| 6188f7f6456585b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6455 | 0.9301 | False | PASS |
| 61f11007cfb9847a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5025 | 0.9733 | False | PASS |
| 620bf3962d64a61e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.281 | 0.8185 | False | PASS |
| 62d868114ed67821.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1918 | 1.0 | False | PASS |
| 65536c67ad95d72f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 66c2a71927691108.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2168 | 0.8442 | False | PASS |
| 66f46736323f10a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2033 | 0.9834 | False | PASS |
| 6772dbc031ae2bbb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2258 | 0.958 | False | PASS |
| 68cffe023a0ff4cf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3239 | 1.0 | False | PASS |
| 6b3ca3ea7a8ffc31.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1407 | 0.8242 | False | PASS |
| 7112dbd75bff79fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7366 | 0.9523 | False | PASS |
| 7149b4b65e782cdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 71a6fde64489ba1c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5322 | 0.9312 | False | PASS |
| 71cff66bce04c2dc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7424652cd969a9a9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5272 | 0.9475 | False | PASS |
| 75e269f8dbb91ced.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5962 | 0.9675 | False | PASS |
| 76b1b512b398dd69.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7692 | 0.9167 | False | PASS |
| 784f30d25b8b220e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4797 | 0.9658 | False | PASS |
| 78e185b5d2d31e8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5686 | 0.9488 | False | PASS |
| 7ad0a3c095f1f88e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7401 | 1.0 | False | PASS |
| 7c55210219513a7e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1005 | 0.727 | False | PASS |
| 7dc74d667024d524.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7ef092deed8e28de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 80d468fd841d7927.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3633 | 0.9514 | False | PASS |
| 80f3c6b652bff754.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8763a620b1da5979.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5747 | 1.0 | False | PASS |
| 88421c0cf95b5158.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.456 | 0.7965 | False | PASS |
| 8ac802a12a4250a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8f46d4313e8b0acd.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5665 | 0.9131 | False | PASS |
| 903069d3ab4191ba.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5739 | 0.9501 | False | PASS |
| 90bb54caa4a01cfa.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 92e7a34d1e194096.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5168 | 0.9477 | False | PASS |
| 935b8bb2ef98dda7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7345 | 0.9461 | False | PASS |
| 96f3bc5d0da97b77.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5275 | 0.9795 | False | PASS |
| 971f0a0c39a50b0c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5931 | 0.8965 | False | PASS |
| 97855261f8d8f28b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.25 | 0.7757 | False | PASS |
| 9915a2758ab0b323.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3493 | 0.7745 | False | PASS |
| 9adf1b577c5f10e1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4247 | 0.8804 | False | PASS |
| 9c1e94eb0020f656.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2188 | 0.8265 | False | PASS |
| 9c4e24a7db0256e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6607 | 1.0 | False | PASS |
| 9d3e7c016b5d69d8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 9f4de6d32ea64058.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2069 | 0.9614 | False | PASS |
| 9ff63b102f0e038b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4828 | 0.882 | False | PASS |
| a12610ded7899bdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4459 | 1.0 | False | PASS |
| a4d38174b262d426.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4 | 1.0 | False | PASS |
| a7a413e6894600bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8503 | 0.4971 | False | PASS |
| a8375d9ea694d782.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5865 | 0.972 | False | PASS |
| a8c73e9e5ec0f7a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a9d32cd6acbe66bf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6829 | 1.0 | False | PASS |
| aa88c871b15ede3e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7308 | 0.9939 | False | PASS |
| aae54ab85548baab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1579 | 1.0 | False | PASS |
| ab73991c69039503.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7697 | 0.9675 | False | PASS |
| ad32fc2d17f5446a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4255 | 1.0 | False | PASS |
| ad6d5ab371e1f730.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1444 | 0.889 | False | PASS |
| ad82cf06df16a422.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4013 | 0.9438 | False | PASS |
| adcc3a270c38cab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5455 | 0.9899 | False | PASS |
| ae23a1bcc7df591a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3854 | 0.9816 | False | PASS |
| b0017283a7131756.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1944 | 1.0 | False | PASS |
| b23c91a03aa3de99.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6417 | 0.994 | False | PASS |
| b7acb5c421094788.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8919 | 1.0 | False | PASS |
| b822acc3eb7f8a4e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4715 | 0.9566 | False | PASS |
| bafbb7458e8d4c83.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5616 | 1.0 | False | PASS |
| bd958634ab157f01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2032 | 0.8741 | False | PASS |
| c2364dd54341596a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3504 | 0.791 | False | PASS |
| c23afe22fdf6870d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4259 | 0.9361 | False | PASS |
| c2c2c9c228032d12.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1075 | 0.7627 | False | PASS |
| c2d57ed0540b61ce.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.268 | 0.926 | False | PASS |
| c4805003b0e6339f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6452 | 0.8857 | False | PASS |
| c49f6fce042370fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5816 | 0.993 | False | PASS |
| d201de7a2bbbf7c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7569 | 0.728 | False | PASS |
| d2471b7030551253.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7304 | 0.9257 | False | PASS |
| d4e6549121fa33d2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7123 | 0.8937 | False | PASS |
| d68b31e0da8270bc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6705 | 0.8973 | False | PASS |
| da76a667da2741de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8735 | 0.9793 | False | PASS |
| dadc8f6597b1e069.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5532 | 0.9469 | False | PASS |
| dadf4fa7819e7240.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4954 | 0.9553 | False | PASS |
| daea82ebd310a76c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.575 | 0.9038 | False | PASS |
| e0114f0cd7adf234.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1957 | 0.9567 | False | PASS |
| e0845f3116d58430.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4689 | 0.8989 | False | PASS |
| e6b9e1fa35c3047f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8987 | 0.9463 | False | PASS |
| e7274a21c5f89fac.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2121 | 0.8638 | False | PASS |
| e8edf7f502f2f96f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| e9a9567a51d22ef2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4662 | 0.9807 | False | PASS |
| e9d7ab4c0e296a01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1084 | 0.6777 | False | PASS |
| eaaf68fcc4e2f210.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ece56847aee0042c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ee6a4fc5d8db44ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5495 | 0.8471 | False | PASS |
| f1813f6bd79341a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3809 | 0.8745 | False | PASS |
| f30848073f05030b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5532 | 0.9848 | False | PASS |
| f531745ba1cfb288.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0196 | 0.9327 | False | PASS |
| f821eb355c7d3f14.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5581 | 0.9139 | False | PASS |
| f95670219896f0bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4259 | 0.9361 | False | PASS |
| f95e76bf946f7d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.15 | 0.9446 | False | PASS |
| fb9e177af75aeedb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0505 | 0.7916 | False | PASS |
| fc88a807a6e1bd07.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0698 | 1.0 | False | PASS |
| fe83c4455b17aa9a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.736 | 0.9776 | False | PASS |
| 0078511ed90bd371.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5455 | 1.0 | False | PASS |
| 00df96c253c861e4.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3544 | 0.9534 | False | PASS |
| 060f5c86885e5894.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3212 | 0.99 | False | PASS |
| 0619c0d75772f7cd.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0265 | 0.9165 | False | PASS |
| 06365638366ede99.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6111 | 0.8867 | False | PASS |
| 0638730a62701811.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5391 | 0.9503 | False | PASS |
| 066c096b061b726d.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2096 | 0.8492 | False | PASS |
| 099d910cd35521d5.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3457 | 0.9999 | False | PASS |
| 0b81b0ef20837653.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4368 | 0.8792 | False | PASS |
| 0bcc66ac014ae9a0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4286 | 0.8296 | False | PASS |
| 0c0e0f5fa179b20e.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.806 | False | PASS |
| 0d03493c5410581f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5403 | 0.8416 | False | PASS |
| 0f7d72a72daeb9eb.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8634 | False | PASS |
| 11801353ab959ee0.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0444 | 0.8978 | False | PASS |
| 1204baf733d8a2e5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3901 | 0.9447 | False | PASS |
| 1847676e819915c2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0549 | 0.8711 | False | PASS |
| 18732764e97b1b10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4167 | 0.992 | False | PASS |
| 1d028f02c0ae44da.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5833 | 0.8972 | False | PASS |
| 1ecc8c21a7fb5727.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3846 | 0.805 | False | PASS |
| 24580d411b0a48c4.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6471 | 0.9989 | False | PASS |
| 254edbdb0495c2fe.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4773 | 0.8929 | False | PASS |
| 262f54cc3967bb42.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7115 | 0.9901 | False | PASS |
| 28097cf281713266.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5192 | 0.9307 | False | PASS |
| 288b62a4917f3bc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.093 | 0.8934 | False | PASS |
| 28bb94978a2bfcf2.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7903 | 0.9946 | False | PASS |
| 2b65008c56f1d198.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2857 | 0.8165 | False | PASS |
| 2b74634802c971bb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0157 | 1.0 | False | PASS |
| 2c61e9f529b43f90.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5517 | 0.9963 | False | PASS |
| 2d1a1c9be8b50a68.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7995 | False | PASS |
| 2d2381d62c7c77ed.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.476 | 0.9414 | False | PASS |
| 2db7aadcd3893229.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.92 | 0.9273 | False | PASS |
| 2f87749ae9ee9406.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2343 | 0.2274 | False | PASS |
| 2fb007aecb37f53f.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4066 | 0.5226 | False | PASS |
| 306c002fd1ee7228.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.256 | 0.9542 | False | PASS |
| 309576ffc34faebf.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.626 | 0.953 | False | PASS |
| 30f6cddc115bf239.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.245 | 0.9876 | False | PASS |
| 313d6c615461c493.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6131 | 0.9993 | False | PASS |
| 31b3e2428628e8d2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9318 | 0.9653 | False | PASS |
| 31c6677632720b8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5058 | 0.9332 | False | PASS |
| 33ca48e36042cc06.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0677 | 1.0 | False | PASS |
| 33f6a253b62efed9.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6508 | 1.0 | False | PASS |
| 3486cf0ad8340149.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0445 | 0.9084 | False | PASS |
| 34c932f5dbd0d1cc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8166 | 0.9384 | False | PASS |
| 3623e0b8b0e42be1.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1003 | 0.9226 | False | PASS |
| 37271b1f73002f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.129 | 1.0 | False | PASS |
| 377e0b3dbb2b4969.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3736 | 0.5156 | False | PASS |
| 37f7742c73ff0d1c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2355 | 0.9128 | False | PASS |
| 384194ae1351018e.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0783 | 0.9251 | False | PASS |
| 399d83209303a71a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7333 | 1.0 | False | PASS |
| 39aa43a2f4b764d0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4687 | 0.5944 | False | PASS |
| 39fbab70d30697c8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4632 | 0.7543 | False | PASS |
| 3a00d0c1a1d6d3a8.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0559 | 0.92 | False | PASS |
| 3e6442977261ba78.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3271 | 0.9998 | False | PASS |
| 3f17196e4cb9de07.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3919 | 1.0 | False | PASS |
| 3f869fdb39459be2.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0393 | 0.9347 | False | PASS |
| 41e82099a8f520cf.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5313 | 0.9619 | False | PASS |
| 474659e3035daee5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9048 | 0.9967 | False | PASS |
| 48cc635f8996152c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3747 | 0.9302 | False | PASS |
| 4b465728240cf976.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3386 | 0.9016 | False | PASS |
| 4b65d39bba7b8b3b.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3086 | 0.3536 | False | PASS |
| 4c9497afcbec1636.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5869 | 0.9444 | False | PASS |
| 4cdae2a0638d6b7a.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4939 | 0.9496 | False | PASS |
| 4cfa79966b41d46c.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3566 | 0.8591 | False | PASS |
| 4e544783224c0def.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.75 | 1.0 | False | PASS |
| 4f156769e328ebdf.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3249 | 0.2125 | False | PASS |
| 4f15acc11376506b.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3663 | 0.9775 | False | PASS |
| 506d4b9bc4b5bc02.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5325 | 0.4599 | False | PASS |
| 527e808af0ce1b29.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4767 | 0.4002 | False | PASS |
| 54734b102a1cf069.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2339 | 0.8722 | False | PASS |
| 557de0a6e2e0dad0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0386 | 0.8695 | False | PASS |
| 569feef1b0c355d6.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1306 | 0.9076 | False | PASS |
| 57244f6422e357d7.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2454 | 0.9131 | False | PASS |
| 57e4e6c6e39b49a8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6533 | 0.9484 | False | PASS |
| 5816acd8427cdae6.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7918 | 0.948 | False | PASS |
| 585046755a1154a7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4521 | 0.9981 | False | PASS |
| 5dcb5a1c97b55a7b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4 | 1.0 | False | PASS |
| 5f5ccd0c83c35b86.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6689 | 1.0 | False | PASS |
| 61ae00aed538c28a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3939 | 1.0 | False | PASS |
| 61bb4d52fa8c218d.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0837 | 0.9139 | False | PASS |
| 61ecaec9a8d00c8d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1362 | 0.9206 | False | PASS |
| 6371f87166e4b93f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5385 | 0.9842 | False | PASS |
| 643103daa8dbe826.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6125 | 0.8964 | False | PASS |
| 6489119ace4045be.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7704 | 1.0 | False | PASS |
| 66aa6f9f6cd3dd44.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3318 | 0.9682 | False | PASS |
| 66effe1663511db5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3913 | 0.8901 | False | PASS |
| 685d7b1a5b2d200a.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5246 | 1.0 | False | PASS |
| 68fdf9db386ef1c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8353 | False | PASS |
| 69cf35bd8f103a1b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7173 | 0.99 | False | PASS |
| 6ade82c46d748dc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0818 | 0.9155 | False | PASS |
| 6d42ea05f8b8b3ec.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4081 | 0.84 | False | PASS |
| 6e29e9f330a41eab.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0909 | 0.3333 | False | PASS |
| 6ef0fc48e4382c3f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4 | 0.9818 | False | PASS |
| 7165610594367362.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.013 | 0.7473 | False | PASS |
| 72136f4ec750020c.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2517 | 0.9127 | False | PASS |
| 722639ba7bfd6f53.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0775 | 0.8853 | False | PASS |
| 737e52e24d75ea07.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0927 | 0.9092 | False | PASS |
| 73c0f79727bc1e8a.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1157 | 0.8987 | False | PASS |
| 744c96f565405c03.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4991 | 0.9438 | False | PASS |
| 74ff8a80f72a8f94.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4107 | 0.9463 | False | PASS |
| 764432bd9da00ca1.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3673 | 0.9073 | False | PASS |
| 7ac47500c3c38910.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3261 | 0.9943 | False | PASS |
| 7b4e1e80da63bc21.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.414 | 0.9668 | False | PASS |
| 7bd86186ccfca916.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4925 | 0.9478 | False | PASS |
| 7c0d952d9eea4c00.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5755 | 0.9437 | False | PASS |
| 7c8092fc07bbe5ef.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5275 | 0.9834 | False | PASS |
| 7e63f754666fc545.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5734 | 0.9585 | False | PASS |
| 7ff4518144df4997.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.155 | 0.7587 | False | PASS |
| 81acbb9eb92d4873.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3906 | 0.8744 | False | PASS |
| 84d6c87afc2dd395.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7226 | 0.9943 | False | PASS |
| 855bce5f83379f8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5047 | 0.9136 | False | PASS |
| 863800c1f949f37e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6026 | 0.8867 | False | PASS |
| 89cc34eee66c7f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5513 | 0.9474 | False | PASS |
| 8aba87a15c9fdee3.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3942 | 0.8628 | False | PASS |
| 8b0a1e26ca92d81c.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3333 | 0.9547 | False | PASS |
| 8d266d7e697fba02.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6105 | 0.988 | False | PASS |
| 8d3311a0b65947b3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9032 | 0.9922 | False | PASS |
| 8ec4fbf172d8954d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5936 | 0.9299 | False | PASS |
| 8f22a66df79fba92.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2962 | 0.6097 | False | PASS |
| 8f3ead17eae7cf26.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.614 | 1.0 | False | PASS |
| 9192b7c8c5cf5a78.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.48 | 0.9711 | False | PASS |
| 91c16790a4b38f06.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1707 | 0.8421 | False | PASS |
| 925d77d3775a6775.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0569 | 0.8899 | False | PASS |
| 92e29d9179eaa9fe.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8731 | 0.978 | False | PASS |
| 9451b2e2fc35ff9e.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2286 | 0.9427 | False | PASS |
| 9513d3dde0672a67.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7037 | 1.0 | False | PASS |
| 961a206268fd9c5f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.708 | False | PASS |
| 969043e1ba731919.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4644 | 0.8573 | False | PASS |
| 96d45c2d12ab9bfc.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4168 | 0.8954 | False | PASS |
| 974e303e936fa8c3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8025 | False | PASS |
| 97cd27d08c17b2aa.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4462 | 0.6474 | False | PASS |
| 97fe58248ef92e33.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3553 | 0.8509 | False | PASS |
| 987cf030972a1985.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3472 | 0.7623 | False | PASS |
| 98ce495a7290c644.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2042 | 0.9748 | False | PASS |
| 99f54b88abbe990c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3758 | 0.273 | False | PASS |
| 9c3e5fee82032e03.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3355 | 0.8903 | False | PASS |
| 9ee59f0e51e4ce8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4706 | 0.9619 | False | PASS |
| 9f9a6f770d63c17e.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1669 | 0.9262 | False | PASS |
| a035be0eacca0373.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.306 | 1.0 | False | PASS |
| a0af8513d6f45e65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1091 | 0.8723 | False | PASS |
| a1320ec5395f11bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5536 | 0.9084 | False | PASS |
| a1df59ae8886fd8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a3723fc6123f1d98.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False | PASS |
| a404ae7b43e32f91.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7876 | False | PASS |
| a722b242a4ee2527.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7337 | 0.8582 | False | PASS |
| a773f4c1d15822fc.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6219 | 0.9815 | False | PASS |
| aab06f02cabcb6a5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3196 | 1.0 | False | PASS |
| ac01e5b80ebdfb97.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.011 | 0.7818 | False | PASS |
| adf8cf64a21d1d02.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5875 | 0.8863 | False | PASS |
| af50c39f3955f813.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3725 | 0.8598 | False | PASS |
| af7b90f6e8dc0828.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5179 | 0.9607 | False | PASS |
| afc7589828c0af83.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3226 | 1.0 | False | PASS |
| b22fbb7617c0f315.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9921 | False | PASS |
| b46c3622439d8521.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1503 | 0.9025 | False | PASS |
| b528d431c1dfbe1c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1749 | 0.2385 | False | PASS |
| b60bffd78f5227ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2189 | 0.2633 | False | PASS |
| b6a6c3363ff7a06b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0527 | 0.9103 | False | PASS |
| b6bc3847f6598ff2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.779 | False | PASS |
| ba39598b20b9e6be.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0339 | 0.9557 | False | PASS |
| ba69b1b1e1f4a309.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6182 | 0.8864 | False | PASS |
| bcb08bcf65f1aa61.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9424 | False | PASS |
| bcc93a12b012a7cc.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1587 | 0.7235 | False | PASS |
| bce4313a9c38ae53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6536 | 0.896 | False | PASS |
| bd41f9a9a437e573.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7173 | 0.99 | False | PASS |
| bdd29b5fcc41fa1f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1622 | 0.9731 | False | PASS |
| be415af35b653948.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0345 | 0.8861 | False | PASS |
| bf7a33ae40225754.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3858 | 0.748 | False | PASS |
| c2d2ddd8a3f7a6b4.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9863 | 0.9768 | False | PASS |
| c3b64aa93f0c3ce8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3927 | 0.9355 | False | PASS |
| c4963877b480b154.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3292 | 0.9048 | False | PASS |
| c4b2bf1b7fc1e667.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5263 | 0.9506 | False | PASS |
| c5c177d2faf24cf2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.6668 | False | PASS |
| c643739a511c1152.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3914 | 0.3273 | False | PASS |
| c68a7657973f3afb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0361 | 0.9077 | False | PASS |
| c69e87caa93cdefa.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1243 | 0.8958 | False | PASS |
| c8ae6ab517605cb7.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0006 | 0.7596 | False | PASS |
| cd270bf028be863f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6182 | 0.8864 | False | PASS |
| cd4cef5931fe31ad.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4297 | 0.8253 | False | PASS |
| cdbed5c0f360df10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2727 | 1.0 | False | PASS |
| cf7a0574b01e671e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3309 | 0.4692 | False | PASS |
| d0678215946d10ba.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4683 | 0.9532 | False | PASS |
| d0edba86c126b9c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.561 | 0.9137 | False | PASS |
| d388821178a1cd89.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3182 | 1.0 | False | PASS |
| d3f656b27309a8fc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7012 | 0.951 | False | PASS |
| d5294ee07424f307.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8333 | 0.9853 | False | PASS |
| d5bfab62e5f25b75.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4005 | 0.2371 | False | PASS |
| d6bf4fa8826c38c4.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| d7d7e3f816bb3e08.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2302 | 0.9719 | False | PASS |
| d82558a051bb97ba.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1364 | 1.0 | False | PASS |
| d87305a0e1817a7f.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0645 | 0.8658 | False | PASS |
| da0b0bb690bbfe15.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4684 | 0.8346 | False | PASS |
| da1c508de9c8d86c.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| daff19c6f3f62630.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6279 | 1.0 | False | PASS |
| ddc3bb15e437bd65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3367 | 0.9004 | False | PASS |
| def94a25804e14bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7924 | False | PASS |
| e3914137d8bea222.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0444 | 0.8796 | False | PASS |
| e688857fc854bba1.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2091 | 0.6651 | False | PASS |
| e6fef1e0c5651510.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4474 | 0.8099 | False | PASS |
| e74b2f088f8f33ff.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0933 | 0.8664 | False | PASS |
| e7d3657887fc438b.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.6759 | False | PASS |
| e8699d4db16e1a1d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5776 | 0.9774 | False | PASS |
| e924d0d63e0f94ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8265 | 0.9996 | False | PASS |
| e98c6c372bab1695.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6842 | 0.828 | False | PASS |
| e9fe487aa3d550ac.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3564 | 0.8585 | False | PASS |
| eab9aeaaa63d47c0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2465 | 0.9049 | False | PASS |
| eb66cbc16d739cfe.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1446 | 0.8501 | False | PASS |
| ec31253735169574.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0012 | 0.6926 | False | PASS |
| ed2cda702aa85487.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2101 | 0.8858 | False | PASS |
| ee22fdb53f79cc53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2 | 0.9928 | False | PASS |
| eeeefdd532935eeb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5738 | 0.9164 | False | PASS |
| ef31689ce892477d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8062 | 0.9868 | False | PASS |
| efa5eadc4df2e9de.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8 | 1.0 | False | PASS |
| efff2004f5bdada1.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.967 | False | PASS |
| f0561a749b263435.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1913 | 0.9478 | False | PASS |
| f192c74489cdf84b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0515 | 0.9559 | False | PASS |
| f20fb085ce9cc01d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.402 | 0.9581 | False | PASS |
| f35f4fe068435f77.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5945 | 0.9117 | False | PASS |
| f3720a71dda9dfd5.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4524 | 0.9727 | False | PASS |
| f7a4d93b93f7bfa6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0651 | 0.9035 | False | PASS |
| f959be92163e0989.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8043 | 1.0 | False | PASS |
| f95fdf301feb8c49.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7 | 0.6111 | False | PASS |
| f9f27266f662bdd7.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6299 | 0.5437 | False | PASS |
| fa7482bd09e199af.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1477 | 0.9564 | False | PASS |
| fb7932b916b23bd7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1251 | 0.6759 | False | PASS |
| fe233663fb82f9b3.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1297 | 0.8092 | False | PASS |
| 02d738b0-7.1-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.625 | 0.9286 | False | PASS |
| 1b7ffb18-5-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 2169f3f4-7.10-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 34e6e80b-7.1-t05-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 39d0ca14-7.1-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 3a4ad807-7.1-t03-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 3ca5c995-7.1-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.625 | 0.9286 | False | PASS |
| 46937e86-7.1-t01-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| 659c9e70-5-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 6d315300-7.1-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.125 | 1.0 | False | PASS |
| 6d8bdd4b-7.1-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7a586ece-5-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7ecfb5b0-7.1-t10-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 864f0c68-5-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 8842b470-5-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 9130b586-7.1-t06-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| b6c272a9-7.1-t08-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| f3957938-7.1-t07-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| f4e8bcd4-7.1-t02-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False | PASS |
| fb05cfbc-7.1-t09-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| doc1.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc10.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc11.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc12.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc13.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc14.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc15.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc16.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc17.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc18.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc19.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc2.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc20.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc3.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc4.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc5.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc6.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc7.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc8.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc9.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |

## Run 2026-12-02 23:13 — commit `e3b639b` (FULL)

Contract v3; veraPDF 1.30.4; strict=152/152; real-tagged=376/376; fixtures=20/20; synthetic=20/20; unique-docs=416; strip-and-rebuild=395 (real=376); checker=297/297

| Component | Judge | Result | Target | Status |
|---|---|---|---|---|
| C8 pipeline | J1 pass→fail regressions | 0 (N=416) | 0 | PASS |
| C13 bench | J1 veraPDF ERROR results | 0 before / 0 after / 0 rebuilt (N=416) | 0 | PASS |
| C7 verify | J1 checker agreement | 100.0% (297/297; FP=0, FN=0) | ≥99.5% | PASS |
| C2 pdftext | J4 text fidelity | 100.00% (N=416) | ≥99.9% | PASS |
| C1 pdfobj | J6 structural integrity | 100.0% (416/416) | 100% | PASS |
| C8 pipeline | J1 remediation pass (changed docs) | 100.0% (20/20) | gate | PASS |
| C8 pipeline | J1 no-harm preserved (tagged) | 100.0% (376/376) | 100% | PASS |
| C4 structgen | J8 strict UA-1 role accuracy / exact | 39.8% / 0.7% (N=152) | ≥80% | FAIL |
| C4 structgen | J8 real-tagged role accuracy / exact | 37.8% / 0.5% (N=376) | ≥80% | FAIL |
| C4 structgen | J8 fixtures role accuracy / exact | 78.2% / 47.4% (N=19) | ≥80% | FAIL |
| C4 structgen | J8 rebuilt real docs pass veraPDF | 99.7% (375/376; err=0) | ≥95% | PASS |
| C4 structgen | J8 rebuilt all docs pass veraPDF | 99.7% (394/395; err=0) | ≥95% | PASS |
| C3 layout | J5 source-truth role F1 / exact | 100.0% / 100.0% (N=20) | ≥85% (M2) | PASS |
| C1/C8 | J3 render SSIM mean / min | 1.000000 / 1.000000 (N=416) | ≥0.999 / ≥0.995 | PASS |
| C8 pipeline | J7 end-to-end (remediated docs) | 100.0% (20/20) | gate | PASS |

### J8 by publisher

| Publisher | N | Scored | Role acc | Coverage | Order tau | Exact | Rebuilt PASS | Rebuilt ERROR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ca-partner | 11 | 11 | 31.6% | 50.7% | 0.897 | 0/11 | 11/11 (100.0%) | 0 |
| corporate-reports | 34 | 34 | 33.1% | 63.7% | 0.874 | 0/34 | 34/34 (100.0%) | 0 |
| courts.ca.gov | 194 | 194 | 40.8% | 59.5% | 0.916 | 1/194 | 194/194 (100.0%) | 0 |
| eu-publications | 35 | 35 | 46.2% | 68.1% | 0.915 | 1/35 | 35/35 (100.0%) | 0 |
| uk-gov.uk | 35 | 35 | 42.4% | 68.9% | 0.929 | 0/35 | 35/35 (100.0%) | 0 |
| universities | 32 | 32 | 37.0% | 56.5% | 0.668 | 0/32 | 32/32 (100.0%) | 0 |
| us-federal | 35 | 35 | 15.5% | 43.2% | 0.895 | 0/35 | 34/35 (97.1%) | 0 |

### veraPDF ERROR list

None (0 files).

### Per document

| Document | Set | Publisher | Before | After | Regress | SSIM | Text | Integrity | Role acc | Tau | Exact | Rebuilt VP |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0227e92eade5f057.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3684 | 0.9105 | False | PASS |
| 02469578498fc498.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7654 | 0.9739 | False | PASS |
| 0258b5cee1fffe7c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2566 | 0.8188 | False | PASS |
| 03212f6e3208ec25.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3182 | 1.0 | False | PASS |
| 03aa0b0d28b8a119.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8621 | 0.92 | False | PASS |
| 040084281aca1838.pdf | real/tagged | uk-gov.uk | PASS | PASS | False | 1.0 | 1.0 | True | 0.3519 | 0.9733 | False | PASS |
| 04a755ece991d9f6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8229 | 0.9608 | False | PASS |
| 09b8a3ec8cf3e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4859 | 0.9436 | False | PASS |
| 0bdb67367dc4adfe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.266 | 0.9218 | False | PASS |
| 0daf982dacd7dadf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4961 | 0.9813 | False | PASS |
| 0e5b94ac02f3ab7a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6492 | 0.9327 | False | PASS |
| 0eb6370c3b5c91c2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3412 | 0.8386 | False | PASS |
| 102957ba19388d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2084 | 0.8468 | False | PASS |
| 1181e7db487ea57a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6677 | 0.9608 | False | PASS |
| 1780cb5bc7785403.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3333 | 0.956 | False | PASS |
| 187ee7bdd6a569ab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4141 | 0.9816 | False | PASS |
| 1af722a7e90c86f7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.693 | 0.9961 | False | PASS |
| 1bd962b3c5ed8714.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 1c786feb2672b595.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4763 | 0.8706 | False | PASS |
| 1cbdc2b1591f1f44.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7296 | 0.9915 | False | PASS |
| 2061295b56a2227f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6271 | 0.9529 | False | PASS |
| 209b44721652c451.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2629 | 0.7974 | False | PASS |
| 2293aa77475b3fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5864 | 0.9628 | False | PASS |
| 22d957d2153caa13.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.53 | 0.8424 | False | PASS |
| 2489f841b10e4a45.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2099 | 0.971 | False | PASS |
| 2820544b9a9ffd41.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 0.559 | False | PASS |
| 28e4a8e4742642ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 2ade137974c556e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.9013 | False | PASS |
| 2d30b9ad75a34e8d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 0.8571 | False | PASS |
| 302a8d8c64075919.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6183 | 0.9696 | False | PASS |
| 3099b49cbe1b4bf5.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 30d64d3bf4fc5fb8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2651 | 0.999 | False | PASS |
| 347e398348ed5610.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3025 | 0.8203 | False | PASS |
| 350d3d6055efc597.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3248 | 0.5166 | False | PASS |
| 363c51f354ae9bb2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 36b518924955a91e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6591 | 0.9627 | False | PASS |
| 375ad2ad3ee6a6b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0854 | 0.9167 | False | PASS |
| 37d45d4666925280.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4343 | 0.8113 | False | PASS |
| 3a50c81aa7f4b236.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2215 | 0.9367 | False | PASS |
| 3bbdfb20b7e5333a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 4153e7ee45976542.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7708 | 0.9736 | False | PASS |
| 48fc56cbcc5ce1a1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1924 | 0.9901 | False | PASS |
| 49cd15d2ac5802c7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5476 | 0.966 | False | PASS |
| 4a2fb2b56dab127b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3647 | 0.9347 | False | PASS |
| 4a8b0f23a7dce7fc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2097 | 0.8947 | False | PASS |
| 4a9083959d57bb8e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5298 | 0.9457 | False | PASS |
| 4ac170a756be8fb9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1228 | 1.0 | False | PASS |
| 4aeed97c95cbf9c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8087 | 1.0 | False | PASS |
| 4ce52452c732a9b4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4218 | 0.9824 | False | PASS |
| 50382bb3f655673a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2807 | 1.0 | False | PASS |
| 511ed34d12fb71f4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4032 | 0.977 | False | PASS |
| 53e5e2e82746e1b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8213 | 0.9822 | False | PASS |
| 54c16139ee56eab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 5adeb07965faa098.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7301 | 0.9297 | False | PASS |
| 5c88c4f2aa117e27.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3043 | 0.2764 | False | PASS |
| 5fe160f4a9d2e803.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7143 | 1.0 | False | PASS |
| 6188f7f6456585b9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4636 | 0.9442 | False | PASS |
| 61f11007cfb9847a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4824 | 0.9659 | False | PASS |
| 620bf3962d64a61e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2925 | 0.8268 | False | PASS |
| 62d868114ed67821.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1918 | 1.0 | False | PASS |
| 65536c67ad95d72f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 66c2a71927691108.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2311 | 0.8415 | False | PASS |
| 66f46736323f10a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1992 | 0.9834 | False | PASS |
| 6772dbc031ae2bbb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3629 | 0.9643 | False | PASS |
| 68cffe023a0ff4cf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.338 | 0.954 | False | PASS |
| 6b3ca3ea7a8ffc31.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1651 | 0.8273 | False | PASS |
| 7112dbd75bff79fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7293 | 0.9506 | False | PASS |
| 7149b4b65e782cdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 71a6fde64489ba1c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5281 | 0.9451 | False | PASS |
| 71cff66bce04c2dc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7424652cd969a9a9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5326 | 0.9487 | False | PASS |
| 75e269f8dbb91ced.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5962 | 0.9734 | False | PASS |
| 76b1b512b398dd69.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7308 | 0.9416 | False | PASS |
| 784f30d25b8b220e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5081 | 0.9601 | False | PASS |
| 78e185b5d2d31e8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.549 | 0.9159 | False | PASS |
| 7ad0a3c095f1f88e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6893 | 1.0 | False | PASS |
| 7c55210219513a7e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0935 | 0.7289 | False | PASS |
| 7dc74d667024d524.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 7ef092deed8e28de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.03 | 1.0 | False | PASS |
| 80d468fd841d7927.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3706 | 0.941 | False | PASS |
| 80f3c6b652bff754.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8763a620b1da5979.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5709 | 1.0 | False | PASS |
| 88421c0cf95b5158.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.456 | 0.7968 | False | PASS |
| 8ac802a12a4250a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 8f46d4313e8b0acd.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6851 | 0.9744 | False | PASS |
| 903069d3ab4191ba.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5609 | 0.9521 | False | PASS |
| 90bb54caa4a01cfa.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| 92e7a34d1e194096.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5235 | 1.0 | False | PASS |
| 935b8bb2ef98dda7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7257 | 0.9463 | False | PASS |
| 96f3bc5d0da97b77.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4526 | 0.9726 | False | PASS |
| 971f0a0c39a50b0c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5806 | 0.8998 | False | PASS |
| 97855261f8d8f28b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3056 | 0.755 | False | PASS |
| 9915a2758ab0b323.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3865 | 0.7857 | False | PASS |
| 9adf1b577c5f10e1.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4178 | 0.8793 | False | PASS |
| 9c1e94eb0020f656.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1688 | 0.8219 | False | PASS |
| 9c4e24a7db0256e2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6607 | 1.0 | False | PASS |
| 9d3e7c016b5d69d8.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 9f4de6d32ea64058.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1379 | 0.8929 | False | PASS |
| 9ff63b102f0e038b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4621 | 0.8894 | False | PASS |
| a12610ded7899bdb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4459 | 1.0 | False | PASS |
| a4d38174b262d426.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.375 | 1.0 | False | PASS |
| a7a413e6894600bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4246 | 0.484 | False | PASS |
| a8375d9ea694d782.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5865 | 0.974 | False | PASS |
| a8c73e9e5ec0f7a7.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a9d32cd6acbe66bf.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6829 | 1.0 | False | PASS |
| aa88c871b15ede3e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7308 | 0.9877 | False | PASS |
| aae54ab85548baab.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1228 | 1.0 | False | PASS |
| ab73991c69039503.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7566 | 0.9675 | False | PASS |
| ad32fc2d17f5446a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4255 | 0.9158 | False | PASS |
| ad6d5ab371e1f730.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1947 | 0.9458 | False | PASS |
| ad82cf06df16a422.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3779 | 0.9862 | False | PASS |
| adcc3a270c38cab9.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5152 | 0.9994 | False | PASS |
| ae23a1bcc7df591a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.375 | 0.971 | False | PASS |
| b0017283a7131756.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1944 | 1.0 | False | PASS |
| b23c91a03aa3de99.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.65 | 0.9942 | False | PASS |
| b7acb5c421094788.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7568 | 1.0 | False | PASS |
| b822acc3eb7f8a4e.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4819 | 0.953 | False | PASS |
| bafbb7458e8d4c83.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5616 | 1.0 | False | PASS |
| bd958634ab157f01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1594 | 0.8191 | False | PASS |
| c2364dd54341596a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3583 | 0.6958 | False | PASS |
| c23afe22fdf6870d.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3796 | 0.9367 | False | PASS |
| c2c2c9c228032d12.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1116 | 0.7706 | False | PASS |
| c2d57ed0540b61ce.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3053 | 0.9198 | False | PASS |
| c4805003b0e6339f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6129 | 0.8737 | False | PASS |
| c49f6fce042370fe.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.551 | 0.9002 | False | PASS |
| d201de7a2bbbf7c6.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7569 | 0.8266 | False | PASS |
| d2471b7030551253.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.723 | 0.9242 | False | PASS |
| d4e6549121fa33d2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7103 | 0.9075 | False | PASS |
| d68b31e0da8270bc.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6542 | 0.9026 | False | PASS |
| da76a667da2741de.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.8755 | 0.9849 | False | PASS |
| dadc8f6597b1e069.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4787 | 0.8468 | False | PASS |
| dadf4fa7819e7240.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4382 | 0.9506 | False | PASS |
| daea82ebd310a76c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5594 | 0.8958 | False | PASS |
| e0114f0cd7adf234.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1957 | 0.9567 | False | PASS |
| e0845f3116d58430.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.477 | 0.9026 | False | PASS |
| e6b9e1fa35c3047f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.7119 | 0.8559 | False | PASS |
| e7274a21c5f89fac.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.2186 | 0.8293 | False | PASS |
| e8edf7f502f2f96f.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| e9a9567a51d22ef2.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4286 | 0.9132 | False | PASS |
| e9d7ab4c0e296a01.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1059 | 0.8707 | False | PASS |
| eaaf68fcc4e2f210.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ece56847aee0042c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| ee6a4fc5d8db44ef.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6264 | 0.8696 | False | PASS |
| f1813f6bd79341a4.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3557 | 0.8858 | False | PASS |
| f30848073f05030b.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.4681 | 0.9839 | False | PASS |
| f531745ba1cfb288.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0023 | 0.9052 | False | PASS |
| f821eb355c7d3f14.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.5851 | 0.9217 | False | PASS |
| f95670219896f0bb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.3796 | 0.9367 | False | PASS |
| f95e76bf946f7d8c.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.1714 | 0.9655 | False | PASS |
| fb9e177af75aeedb.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0505 | 0.8241 | False | PASS |
| fc88a807a6e1bd07.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.0698 | 1.0 | False | PASS |
| fe83c4455b17aa9a.pdf | real/tagged | courts.ca.gov | PASS | PASS | False | 1.0 | 1.0 | True | 0.6966 | 0.9046 | False | PASS |
| 0078511ed90bd371.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5152 | 0.7895 | False | PASS |
| 00df96c253c861e4.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3608 | 0.9481 | False | PASS |
| 060f5c86885e5894.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.342 | 0.9749 | False | PASS |
| 0619c0d75772f7cd.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0262 | 0.9364 | False | PASS |
| 06365638366ede99.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6111 | 0.8867 | False | PASS |
| 0638730a62701811.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5445 | 0.9107 | False | PASS |
| 066c096b061b726d.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1377 | 0.9077 | False | PASS |
| 099d910cd35521d5.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3567 | 0.9936 | False | PASS |
| 0b81b0ef20837653.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4023 | 0.8963 | False | PASS |
| 0bcc66ac014ae9a0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4432 | 0.824 | False | PASS |
| 0c0e0f5fa179b20e.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8446 | False | PASS |
| 0d03493c5410581f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5552 | 0.8316 | False | PASS |
| 0f7d72a72daeb9eb.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.857 | False | PASS |
| 11801353ab959ee0.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0367 | 0.9056 | False | PASS |
| 1204baf733d8a2e5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3777 | 0.9428 | False | PASS |
| 1847676e819915c2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0527 | 0.8661 | False | PASS |
| 18732764e97b1b10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4087 | 0.9917 | False | PASS |
| 1d028f02c0ae44da.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6167 | 0.9048 | False | PASS |
| 1ecc8c21a7fb5727.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3803 | 0.8014 | False | PASS |
| 24580d411b0a48c4.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6405 | 0.9522 | False | PASS |
| 254edbdb0495c2fe.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4773 | 0.8264 | False | PASS |
| 262f54cc3967bb42.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7033 | 0.896 | False | PASS |
| 28097cf281713266.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5445 | 0.9295 | False | PASS |
| 288b62a4917f3bc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0749 | 0.8908 | False | PASS |
| 28bb94978a2bfcf2.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8065 | 0.837 | False | PASS |
| 2b65008c56f1d198.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2789 | 0.8107 | False | PASS |
| 2b74634802c971bb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.011 | 1.0 | False | PASS |
| 2c61e9f529b43f90.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5517 | 0.9232 | False | PASS |
| 2d1a1c9be8b50a68.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8311 | False | PASS |
| 2d2381d62c7c77ed.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4725 | 0.9568 | False | PASS |
| 2db7aadcd3893229.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.92 | 0.9273 | False | PASS |
| 2f87749ae9ee9406.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2092 | 0.3259 | False | PASS |
| 2fb007aecb37f53f.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4396 | 0.6471 | False | PASS |
| 306c002fd1ee7228.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2535 | 0.9049 | False | PASS |
| 309576ffc34faebf.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6492 | 0.9255 | False | PASS |
| 30f6cddc115bf239.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.135 | 0.9499 | False | PASS |
| 313d6c615461c493.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6726 | 0.9724 | False | PASS |
| 31b3e2428628e8d2.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9141 | 0.9558 | False | PASS |
| 31c6677632720b8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.604 | 0.9192 | False | PASS |
| 33ca48e36042cc06.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0226 | 0.9706 | False | PASS |
| 33f6a253b62efed9.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6984 | 1.0 | False | PASS |
| 3486cf0ad8340149.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0468 | 0.8995 | False | PASS |
| 34c932f5dbd0d1cc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8119 | 0.9317 | False | PASS |
| 3623e0b8b0e42be1.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0996 | 0.9473 | False | PASS |
| 37271b1f73002f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1613 | 1.0 | False | PASS |
| 377e0b3dbb2b4969.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3593 | 0.5099 | False | PASS |
| 37f7742c73ff0d1c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2246 | 0.892 | False | PASS |
| 384194ae1351018e.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.038 | 0.9259 | False | PASS |
| 399d83209303a71a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6667 | 1.0 | False | PASS |
| 39aa43a2f4b764d0.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4573 | 0.5239 | False | PASS |
| 39fbab70d30697c8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4632 | 0.7543 | False | PASS |
| 3a00d0c1a1d6d3a8.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0552 | 0.9145 | False | PASS |
| 3e6442977261ba78.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3248 | 0.9958 | False | PASS |
| 3f17196e4cb9de07.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3919 | 1.0 | False | PASS |
| 3f869fdb39459be2.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.04 | 0.9336 | False | PASS |
| 41e82099a8f520cf.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4896 | 0.9577 | False | PASS |
| 474659e3035daee5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9048 | 0.9967 | False | PASS |
| 48cc635f8996152c.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.393 | 0.9181 | False | PASS |
| 4b465728240cf976.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2913 | 0.8954 | False | PASS |
| 4b65d39bba7b8b3b.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2505 | 0.3142 | False | PASS |
| 4c9497afcbec1636.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6056 | 0.9434 | False | PASS |
| 4cdae2a0638d6b7a.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4802 | 0.9234 | False | PASS |
| 4cfa79966b41d46c.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3643 | 0.8405 | False | PASS |
| 4e544783224c0def.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.625 | 1.0 | False | PASS |
| 4f156769e328ebdf.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2944 | 0.4092 | False | PASS |
| 4f15acc11376506b.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3861 | 0.9225 | False | PASS |
| 506d4b9bc4b5bc02.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4941 | 0.5452 | False | PASS |
| 527e808af0ce1b29.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.44 | 0.3778 | False | PASS |
| 54734b102a1cf069.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2339 | 0.8783 | False | PASS |
| 557de0a6e2e0dad0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0398 | 0.8573 | False | PASS |
| 569feef1b0c355d6.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1336 | 0.8998 | False | PASS |
| 57244f6422e357d7.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2381 | 0.8548 | False | PASS |
| 57e4e6c6e39b49a8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.635 | 0.9393 | False | PASS |
| 5816acd8427cdae6.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7802 | 0.9166 | False | PASS |
| 585046755a1154a7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1096 | 0.9921 | False | PASS |
| 5dcb5a1c97b55a7b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4 | 1.0 | False | PASS |
| 5f5ccd0c83c35b86.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6821 | 1.0 | False | PASS |
| 61ae00aed538c28a.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3485 | 1.0 | False | PASS |
| 61bb4d52fa8c218d.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0741 | 0.9226 | False | PASS |
| 61ecaec9a8d00c8d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1371 | 0.9238 | False | PASS |
| 6371f87166e4b93f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5385 | 0.9842 | False | PASS |
| 643103daa8dbe826.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6 | 0.7607 | False | PASS |
| 6489119ace4045be.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7778 | 1.0 | False | PASS |
| 66aa6f9f6cd3dd44.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3622 | 0.9381 | False | PASS |
| 66effe1663511db5.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3478 | 0.7143 | False | PASS |
| 685d7b1a5b2d200a.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5082 | 1.0 | False | PASS |
| 68fdf9db386ef1c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8204 | False | PASS |
| 69cf35bd8f103a1b.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7573 | 0.9893 | False | PASS |
| 6ade82c46d748dc3.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0813 | 0.9351 | False | PASS |
| 6d42ea05f8b8b3ec.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6372 | 0.8274 | False | PASS |
| 6e29e9f330a41eab.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0909 | 0.3333 | False | PASS |
| 6ef0fc48e4382c3f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3891 | 0.9773 | False | PASS |
| 7165610594367362.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0084 | 0.6886 | False | PASS |
| 72136f4ec750020c.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2293 | 0.8988 | False | PASS |
| 722639ba7bfd6f53.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0677 | 0.8837 | False | PASS |
| 737e52e24d75ea07.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0904 | 0.904 | False | PASS |
| 73c0f79727bc1e8a.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1 | 0.8825 | False | PASS |
| 744c96f565405c03.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4901 | 0.9557 | False | PASS |
| 74ff8a80f72a8f94.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3497 | 0.94 | False | PASS |
| 764432bd9da00ca1.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3469 | 0.943 | False | PASS |
| 7ac47500c3c38910.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3043 | 0.9259 | False | PASS |
| 7b4e1e80da63bc21.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2984 | 0.9461 | False | PASS |
| 7bd86186ccfca916.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5356 | 0.8468 | False | PASS |
| 7c0d952d9eea4c00.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5365 | 0.9407 | False | PASS |
| 7c8092fc07bbe5ef.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4945 | 0.9839 | False | PASS |
| 7e63f754666fc545.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5671 | 0.9494 | False | PASS |
| 7ff4518144df4997.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.16 | 0.7399 | False | PASS |
| 81acbb9eb92d4873.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.375 | 0.8707 | False | PASS |
| 84d6c87afc2dd395.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7178 | 0.9924 | False | PASS |
| 855bce5f83379f8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.514 | 0.9495 | False | PASS |
| 863800c1f949f37e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5762 | 0.8475 | False | PASS |
| 89cc34eee66c7f86.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5385 | 0.9347 | False | PASS |
| 8aba87a15c9fdee3.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3942 | 0.8763 | False | PASS |
| 8b0a1e26ca92d81c.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3333 | 0.9536 | False | PASS |
| 8d266d7e697fba02.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.573 | 0.9881 | False | PASS |
| 8d3311a0b65947b3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9194 | 0.9912 | False | PASS |
| 8ec4fbf172d8954d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6822 | 0.9263 | False | PASS |
| 8f22a66df79fba92.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2536 | 0.6255 | False | PASS |
| 8f3ead17eae7cf26.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.614 | 1.0 | False | PASS |
| 9192b7c8c5cf5a78.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6489 | 0.8133 | False | PASS |
| 91c16790a4b38f06.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1463 | 0.8039 | False | PASS |
| 925d77d3775a6775.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0503 | 0.8824 | False | PASS |
| 92e29d9179eaa9fe.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8563 | 0.8683 | False | PASS |
| 9451b2e2fc35ff9e.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2381 | 0.9516 | False | PASS |
| 9513d3dde0672a67.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6296 | 1.0 | False | PASS |
| 961a206268fd9c5f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.6789 | False | PASS |
| 969043e1ba731919.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4236 | 0.8455 | False | PASS |
| 96d45c2d12ab9bfc.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4088 | 0.8926 | False | PASS |
| 974e303e936fa8c3.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7881 | False | PASS |
| 97cd27d08c17b2aa.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4157 | 0.7034 | False | PASS |
| 97fe58248ef92e33.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3582 | 0.8849 | False | PASS |
| 987cf030972a1985.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4836 | 0.8939 | False | PASS |
| 98ce495a7290c644.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2042 | 0.9745 | False | PASS |
| 99f54b88abbe990c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2953 | 0.3376 | False | PASS |
| 9c3e5fee82032e03.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3325 | 0.877 | False | PASS |
| 9ee59f0e51e4ce8f.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4147 | 0.9333 | False | PASS |
| 9f9a6f770d63c17e.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1656 | 0.9266 | False | PASS |
| a035be0eacca0373.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2978 | 0.9974 | False | PASS |
| a0af8513d6f45e65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0786 | 0.8624 | False | PASS |
| a1320ec5395f11bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5395 | 0.9009 | False | PASS |
| a1df59ae8886fd8b.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 1.0 | False | PASS |
| a3723fc6123f1d98.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4375 | 1.0 | False | PASS |
| a404ae7b43e32f91.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.7845 | False | PASS |
| a722b242a4ee2527.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7499 | 0.8794 | False | PASS |
| a773f4c1d15822fc.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6219 | 0.9809 | False | PASS |
| aab06f02cabcb6a5.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3299 | 1.0 | False | PASS |
| ac01e5b80ebdfb97.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.011 | 0.7818 | False | PASS |
| adf8cf64a21d1d02.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.575 | 0.7617 | False | PASS |
| af50c39f3955f813.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3922 | 0.9754 | False | PASS |
| af7b90f6e8dc0828.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.416 | 0.937 | False | PASS |
| afc7589828c0af83.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3226 | 1.0 | False | PASS |
| b22fbb7617c0f315.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9921 | False | PASS |
| b46c3622439d8521.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1398 | 0.8974 | False | PASS |
| b528d431c1dfbe1c.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1542 | 0.2234 | False | PASS |
| b60bffd78f5227ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1953 | 0.453 | False | PASS |
| b6a6c3363ff7a06b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0356 | 0.9071 | False | PASS |
| b6bc3847f6598ff2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8207 | False | PASS |
| ba39598b20b9e6be.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0452 | 0.9405 | False | PASS |
| ba69b1b1e1f4a309.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6167 | 0.8779 | False | PASS |
| bcb08bcf65f1aa61.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9358 | False | PASS |
| bcc93a12b012a7cc.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1147 | 0.7535 | False | PASS |
| bce4313a9c38ae53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6726 | 0.8945 | False | PASS |
| bd41f9a9a437e573.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7573 | 0.9893 | False | PASS |
| bdd29b5fcc41fa1f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1595 | 0.9612 | False | PASS |
| be415af35b653948.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0388 | 0.8762 | False | PASS |
| bf7a33ae40225754.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3613 | 0.7737 | False | PASS |
| c2d2ddd8a3f7a6b4.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.9853 | 0.9938 | False | PASS |
| c3b64aa93f0c3ce8.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4858 | 0.9105 | False | PASS |
| c4963877b480b154.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2919 | 0.9228 | False | PASS |
| c4b2bf1b7fc1e667.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5017 | 0.9482 | False | PASS |
| c5c177d2faf24cf2.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.6929 | False | PASS |
| c643739a511c1152.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3856 | 0.3621 | False | PASS |
| c68a7657973f3afb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0361 | 0.8484 | False | PASS |
| c69e87caa93cdefa.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0802 | 0.8912 | False | PASS |
| c8ae6ab517605cb7.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0004 | 0.7605 | False | PASS |
| cd270bf028be863f.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6167 | 0.8779 | False | PASS |
| cd4cef5931fe31ad.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4336 | 0.8245 | False | PASS |
| cdbed5c0f360df10.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1818 | 0.9026 | False | PASS |
| cf7a0574b01e671e.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2921 | 0.4917 | False | PASS |
| d0678215946d10ba.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4965 | 0.9607 | False | PASS |
| d0edba86c126b9c6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5215 | 0.8906 | False | PASS |
| d388821178a1cd89.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4091 | 1.0 | False | PASS |
| d3f656b27309a8fc.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7472 | 0.9454 | False | PASS |
| d5294ee07424f307.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8889 | 0.9853 | False | PASS |
| d5bfab62e5f25b75.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.374 | 0.2465 | False | PASS |
| d6bf4fa8826c38c4.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| d7d7e3f816bb3e08.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2281 | 0.9748 | False | PASS |
| d82558a051bb97ba.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1364 | 1.0 | False | PASS |
| d87305a0e1817a7f.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0408 | 0.8654 | False | PASS |
| da0b0bb690bbfe15.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4304 | 0.7593 | False | PASS |
| da1c508de9c8d86c.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.956 | False | PASS |
| daff19c6f3f62630.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6279 | 1.0 | False | PASS |
| ddc3bb15e437bd65.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3499 | 0.9199 | False | PASS |
| def94a25804e14bf.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.8101 | False | PASS |
| e3914137d8bea222.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0385 | 0.8629 | False | PASS |
| e688857fc854bba1.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2212 | 0.6461 | False | PASS |
| e6fef1e0c5651510.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4671 | 0.7911 | False | PASS |
| e74b2f088f8f33ff.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0946 | 0.8424 | False | PASS |
| e7d3657887fc438b.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.6528 | False | PASS |
| e8699d4db16e1a1d.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5383 | 0.9602 | False | PASS |
| e924d0d63e0f94ea.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8214 | 0.9975 | False | PASS |
| e98c6c372bab1695.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6842 | 0.7196 | False | PASS |
| e9fe487aa3d550ac.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3544 | 0.8565 | False | PASS |
| eab9aeaaa63d47c0.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2484 | 0.9073 | False | PASS |
| eb66cbc16d739cfe.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.144 | 0.8655 | False | PASS |
| ec31253735169574.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0008 | 0.7955 | False | PASS |
| ed2cda702aa85487.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2319 | 0.7805 | False | PASS |
| ee22fdb53f79cc53.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2222 | 0.9637 | False | PASS |
| eeeefdd532935eeb.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6557 | 0.9124 | False | PASS |
| ef31689ce892477d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8287 | 0.9823 | False | PASS |
| efa5eadc4df2e9de.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.8 | 1.0 | False | PASS |
| efff2004f5bdada1.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0 | 0.9608 | False | PASS |
| f0561a749b263435.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.2551 | 0.9667 | False | PASS |
| f192c74489cdf84b.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0475 | 0.9674 | False | FAIL |
| f20fb085ce9cc01d.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.3725 | 0.9526 | False | PASS |
| f35f4fe068435f77.pdf | tagged | uk-gov.uk | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.5814 | 0.9102 | False | PASS |
| f3720a71dda9dfd5.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.4454 | 0.9478 | False | PASS |
| f7a4d93b93f7bfa6.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.0636 | 0.9002 | False | PASS |
| f959be92163e0989.pdf | tagged | corporate-reports | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7826 | 1.0 | False | PASS |
| f95fdf301feb8c49.pdf | tagged | courts.ca.gov | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.7 | 0.6111 | False | PASS |
| f9f27266f662bdd7.pdf | tagged | eu-publications | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.6299 | 0.5069 | False | PASS |
| fa7482bd09e199af.pdf | tagged | us-federal | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1415 | 0.9318 | False | PASS |
| fb7932b916b23bd7.pdf | tagged | universities | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1024 | 0.7215 | False | PASS |
| fe233663fb82f9b3.pdf | tagged | ca-partner | FAIL | FAIL | False | 1.0 | 1.0 | True | 0.1257 | 0.7532 | False | PASS |
| 02d738b0-7.1-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.625 | 0.9286 | False | PASS |
| 1b7ffb18-5-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 2169f3f4-7.10-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 34e6e80b-7.1-t05-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.3333 | 1.0 | False | PASS |
| 39d0ca14-7.1-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.7 | 1.0 | False | PASS |
| 3a4ad807-7.1-t03-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 3ca5c995-7.1-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.625 | 0.9286 | False | PASS |
| 46937e86-7.1-t01-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| 659c9e70-5-t05-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 6d315300-7.1-t04-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.125 | 1.0 | False | PASS |
| 6d8bdd4b-7.1-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7a586ece-5-t03-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 7ecfb5b0-7.1-t10-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 864f0c68-5-t02-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| 8842b470-5-t01-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.875 | 1.0 | False | PASS |
| 9130b586-7.1-t06-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.7 | 1.0 | False | PASS |
| b6c272a9-7.1-t08-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.875 | 1.0 | False | PASS |
| f3957938-7.1-t07-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False | PASS |
| f4e8bcd4-7.1-t02-pass-b.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 0.5 | 1.0 | False | PASS |
| fb05cfbc-7.1-t09-pass-a.pdf | fixture | fixture | PASS | PASS | False | 1.0 | 1.0 | True | 1.0 | 1.0 | True | PASS |
| doc1.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc10.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc11.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc12.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc13.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc14.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc15.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc16.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc17.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc18.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc19.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc2.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc20.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc3.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc4.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc5.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc6.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc7.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc8.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |
| doc9.pdf | synthetic | synthetic | FAIL | PASS | False | 1.0 | 1.0 | True | - | - | - | - |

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

## J8 error budget — why real-document role accuracy cannot reach the 80% gate

`bench/scoreboard` reports J8 as the mean per-document role accuracy of a strip-and-rebuild against
the publisher's own tags (40.8% on `real-tagged`, N=376; 43.3% on the strict UA-1 subset, N=152,
at `b67e1ce`).
`crates/bench-tools compare` matches each expected leaf to the earliest unused rebuilt leaf whose
normalised text is equal or a ≥20-byte prefix, counts a hit only when the role string matches, and
does not penalise extra rebuilt leaves.

A stratified error budget over 56 documents (8 per publisher, 275,761 expected leaves, using the
same matching, measured at `950c010` before Link elements were emitted) shows where the loss is:

| Expected role | Leaves | Share | Coverage | Role accuracy |
|---|---:|---:|---:|---:|
| Span | 164,956 | 59.8% | 0.129 | 0.000 |
| P | 96,575 | 35.0% | 0.791 | 0.675 |
| Link | 8,799 | 3.2% | 0.050 | 0.000 |
| LBody | 1,424 | 0.5% | 0.534 | 0.461 |
| Lbl | 1,012 | 0.4% | 0.822 | 0.770 |
| H2 | 797 | 0.3% | 0.581 | 0.083 |
| H3 | 676 | 0.2% | 0.580 | 0.064 |
| Div | 501 | 0.2% | 0.519 | 0.000 |
| TD | 356 | 0.1% | 0.843 | 0.256 |
| LI | 267 | 0.1% | 0.000 | 0.000 |
| H1 | 147 | 0.1% | 0.578 | 0.231 |
| Caption | 36 | <0.1% | 0.472 | 0.000 |
| Figure | 62 | <0.1% | 0.371 | 0.000 |

Pooled: 101,310 of 275,761 expected leaves matched (coverage 0.367) and 66,848 carried the right
role (role accuracy 0.242).

Consequences:

- **Span is 59.8% of the expected leaf mass and a layout rebuild never emits it**, so at most
  40.2% of expected leaves can be role-correct on this corpus. Link (3.2%) is emitted since
  `b67e1ce`: text runs break at link annotation boundaries and each link's runs sit in a `Link`
  element inside their block, with the annotation as an OBJR kid. On
  `us-federal/0619c0d75772f7cd.pdf`, 2,102 of the 2,289 expected Link leaves now come out as `Link`
  with the same text (0 before). The per-document mean rose from 38.6% to 40.8%.
- Those leaves are fragment-level: `us-federal/0619c0d75772f7cd.pdf` expects 42,374 Span, 6,804 P
  and 2,289 Link of 51,887 leaves, and `corporate-reports/0f7d72a72daeb9eb.pdf` expects 4,145 leaves
  that are all Span, split mid-word at hyphenation (`"…contains certain forward"`, `"-"`,
  `"looking statements. These forward"`, `"-"`). Reproducing them means guessing the original
  tagger's fragment boundaries; emitting both a paragraph leaf and per-fragment Span leaves would
  duplicate content in the structure tree, which is invalid.
- The block-tagged roles are where a rebuild can still improve: `P` 0.675, `Lbl` 0.770,
  `LBody` 0.461, `TD` 0.256, `H1`–`H3` 0.06–0.23 (heading levels differ from the publisher's
  convention: 6 tiers are emitted where publishers use 2–3), `Caption` 0.000 (36 expected, e.g.
  `"Figure 2: Revenues by Category"`), `Figure` 0.000 (62 expected, where the publisher tagged text
  blocks as Figure), `LI` 0.000 (267 expected, whole list items where Pagetree splits `Lbl` +
  `LBody`).

Reproduce one document: `pagetree-bench truth <original> exp.json`, `pagetree-bench strip <original>
stripped.pdf`, `pagetree fix stripped.pdf -o rebuilt.pdf --rebuild`, `pagetree-bench truth
rebuilt.pdf act.json`, `pagetree-bench compare exp.json act.json`.


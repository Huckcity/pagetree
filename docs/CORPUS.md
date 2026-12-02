# J8 corpus

J8 (strip-and-rebuild) needs real documents whose **publisher tags** can serve as ground truth.
Two real sets are kept apart, and neither is mixed with the validator's fixtures:

| Set | Admission | What it measures |
|---|---|---|
| `bench/corpus/real-ua1/` | passes `veraPDF -f ua1` **as published** (74 documents) | rebuild fidelity on formally conformant real documents |
| `bench/corpus/real-tagged/` | real publication with a structure tree, ParentTree, ≥2 pages, ≥6 text leaves; formal UA-1 may fail | rebuild fidelity where the publisher's tags are the truth |
| `bench/corpus/sample/ua1/` | veraPDF conformance fixtures (atomic test files) | validator regression only — **never reported as a real-document rate** |

The fixtures are one-page, single-purpose files. They are useful for catching parser/validator
regressions and useless as evidence about real documents, so the scoreboard reports them in a
separate row.

## Measured reality (2026-12-02)

A first scan of major public-sector and academic publishers produced **zero documents that pass
veraPDF PDF/UA-1 as published**:

| Source | Validated | Passed UA-1 |
|---|---:|---:|
| World Bank, OECD, IMF, RAND, WHO, UN, JRC, Brookings, ADB, IDB, Pew, NBER (OpenAlex OA PDFs) | 72 | 0 |
| arXiv, OUP, PLoS, MDPI, Frontiers, F1000 | 16 | 0 |
| California courts forms and publications | 130 | 0 |
| European Commission documents | 242 attempted | blocked (HTTP 429), no verdicts |

Metadata-only normalisation (adding `pdfuaid:part`, `/Lang`, `/DisplayDocTitle`, `dc:title`
without touching tags) did not rescue the sample: those files fail structural checks too. This
matches independent measurements (Palanisi Labs: 4 of 84 real documents pass; a public-sector
scan of 1,212 PDFs found the same).

A broader crawl of the California judicial branch changed the picture: of **205 real
multi-page documents** admitted by tag sanity, **74 pass veraPDF UA-1 as published** and 131 do
not. Those 74 are copied into `real-ua1` (strict) and remain in `real-tagged`; the two rows in
the scoreboard measure different admission rules.

So the 200-document target is met by `real-tagged` (**205 documents**), with 74 also strict
passes. No fixture is moved into either real set to make a number, and no document is
remediated before admission.

## What is in `real-tagged`

205 real documents from the California judicial branch: court forms (multi-page, form fields,
tables), benchbook materials and reports (multi-page prose, tables, lists, slides). All are
public records. Single-source is a limitation: it tests real structures but not a wide variety
of publishers. Adding a second source is the next corpus task; the builder and discovery
scripts make it a data change, not a code change.

Every document has a manifest line: `sha256`, `file`, `url`, `licence`, `source`, `bytes`,
`leaves`, `ua1`. Files are content-addressed (`sha[:16].pdf`) and deduplicated. Corpora are
gitignored; the scripts and this policy are in git. No document is redistributed.

## Rebuild

```bash
cargo build --release -p pagetree-bench -p pagetree-cli
bash bench/fetch-corpus.sh                  # fixtures + synthetic
python3 bench/discover.py <site> --out urls.txt
python3 bench/build-real-corpus.py --urls urls.txt --source <site> --licence <licence> \
    --admit tagged --target 200
bench/scoreboard --full
```

# J8 corpus

J8 (strip-and-rebuild) needs real documents whose **publisher tags** can serve as ground truth.
Two sets are kept apart because they answer different questions:

| Set | Admission | What it measures |
|---|---|---|
| `bench/corpus/real-ua1/` | passes `veraPDF -f ua1` **as published** | rebuild fidelity on formally conformant real documents |
| `bench/corpus/real-tagged/` | has a structure tree, ParentTree, ≥2 pages, ≥6 text leaves; formal UA-1 may fail | rebuild fidelity on real, tagged publications where the publisher's tags are the truth |
| `bench/corpus/sample/ua1/` | veraPDF conformance fixtures (atomic test files) | regression check on the validator's own suite — **not** a real-document rate |

Fixtures are never reported as real documents.

## Measured reality (2026-12-02)

The strict set is hard to populate. A scan of real PDFs from major public-sector and academic
publishers produced **0 documents that pass veraPDF PDF/UA-1 as published**:

| Source | Validated | Passed |
|---|---:|---:|
| World Bank / OECD / IMF / RAND / WHO / UN / JRC / Brookings / ADB / IDB / Pew / NBER (OpenAlex OA PDFs) | 72 | 0 |
| arXiv, OUP, PLoS, MDPI, Frontiers, F1000 | 16 | 0 |
| California courts forms | 15 | 0 |
| European Commission documents | 242 attempted | blocked (HTTP 429), no verdicts |

Metadata-only normalisation (adding `pdfuaid:part`, `/Lang`, `/DisplayDocTitle`, `dc:title`
without touching tags) did not rescue them: they fail structural checks too. This matches
independent measurements (Palanisi Labs: 4 of 84 real documents pass; DEV public-sector scan:
1,212 PDFs, mostly failing).

Consequence: a 200-document **pass-first** corpus does not exist on the public web at that
scale. The 200-document target is met with `real-tagged` (publisher tags, formal conformance not
required), and the strict set is reported separately, with its true size. No fixture is moved
into either real set to make a number.

## Admission and provenance

`bench/build-real-corpus.py --admit pass` keeps only formal passes.
`--admit tagged` keeps real tagged documents; the manifest records `"ua1": true|false` for each.

Every document has a manifest line: `sha256`, `file`, `url`, `licence`, `source`, `bytes`,
`leaves`, `ua1`. Files are content-addressed (`sha[:16].pdf`) and deduplicated. Corpora are
gitignored; only the fetch script and manifests' schema are in git.

Licences are recorded per source. California judicial-branch forms are public records; the
European Commission reuse decision is CC BY 4.0 unless stated; the veraPDF corpus is CC BY 4.0.
No document is redistributed in the repository.

## Rebuild

```bash
cargo build --release -p pagetree-bench -p pagetree-cli
bash bench/fetch-corpus.sh                  # fixtures + synthetic
python3 bench/discover.py <site> --out urls.txt
python3 bench/build-real-corpus.py --urls urls.txt --source <site> --licence <licence> \
    --admit tagged --target 200
bench/scoreboard --full
```

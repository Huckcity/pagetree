# J8 corpus

J8 (strip-and-rebuild) needs real documents whose **publisher tags** can serve as ground truth.
Two real sets are kept apart, and neither is mixed with the validator's fixtures:

| Set | Admission | Count | What it measures |
|---|---|---:|---|
| `bench/corpus/real-ua1/` | passes `veraPDF -f ua1` **as published** | 152 | rebuild fidelity on formally conformant real documents |
| `bench/corpus/real-tagged/` | real publication with a structure tree, ParentTree, ≥2 pages, ≥6 text leaves; formal UA-1 may fail | 376 | rebuild fidelity where the publisher's tags are the truth |
| `bench/corpus/sample/ua1/` | veraPDF conformance fixtures (atomic test files) | 20 | validator regression only — **never reported as a real-document rate** |

The fixtures are one-page, single-purpose files. They are useful for catching parser/validator
regressions and useless as evidence about real documents, so the scoreboard reports them in a
separate row.

## Publisher breakdown (`real-tagged`, N=376)

Every document has a committed manifest entry in `bench/manifests/real-tagged.jsonl` (and
`bench/manifests/real-ua1.jsonl` for as-published UA-1 passes) with `sha256`, `file`, `url`,
`licence`, `source`, `bytes`, `leaves`, and `ua1`. Files are content-addressed (`sha[:16].pdf`)
and deduplicated; downloaded PDFs live in gitignored `bench/corpus/` and are never redistributed.

| Publisher (`source`) | Docs | As-published UA-1 | Licence recorded per document |
|---|---:|---:|---|
| `courts.ca.gov` | 194 | 151 | California judicial branch publication/form; public record |
| `ca-partner` | 11 | 0 | California judicial branch linked public record |
| `uk-gov.uk` | 35 | 1 | Open Government Licence v3.0 (OGL-UK-3.0) |
| `eu-publications` | 35 | 0 | European Banking Authority (EU public document) |
| `us-federal` | 35 | 0 | US Government Work (17 U.S.C. 105; public domain) |
| `universities` | 32 | 0 | CC BY 4.0 / open-access repository or university public institutional report |
| `corporate-reports` | 34 | 0 | Corporate public annual/ESG report (benchmark-only, not redistributed) |
| **Total** | **376** | **152** | |

Notes:
- Earlier wave-1 counts reported 74/205 strict UA-1 passes because `verapdf()` inspected the last
  line of `stdout + stderr`, misclassifying 77 passing documents that emitted Java CMap parser
  warnings on stderr as `ERROR`/`FAIL`. Parsing `stdout` only recovers all 151 true as-published
  UA-1 passes in the California set plus 1 in `uk-gov.uk` (152 total).
- Genuine veraPDF `ERROR` verdicts are tracked as their own scoreboard row and listed by file,
  never silently counted as 0.
- No fixture is moved into either real set to make a number, and no document is remediated before
  admission.

## Rebuild from a fresh clone

```bash
bash bench/install-tools.sh
cargo build --release -p pagetree-bench -p pagetree-cli
bash bench/fetch-corpus.sh --strict          # rebuilds veraPDF-corpus, fixtures, synthetic, real-tagged, real-ua1
bench/scoreboard --full                      # scores every document in every set + full checker corpus
```

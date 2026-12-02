# Bench

The judges, the corpora and the scoreboard. Nothing here ships in the product binary.

## Tools (gitignored, installed by `bench/install-tools.sh`)

| Tool | Version | Licence | Role |
|---|---|---|---|
| veraPDF | 1.30.4 | GPL-3.0+ / MPL-2.0 | J1/J2 conformance judge (invoked as a subprocess) |
| poppler (`pdftoppm`, `pdftotext`) | system | GPL-2.0+ | J3 renderer, J4 extractor |
| Ghostscript | system | AGPL-3.0 | J3 secondary renderer, J6 parse |
| pikepdf (qpdf) | venv | MPL-2.0 | J6 `Pdf.check()`, independent parser |
| pypdfium2 (PDFium) | venv | Apache-2.0 / BSD-3 | independent renderer/extractor for spot checks |
| Pillow + NumPy | venv | HPND / BSD-3 | J3 blockwise SSIM |

`java` 17+ is required by veraPDF. The installer is IzPack; the console answers are in
`bench/install-tools.sh` so the install is reproducible from a fresh clone.

## Corpora (gitignored, rebuilt by `bench/fetch-corpus.sh`)

Committed manifests live in `bench/manifests/real-tagged.jsonl` and
`bench/manifests/real-ua1.jsonl` (URL, SHA-256, publisher/source, licence, bytes, leaves, ua1).
`bench/fetch-corpus.sh` rebuilds every set from scratch.

| Corpus | Source | Licence | Use |
|---|---|---|---|
| veraPDF-corpus | https://github.com/veraPDF/veraPDF-corpus | CC BY 4.0 | J1/J2 atomic pass/fail files |
| sample/ua1 | 20 pass files copied from veraPDF-corpus | CC BY 4.0 | J8 on conformance fixtures (atomic, single-purpose files — not real publications) |
| real-ua1 | real publications that pass veraPDF UA-1 as published, fetched from `bench/manifests/real-ua1.jsonl` | varies, recorded per document | J8 strict real documents; J1/J7 rates |
| real-tagged | multi-publisher real tagged publications, fetched from `bench/manifests/real-tagged.jsonl` | varies, recorded per document | J8 real documents per publisher; J1/J7 rates |
| synthetic | generated HTML → LibreOffice tagged PDF | ours | J5 source-truth structure; J8 on generated docs |

Nothing is redistributed: downloaded PDFs live under `bench/corpus`, which is gitignored.

## Judges

| Script | Judge | Output |
|---|---|---|
| `judge/verapdf.py <pdf> [ua1\|ua2]` | J1/J2 | `PASS`/`FAIL`/`ERROR` (parses stdout only) |
| `judge/render.py <a> <b>` | J3 | `{pages, mean, min, per_page}` SSIM at 100 dpi |
| `judge/text.py <a> <b>` | J4 | `{ratio, equal, chars_a, chars_b}` |
| `judge/integrity.py <pdf>` | J6 | `{qpdf, gs, ok, problems}` |
| `judge/structure.py <pdf>` | J8 | strip → fix → truth → `{role_acc, coverage, order_tau, exact, verapdf_after}` |
| `crates/bench-tools` | J8 support | `strip`, `truth`, `compare` |

## Reproducing from a fresh clone

```bash
bash bench/install-tools.sh
cargo build --release -p pagetree-cli -p pagetree-bench
bash bench/fetch-corpus.sh
bench/scoreboard --full     # every document in every set + full checker corpus
bench/scoreboard            # fast per-merge sample
```

It prepends a run to `docs/SCOREBOARD.md`, keeps history, reports J8 per publisher, and lists
every veraPDF `ERROR` by file (never silently as 0).

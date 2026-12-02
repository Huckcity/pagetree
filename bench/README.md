# Bench

The judges, the corpora and the scoreboard. Nothing here ships in the product binary.

## Tools (gitignored, installed by `bench/tools/install.sh`)

| Tool | Version | Licence | Role |
|---|---|---|---|
| veraPDF | 1.30.4 | GPL-3.0+ / MPL-2.0 | J1/J2 conformance judge (invoked as a subprocess) |
| poppler (`pdftoppm`, `pdftotext`) | system | GPL-2.0+ | J3 renderer, J4 extractor |
| ImageMagick (`compare -metric SSIM`) | system | ImageMagick licence | J3 SSIM |
| Ghostscript | system | AGPL-3.0 | J3 secondary renderer, J6 parse |
| pikepdf (qpdf) | venv | MPL-2.0 | J6 `Pdf.check()`, independent parser |
| pypdfium2 (PDFium) | venv | Apache-2.0 / BSD-3 | independent renderer/extractor for spot checks |

`java` 17+ is required by veraPDF. The installer is IzPack; the console answers are in
`install.sh` so the install is reproducible.

## Corpora (gitignored, built by `bench/fetch-corpus.sh`)

| Corpus | Source | Licence | Use |
|---|---|---|---|
| veraPDF-corpus | https://github.com/veraPDF/veraPDF-corpus | CC BY 4.0 | J1/J2 atomic pass/fail files; 141 PDF/UA-1 pass files |
| sample/ua1 | 20 pass files copied from the corpus | CC BY 4.0 | J8 on conformance fixtures (atomic, single-purpose files — not real publications) |
| real-ua1 | 200+ real publications that pass veraPDF UA-1, fetched by URL with licence metadata | varies, recorded per document | J8 on real documents; J1/J7 rates |
| synthetic | generated HTML → LibreOffice tagged PDF | ours | J5 source-truth structure; J8 on generated docs |

Nothing is redistributed: corpora live under `bench/corpus`, which is gitignored.

## Judges

| Script | Judge | Output |
|---|---|---|
| `judge/verapdf.py <pdf> [ua1\|ua2]` | J1/J2 | `PASS`/`FAIL` |
| `judge/render.py <a> <b>` | J3 | `{pages, mean, min, per_page}` SSIM at 100 dpi |
| `judge/text.py <a> <b>` | J4 | `{ratio, equal, chars_a, chars_b}` |
| `judge/integrity.py <pdf>` | J6 | `{qpdf, gs, ok, problems}` |
| `judge/structure.py <pdf>` | J8 | strip → fix → truth → `{role_acc, coverage, order_tau, exact, verapdf_after}` |
| `crates/bench-tools` | J8 support | `strip`, `truth`, `compare` |

## Scoreboard

```
cargo build --release -p pagetree-cli -p pagetree-bench
bench/fetch-corpus.sh
bench/scoreboard            # 6 real UA1 pass docs + 3 synthetic
bench/scoreboard --full     # every PDF/UA-1 pass file
```

It appends a run to `docs/SCOREBOARD.md`, keeps history, and prints the table. A judge that
errors is recorded as an error, never silently skipped.

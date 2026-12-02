#!/usr/bin/env bash
# Generate synthetic documents with known structure and a tagged PDF for each.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
SRC=$ROOT/bench/corpus/synthetic/src
OUT=$ROOT/bench/corpus/synthetic/pdf
mkdir -p "$SRC" "$OUT"
command -v soffice >/dev/null || { echo "soffice missing" >&2; exit 1; }

FORCE=${1:-}

make_doc() {
  local n=$1 title=$2
  if [ "$FORCE" != "--force" ] && [ -f "$SRC/doc$n.html" ] && [ -f "$OUT/doc$n.pdf" ]; then
    return 0
  fi
  cat > "$SRC/doc$n.html" <<HTML
<html><head><meta charset="utf-8"><title>$title</title></head><body>
<h1>$title</h1>
<p>This is the opening paragraph of document $n. It exists so the layout engine has real prose
to group into lines and blocks, with a second sentence to make wrapping likely.</p>
<h2>Scope</h2>
<p>The scope section covers the items in the list below and the table that follows.</p>
<ul><li>First finding for document $n</li><li>Second finding with more words</li><li>Third finding</li></ul>
<h2>Figures</h2>
<table border="1">
<tr><th>Measure</th><th>Value</th><th>Unit</th></tr>
<tr><td>Alpha</td><td>$((n * 10))</td><td>mm</td></tr>
<tr><td>Beta</td><td>$((n * 20))</td><td>kg</td></tr>
<tr><td>Gamma</td><td>$((n * 30))</td><td>s</td></tr>
</table>
<h2>Notes</h2>
<p>A closing paragraph with a <strong>bold phrase</strong> and ordinary text, so runs and
spacing are exercised beyond a single line.</p>
</body></html>
HTML
  timeout 120 soffice --headless \
    --convert-to 'pdf:writer_pdf_Export:{"UseTaggedPDF":{"type":"boolean","value":"true"}}' \
    --outdir "$OUT" "$SRC/doc$n.html" >/dev/null 2>&1
}

for n in $(seq 1 20); do
  make_doc "$n" "Synthetic Report $n"
done
ls -l "$OUT" | tail -7

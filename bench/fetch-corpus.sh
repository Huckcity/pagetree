#!/usr/bin/env bash
# Fetch and build the corpora. Everything under bench/corpus is gitignored;
# URLs, SHA-256 hashes and licences are committed in bench/manifests/.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
CORPUS=$ROOT/bench/corpus
mkdir -p "$CORPUS/sample/ua1"

# 1. veraPDF corpus: PDF/A + PDF/UA atomic test files, CC BY 4.0.
if [ ! -d "$CORPUS/veraPDF-corpus" ]; then
  git clone --depth 1 https://github.com/veraPDF/veraPDF-corpus.git "$CORPUS/veraPDF-corpus"
fi

# 2. A stable sample of conformance fixtures that pass veraPDF UA-1.
# Use relative paths so filenames and ordering are identical across clones, and consume
# all stdin in awk so `set -o pipefail` never trips on SIGPIPE.
if [ -z "$(ls -A "$CORPUS/sample/ua1" 2>/dev/null)" ]; then
  (
    cd "$CORPUS"
    find veraPDF-corpus/PDF_UA-1 -name '*-pass-*.pdf' | LC_ALL=C sort | awk 'NR<=20' |
      while IFS= read -r rel; do
        prefix=$(printf '%s\n' "$rel" | md5sum | cut -c1-8)
        cp "$rel" "sample/ua1/${prefix}-$(basename "$rel")"
      done
  )
fi

# 3. Synthetic documents with known structure, tagged by LibreOffice.
bash "$ROOT/bench/gen-synthetic.sh"

# 4. Real-world corpora rebuilt from committed manifests (real-tagged + real-ua1).
if [ -f "$ROOT/bench/manifests/real-tagged.jsonl" ]; then
  python3 "$ROOT/bench/fetch-manifests.py" "$@"
fi

echo "corpora ready:"
du -sh "$CORPUS"/veraPDF-corpus "$CORPUS"/sample "$CORPUS"/synthetic "$CORPUS"/real-tagged "$CORPUS"/real-ua1 2>/dev/null || true

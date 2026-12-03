#!/usr/bin/env bash
# Build the Pagetree static site and WebAssembly checker into site/public.
set -euo pipefail
cd "$(dirname "$0")/.."

TARGET_DIR="${CARGO_TARGET_DIR:-target-wasm}"
BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"

CARGO_TARGET_DIR="$TARGET_DIR" CARGO_BUILD_JOBS="$BUILD_JOBS" \
  cargo build --release -p pagetree-wasm --target wasm32-unknown-unknown

rm -rf site/public
mkdir -p site/public/pkg

wasm-bindgen --target web --out-dir site/public/pkg \
  "$TARGET_DIR/wasm32-unknown-unknown/release/pagetree_wasm.wasm"

cp web/*.html web/*.css web/*.js web/*.svg web/robots.txt web/sitemap.xml site/public/
for d in web/*/; do
  [ -d "$d" ] && cp -r "$d" site/public/
done
cp site/public-claim.js site/public/claim.js

PUB="$(grep -o '"LICENCE_PUBLIC_KEY": "[^"]*"' site/wrangler.jsonc | cut -d'"' -f4)"
if [ -z "$PUB" ]; then
  echo "error: LICENCE_PUBLIC_KEY missing from site/wrangler.jsonc" >&2
  exit 1
fi
sed -i "s/__PAGETREE_PUBLIC_KEY__/$PUB/" site/public/licence.js

RAW_BYTES="$(wc -c < site/public/pkg/pagetree_wasm_bg.wasm | tr -d ' ')"
GZIP_BYTES="$(gzip -c site/public/pkg/pagetree_wasm_bg.wasm | wc -c | tr -d ' ')"
echo "site/public built (wasm raw=${RAW_BYTES} B, gzip=${GZIP_BYTES} B)"

#!/usr/bin/env bash
# Install the judge rig. Idempotent; everything lands in gitignored bench/tools.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
TOOLS=$ROOT/bench/tools
mkdir -p "$TOOLS"

need() { command -v "$1" >/dev/null || { echo "missing: $1" >&2; exit 1; }; }
need java; need pdftoppm; need pdftotext; need gs; need python3; need curl; need unzip; need git

# veraPDF 1.30.4 (GPL-3.0+/MPL-2.0), installed with the CLI pack only.
if [ ! -x "$TOOLS/verapdf/verapdf" ]; then
  if [ ! -f "$TOOLS/verapdf.zip" ]; then
    curl -fsSL -o "$TOOLS/verapdf.zip" \
      https://software.verapdf.org/rel/1.30/verapdf-greenfield-1.30.4-installer.zip
  fi
  ( cd "$TOOLS" && unzip -oq verapdf.zip )
  # IzPack console answers: continue, target, confirm, five info screens,
  # then GUI=N, CLI=Y, docs=N, samples=N, and continue through install.
  printf '1\n%s/verapdf\nO\n1\n1\n1\n1\n1\nN\nY\nN\nN\n1\n1\n1\n' "$TOOLS" \
    | java -jar "$TOOLS/verapdf-greenfield-1.30.4/verapdf-izpack-installer-1.30.4.jar" -console
fi
"$TOOLS/verapdf/verapdf" --version | head -1

# Python judge helpers: PDFium (pypdfium2), qpdf (pikepdf), Pillow, and NumPy (SSIM).
if [ ! -x "$TOOLS/venv/bin/python" ]; then
  python3 -m venv "$TOOLS/venv"
fi
"$TOOLS/venv/bin/pip" -q install --upgrade pip
"$TOOLS/venv/bin/pip" -q install pypdfium2 pikepdf pillow numpy
"$TOOLS/venv/bin/python" - <<'PY'
import numpy, pikepdf, pypdfium2
from PIL import Image
print("pikepdf", pikepdf.__version__, "qpdf", pikepdf.__libqpdf_version__)
print("numpy", numpy.__version__, "pillow", Image.__version__)
print("pdfium ok")
PY

echo "judge tools ready in $TOOLS"

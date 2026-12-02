#!/usr/bin/env python3
"""Render-preservation judge: per-page SSIM between two PDFs at 100 dpi.

Renders with poppler (pdftoppm) and computes blockwise SSIM in numpy (8x8 blocks, 8-bit grey).
ImageMagick's SSIM metric is broken in this build (returns 0 for identical images), so it is
not used. Prints JSON: {pages, mean, min, per_page}.
"""
import json
import os
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image

C1 = (0.01 * 255) ** 2
C2 = (0.03 * 255) ** 2


def render(pdf: str, outdir: str, dpi: int = 100) -> list[str]:
    prefix = os.path.join(outdir, "p")
    subprocess.run(
        ["pdftoppm", "-r", str(dpi), "-png", pdf, prefix],
        check=True,
        capture_output=True,
        timeout=300,
    )
    return sorted(
        os.path.join(outdir, f) for f in os.listdir(outdir) if f.endswith(".png")
    )


def ssim(a: str, b: str) -> float:
    x = np.asarray(Image.open(a).convert("L"), dtype=np.float64)
    y = np.asarray(Image.open(b).convert("L"), dtype=np.float64)
    if x.shape != y.shape:
        return 0.0
    h8 = (x.shape[0] // 8) * 8
    w8 = (x.shape[1] // 8) * 8
    if h8 == 0 or w8 == 0:
        return 1.0 if np.array_equal(x, y) else 0.0
    xb = (
        x[:h8, :w8]
        .reshape(h8 // 8, 8, w8 // 8, 8)
        .transpose(0, 2, 1, 3)
        .reshape(-1, 64)
    )
    yb = (
        y[:h8, :w8]
        .reshape(h8 // 8, 8, w8 // 8, 8)
        .transpose(0, 2, 1, 3)
        .reshape(-1, 64)
    )
    mx = xb.mean(axis=1)
    my = yb.mean(axis=1)
    vx = xb.var(axis=1)
    vy = yb.var(axis=1)
    cxy = ((xb - mx[:, None]) * (yb - my[:, None])).mean(axis=1)
    s = ((2 * mx * my + C1) * (2 * cxy + C2)) / (
        (mx**2 + my**2 + C1) * (vx + vy + C2)
    )
    return float(s.mean())


def main() -> None:
    if len(sys.argv) < 3:
        print("usage: render.py a.pdf b.pdf", file=sys.stderr)
        sys.exit(2)
    with tempfile.TemporaryDirectory() as ta, tempfile.TemporaryDirectory() as tb:
        a = render(sys.argv[1], ta)
        b = render(sys.argv[2], tb)
        n = max(len(a), len(b))
        scores = []
        for i in range(n):
            if i >= len(a) or i >= len(b):
                scores.append(0.0)
            else:
                scores.append(ssim(a[i], b[i]))
        print(
            json.dumps(
                {
                    "pages": n,
                    "mean": round(sum(scores) / n, 6) if n else 0.0,
                    "min": round(min(scores), 6) if n else 0.0,
                    "per_page": [round(s, 6) for s in scores],
                }
            )
        )


if __name__ == "__main__":
    main()

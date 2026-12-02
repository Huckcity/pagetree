#!/usr/bin/env python3
"""Text-fidelity judge: pdftotext of both files, normalised, per-document similarity."""
import difflib
import json
import re
import subprocess
import sys


def text(pdf: str) -> str:
    p = subprocess.run(
        ["pdftotext", "-layout", pdf, "-"],
        capture_output=True,
        text=True,
        errors="replace",
        timeout=180,
    )
    return p.stdout


def norm(s: str) -> str:
    s = s.replace("\u00a0", " ")
    s = re.sub(r"[ \t]+", " ", s)
    s = re.sub(r"\n{2,}", "\n", s)
    return s.strip()


def main() -> None:
    if len(sys.argv) < 3:
        print("usage: text.py a.pdf b.pdf", file=sys.stderr)
        sys.exit(2)
    a = norm(text(sys.argv[1]))
    b = norm(text(sys.argv[2]))
    ratio = difflib.SequenceMatcher(None, a, b).ratio()
    print(
        json.dumps(
            {
                "ratio": round(ratio, 6),
                "equal": a == b,
                "chars_a": len(a),
                "chars_b": len(b),
            }
        )
    )


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Structural integrity judge: qpdf (via pikepdf) and Ghostscript must both accept the file."""
import io
import json
import subprocess
import sys


def main() -> None:
    if len(sys.argv) < 2:
        print("usage: integrity.py <file>", file=sys.stderr)
        sys.exit(2)
    path = sys.argv[1]
    result = {"qpdf": False, "gs": False, "problems": []}
    try:
        import pikepdf

        with pikepdf.open(path) as pdf:
            n = len(pdf.pages)
            buf = io.BytesIO()
            pdf.save(buf)  # forces a full qpdf write; a parse error would raise
            result["qpdf"] = True
            result["pages"] = n
    except Exception as e:  # noqa: BLE001 - report, do not crash the scoreboard
        result["problems"].append(f"pikepdf: {e}")
    p = subprocess.run(
        ["gs", "-dNOPAUSE", "-dBATCH", "-sDEVICE=nullpage", path],
        capture_output=True,
        text=True,
        errors="replace",
        timeout=180,
    )
    result["gs"] = p.returncode == 0
    result["ok"] = result["qpdf"] and result["gs"]
    print(json.dumps(result))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""veraPDF judge: print PASS, FAIL, or ERROR for a file and profile."""
import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))


def parse_verapdf_stdout(stdout: str) -> str:
    """Parse veraPDF --format text stdout only (stderr may carry Java parser warnings)."""
    lines = [l.strip() for l in stdout.splitlines() if l.strip()]
    for line in reversed(lines):
        if line.startswith("PASS ") or line == "PASS":
            return "PASS"
        if line.startswith("FAIL ") or line == "FAIL":
            return "FAIL"
    return "ERROR"


def verapdf(path: str, flavour: str = "ua1") -> str:
    exe = os.path.join(ROOT, "bench", "tools", "verapdf", "verapdf")
    try:
        p = subprocess.run(
            [exe, "-f", flavour, "--format", "text", path],
            capture_output=True,
            text=True,
            errors="replace",
            timeout=180,
        )
    except Exception:
        return "ERROR"
    return parse_verapdf_stdout(p.stdout)


if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("usage: verapdf.py <file> [ua1|ua2]", file=sys.stderr)
        sys.exit(2)
    print(verapdf(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "ua1"))

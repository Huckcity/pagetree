#!/usr/bin/env python3
"""veraPDF judge: print PASS or FAIL for a file and profile."""
import subprocess
import sys


def verapdf(path: str, flavour: str = "ua1") -> str:
    exe = "bench/tools/verapdf/verapdf"
    p = subprocess.run(
        [exe, "-f", flavour, "--format", "text", path],
        capture_output=True,
        text=True,
        timeout=180,
    )
    out = (p.stdout + p.stderr).strip().splitlines()
    last = out[-1] if out else ""
    if last.startswith("PASS"):
        return "PASS"
    if last.startswith("FAIL"):
        return "FAIL"
    return "ERROR"


if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("usage: verapdf.py <file> [ua1|ua2]", file=sys.stderr)
        sys.exit(2)
    print(verapdf(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "ua1"))

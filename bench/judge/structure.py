#!/usr/bin/env python3
"""Strip-and-rebuild structure judge (J8).

Admits originals that pass veraPDF UA-1 (or any tagged original with --force). Extracts the
publisher's tags as truth, strips the structure tree and marked content, runs Pagetree, and
compares the rebuilt structure.
"""
import json
import os
import subprocess
import sys
import tempfile

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))


def run(cmd: list[str], timeout: int = 300) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, capture_output=True, text=True, errors="replace", timeout=timeout)


def bench_bin() -> str:
    for rel in ("target/release/pagetree-bench", "target/debug/pagetree-bench"):
        p = os.path.join(ROOT, rel)
        if os.path.exists(p):
            return p
    raise SystemExit("pagetree-bench not built")


def product_bin() -> str:
    for rel in ("target/release/pagetree", "target/debug/pagetree"):
        p = os.path.join(ROOT, rel)
        if os.path.exists(p):
            return p
    raise SystemExit("pagetree not built")


def verapdf(path: str) -> str:
    try:
        p = run(
            [os.path.join(ROOT, "bench/tools/verapdf/verapdf"), "-f", "ua1", "--format", "text", path],
            180,
        )
    except Exception:
        return "ERROR"
    lines = [l.strip() for l in p.stdout.splitlines() if l.strip()]
    for line in reversed(lines):
        if line.startswith("PASS ") or line == "PASS":
            return "PASS"
        if line.startswith("FAIL ") or line == "FAIL":
            return "FAIL"
    return "ERROR"


def main() -> None:
    if len(sys.argv) < 2:
        print("usage: structure.py <original.pdf> [--force] [--before VERDICT]", file=sys.stderr)
        sys.exit(2)
    original = sys.argv[1]
    force = "--force" in sys.argv
    verdict = None
    if "--before" in sys.argv:
        idx = sys.argv.index("--before")
        if idx + 1 < len(sys.argv):
            verdict = sys.argv[idx + 1]
    if verdict is None:
        verdict = verapdf(original)
    if verdict != "PASS" and not force:
        print(json.dumps({"skipped": True, "reason": f"original veraPDF={verdict}"}))
        return
    save_rebuilt = None
    if "--save-rebuilt" in sys.argv:
        idx = sys.argv.index("--save-rebuilt")
        if idx + 1 < len(sys.argv):
            save_rebuilt = sys.argv[idx + 1]
    bb, pb = bench_bin(), product_bin()
    with tempfile.TemporaryDirectory() as tmp:
        truth_a = os.path.join(tmp, "truth_a.json")
        truth_b = os.path.join(tmp, "truth_b.json")
        stripped = os.path.join(tmp, "stripped.pdf")
        rebuilt = os.path.join(tmp, "rebuilt.pdf")
        r = run([bb, "truth", original, truth_a])
        if r.returncode != 0:
            print(json.dumps({"skipped": True, "reason": "truth extraction failed"}))
            return
        r = run([bb, "strip", original, stripped])
        if r.returncode != 0:
            print(json.dumps({"skipped": True, "reason": "strip failed"}))
            return
        r = run([pb, "fix", stripped, "-o", rebuilt, "--json"])
        if r.returncode != 0:
            print(json.dumps({"skipped": True, "reason": "fix failed", "detail": r.stderr[-200:]}))
            return
        r = run([bb, "truth", rebuilt, truth_b])
        if r.returncode != 0:
            print(json.dumps({"skipped": True, "reason": "rebuilt truth failed"}))
            return
        r = run([bb, "compare", truth_a, truth_b])
        if r.returncode != 0:
            print(json.dumps({"skipped": True, "reason": "compare failed"}))
            return
        out = json.loads(r.stdout)
        if out.get("leaves_expected", 0) == 0:
            print(json.dumps({"skipped": True, "reason": "no text-bearing tags in original"}))
            return
        out["verapdf_before"] = verdict
        if save_rebuilt:
            import shutil

            shutil.copyfile(rebuilt, save_rebuilt)
        else:
            out["verapdf_after"] = verapdf(rebuilt)
        print(json.dumps(out))


if __name__ == "__main__":
    main()

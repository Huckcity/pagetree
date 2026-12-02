#!/usr/bin/env python3
"""Build the real J8 corpus: keep only real publications that pass veraPDF PDF/UA-1.

Each kept document is a real publication (multi-page, with structure) that the publisher made
conformant; nothing is remediated before admission. Manifest records URL, licence, SHA-256.

Usage:
  bench/build-real-corpus.py --urls urls.txt --licence "OGL v3.0" --source gov.uk
"""
import argparse
import hashlib
import json
import shutil
import os
import subprocess
import sys
import tempfile
import threading
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
VERA = os.path.join(ROOT, "bench", "tools", "verapdf", "verapdf")
BENCH = os.path.join(ROOT, "target", "release", "pagetree-bench")
OUT = os.path.join(ROOT, "bench", "corpus", "real-ua1")
UA = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/157 Safari/537.36"
MAX_BYTES = 40 * 1024 * 1024
lock = threading.Lock()


def fetch(url: str) -> bytes | None:
    try:
        req = urllib.request.Request(url, headers={"User-Agent": UA, "Accept": "application/pdf,*/*"})
        with urllib.request.urlopen(req, timeout=60) as r:
            data = r.read(MAX_BYTES + 1)
        if len(data) > MAX_BYTES or not data.startswith(b"%PDF"):
            return None
        return data
    except Exception:
        return None


def verapdf(path: str) -> str:
    try:
        p = subprocess.run(
            [VERA, "-f", "ua1", "--format", "text", path],
            capture_output=True,
            text=True,
            timeout=180,
        )
        lines = [l.strip() for l in p.stdout.splitlines() if l.strip()]
        for line in reversed(lines):
            if line.startswith("PASS ") or line == "PASS":
                return "PASS"
            if line.startswith("FAIL ") or line == "FAIL":
                return "FAIL"
        return "ERROR"
    except Exception:
        return "ERROR"


def structure_ok(path: str) -> tuple[bool, int]:
    """Multi-page and text-bearing: a real document, not a one-line fixture."""
    try:
        p = subprocess.run([BENCH, "truth", path], capture_output=True, text=True, timeout=120)
        data = json.loads(p.stdout)
        leaves = [x for x in data.get("leaves", []) if x.get("text", "").strip()]
        return len(leaves) >= 6 and data.get("pages", 0) >= 2, len(leaves)
    except Exception:
        return False, 0


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--urls", required=True)
    ap.add_argument("--licence", required=True)
    ap.add_argument("--source", required=True)
    ap.add_argument("--target", type=int, default=200)
    ap.add_argument("--admit", choices=["pass", "tagged"], default="pass")
    ap.add_argument("--out", default="")
    ap.add_argument("--workers", type=int, default=6)
    ap.add_argument("--max-attempts", type=int, default=0)
    args = ap.parse_args()

    out_dir = args.out or (OUT if args.admit == "pass" else os.path.join(ROOT, "bench", "corpus", "real-tagged"))
    os.makedirs(out_dir, exist_ok=True)
    manifest_path = os.path.join(out_dir, "manifest.jsonl")
    seen_shas = set()
    kept = 0
    if os.path.exists(manifest_path):
        for line in open(manifest_path):
            try:
                seen_shas.add(json.loads(line)["sha256"])
                kept += 1
            except Exception:
                pass
    urls = [u.strip() for u in open(args.urls) if u.strip().startswith("http")]
    urls = [u for u in urls if not u.lower().endswith((".html", ".htm"))]
    if args.max_attempts:
        urls = urls[: args.max_attempts]
    print(f"{len(urls)} urls, already kept {kept}", flush=True)

    def work(url: str):
        if kept >= args.target:
            return None
        data = fetch(url)
        if data is None:
            return None
        sha = hashlib.sha256(data).hexdigest()
        with lock:
            if sha in seen_shas:
                return None
        with tempfile.NamedTemporaryFile(suffix=".pdf", delete=False) as f:
            f.write(data)
            path = f.name
        try:
            verdict = verapdf(path)
            passes = verdict == "PASS"
            if args.admit == "pass" and not passes:
                return None
            ok, leaves = structure_ok(path)
            if not ok:
                return None
            with lock:
                if sha in seen_shas:
                    return None
                seen_shas.add(sha)
            dest = os.path.join(out_dir, sha[:16] + ".pdf")
            shutil.copyfile(path, dest)
            rec = {
                "sha256": sha,
                "file": os.path.basename(dest),
                "url": url,
                "licence": args.licence,
                "source": args.source,
                "bytes": len(data),
                "leaves": leaves,
                "ua1": passes,
            }
            with lock, open(manifest_path, "a") as mf:
                mf.write(json.dumps(rec) + "\n")
            return rec
        finally:
            if os.path.exists(path):
                os.unlink(path)

    with ThreadPoolExecutor(max_workers=args.workers) as ex:
        for rec in ex.map(work, urls):
            if rec:
                with lock:
                    kept += 1
                    n = kept
                print(f"KEEP {n}: {rec['file']} leaves={rec['leaves']} {rec['url'][:90]}", flush=True)
                if n >= args.target:
                    break
    print(f"done: {kept} kept in {out_dir}", flush=True)


if __name__ == "__main__":
    main()

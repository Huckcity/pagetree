#!/usr/bin/env python3
"""Rebuild bench/corpus/real-tagged and bench/corpus/real-ua1 from committed manifests.

Reads bench/manifests/real-tagged.jsonl and bench/manifests/real-ua1.jsonl, downloads every
missing PDF from its recorded URL, verifies SHA-256, and writes the runtime manifests inside
bench/corpus/real-*/manifest.jsonl. Idempotent: existing files with matching SHA-256 are kept.
"""
import argparse
import hashlib
import json
import os
import shutil
import sys
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
MANIFEST_DIR = os.path.join(ROOT, "bench", "manifests")
CORPUS_DIR = os.path.join(ROOT, "bench", "corpus")
TAGGED_MANIFEST = os.path.join(MANIFEST_DIR, "real-tagged.jsonl")
UA1_MANIFEST = os.path.join(MANIFEST_DIR, "real-ua1.jsonl")
TAGGED_DIR = os.path.join(CORPUS_DIR, "real-tagged")
UA1_DIR = os.path.join(CORPUS_DIR, "real-ua1")

UA = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/157 Safari/537.36"
MAX_BYTES = 50 * 1024 * 1024


def sha256_file(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def load_manifest(path: str) -> list[dict]:
    if not os.path.exists(path):
        return []
    recs = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line:
                recs.append(json.loads(line))
    return recs


def download(url: str, retries: int = 3) -> tuple[bytes | None, str]:
    last_err = ""
    for attempt in range(retries):
        try:
            req = urllib.request.Request(
                url,
                headers={"User-Agent": UA, "Accept": "application/pdf,*/*"},
            )
            with urllib.request.urlopen(req, timeout=60) as r:
                data = r.read(MAX_BYTES + 1)
            if len(data) > MAX_BYTES:
                return None, "exceeds max bytes"
            if not data.startswith(b"%PDF"):
                return None, "not a PDF"
            return data, ""
        except Exception as e:
            last_err = str(e)
            if attempt + 1 < retries:
                time.sleep(1.0 * (attempt + 1))
    return None, last_err


def fetch_one(rec: dict, dest_dir: str, fallback_dir: str | None = None) -> tuple[dict, str, str]:
    """Return (rec, status, detail) where status is 'cached' | 'downloaded' | 'copied' | 'mismatch' | 'failed'."""
    dest = os.path.join(dest_dir, rec["file"])
    want_sha = rec["sha256"]
    if os.path.isfile(dest) and sha256_file(dest) == want_sha:
        return rec, "cached", ""
    if fallback_dir:
        src = os.path.join(fallback_dir, rec["file"])
        if os.path.isfile(src) and sha256_file(src) == want_sha:
            shutil.copyfile(src, dest)
            return rec, "copied", ""
    data, err = download(rec["url"])
    if data is None:
        return rec, "failed", err
    got_sha = hashlib.sha256(data).hexdigest()
    if got_sha != want_sha:
        return rec, "mismatch", f"expected {want_sha[:12]} got {got_sha[:12]}"
    tmp = dest + ".part"
    with open(tmp, "wb") as f:
        f.write(data)
    os.replace(tmp, dest)
    return rec, "downloaded", ""


def sync_set(
    name: str,
    recs: list[dict],
    dest_dir: str,
    workers: int,
    fallback_dir: str | None = None,
) -> tuple[int, list[tuple[dict, str, str]]]:
    os.makedirs(dest_dir, exist_ok=True)
    counts = {"cached": 0, "downloaded": 0, "copied": 0, "mismatch": 0, "failed": 0}
    failures: list[tuple[dict, str, str]] = []
    present: list[dict] = []
    with ThreadPoolExecutor(max_workers=workers) as ex:
        futs = [ex.submit(fetch_one, r, dest_dir, fallback_dir) for r in recs]
        for i, fut in enumerate(futs, 1):
            rec, status, detail = fut.result()
            counts[status] += 1
            if status in ("cached", "downloaded", "copied"):
                present.append(rec)
            else:
                failures.append((rec, status, detail))
            if i % 25 == 0 or i == len(recs):
                print(
                    f"[{name}] {i}/{len(recs)} cached={counts['cached']} "
                    f"downloaded={counts['downloaded']} copied={counts['copied']} "
                    f"failed={counts['failed'] + counts['mismatch']}",
                    flush=True,
                )
    # Keep only files listed in the manifest so stale files cannot skew scores.
    wanted_files = {r["file"] for r in present}
    for fn in os.listdir(dest_dir):
        if fn.endswith(".pdf") and fn not in wanted_files:
            os.unlink(os.path.join(dest_dir, fn))
    with open(os.path.join(dest_dir, "manifest.jsonl"), "w", encoding="utf-8") as mf:
        for r in present:
            mf.write(json.dumps(r) + "\n")
    return len(present), failures


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--strict", action="store_true", help="exit non-zero if any URL fails or hash mismatches")
    args = ap.parse_args()

    tagged = load_manifest(TAGGED_MANIFEST)
    ua1 = load_manifest(UA1_MANIFEST)
    if not tagged and not ua1:
        print("no committed manifests in bench/manifests/", file=sys.stderr)
        sys.exit(1)

    t_ok, t_fail = sync_set("real-tagged", tagged, TAGGED_DIR, args.workers)
    u_ok, u_fail = sync_set("real-ua1", ua1, UA1_DIR, args.workers, fallback_dir=TAGGED_DIR)

    print(f"real-tagged: {t_ok}/{len(tagged)} ready; real-ua1: {u_ok}/{len(ua1)} ready", flush=True)
    for label, fails in (("real-tagged", t_fail), ("real-ua1", u_fail)):
        for rec, status, detail in fails:
            print(f"MISS [{label}] {rec['file']} ({status}: {detail}) {rec['url']}", file=sys.stderr)
    if args.strict and (t_fail or u_fail):
        sys.exit(1)


if __name__ == "__main__":
    main()

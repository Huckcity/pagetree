#!/usr/bin/env python3
"""Collect diverse real tagged publications across 5+ publisher categories.

Admits multi-page (>=2 pages) tagged PDFs (>=6 non-empty text leaves per pagetree-bench truth),
records SHA-256, URL, publisher/source and per-document licence, checks veraPDF UA-1 as
published, writes into bench/corpus/real-tagged/ (and real-ua1/ when ua1==True), and updates
committed bench/manifests/real-tagged.jsonl and real-ua1.jsonl.
"""
import argparse
import collections
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
VERA = os.path.join(ROOT, "bench", "tools", "verapdf", "verapdf")
BENCH = os.path.join(ROOT, "target", "release", "pagetree-bench")
TAGGED_DIR = os.path.join(ROOT, "bench", "corpus", "real-tagged")
UA1_DIR = os.path.join(ROOT, "bench", "corpus", "real-ua1")
TAGGED_MANIFEST = os.path.join(ROOT, "bench", "manifests", "real-tagged.jsonl")
UA1_MANIFEST = os.path.join(ROOT, "bench", "manifests", "real-ua1.jsonl")

UA = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/157 Safari/537.36"
MAX_BYTES = 18 * 1024 * 1024


def http_get(url: str, timeout: int = 30) -> bytes | None:
    try:
        req = urllib.request.Request(
            url, headers={"User-Agent": UA, "Accept": "application/pdf,text/html,application/json,*/*"}
        )
        with urllib.request.urlopen(req, timeout=timeout) as r:
            data = r.read(MAX_BYTES + 1)
        if len(data) > MAX_BYTES:
            return None
        return data
    except Exception:
        return None


def extract_page_pdfs(page_url: str) -> list[str]:
    raw = http_get(page_url, timeout=20)
    if not raw:
        return []
    text = raw.decode("utf-8", "ignore")
    found = set()
    for m in re.findall(r'https?://[^"\'\s<>()\\]+\.pdf', text, re.I):
        if "&quot;" not in m:
            found.add(m)
    for m in re.findall(r'["\'](/[^"\'\s<>()\\]+\.pdf)["\']', text, re.I):
        found.add(urllib.parse.urljoin(page_url, m))
    return sorted(found)


def discover_uk_gov(limit: int = 160) -> list[tuple[str, str]]:
    lic = "Open Government Licence v3.0 (OGL-UK-3.0)"
    out: list[tuple[str, str]] = []
    seen = set()
    doc_types = ["research", "corporate_report", "official_statistics", "guidance", "policy_paper"]
    for dt in doc_types:
        if len(out) >= limit:
            break
        raw = http_get(
            f"https://www.gov.uk/api/search.json?count=60&filter_content_store_document_type={dt}&order=-public_timestamp"
        )
        if not raw:
            continue
        try:
            items = json.loads(raw).get("results", [])
        except Exception:
            continue
        for res in items:
            if len(out) >= limit:
                break
            link = res.get("link", "")
            if not link:
                continue
            craw = http_get("https://www.gov.uk/api/content" + link, timeout=15)
            if not craw:
                continue
            txt = craw.decode("utf-8", "ignore")
            for u in re.findall(r'https://assets\.publishing\.service\.gov\.uk/[^"\'\\\s<>]+?\.pdf', txt, re.I):
                if u not in seen:
                    seen.add(u)
                    out.append((u, lic))
                    break  # 1 PDF per publication for broad departmental diversity
    return out


def discover_eu(limit: int = 140) -> list[tuple[str, str]]:
    out: list[tuple[str, str]] = []
    seen = set()
    # EBA publications (pages 0..8)
    eba_lic = "European Banking Authority publication (EU public document)"
    for page in range(8):
        if len(out) >= limit // 2:
            break
        for u in extract_page_pdfs(f"https://www.eba.europa.eu/publications-and-media/publications?page={page}"):
            if u not in seen and "eba.europa.eu" in u:
                seen.add(u)
                out.append((u, eba_lic))
    # ECB Economic Bulletins (recent first — reverse sorted so 2020-2026 come first)
    ecb_lic = "European Central Bank publication (reproduction permitted with source acknowledgement)"
    ecb_pdfs = sorted(
        extract_page_pdfs("https://www.ecb.europa.eu/pub/economic-bulletin/html/all_releases.en.html"),
        reverse=True,
    )
    for u in ecb_pdfs:
        if len(out) >= limit:
            break
        if u not in seen:
            seen.add(u)
            out.append((u, ecb_lic))
    return out


def discover_us_federal(limit: int = 140) -> list[tuple[str, str]]:
    lic = "US Government Work (17 U.S.C. 105; public domain)"
    out: list[tuple[str, str]] = []
    seen = set()
    # Federal Reserve annual reports (recent first)
    fed_pdfs = sorted(
        extract_page_pdfs("https://www.federalreserve.gov/publications/annual-report.htm"),
        reverse=True,
    )
    for u in fed_pdfs[:35]:
        if u not in seen:
            seen.add(u)
            out.append((u, lic))
    # IRS publications and forms/instructions (interleave so we get diverse publications + forms)
    irs_pubs = extract_page_pdfs("https://www.irs.gov/publications")
    irs_forms = extract_page_pdfs("https://www.irs.gov/forms-instructions")
    for u in irs_pubs + irs_forms:
        if len(out) >= limit:
            break
        if u not in seen and "irs.gov/pub/irs-pdf/" in u.lower():
            seen.add(u)
            out.append((u, lic))
    return out


def discover_universities(limit: int = 400) -> list[tuple[str, str]]:
    out: list[tuple[str, str]] = []
    seen = set()
    # 1. University institutional reports (U of Toronto, U of Glasgow, U of Sydney, ETH Zurich)
    inst_lic = "University public institutional report (benchmark-only, not redistributed)"
    inst_pages = [
        ("https://finance.utoronto.ca/reports/financial/", 15),
        ("https://www.gla.ac.uk/myglasgow/finance/financialstatements/", 10),
        ("https://www.sydney.edu.au/about-us/vision-and-values/annual-report.html", 8),
        ("https://ethz.ch/en/the-eth-zurich/portrait/information-material.html", 8),
    ]
    for page_url, cap in inst_pages:
        pdfs = sorted(extract_page_pdfs(page_url), reverse=True)
        n = 0
        for u in pdfs:
            if u not in seen and n < cap:
                seen.add(u)
                out.append((u, inst_lic))
                n += 1
    # 2. OpenAlex CC-BY university-hosted open-access PDFs
    edu_domains = (
        ".edu/",
        ".ac.uk/",
        "escholarship.org",
        "dspace.mit.edu",
        "dash.harvard.edu",
        "ora.ox.ac.uk",
        "repository.cam.ac.uk",
        "repositori.",
        "eprints.",
        "scholarworks",
        "pure.",
    )
    for page in range(1, 20):
        if len(out) >= limit:
            break
        raw = http_get(
            f"https://api.openalex.org/works?filter=is_oa:true,primary_location.license:cc-by,publication_year:>2019&per-page=100&page={page}&mailto=pagetree-bench@example.com",
            timeout=25,
        )
        if not raw:
            continue
        try:
            works = json.loads(raw).get("results", [])
        except Exception:
            continue
        for w in works:
            if len(out) >= limit:
                break
            for loc in w.get("locations", []):
                pu = loc.get("pdf_url") or ""
                if pu and pu not in seen and any(dom in pu.lower() for dom in edu_domains):
                    seen.add(pu)
                    lic = f"{(loc.get('license') or 'CC BY 4.0').upper()} (university open-access repository)"
                    out.append((pu, lic))
                    break
    return out


def discover_corporate(limit: int = 160) -> list[tuple[str, str]]:
    lic = "Corporate public annual/ESG report (benchmark-only, not redistributed)"
    sources = [
        ("BP", "https://www.bp.com/en/global/corporate/investors/results-reporting-and-presentations/annual-report.html", 12),
        ("AstraZeneca", "https://www.astrazeneca.com/investor-relations/annual-reports.html", 14),
        ("Novartis", "https://www.novartis.com/investors/financial-data/annual-results", 14),
        ("Roche", "https://www.roche.com/investors/reports", 18),
        ("Barclays", "https://home.barclays/investor-relations/reports-and-events/annual-reports/", 18),
        ("Lloyds", "https://www.lloydsbankinggroup.com/investors/financial-downloads.html", 18),
        ("NatWest", "https://investors.natwestgroup.com/reports-archive.aspx", 18),
        ("Nokia", "https://www.nokia.com/about-us/investors/results-reports/", 18),
        ("Aviva", "https://www.aviva.com/investors/reports/", 10),
        ("Volvo", "https://www.volvogroup.com/en/investors/reports-and-presentations.html", 10),
    ]
    out: list[tuple[str, str]] = []
    seen = set()
    for _name, url, cap in sources:
        pdfs = extract_page_pdfs(url)
        # Prefer recent years (2022-2026) and annual/report PDFs
        pdfs.sort(
            key=lambda u: (
                any(y in u for y in ("2026", "2025", "2024", "2023", "2022")),
                any(k in u.lower() for k in ("annual", "report", "esg", "sustainability", "financial")),
                u,
            ),
            reverse=True,
        )
        n = 0
        for u in pdfs:
            if u not in seen and n < cap and len(out) < limit:
                seen.add(u)
                out.append((u, lic))
                n += 1
    return out


def verapdf(path: str) -> str:
    try:
        p = subprocess.run(
            [VERA, "-f", "ua1", "--format", "text", path],
            capture_output=True,
            text=True,
            errors="replace",
            timeout=120,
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
    try:
        p = subprocess.run([BENCH, "truth", path], capture_output=True, text=True, errors="replace", timeout=30)
        if p.returncode != 0:
            return False, 0
        data = json.loads(p.stdout)
        leaves = [x for x in data.get("leaves", []) if x.get("text", "").strip()]
        pages = data.get("pages", 0)
        # Keep multi-page real documents with meaningful tags, skip giant >150-page books for speed
        return 2 <= pages <= 150 and len(leaves) >= 6, len(leaves)
    except Exception:
        return False, 0


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--target", type=int, default=35, help="target docs per publisher")
    ap.add_argument("--workers", type=int, default=6)
    ap.add_argument("--only", nargs="*", default=[])
    args = ap.parse_args()

    os.makedirs(TAGGED_DIR, exist_ok=True)
    os.makedirs(UA1_DIR, exist_ok=True)
    os.makedirs(os.path.dirname(TAGGED_MANIFEST), exist_ok=True)

    existing: list[dict] = []
    seen_shas: set[str] = set()
    by_source: collections.Counter = collections.Counter()
    if os.path.isfile(TAGGED_MANIFEST):
        for line in open(TAGGED_MANIFEST, encoding="utf-8"):
            line = line.strip()
            if not line:
                continue
            r = json.loads(line)
            existing.append(r)
            seen_shas.add(r["sha256"])
            by_source[r.get("source", "")] += 1

    print("Existing counts:", dict(by_source), flush=True)

    publishers = [
        ("uk-gov.uk", discover_uk_gov),
        ("eu-publications", discover_eu),
        ("us-federal", discover_us_federal),
        ("universities", discover_universities),
        ("corporate-reports", discover_corporate),
    ]
    if args.only:
        publishers = [p for p in publishers if p[0] in args.only]

    lock = threading.Lock()

    for pub, discover_fn in publishers:
        have = by_source[pub]
        if have >= args.target:
            print(f"[{pub}] already have {have} >= {args.target}, skipping", flush=True)
            continue
        print(f"\n=== Discovering {pub} (have {have}, target {args.target}) ===", flush=True)
        candidates = discover_fn()
        print(f"[{pub}] discovered {len(candidates)} candidate PDF URLs", flush=True)

        kept_pub = have
        stop = threading.Event()

        def try_one(item: tuple[str, str]):
            nonlocal kept_pub
            url, lic = item
            if stop.is_set():
                return None
            data = http_get(url, timeout=45)
            if not data or not data.startswith(b"%PDF"):
                return None
            sha = hashlib.sha256(data).hexdigest()
            with lock:
                if sha in seen_shas or stop.is_set():
                    return None
            with tempfile.NamedTemporaryFile(suffix=".pdf", delete=False) as tf:
                tf.write(data)
                tmp_path = tf.name
            try:
                ok, leaves = structure_ok(tmp_path)
                if not ok:
                    return None
                verdict = verapdf(tmp_path)
                passes = verdict == "PASS"
                with lock:
                    if sha in seen_shas or kept_pub >= args.target:
                        stop.set()
                        return None
                    seen_shas.add(sha)
                    kept_pub += 1
                    n = kept_pub
                    if kept_pub >= args.target:
                        stop.set()
                fname = sha[:16] + ".pdf"
                dest = os.path.join(TAGGED_DIR, fname)
                shutil.copyfile(tmp_path, dest)
                if passes:
                    shutil.copyfile(tmp_path, os.path.join(UA1_DIR, fname))
                rec = {
                    "sha256": sha,
                    "file": fname,
                    "url": url,
                    "licence": lic,
                    "source": pub,
                    "bytes": len(data),
                    "leaves": leaves,
                    "ua1": passes,
                }
                with lock:
                    existing.append(rec)
                    by_source[pub] += 1
                    with open(TAGGED_MANIFEST, "a", encoding="utf-8") as mf:
                        mf.write(json.dumps(rec) + "\n")
                    if passes:
                        with open(UA1_MANIFEST, "a", encoding="utf-8") as mf:
                            mf.write(json.dumps(rec) + "\n")
                print(
                    f"  KEEP [{pub}] {n}/{args.target}: {fname} leaves={leaves} ua1={passes} {url[:80]}",
                    flush=True,
                )
                return rec
            finally:
                if os.path.exists(tmp_path):
                    os.unlink(tmp_path)

        with ThreadPoolExecutor(max_workers=args.workers) as ex:
            list(ex.map(try_one, candidates))
        print(f"[{pub}] finished with {by_source[pub]} docs", flush=True)

    # Sync runtime manifests inside bench/corpus/
    shutil.copyfile(TAGGED_MANIFEST, os.path.join(TAGGED_DIR, "manifest.jsonl"))
    shutil.copyfile(UA1_MANIFEST, os.path.join(UA1_DIR, "manifest.jsonl"))
    print("\nFinal publisher counts:", dict(by_source), flush=True)


if __name__ == "__main__":
    main()

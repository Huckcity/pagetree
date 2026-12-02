#!/usr/bin/env python3
"""Discover PDF URLs on a site: sitemaps first, then PDF links on HTML pages.

Usage: bench/discover.py https://example.com [--max-pages 200] [--out urls.txt]
"""
import argparse
import gzip
import io
import re
import sys
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from xml.etree import ElementTree as ET

UA = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/157 Safari/537.36"
PDF_RE = re.compile(r'''["'(\s](https?://[^"'()<>\s]+?\.pdf(?:\?[^"'()<>\s]*)?)''', re.I)
REL_RE = re.compile(r'''["'](/[^"'()<>\s]+?\.pdf(?:\?[^"'()<>\s]*)?)["']''', re.I)


def get(url: str, timeout: int = 30) -> bytes | None:
    try:
        req = urllib.request.Request(url, headers={"User-Agent": UA})
        with urllib.request.urlopen(req, timeout=timeout) as r:
            data = r.read()
            if r.headers.get("Content-Encoding") == "gzip" or url.endswith(".gz"):
                data = gzip.decompress(data)
            return data
    except Exception:
        return None


def sitemap_urls(base: str) -> list[str]:
    found: list[str] = []
    queue = [base.rstrip("/") + "/sitemap.xml", base.rstrip("/") + "/sitemap_index.xml"]
    seen = set()
    while queue and len(seen) < 20:
        url = queue.pop(0)
        if url in seen:
            continue
        seen.add(url)
        data = get(url)
        if not data:
            continue
        try:
            root = ET.fromstring(data)
        except Exception:
            continue
        ns = {"s": "http://www.sitemaps.org/schemas/sitemap/0.9"}
        for loc in root.findall(".//s:loc", ns):
            u = (loc.text or "").strip()
            if not u:
                continue
            if u.endswith((".pdf", ".PDF")):
                found.append(u)
            elif u.endswith((".xml", ".xml.gz")):
                queue.append(u)
    return found


def page_pdfs(page: str) -> list[str]:
    data = get(page, 30)
    if not data:
        return []
    text = data.decode("utf-8", "ignore")
    out = []
    for m in PDF_RE.finditer(text):
        out.append(m.group(1))
    for m in REL_RE.finditer(text):
        out.append(urllib.parse.urljoin(page, m.group(1)))
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("base")
    ap.add_argument("--max-pages", type=int, default=200)
    ap.add_argument("--out", default="-")
    args = ap.parse_args()
    urls = set(sitemap_urls(args.base))
    if len(urls) < 20:
        # walk HTML pages listed in the sitemap and pull PDF links
        data = get(args.base.rstrip("/") + "/sitemap.xml")
        pages = []
        if data:
            try:
                root = ET.fromstring(data)
                ns = {"s": "http://www.sitemaps.org/schemas/sitemap/0.9"}
                pages = [(l.text or "").strip() for l in root.findall(".//s:loc", ns)]
            except Exception:
                pass
        pages = [p for p in pages if not p.endswith(".pdf")][: args.max_pages]
        with ThreadPoolExecutor(max_workers=8) as ex:
            for got in ex.map(page_pdfs, pages):
                urls.update(got)
    out = "\n".join(sorted(urls)) + "\n"
    if args.out == "-":
        sys.stdout.write(out)
    else:
        open(args.out, "w").write(out)
        print(f"{len(urls)} pdf urls -> {args.out}", file=sys.stderr)


if __name__ == "__main__":
    main()

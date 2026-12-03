#!/usr/bin/env python3
"""Build seed corpora for the five cargo-fuzz parser targets from bench/corpus.

The corpora themselves are gitignored (bench/corpus is fetched, never redistributed);
this script is the reproducible way to rebuild them:

    python3 fuzz/seed-corpus.py --corpus bench/corpus --out fuzz/corpus

Targets and what they are seeded with:

    fuzz_lexer_xref    whole small PDFs plus 128 KiB prefixes of larger ones
                       (lexer, object parser, xref, Document::load recovery paths)
    fuzz_forms         the same PDF set (forms repair + UA-1/UA-2 validation)
    fuzz_content       decoded page content streams
    fuzz_fonts_cmaps   embedded font programs (Type1/CFF/TrueType/OpenType) and CMaps
    fuzz_xmp           decoded XMP metadata streams and raw XMP packets
"""

from __future__ import annotations

import argparse
import hashlib
import sys
from pathlib import Path

from pypdf import PdfReader
from pypdf.generic import ArrayObject, DictionaryObject, IndirectObject, StreamObject

FONT_MAGIC = (b"\x00\x01\x00\x00", b"true", b"OTTO", b"ttcf")
CMAP_MARKERS = (b"begincodespacerange", b"beginbfchar", b"beginbfrange")
FONT_SUBTYPES = {"/Type1C", "/CIDFontType0C", "/OpenType"}
IMAGE_SUBTYPE = "/Image"
TARGETS = (
    "fuzz_lexer_xref",
    "fuzz_forms",
    "fuzz_content",
    "fuzz_fonts_cmaps",
    "fuzz_xmp",
)


def walk(root, limit: int = 20000):
    """Every object reachable from the trailer, with indirect references resolved."""
    seen: set[tuple[int, int] | int] = set()
    keep: list[object] = []  # keeps ids stable while the walk is in progress
    queue = [root]
    while queue and len(seen) < limit:
        obj = queue.pop()
        if isinstance(obj, IndirectObject):
            key: tuple[int, int] | int = (obj.idnum, obj.generation)
            if key in seen:
                continue
            seen.add(key)
            try:
                obj = obj.get_object()
            except Exception:
                continue
        else:
            ref = getattr(obj, "indirect_reference", None)
            key = (ref.idnum, ref.generation) if ref is not None else id(obj)
            if key in seen:
                continue
            seen.add(key)
        keep.append(obj)
        yield obj
        if isinstance(obj, DictionaryObject):
            queue.extend(obj.values())
        elif isinstance(obj, (ArrayObject, list)):
            queue.extend(obj)


def classify(stream: StreamObject, data: bytes) -> str | None:
    dtype = stream.get("/Type")
    subtype = stream.get("/Subtype")
    if subtype == IMAGE_SUBTYPE:
        return None
    if dtype == "/Metadata" or subtype == "/XML":
        return "fuzz_xmp"
    if subtype in FONT_SUBTYPES or "/Length1" in stream:
        return "fuzz_fonts_cmaps"
    if data.startswith(FONT_MAGIC) or any(m in data for m in CMAP_MARKERS):
        return "fuzz_fonts_cmaps"
    if dtype == "/XObject":
        return None
    return "fuzz_content"


class Seeder:
    def __init__(self, out: Path, max_seeds: int, max_bytes: int) -> None:
        self.out = out
        self.max_seeds = max_seeds
        self.max_bytes = max_bytes
        self.counts = dict.fromkeys(TARGETS, 0)
        self.digests: dict[str, set[str]] = {t: set() for t in TARGETS}
        for target in TARGETS:
            (out / target).mkdir(parents=True, exist_ok=True)

    def full(self, target: str) -> bool:
        return self.counts[target] >= self.max_seeds

    def add(self, target: str, data: bytes) -> None:
        if not data or len(data) > self.max_bytes or self.full(target):
            return
        digest = hashlib.sha256(data).hexdigest()[:16]
        if digest in self.digests[target]:
            return
        self.digests[target].add(digest)
        (self.out / target / digest).write_bytes(data)
        self.counts[target] += 1

    def seed_whole(self, path: Path) -> None:
        raw = path.read_bytes()
        data = raw if len(raw) <= self.max_bytes else raw[: self.max_bytes]
        self.add("fuzz_lexer_xref", data)
        self.add("fuzz_forms", data)

    def seed_streams(self, path: Path) -> None:
        try:
            reader = PdfReader(str(path), strict=False)
            trailer = reader.trailer
        except Exception:
            return
        for obj in walk(trailer):
            if not isinstance(obj, StreamObject):
                continue
            try:
                data = obj.get_data()
            except Exception:
                continue
            target = classify(obj, data)
            if target is not None:
                self.add(target, data)
            if data.lstrip().startswith(b"<?xpacket") or b"<x:xmpmeta" in data[:4096]:
                self.add("fuzz_xmp", data)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--corpus", default="bench/corpus", type=Path)
    ap.add_argument("--out", default="fuzz/corpus", type=Path)
    ap.add_argument("--max-seeds", type=int, default=1500)
    ap.add_argument("--max-bytes", type=int, default=131072)
    ap.add_argument("--max-files", type=int, default=4000)
    args = ap.parse_args()

    pdfs = sorted(args.corpus.rglob("*.pdf"), key=lambda p: p.stat().st_size)
    seeder = Seeder(args.out, args.max_seeds, args.max_bytes)

    # Pass 1: decoded streams, smallest files first, so the stream targets fill with
    # content/font/XMP material rather than being starved by the whole-file caps.
    for path in pdfs[: args.max_files]:
        if all(seeder.full(t) for t in ("fuzz_content", "fuzz_fonts_cmaps", "fuzz_xmp")):
            break
        try:
            seeder.seed_streams(path)
        except Exception as exc:  # a malformed corpus file must not stop seeding
            print(f"skip {path}: {exc}", file=sys.stderr)

    # Pass 2: whole files, spread across the size distribution so the parser sees both
    # the tiny malformed fixtures and the prefixes of real publisher documents.
    step = max(1, len(pdfs) // args.max_seeds)
    for path in pdfs[::step][: args.max_seeds]:
        if seeder.full("fuzz_lexer_xref") and seeder.full("fuzz_forms"):
            break
        try:
            seeder.seed_whole(path)
        except Exception as exc:
            print(f"skip {path}: {exc}", file=sys.stderr)

    for target in TARGETS:
        print(f"{target}: {seeder.counts[target]} seeds")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

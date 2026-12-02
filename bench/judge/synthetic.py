#!/usr/bin/env python3
"""Synthetic structure judge (J5): compare the source HTML's structure with the rebuilt PDF.

The HTML is the ground truth: h1-h6, p, li, th, td become roles; text is normalised. The actual
side is `pagetree-bench truth` on the rebuilt PDF.
"""
import json
import os
import re
import subprocess
import sys
from html.parser import HTMLParser

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))


class Source(HTMLParser):
    LEAF = {
        "h1": "H1",
        "h2": "H2",
        "h3": "H3",
        "h4": "H4",
        "h5": "H5",
        "h6": "H6",
        "p": "P",
        "li": "LI",
        "th": "TH",
        "td": "TD",
        "caption": "Caption",
    }

    def __init__(self) -> None:
        super().__init__()
        self.current: list[str] = []
        self.leaves: list[dict] = []
        self._buf = ""

    def handle_starttag(self, tag, attrs):
        if tag in self.LEAF:
            self.current.append(self.LEAF[tag])

    def handle_endtag(self, tag):
        if tag in self.LEAF and self.current:
            role = self.current.pop()
            text = self._buf
            self._buf = ""
            if text.strip():
                self.leaves.append({"role": role, "text": norm(text)})

    _buf = ""

    def handle_data(self, data):
        if self.current:
            self._buf += data


def norm(s: str) -> str:
    s = re.sub(r"^[\s•·*\-–—]+", "", s)
    s = re.sub(r"^\d+[.)]\s*", "", s)
    return " ".join(s.split())


def bench_bin() -> str:
    for rel in ("target/release/pagetree-bench", "target/debug/pagetree-bench"):
        p = os.path.join(ROOT, rel)
        if os.path.exists(p):
            return p
    raise SystemExit("pagetree-bench not built")


def truth(pdf: str) -> list[dict]:
    p = subprocess.run([bench_bin(), "truth", pdf], capture_output=True, text=True, timeout=180)
    data = json.loads(p.stdout)
    out = []
    for x in data["leaves"]:
        role = "LI" if x["role"] == "LBody" else x["role"]
        if role == "Lbl":
            continue
        out.append({"role": role, "text": norm(x["text"])})
    return out


def compare(a: list[dict], b: list[dict]) -> dict:
    from collections import Counter

    ca = Counter(x["role"] for x in a)
    cb = Counter(x["role"] for x in b)
    tp = sum(min(ca[r], cb[r]) for r in ca | cb)
    fp = sum(max(0, cb[r] - ca[r]) for r in ca | cb)
    fn = sum(max(0, ca[r] - cb[r]) for r in ca | cb)
    f1 = 0.0 if tp == 0 else 2 * tp / (2 * tp + fp + fn)
    ta = [x["text"] for x in a]
    tb = [x["text"] for x in b]
    used = [False] * len(tb)
    seq = []
    for t in ta:
        for i, u in enumerate(tb):
            if not used[i] and u == t:
                used[i] = True
                seq.append(i)
                break
    conc = disc = 0
    for i in range(len(seq)):
        for j in range(i + 1, len(seq)):
            if seq[i] < seq[j]:
                conc += 1
            elif seq[i] > seq[j]:
                disc += 1
    tau = 0.0 if conc + disc == 0 else (conc - disc) / (conc + disc)
    return {
        "role_f1": round(f1 * 10000) / 10000,
        "order_tau": round(tau * 10000) / 10000,
        "exact": ta == tb,
        "leaves_expected": len(ta),
        "leaves_actual": len(tb),
    }


def main() -> None:
    if len(sys.argv) < 3:
        print("usage: synthetic.py <source.html> <rebuilt.pdf>", file=sys.stderr)
        sys.exit(2)
    src = Source()
    src.feed(open(sys.argv[1], encoding="utf-8").read())
    print(json.dumps(compare(src.leaves, truth(sys.argv[2]))))


if __name__ == "__main__":
    main()

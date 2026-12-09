#!/usr/bin/env python3
"""Queries where the pairs of head words have the right first article and near3/32 does not, to pick an example from.

    python3 -I -B near_examples.py <work directory> <near tsv> <articles directory> <scale>

Prints, for each such query, the first article of near3/32 and the right first article of the
pairs, with their sentences that have two or more of A, B and C.
"""

import sys
from pathlib import Path

work, near_path, source, scale = (
    Path(sys.argv[1]),
    Path(sys.argv[2]),
    Path(sys.argv[3]),
    sys.argv[4],
)
articles = {}
for path in sorted(source.glob("*/*.txt")):
    title, _, text = path.read_text(encoding="utf-8").partition("\n")
    articles.setdefault(title, text.strip())
titles, texts = list(articles), list(articles.values())
near = {}
for line in near_path.read_text(encoding="utf-8").splitlines():
    query, s, way, wrong, first = line.split("\t")
    if way == "near3/32" and s == scale:
        near[query] = (wrong == "1", int(first))
for line in (
    (work / f"x{scale}" / "search.tsv").read_text(encoding="utf-8").splitlines()
):
    cells = line.split("\t")
    query, a, b, c = cells[:4]
    if cells[10] != "1" or not near[query][0]:
        continue
    print(f"## {query}")
    for label, number in (("near", near[query][1]), ("pairs", int(cells[5]))):
        print(f"- {label}: {number} {titles[number - 1]}")
        stem = c[:-1] if len(c) > 1 else c
        for sentence in texts[number - 1].replace("\n", "。").split("。"):
            if sum(key in sentence for key in (a, b, stem)) >= 2:
                print(f"    {sentence.strip()[:170]}")

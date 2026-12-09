#!/usr/bin/env python3
"""Compare, query by query, the dependency pairs of compound_search.py with a way of near_search.py.

    python3 -I -B paired.py <work directory> <near tsv> <way of near_search.py>

For the points 1, 2 and 4 times as large: the queries where only one of the two has a wrong
first article (the right article is one the query was made from), and the sign test.
"""

import sys
from math import comb
from pathlib import Path

work, near_path, way = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
near = {}
for line in near_path.read_text(encoding="utf-8").splitlines():
    query, scale, name, wrong = line.split("\t")[:4]
    if name == way:
        near[(query, scale)] = wrong == "1"
for scale in ("1", "2", "4"):
    for column, label in ((10, "head"), (11, "compound")):
        only_pairs = only_near = both = 0
        for line in (
            (work / f"x{scale}" / "search.tsv").read_text(encoding="utf-8").splitlines()
        ):
            cells = line.split("\t")
            pairs_wrong, near_wrong = cells[column] != "1", near[(cells[0], scale)]
            only_pairs += pairs_wrong and not near_wrong
            only_near += near_wrong and not pairs_wrong
            both += pairs_wrong and near_wrong
        total = only_pairs + only_near
        tail = (
            sum(comb(total, k) for k in range(min(only_pairs, only_near) + 1))
            / 2**total
        )
        print(
            f"x{scale} {label} against {way}: wrong only with the pairs {only_pairs}, only with {way} {only_near}, with both {both}; p = {min(1.0, 2 * tail):.2g}"
        )

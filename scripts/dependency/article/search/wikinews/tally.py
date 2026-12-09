#!/usr/bin/env python3
"""Count the judgements of a sheet of compound_search.py by the way of each article.

    python3 -I -B tally.py <sheet>.key <judged>

`<judged>` has one line for each query of the sheet: its number and x, y, b (both articles
say what the query says) or n (neither).
"""

import sys
from collections import Counter
from math import comb

ways = {}
with open(sys.argv[1], encoding="utf-8") as lines:
    for line in lines:
        number, _, x, y = line.rstrip("\n").split("\t")
        ways[number] = {"x": x, "y": y}
counts = Counter()
with open(sys.argv[2], encoding="utf-8") as lines:
    for line in lines:
        number, mark = line.split()
        counts[
            "only " + ways[number][mark]
            if mark in "xy"
            else {"b": "both", "n": "neither"}[mark]
        ] += 1
assert sum(counts.values()) == len(ways), (sum(counts.values()), len(ways))
only = sorted(count for key, count in counts.items() if key.startswith("only "))
tail = (
    sum(comb(sum(only), k) for k in range(only[0] + 1)) / 2 ** sum(only)
    if len(only) == 2
    else 0.0
)
print(dict(counts), f"sign test p = {min(1.0, 2 * tail):.2g}")

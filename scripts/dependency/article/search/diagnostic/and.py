#!/usr/bin/env python3
"""The diagnostic of reversed relations: what an AND search would do. A
query hits a document when every word of the query is in the document (the
words of Lindera, IPADIC). A search is right when the query hits the right
document only, reversed when it hits the reversed one only, and a tie
otherwise (both, or neither). When both hit, the scores of BM25 in the file
say which is higher.

    python -I -B and.py <scores/bm25.jsonl> <dictionary>
"""

import json
import sys
from collections import Counter

from lindera import TokenizerBuilder

tokenizer = TokenizerBuilder().set_dictionary(sys.argv[2]).build()
cache = {}


def words(text):
    if text not in cache:
        cache[text] = {token.surface for token in tokenizer.tokenize(text)}
    return cache[text]


counts = Counter()
with open(sys.argv[1], encoding="utf-8") as lines:
    for line in lines:
        row = json.loads(line)
        q = words(row["query"])
        pos, neg = q <= words(row["pos_text"]), q <= words(row["neg_text"])
        if pos and neg:
            hits = "both"
            result = (
                "right"
                if row["pos"] > row["neg"]
                else "reversed"
                if row["neg"] > row["pos"]
                else "tie"
            )
        else:
            hits = "right-only" if pos else "reversed-only" if neg else "neither"
            result = "right" if pos else "reversed" if neg else "tie"
        counts[(row["documents"], row["realization"], hits, result)] += 1
for key in sorted(counts):
    print(*key, counts[key])

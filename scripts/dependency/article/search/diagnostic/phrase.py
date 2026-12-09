#!/usr/bin/env python3
"""The diagnostic of reversed relations: what a phrase search would do. A
query hits a document when the words of the query are in the document in
the same order and next to each other (the words of Lindera, IPADIC). A
search is right when the query hits the right document only, reversed when
it hits the reversed one only, and a tie otherwise.

    python -I -B phrase.py <scores/bm25.jsonl> <dictionary>
"""

import json
import sys
from collections import Counter

from lindera import TokenizerBuilder

tokenizer = TokenizerBuilder().set_dictionary(sys.argv[2]).build()
cache = {}


def words(text):
    if text not in cache:
        cache[text] = [token.surface for token in tokenizer.tokenize(text)]
    return cache[text]


def hit(query, document):
    q, d = words(query), words(document)
    return any(d[i : i + len(q)] == q for i in range(len(d) - len(q) + 1))


counts = Counter()
with open(sys.argv[1], encoding="utf-8") as lines:
    for line in lines:
        row = json.loads(line)
        pos, neg = (
            hit(row["query"], row["pos_text"]),
            hit(row["query"], row["neg_text"]),
        )
        result = (
            "right" if pos and not neg else "reversed" if neg and not pos else "tie"
        )
        counts[(row["documents"], row["realization"], result)] += 1
for key in sorted(counts):
    print(*key, counts[key])

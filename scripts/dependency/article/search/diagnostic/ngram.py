#!/usr/bin/env python3
"""The overlap of character n-grams on the 300 groups of the diagnostic: right / tie / reversed.

    python3 -I -B ngram.py <scores directory> [<n, default 3>]

The way of long_overall.py, on the groups of lindera-sqlite's
examples/python/direction: a document scores the number of distinct n-grams
of characters of the query that it has, and a search is right when the
document of the direction of the query scores higher (a tie is wrong). The
texts are read from pairs-particle.jsonl of the scores directory (score.py
writes the query and the two documents into each line). Prints the counts on
the same wording (documents `document`) for the query in the order of the
document, in the other order, and both, and on the other wording
(`document_paraphrase`). The article gives the 3-grams: 99 %, 91 % and 95 %
on the same wording, and 774 reversed of 1,200 on the other wording.
"""

import json
import sys
from collections import Counter

directory = sys.argv[1]
n = int(sys.argv[2]) if len(sys.argv) > 2 else 3


def grams(text):
    return {text[i : i + n] for i in range(len(text) - n + 1)}


def sign(value):
    return 0 if value == 0 else (1 if value > 0 else -1)


counts = Counter()
with open(f"{directory}/pairs-particle.jsonl", encoding="utf-8") as lines:
    for line in lines:
        row = json.loads(line)
        query = grams(row["query"])
        value = sign(
            len(query & grams(row["pos_text"])) - len(query & grams(row["neg_text"]))
        )
        outcome = {1: "right", 0: "tie", -1: "reversed"}[value]
        counts[(row["documents"], row["realization"], outcome)] += 1
        counts[(row["documents"], "both", outcome)] += 1

print(f"character {n}-grams: right / tie / reversed")
for documents in ("document", "document_paraphrase"):
    for realization in ("query", "query_equivalent", "both"):
        right, tie, reversed_ = (
            counts[(documents, realization, outcome)]
            for outcome in ("right", "tie", "reversed")
        )
        total = right + tie + reversed_
        print(
            f"  {documents} {realization}: {right} / {tie} / {reversed_} of {total} ({right / total:.0%} right)"
        )

#!/usr/bin/env python3
"""The check with long sentences of the article: right / tie / reversed.

    python3 -I -B long_overall.py <scores directory>

For each kind of document and for each frame: the pairs with particles, the
character 2-grams and 3-grams (the number of distinct n-grams of the query
that a document has), the words (BM25), and the models, alone and with the
pairs or the 3-grams deciding first. Only the rows of `document` count.
"""

import json
import sys
from collections import Counter, defaultdict

directory = sys.argv[1]
KINDS = ("insertion", "subjects", "objects", "relative")


def load(method):
    rows = {}
    with open(f"{directory}/{method}.jsonl", encoding="utf-8") as lines:
        for line in lines:
            row = json.loads(line)
            if row["documents"] == "document":
                rows[(row["group"], row["realization"], row["direction"])] = row
    return rows


def sign(value):
    return 0 if abs(value) <= 1e-9 else (1 if value > 0 else -1)


def grams(text, n):
    return {text[i : i + n] for i in range(len(text) - n + 1)}


def ngram(row, n):
    query = grams(row["query"], n)
    return sign(
        len(query & grams(row["pos_text"], n)) - len(query & grams(row["neg_text"], n))
    )


pairs = load("pairs-particle")
answers = {
    "words (BM25)": {
        key: sign(row["pos"] - row["neg"]) for key, row in load("bm25").items()
    },
    "2-grams": {key: ngram(row, 2) for key, row in pairs.items()},
    "3-grams": {key: ngram(row, 3) for key, row in pairs.items()},
    "pairs": {key: sign(row["pos"] - row["neg"]) for key, row in pairs.items()},
}
for method in ("e5", "ruri", "ruri-plain", "reranker"):
    answers[method] = {
        key: sign(row["pos"] - row["neg"]) for key, row in load(method).items()
    }
for first in ("3-grams", "pairs"):
    for method in ("e5", "ruri-plain", "reranker"):
        answers[f"{first}, then {method}"] = {
            key: answers[first][key] or answers[method][key] for key in pairs
        }


def tally(keys, table):
    count = Counter(table[key] for key in keys)
    return f"{count[1]:4}/{count[0]:4}/{count[-1]:4}"


by_kind, by_frame = defaultdict(list), defaultdict(list)
for key, row in pairs.items():
    by_kind[row["relation"]].append(key)
    by_frame[row["pattern"]].append(key)
print("right / tie / reversed, of", len(pairs), "searches")
print(f"{'way':28}" + "".join(f"{kind:>17}" for kind in KINDS) + f"{'all':>17}")
for name, table in answers.items():
    print(
        f"{name:28}"
        + "".join(f"{tally(by_kind[kind], table):>17}" for kind in KINDS)
        + f"{tally(list(pairs), table):>17}"
    )
print()
print("by frame: pairs, 2-grams, 3-grams, reranker")
for frame, keys in by_frame.items():
    print(
        f"  {frame:14}"
        + "".join(
            f"{tally(keys, answers[name]):>17}"
            for name in ("pairs", "2-grams", "3-grams", "reranker")
        )
    )
lengths = [len(row["pos_text"]) for row in pairs.values()]
print("mean length of a document:", round(sum(lengths) / len(lengths), 1))

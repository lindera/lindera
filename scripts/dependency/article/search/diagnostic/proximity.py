#!/usr/bin/env python3
"""Baselines without a parser for the checks of the article, fixed before measuring.

    <venv>/bin/python -I -B proximity.py <groups.jsonl> <dictionary> <document kind>...

- particles: the number of distinct (word, particle that follows it) of the
  query that a document has, such as 犬+が and 猫+を. What a dependency pair
  with a particle holds, without its head.
- window +k: 1 when the words of the query occur in a document in the order
  of the query within len(query) + k words, 0 otherwise (k = 0 is a phrase
  search; `any` has no limit). Punctuation is not a word.
- nearest: minus the length, in words, of the shortest span of a document that
  has every word of the query but its particles and auxiliary verbs, in any
  order (a document without one of them scores below every span). What NEAR
  of FTS5 and a phrase with a slop look at. Added on 2026-12-04, fixed before
  it was measured.

A search is right when the document of the direction of the query scores
above the other, and a tie is wrong, as in score.py. For each kind of
documents and each relation: right / tie / reversed.
"""

import json
import sys
from collections import Counter, defaultdict
from itertools import pairwise

from lindera import TokenizerBuilder

groups_path, dictionary = sys.argv[1:3]
kinds = sys.argv[3:]
tokenizer = TokenizerBuilder().set_dictionary(dictionary).build()
cache = {}


def tokens(text):
    if text not in cache:
        cache[text] = [
            (t.surface, t.details[0])
            for t in tokenizer.tokenize(text)
            if t.details[0] != "記号"
        ]
    return cache[text]


def particles(text):
    words = tokens(text)
    return {
        (a[0], b[0]) for a, b in pairwise(words) if b[1] == "助詞" and a[1] != "助詞"
    }


def in_window(query, document, extra):
    """Whether the words of the query occur in order within len(query) + extra words."""
    q, d = [w for w, _ in tokens(query)], [w for w, _ in tokens(document)]
    limit = len(d) if extra is None else len(q) + extra
    for start in range(len(d)):
        if d[start] != q[0]:
            continue
        position, matched = start, 1
        while matched < len(q) and position + 1 < min(len(d), start + limit):
            position += 1
            if d[position] == q[matched]:
                matched += 1
        if matched == len(q):
            return 1
    return 0


def nearest(query, document):
    """Minus the length of the shortest span with every content word of the query."""
    wanted = {w for w, pos in tokens(query) if pos not in ("助詞", "助動詞")}
    words = [w for w, _ in tokens(document)]
    best = None
    for start in range(len(words)):
        seen = set()
        for end in range(start, len(words)):
            if words[end] in wanted:
                seen.add(words[end])
            if seen == wanted:
                best = end - start + 1 if best is None else min(best, end - start + 1)
                break
    return -(10**6) if best is None else -best


WAYS = {
    "nearest": nearest,
    "particles": lambda q, d: len(particles(q) & particles(d)),
    "window +0 (phrase)": lambda q, d: in_window(q, d, 0),
    "window +2": lambda q, d: in_window(q, d, 2),
    "window +5": lambda q, d: in_window(q, d, 5),
    "window any": lambda q, d: in_window(q, d, None),
}
with open(groups_path, encoding="utf-8") as lines:
    groups = [json.loads(line) for line in lines]
for kind in kinds:
    counts = defaultdict(Counter)
    for group in groups:
        for realization in ("query", "query_equivalent"):
            for direction, other in (("ab", "ba"), ("ba", "ab")):
                query = group[realization][direction]
                for name, way in WAYS.items():
                    difference = way(query, group[kind][direction]) - way(
                        query, group[kind][other]
                    )
                    sign = (difference > 0) - (difference < 0)
                    counts[(name, "all")][sign] += 1
                    counts[(name, realization)][sign] += 1
                    counts[(name, group["relation"])][sign] += 1
    columns = ["all", "query", "query_equivalent"] + sorted(
        {g["relation"] for g in groups}
    )
    print(f"{kind}: right / tie / reversed")
    print(f"{'way':20}" + "".join(f"{column:>18}" for column in columns))
    for name in WAYS:
        print(
            f"{name:20}"
            + "".join(
                f"{counts[(name, c)][1]:>8}/{counts[(name, c)][0]:>4}/{counts[(name, c)][-1]:>4}"
                for c in columns
            )
        )

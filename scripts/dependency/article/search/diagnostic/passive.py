#!/usr/bin/env python3
"""The diagnostic of reversed relations: dependency pairs with the passive voice normalized.

    python -I -B passive.py <groups.jsonl> <scores directory> <out directory> <dictionary> <model>

An experiment of 2026-12-04, outside Lindera: the pairs of the form
`word_particle` are built here from the tokens of `japanese_dependency`, and
checked against the output of `japanese_dependency_pair` on every text. Then
the particles of the dependents of a passive predicate are rewritten to those
of the active sentence, in the query and in the document alike:

- `passive`: a predicate with the suffix れる or られる, not after せる or させる.
  が and は become を; に and によって become が.
- `causative`: as `passive`, and for a predicate with せる or させる followed by
  れる or られる, が and は become に; に becomes が.

Writes `<out directory>/pairs-<variant>.jsonl` in the format of `score.py`,
and prints the right answers, ties and reversed answers on the same wording
and on the other wording, by pattern, and with another way deciding the ties.
"""

import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

from lindera import TokenizerBuilder

groups_path, scores, out, dictionary, model = sys.argv[1:6]
scores, out = Path(scores), Path(out)
with open(groups_path, encoding="utf-8") as lines:
    groups = [json.loads(line) for line in lines]

QUERIES = ("query", "query_equivalent")
DOCUMENTS = ("document", "document_paraphrase")
DIRECTIONS = ("ab", "ba")
PASSIVE = {"れる", "られる"}
CAUSATIVE = {"せる", "させる"}
DIRECT = {"が": "を", "は": "を", "に": "が", "によって": "が"}
CAUSED = {"が": "に", "は": "に", "に": "が"}

base = (
    TokenizerBuilder()
    .set_dictionary(dictionary)
    .append_token_filter("japanese_dependency", {"model": model})
)
parser = base.build()
filter_ = (
    TokenizerBuilder()
    .set_dictionary(dictionary)
    .append_token_filter("japanese_dependency", {"model": model})
    .append_token_filter("japanese_dependency_pair", {"form": "word_particle"})
    .build()
)


def lemma(token):
    value = token.details[6] if len(token.details) > 6 else "*"
    return token.surface if value == "*" else value


def bunsetsu(text):
    """The bunsetsu of a text: head lemma, particle, target, and the voice of its predicate."""
    table = {}
    for token in parser.tokenize(text):
        dep = token.dependency
        one = table.setdefault(
            (dep.sentence, dep.bunsetsu),
            {"head": None, "particle": None, "target": dep.head, "suffixes": []},
        )
        if dep.role in ("head", "head_function") and one["head"] is None:
            one["head"] = lemma(token)
        if dep.role in ("function", "head_function") and token.details[0] == "助詞":
            one["particle"] = token.surface
        if token.details[0] == "動詞" and token.details[1] == "接尾":
            one["suffixes"].append(lemma(token))
    for one in table.values():
        suffixes = one["suffixes"]
        passive = bool(suffixes) and suffixes[-1] in PASSIVE
        caused = any(s in CAUSATIVE for s in suffixes)
        one["voice"] = (
            "causative-passive"
            if passive and caused
            else "passive"
            if passive
            else "active"
        )
    return table


def pairs(text, variant):
    table = bunsetsu(text)
    result = set()
    for (sentence, _), one in table.items():
        if one["target"] is None or one["head"] is None or one["particle"] is None:
            continue
        target = table.get((sentence, one["target"]))
        if target is None or target["head"] is None:
            continue
        particle = one["particle"]
        if variant != "plain" and target["voice"] == "passive":
            particle = DIRECT.get(particle, particle)
        if variant == "causative" and target["voice"] == "causative-passive":
            particle = CAUSED.get(particle, particle)
        result.add(f"{one['head']}/{particle}>{target['head']}")
    return result


texts = sorted(
    {g[k][d] for g in groups for k in QUERIES + DOCUMENTS for d in DIRECTIONS}
)
mismatch = [
    t
    for t in texts
    if pairs(t, "plain") != {token.surface for token in filter_.tokenize(t)}
]
print(
    f"texts {len(texts)}; pairs built here that differ from the token filter: {len(mismatch)}"
)
for text in mismatch[:10]:
    print(
        "  ",
        text,
        sorted(pairs(text, "plain")),
        sorted(token.surface for token in filter_.tokenize(text)),
    )
voices = Counter(one["voice"] for t in texts for one in bunsetsu(t).values())
print("bunsetsu by voice:", dict(voices))


def rows(variant):
    for group in groups:
        for documents in DOCUMENTS:
            for realization in QUERIES:
                for direction in DIRECTIONS:
                    other = "ba" if direction == "ab" else "ab"
                    query = pairs(group[realization][direction], variant)
                    yield {
                        "group": group["id"],
                        "relation": group["relation"],
                        "pattern": group["pattern"],
                        "documents": documents,
                        "realization": realization,
                        "direction": direction,
                        "method": f"pairs-{variant}",
                        "pos": float(
                            len(query & pairs(group[documents][direction], variant))
                        ),
                        "neg": float(
                            len(query & pairs(group[documents][other], variant))
                        ),
                    }


def outcomes(path, lexical):
    table = {}
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            row = json.loads(line)
            difference = row["pos"] - row["neg"]
            value = (
                0
                if lexical and abs(difference) <= 1e-9
                else (difference > 0) - (difference < 0)
            )
            table[
                (row["group"], row["documents"], row["realization"], row["direction"])
            ] = (value, row["pattern"])
    return table


def count(table, documents):
    c = Counter(
        value
        for key, (value, _) in table.items()
        if documents is None or key[1] == documents
    )
    return c[1], c[0], c[-1]


out.mkdir(parents=True, exist_ok=True)
tables = {}
for variant in ("plain", "passive", "causative"):
    path = out / f"pairs-{variant}.jsonl"
    with open(path, "w", encoding="utf-8") as file:
        file.writelines(
            json.dumps(row, ensure_ascii=False) + "\n" for row in rows(variant)
        )
    tables[variant] = outcomes(path, True)

released = outcomes(scores / "pairs-particle.jsonl", True)
print("plain equals the released scores:", tables["plain"] == released)
print()
print(
    f"{'pairs':12s} {'same wording r/t/x':>22s} {'other wording r/t/x':>22s} {'all r/t/x':>22s}"
)
for variant, table in tables.items():
    print(
        f"{variant:12s} "
        + " ".join(
            f"{'/'.join(map(str, count(table, d))):>22s}"
            for d in ("document", "document_paraphrase", None)
        )
    )

print()
print(
    "with another way deciding the ties: right answers on the other wording and on all"
)
for name, lexical in (
    ("bm25", True),
    ("e5", False),
    ("ruri-plain", False),
    ("reranker", False),
):
    alone = outcomes(scores / f"{name}.jsonl", lexical)
    cells = [
        f"{name} alone {count(alone, 'document_paraphrase')[0]:4d} {count(alone, None)[0]:4d}"
    ]
    for variant, table in tables.items():
        merged = {
            key: (value if value != 0 else alone[key][0], pattern)
            for key, (value, pattern) in table.items()
        }
        cells.append(
            f"{variant} {count(merged, 'document_paraphrase')[0]:4d} {count(merged, None)[0]:4d}"
        )
    print("  " + " | ".join(cells))

print()
print("the other wording, by pattern: right/tie/reversed for plain, passive, causative")
by = {variant: defaultdict(Counter) for variant in tables}
for variant, table in tables.items():
    for key, (value, pattern) in table.items():
        if key[1] == "document_paraphrase":
            by[variant][pattern][value] += 1
for pattern in sorted(by["plain"]):
    cells = [
        f"{by[v][pattern][1]:3d}/{by[v][pattern][0]:3d}/{by[v][pattern][-1]:3d}"
        for v in tables
    ]
    changed = "*" if len(set(cells)) > 1 else " "
    print(f" {changed} {pattern:22s} " + "   ".join(cells))

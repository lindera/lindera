#!/usr/bin/env python3
"""The bunsetsu that end with と, against the answer (#1528).

IPADIC gives と the part of speech 並立助詞 whenever a noun follows it,
whatever it means, so the parser sees 友人と京都の (with a friend, to the
temples of Kyoto) as it sees 東京と京都の (Tokyo and Kyoto). This script
counts how the parsers do on the bunsetsu that end with と.

Usage:
    python3 -I -B to_bunsetsu.py count <answer> [<name>=<output>...]
    python3 -I -B to_bunsetsu.py compare <answer> <first output> <second output>
    python3 -I -B to_bunsetsu.py scores <answer> <output>
    python3 -I -B to_bunsetsu.py rewrite <lattice> <output>

A bunsetsu ends with と when its last morpheme that is not a symbol (記号)
has the surface と. The last bunsetsu of a sentence has no head and is left
out, as level 1 of `lindera dependency evaluate` leaves it out. The kinds:

    farther  と, and the head in the answer is not the next bunsetsu
    with     of these, a と of 並立助詞 with an arc D: 友人と of the issue
    next P   と, the head is the next bunsetsu, and the arc is P: a true
             coordination, 東京と of 東京と京都の
    all      every bunsetsu but the last of its sentence

count    The bunsetsu that end with と in the answer, by the part of speech
         of the と, by kind and by the letter of the arc; and for each
         output, how many of each kind it has right. An output parsed from
         the bunsetsu of the answer is compared head by head; one parsed from
         the morphemes end to end, as `evaluate` does: right when it has a
         bunsetsu with the morphemes of the one of the answer, whose head has
         the morphemes of the head in the answer.
compare  The two outputs paired on each kind: right in both, in the first
         only, in the second only, in neither, and the p-value of McNemar's
         exact test, as `evaluate --compare` gives it.
scores   For the bunsetsu that end with と and that the output attaches to
         the next bunsetsu: how many are right and wrong, by the score of the
         decision that attached them (the fourth field of a bunsetsu line).
rewrite  The lattice with every と of 並立助詞 written as a と of 格助詞
         (助詞,格助詞,一般), so that no feature tells the two apart.

An output and the answer must have the same morphemes in each sentence, by
their surfaces, or the script stops.
"""

import math
import sys
from collections import Counter

COORDINATING = "助詞,並立助詞,*,*,*,*,と,ト,ト"
CASE = "助詞,格助詞,一般,*,*,*,と,ト,ト"
KINDS = ("farther", "with", "next P", "all")
SCORE_BOUNDS = (0.25, 0.5, 0.75, 1.0, 1.5)


def parse(path):
    """The sentences of a lattice file: lists of bunsetsu, each a dict."""
    sentences, bunsetsu = [], []
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line == "EOS":
                sentences.append(bunsetsu)
                bunsetsu = []
            elif line.startswith("* "):
                fields = line.split(" ")
                head = fields[2]
                score = float(fields[4]) if len(fields) > 4 and fields[4] else None
                bunsetsu.append(
                    {
                        "head": int(head[:-1]),
                        "type": head[-1],
                        "score": score,
                        "morphemes": [],
                    }
                )
            elif line:
                surface, features = line.split("\t", 1)
                bunsetsu[-1]["morphemes"].append((surface, features.split(",")))
    return sentences


def spans(sentence):
    """The morphemes of each bunsetsu, as (start, end)."""
    out, start = [], 0
    for b in sentence:
        out.append((start, start + len(b["morphemes"])))
        start += len(b["morphemes"])
    return out


def surfaces(sentence):
    return [m[0] for b in sentence for m in b["morphemes"]]


def ending_to(b):
    """The part of speech of the と a bunsetsu ends with, or None."""
    for surface, features in reversed(b["morphemes"]):
        if features[0] == "記号":
            continue
        return ",".join(features[:2]) if surface == "と" else None
    return None


def classes(answer):
    """(sentence, bunsetsu) -> (kinds, part of speech, letter, where)."""
    out = {}
    for s, sentence in enumerate(answer):
        for i, b in enumerate(sentence[:-1]):
            kinds = {"all"}
            pos = ending_to(b)
            where = None
            if pos is not None:
                where = "next" if b["head"] == i + 1 else "farther"
                if where == "farther":
                    kinds.add("farther")
                    if pos == "助詞,並立助詞" and b["type"] == "D":
                        kinds.add("with")
                elif b["type"] == "P":
                    kinds.add("next P")
            out[(s, i)] = (kinds, pos, b["type"], where)
    return out


def rights(answer, output):
    """(sentence, bunsetsu) -> (right, index of its head in the output, score)."""
    if len(answer) != len(output):
        sys.exit(f"{len(answer)} sentences in the answer, {len(output)} in the output")
    result = {}
    for s, (a, o) in enumerate(zip(answer, output)):
        if surfaces(a) != surfaces(o):
            sys.exit(f"sentence {s + 1}: the morphemes differ")
        a_spans, o_spans = spans(a), spans(o)
        by_span = {span: j for j, span in enumerate(o_spans)}
        for i, b in enumerate(a[:-1]):
            j = by_span.get(a_spans[i])
            if j is None:
                result[(s, i)] = (False, None, None)
                continue
            head = o[j]["head"]
            right = head >= 0 and o_spans[head] == a_spans[b["head"]]
            result[(s, i)] = (right, j, o[j]["score"])
    return result


def mcnemar_exact(first_only, second_only):
    """The two-sided p-value of McNemar's exact test, as lindera-dependency's."""
    n = first_only + second_only
    if n == 0:
        return 1.0
    k = min(first_only, second_only)
    tail = sum(math.comb(n, i) for i in range(k + 1)) / 2**n
    return min(1.0, 2 * tail)


def count(argv):
    answer = parse(argv[0])
    c = classes(answer)
    ending = {key: v for key, v in c.items() if v[1] is not None}
    groups = Counter((v[3], v[1], v[2]) for v in ending.values())
    print(f"answer: {len(answer)} sentences, {len(ending)} bunsetsu ending with と")
    for (where, pos, letter), n in sorted(groups.items()):
        print(f"  {where} {pos} {letter}: {n}")
    for spec in argv[1:]:
        name, path = spec.split("=", 1)
        result = rights(answer, parse(path))
        parts = []
        for kind in KINDS:
            keys = [key for key, v in c.items() if kind in v[0]]
            right = sum(result[key][0] for key in keys)
            parts.append(f"{kind} {right}/{len(keys)}")
        print(f"{name}: " + ", ".join(parts))


def compare(argv):
    answer = parse(argv[0])
    c = classes(answer)
    first, second = rights(answer, parse(argv[1])), rights(answer, parse(argv[2]))
    for kind in KINDS:
        pairs = Counter(
            (first[key][0], second[key][0]) for key, v in c.items() if kind in v[0]
        )
        both, first_only = pairs[(True, True)], pairs[(True, False)]
        second_only, neither = pairs[(False, True)], pairs[(False, False)]
        print(
            f"{kind}: both {both} first only {first_only} second only {second_only}"
            f" neither {neither} p {mcnemar_exact(first_only, second_only):.4f}"
        )


def scores(argv):
    answer = parse(argv[0])
    output = parse(argv[1])
    c = classes(answer)
    result = rights(answer, output)
    buckets = Counter()
    for (s, i), (kinds, pos, letter, where) in c.items():
        if pos is None:
            continue
        right, j, score = result[(s, i)]
        if j is None or output[s][j]["head"] != j + 1 or score is None:
            continue
        # A score of 0 is that of a bunsetsu no decision attached: the last
        # but one of a sentence, attached to the last.
        if score == 0:
            label = "0, not decided"
        else:
            bound = next((b for b in SCORE_BOUNDS if score < b), None)
            label = (
                f"below {bound}" if bound is not None else f"{SCORE_BOUNDS[-1]} or more"
            )
        for group in ("every と", pos):
            buckets[(group, label, right)] += 1
    labels = (
        ["0, not decided"]
        + [f"below {b}" for b in SCORE_BOUNDS]
        + [f"{SCORE_BOUNDS[-1]} or more"]
    )
    print("と attached to the next bunsetsu, by score: right, wrong")
    for group in ("every と", "助詞,並立助詞"):
        print(f"  {group}")
        for label in labels:
            right, wrong = buckets[(group, label, True)], buckets[(group, label, False)]
            print(f"    {label}: {right}, {wrong}")


def rewrite(argv):
    source, target = argv
    changed = 0
    with (
        open(source, encoding="utf-8") as f,
        open(target, "w", encoding="utf-8") as out,
    ):
        for line in f:
            if line.rstrip("\n") == f"と\t{COORDINATING}":
                line = f"と\t{CASE}\n"
                changed += 1
            out.write(line)
    print(f"{target}: {changed} と of 並立助詞 written as 格助詞")


if __name__ == "__main__":
    commands = {
        "count": count,
        "compare": compare,
        "scores": scores,
        "rewrite": rewrite,
    }
    if len(sys.argv) < 3 or sys.argv[1] not in commands:
        sys.exit(__doc__)
    commands[sys.argv[1]](sys.argv[2:])

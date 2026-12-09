#!/usr/bin/env python3
"""How often the head of a bunsetsu is right, by the score the parser gives it.

    python3 -I -B score_bins.py <answer lattice> <output lattice> [<answer lattice> <output lattice>...]

The article's table of what the score of a bunsetsu says: for the bunsetsu of
the outputs but the last one of each sentence, the share whose head is right,
in five ranges of the score. The outputs are those of `lindera dependency
parse --input-layer morphemes` (parse_corpora.sh), on the morphemes of the
answer, so a bunsetsu of the output and one of the answer are the same when
they hold the same morphemes. A head is right when the bunsetsu is one of the
answer and its head holds the same morphemes as the head of the answer; a
bunsetsu that is not one of the answer has no right head. The article gives
the files of GSD dev and test and of PUD together (16,440 bunsetsu).
"""

import sys

RANGES = (
    ("above 1", lambda score: score > 1),
    ("above 0.5, up to 1", lambda score: 0.5 < score <= 1),
    ("above 0.25, up to 0.5", lambda score: 0.25 < score <= 0.5),
    ("above 0, up to 0.25", lambda score: 0 < score <= 0.25),
    ("exactly 0", lambda score: score == 0),
)


def sentences(path):
    """Each sentence of a lattice file: its bunsetsu, each (first morpheme, end, head, score)."""
    bunsetsu, morphemes = [], 0
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            line = line.rstrip("\n")
            if line == "EOS":
                if bunsetsu:
                    bunsetsu[-1][1] = morphemes
                yield [tuple(one) for one in bunsetsu]
                bunsetsu, morphemes = [], 0
            elif line.startswith("* "):
                fields = line.split(" ")
                if bunsetsu:
                    bunsetsu[-1][1] = morphemes
                score = float(fields[4]) if len(fields) > 4 else 0.0
                bunsetsu.append([morphemes, None, int(fields[2].rstrip("DPAI")), score])
            elif line:
                morphemes += 1


def span(sentence, index):
    return None if index < 0 else sentence[index][:2]


counts = {name: [0, 0] for name, _ in RANGES}
total = 0
files = sys.argv[1:]
if not files or len(files) % 2:
    sys.exit(__doc__)
for answer_path, output_path in zip(files[::2], files[1::2]):
    for answer, output in zip(
        sentences(answer_path), sentences(output_path), strict=True
    ):
        heads = {one[:2]: span(answer, one[2]) for one in answer}
        for one in output[:-1]:
            total += 1
            right = one[:2] in heads and heads[one[:2]] == span(output, one[2])
            for name, inside in RANGES:
                if inside(one[3]):
                    counts[name][0] += right
                    counts[name][1] += 1
print(f"bunsetsu but the last of each sentence: {total:,}")
for name, (right, seen) in counts.items():
    print(
        f"{name}: {right:,} of {seen:,} right ({right / seen:.0%})"
        if seen
        else f"{name}: none"
    )

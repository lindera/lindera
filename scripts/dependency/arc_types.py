#!/usr/bin/env python3
"""The letter of an arc, P against D: what the training data has, and how
well P could be told (#1527).

The parser gives every arc D. The conversion of UD Japanese-GSD gives P to
the arcs between conjuncts, which it makes from the relation conj of UD.
This script shows which coordinations those are, and estimates how well a
decision on an arc the parser has made could give P, before anything of it
is written in the crate.

Usage:
    python3 -I -B arc_types.py conllu <conllu>
    python3 -I -B arc_types.py kinds <answer>
    python3 -I -B arc_types.py estimate <train> <answer>=<output>...

conllu    In a file of UD Japanese: the words with the relation conj, and
          the relation of the word before each や that is a particle (ADP),
          which UD gives as nmod where the Kyoto corpus has a coordination.
kinds     For the bunsetsu of the answer but the last of each sentence: the
          arcs P, by whether their head is the next bunsetsu; the ends of
          their sources (the last morpheme that is not a symbol, by surface
          and the first two levels of its part of speech), each with how
          many of the bunsetsu with that end are P; and the same for the
          other coordinating particles (や, か, とか, やら).
estimate  Two ways to decide the letter of an arc source -> head:
            rule     P when the source ends with a と of 並立助詞;
            learned  logistic regression, trained on the arcs of <train>, on
                     the surface and the part of speech of the end of each
                     bunsetsu, the part of speech of its first morpheme, the
                     distance in three classes, a comma in the source, how
                     many levels of part of speech the first morphemes share,
                     and the pairs of the source's end with the others.
          For each answer, with its own heads and with the heads of the
          output (an arc P is right when its head is right and the answer
          has P): the precision, the recall and the F of P.

The outputs are those of the parser on the bunsetsu of the answer, such as
`<data>/parser/full/default/<file>.gold.lattice` of `parser_experiments.sh
final`. The training is deterministic: the same files give the same lines.
"""

import math
import random
import sys
from collections import Counter, defaultdict

COORDINATING = ("や", "か", "とか", "やら")


def conllu(argv):
    conj = 0
    before = Counter()
    words = []

    def sentence_end():
        for i, word in enumerate(words):
            if word[1] == "や" and word[3] == "ADP" and i > 0:
                before[words[i - 1][7]] += 1

    with open(argv[0], encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if not line:
                sentence_end()
                words = []
                continue
            if line.startswith("#"):
                continue
            fields = line.split("\t")
            if "-" in fields[0] or "." in fields[0]:
                continue
            words.append(fields)
            if fields[7] == "conj":
                conj += 1
    sentence_end()
    print(f"conj: {conj}")
    total = sum(before.values())
    for relation, n in before.most_common(3):
        print(f"before や: {relation} {n} of {total}")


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
                head = line.split(" ")[2]
                bunsetsu.append(
                    {"head": int(head[:-1]), "type": head[-1], "morphemes": []}
                )
            elif line:
                surface, features = line.split("\t", 1)
                bunsetsu[-1]["morphemes"].append((surface, features.split(",")))
    return sentences


def end_of(b):
    """The last morpheme that is not a symbol: its surface, and the first two
    levels of its part of speech."""
    for surface, features in reversed(b["morphemes"]):
        if features[0] != "記号":
            return surface, ",".join(features[:2])
    return "", "記号"


def arcs(sentence):
    """(source, head, letter) for every bunsetsu but the last."""
    for i, b in enumerate(sentence[:-1]):
        if b["head"] >= 0:
            yield i, b["head"], b["type"]


def kinds(argv):
    where = Counter()
    ends = Counter()
    ends_p = Counter()
    for sentence in parse(argv[0]):
        for i, j, letter in arcs(sentence):
            surface, pos = end_of(sentence[i])
            end = f"{surface} {pos}"
            ends[end] += 1
            if letter == "P":
                ends_p[end] += 1
                where["next" if j == i + 1 else "farther"] += 1
    print(
        f"P: {sum(ends_p.values())}, head next {where['next']}, farther {where['farther']}"
    )
    for end, n in ends_p.most_common():
        print(f"P end {end}: {n} of {ends[end]}")
    for particle in COORDINATING:
        end = f"{particle} 助詞,並立助詞"
        print(f"coordinating {end}: P {ends_p[end]} of {ends[end]}")


def features(sentence, i, j):
    s, t = sentence[i], sentence[j]
    s_end, s_end_pos = end_of(s)
    t_end, t_end_pos = end_of(t)
    s_levels = s["morphemes"][0][1][:4]
    t_levels = t["morphemes"][0][1][:4]
    distance = j - i
    dist = "1" if distance == 1 else ("2-5" if distance <= 5 else "6-")
    comma = any(m[0] == "、" for m in s["morphemes"])
    agree = sum(1 for a, b in zip(s_levels, t_levels) if a == b and a != "*")
    key = f"SE:{s_end}/{s_end_pos}"
    base = [
        key,
        f"SEP:{s_end_pos}",
        f"TE:{t_end}/{t_end_pos}",
        f"TEP:{t_end_pos}",
        f"SP:{','.join(s_levels[:2])}",
        f"TP:{','.join(t_levels[:2])}",
        f"D:{dist}",
        f"C:{comma}",
        f"AG:{agree}",
    ]
    return base + [f"{key}&{f}" for f in base[1:]]


def train(sentences, epochs=10, rate=0.1, l2=1e-4, seed=1):
    """Logistic regression by stochastic gradient descent, in a fixed order."""
    weights = defaultdict(float)
    data = [
        (features(s, i, j), 1.0 if letter == "P" else 0.0)
        for s in sentences
        for i, j, letter in arcs(s)
    ]
    random.Random(seed).shuffle(data)
    for _ in range(epochs):
        for f, y in data:
            z = weights["bias"] + sum(weights[x] for x in f)
            p = 1.0 / (1.0 + math.exp(-max(-30.0, min(30.0, z))))
            g = y - p
            weights["bias"] += rate * g
            for x in f:
                weights[x] += rate * (g - l2 * weights[x])
    return weights


def rule(sentence, i, j):
    return end_of(sentence[i]) == ("と", "助詞,並立助詞")


def learned(weights):
    def decide(sentence, i, j):
        z = weights["bias"] + sum(weights.get(x, 0.0) for x in features(sentence, i, j))
        return z > 0.0

    return decide


def score(answer, output, decide):
    """The arcs P right, those decided P, those of the answer."""
    right = decided = gold = 0
    for a, o in zip(answer, output):
        gold += sum(1 for _, _, letter in arcs(a) if letter == "P")
        for i, j, _ in arcs(o):
            if decide(o, i, j):
                decided += 1
                if a[i]["head"] == j and a[i]["type"] == "P":
                    right += 1
    return right, decided, gold


def line(name, right, decided, gold):
    p = right / decided if decided else 0.0
    r = right / gold if gold else 0.0
    f = 2 * p * r / (p + r) if p + r else 0.0
    return (
        f"{name}: precision {100 * p:.1f} ({right}/{decided})"
        f" recall {100 * r:.1f} ({right}/{gold}) F {100 * f:.1f}"
    )


def estimate(argv):
    ways = {"rule": rule, "learned": learned(train(parse(argv[0])))}
    for spec in argv[1:]:
        answer_path, output_path = spec.split("=", 1)
        answer, output = parse(answer_path), parse(output_path)
        if len(answer) != len(output):
            sys.exit(
                f"{output_path}: {len(output)} sentences, {len(answer)} in the answer"
            )
        name = answer_path.rsplit("/", 1)[-1]
        for way, decide in ways.items():
            print(
                line(
                    f"{name} {way}, heads of the answer", *score(answer, answer, decide)
                )
            )
            print(
                line(
                    f"{name} {way}, heads of the output", *score(answer, output, decide)
                )
            )


if __name__ == "__main__":
    commands = {"conllu": conllu, "kinds": kinds, "estimate": estimate}
    if len(sys.argv) < 3 or sys.argv[1] not in commands:
        sys.exit(__doc__)
    commands[sys.argv[1]](sys.argv[2:])

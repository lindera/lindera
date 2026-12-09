#!/usr/bin/env python3
"""How often the pairs of count_pairs.py have the right target, against the answers of a corpus.

    python3 -I -B pair_accuracy.py <dictionary> <model> <lattice file of the answers>...

A lattice file holds, per sentence, the bunsetsu of the answer and their
heads (the files that `lindera dependency convert` writes from UD
Japanese-GSD and UD Japanese-PUD: ../../convert_corpora.sh). Each sentence is parsed from its text, as
count_pairs.py does. A source is a bunsetsu of the parse with nouns and the
case particle (格助詞) が or を. For each source, three methods choose a target bunsetsu:

- parser: the head that Lindera gives,
- nearest verb: the first later bunsetsu of the sentence with a verb
  (no dependency parsing),
- next: the bunsetsu right after the source (no dependency parsing).

A target is right when the answer has a bunsetsu that ends where the source
ends, and its head ends where the target ends. A method gives a pair when
its target has a verb (count_pairs.py counts those). Prints, per file and
method, the pairs, the right ones, and the same split by whether the target
is the bunsetsu right after the source. Then, over the sources, how many
get a wrong pair from one of parser and nearest verb and not from the other,
with the two-sided exact binomial p of that split (a sign test), and of the
sources that get a wrong pair from nearest verb alone, those for which the
parser gives no pair (its target is not a bunsetsu with a verb).
"""

import sys
from collections import Counter
from math import comb

from lindera import TokenizerBuilder

dictionary, model = sys.argv[1:3]
tokenizer = (
    TokenizerBuilder()
    .set_dictionary(dictionary)
    .append_token_filter("japanese_dependency", {"model": model})
    .build()
)


def answers(path):
    """The sentences of a lattice file: lists of (text of the bunsetsu, head or -1)."""
    sentence = []
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            line = line.rstrip("\n")
            if line == "EOS":
                if sentence:
                    yield sentence
                sentence = []
            elif line.startswith("* "):
                sentence.append(["", int(line.split()[2].rstrip("DPAI"))])
            else:
                sentence[-1][0] += line.split("\t")[0]


def parse(text):
    """The bunsetsu of the parse of a text, in order: dictionaries with the end offset."""
    chunks, order, offset = {}, [], 0
    for token in tokenizer.tokenize(text):
        dep, pos = token.dependency, token.details[0]
        key = (dep.sentence, dep.bunsetsu)
        if key not in chunks:
            chunks[key] = {
                "key": key,
                "noun": "",
                "particle": None,
                "verb": False,
                "head": dep.head,
                "end": 0,
            }
            order.append(chunks[key])
        chunk = chunks[key]
        offset += len(token.surface)
        chunk["end"] = offset
        if pos == "名詞" and dep.role != "function":
            chunk["noun"] += token.surface
        if pos == "動詞":
            chunk["verb"] = True
        if dep.role == "function" and token.details[1] == "格助詞":
            chunk["particle"] = token.surface
    return chunks, order, offset


for path in sys.argv[3:]:
    count = Counter()
    sentences = skipped = 0
    for sentence in answers(path):
        sentences += 1
        text = "".join(part for part, _ in sentence)
        ends, end = [], 0
        for part, _ in sentence:
            end += len(part)
            ends.append(end)
        head_end = {
            ends[i]: (ends[head] if head >= 0 else None)
            for i, (_, head) in enumerate(sentence)
        }
        chunks, order, length = parse(text)
        if length != len(text):
            skipped += 1
            continue
        for position, chunk in enumerate(order):
            if not chunk["noun"] or chunk["particle"] not in ("が", "を"):
                continue
            count["sources"] += 1
            later = [c for c in order[position + 1 :] if c["key"][0] == chunk["key"][0]]
            targets = {
                "parser": chunks.get((chunk["key"][0], chunk["head"]))
                if chunk["head"] is not None
                else None,
                "nearest verb": next((c for c in later if c["verb"]), None),
                "next": later[0] if later else None,
            }
            wrong = set()
            for method, target in targets.items():
                if target is None or not target["verb"]:
                    continue
                near = "adjacent" if later and target is later[0] else "distant"
                right = (
                    chunk["end"] in head_end and head_end[chunk["end"]] == target["end"]
                )
                count[(method, "pairs")] += 1
                count[(method, near, "pairs")] += 1
                if right:
                    count[(method, "right")] += 1
                    count[(method, near, "right")] += 1
                else:
                    wrong.add(method)
            if "parser" in wrong and "nearest verb" not in wrong:
                count["only parser wrong"] += 1
            if "nearest verb" in wrong and "parser" not in wrong:
                count["only nearest verb wrong"] += 1
                parser = targets["parser"]
                if parser is None or not parser["verb"]:
                    count["only nearest verb wrong, no pair from the parser"] += 1
    print(
        f"{path.rsplit('/', 1)[-1]}: sentences {sentences}; skipped {skipped}; sources {count['sources']}"
    )
    for method in ("parser", "nearest verb", "next"):
        pairs, right = count[(method, "pairs")], count[(method, "right")]
        line = f"  {method}: pairs {pairs}; right {right} ({100 * right / pairs:.1f}%)"
        for near in ("adjacent", "distant"):
            p, r = count[(method, near, "pairs")], count[(method, near, "right")]
            line += f"; {near} {r}/{p}" + (f" ({100 * r / p:.1f}%)" if p else "")
        print(line)
    a, b = count["only parser wrong"], count["only nearest verb wrong"]
    tail = sum(comb(a + b, k) for k in range(min(a, b) + 1)) / 2 ** (a + b)
    print(
        f"  wrong pair from the parser alone {a}; from nearest verb alone {b}; p = {min(1.0, 2 * tail):.2g}"
    )
    print(
        f"  of those from nearest verb alone, the parser gives no pair {count['only nearest verb wrong, no pair from the parser']}"
    )

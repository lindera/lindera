#!/usr/bin/env python3
"""The sentences of UD Japanese-GSD that Lindera drops for crossing arcs, as
lindera-dependency/src/corpus/convert.rs converts them: the bunsetsu, the
head of each (with the UD relation of the word that gives it, and P for an
arc between conjuncts after coordination is put back) and the arcs that
cross.

    python3 -I -B crossing_sentences_converted.py <conllu>

The steps follow convert.rs: a word with BunsetuBILabel=B starts a bunsetsu;
the last word of a bunsetsu whose head is outside it gives its head;
coordination is put back as in the Kyoto corpus; two arcs to the right cross
when one starts inside the other and ends outside it.
"""

import sys


def sentences(path):
    words, sent_id, text = [], "", ""
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            line = line.rstrip("\n")
            if line.startswith("# sent_id = "):
                sent_id = line[12:]
            elif line.startswith("# text = "):
                text = line[9:]
            elif not line:
                if words:
                    yield sent_id, text, words
                words, sent_id, text = [], "", ""
            elif not line.startswith("#"):
                f = line.split("\t")
                if f[0].isdigit():
                    words.append((f[1], int(f[6]), f[7], "BunsetuBILabel=B" in f[9]))
    if words:
        yield sent_id, text, words


def restore_coordination(heads, conjunct):
    count = len(heads)
    conjuncts = [[] for _ in range(count)]
    for index in range(count):
        if conjunct[index] and heads[index] is not None:
            conjuncts[heads[index]].append(index)
    new_heads = list(heads)
    parallel = [False] * count
    seen = [False] * count
    stack = [
        (index, heads[index], False)
        for index in reversed(range(count))
        if not conjunct[index]
    ]
    while stack:
        index, target, is_parallel = stack.pop()
        if seen[index]:
            continue
        seen[index] = True
        chain = conjuncts[index]
        if not chain:
            new_heads[index] = target
            parallel[index] = is_parallel
            continue
        new_heads[index] = chain[0]
        parallel[index] = True
        for position, other in enumerate(chain):
            if position + 1 < len(chain):
                stack.append((other, chain[position + 1], True))
            else:
                stack.append((other, target, is_parallel))
    return new_heads, parallel


def convert(words):
    if not words[0][3]:
        return None
    bunsetsu_of, ranges = [], []
    for index, (_, _, _, starts) in enumerate(words):
        if starts:
            ranges.append([index, len(words)])
            if len(ranges) > 1:
                ranges[-2][1] = index
        bunsetsu_of.append(len(ranges) - 1)
    count = len(ranges)
    heads = [False] * count
    conjunct = [False] * count
    deprel = [""] * count
    for index, (_, head, rel, _) in enumerate(words):
        bunsetsu = bunsetsu_of[index]
        target = None if head == 0 else bunsetsu_of[head - 1]
        if target == bunsetsu:
            continue
        heads[bunsetsu] = target
        conjunct[bunsetsu] = target is not None and rel == "conj"
        deprel[bunsetsu] = rel
    if any(head is False for head in heads):
        return None
    new_heads, parallel = restore_coordination(heads, conjunct)
    surfaces = ["".join(w[0] for w in words[a:b]) for a, b in ranges]
    return surfaces, new_heads, parallel, deprel


def crossing(heads):
    count = len(heads)
    pairs = []
    for first, head in enumerate(heads):
        if head is None or head <= first:
            continue
        for second in range(first + 1, min(head, count)):
            inner = heads[second]
            if inner is not None and inner > head:
                pairs.append((first, second))
    return pairs


found = []
for sent_id, text, words in sentences(sys.argv[1]):
    result = convert(words)
    if result is None:
        continue
    surfaces, heads, parallel, deprel = result
    pairs = crossing(heads)
    if pairs:
        found.append(
            (len(surfaces), sent_id, text, surfaces, heads, parallel, deprel, pairs)
        )

print(f"sentences with crossing arcs: {len(found)}")
for _, sent_id, text, surfaces, heads, parallel, deprel, pairs in sorted(found):
    print(f"--- {sent_id} {text}")
    for index, surface in enumerate(surfaces):
        head = heads[index]
        target = surfaces[head] if head is not None else "(root)"
        mark = " P" if parallel[index] else ""
        print(f"  {index} {surface} -> {head} {target} [{deprel[index]}]{mark}")
    for first, second in pairs:
        print(
            f"  crossing: {surfaces[first]} -> {surfaces[heads[first]]}"
            f"  x  {surfaces[second]} -> {surfaces[heads[second]]}"
        )

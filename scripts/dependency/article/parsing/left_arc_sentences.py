#!/usr/bin/env python3
"""The sentences of a CoNLL-U file of UD Japanese-GSD in which a bunsetsu
depends on a bunsetsu to its left, shortest first.

    python3 -I -B left_arc_sentences.py <conllu> [<how many>]

The heads are those of the corpus, before coordination is put back in the
form of the Kyoto corpus: the corpus attaches the second conjunct to the
first, to its left. The article gives the count of the train file (482
sentences); after the conversion, `lindera dependency convert` reports 3
(scripts/dependency/convert_corpora.sh).
"""

import sys

path = sys.argv[1]
limit = int(sys.argv[2]) if len(sys.argv) > 2 else 5
found = []
words, text, sent = [], "", ""


def flush():
    if not words:
        return
    of, chunks = {}, []
    for number, form, head, misc in words:
        if "BunsetuBILabel=B" in misc or not chunks:
            chunks.append([])
        chunks[-1].append((number, form, head))
        of[number] = len(chunks) - 1
    heads = []
    for index, chunk in enumerate(chunks):
        out = [of[h] for _, _, h in chunk if h != 0 and of[h] != index]
        heads.append(out[0] if out else -1)
    left = [i for i, h in enumerate(heads) if 0 <= h < i]
    if left:
        found.append(
            (
                len(chunks),
                sent,
                text,
                ["".join(f for _, f, _ in c) for c in chunks],
                heads,
                left,
            )
        )


with open(path, encoding="utf-8") as lines:
    for line in lines:
        line = line.rstrip("\n")
        if line.startswith("# sent_id = "):
            sent = line[12:]
        elif line.startswith("# text = "):
            text = line[9:]
        elif not line:
            flush()
            words = []
        elif not line.startswith("#"):
            f = line.split("\t")
            if f[0].isdigit():
                words.append((int(f[0]), f[1], int(f[6]), f[9]))
flush()
print(f"sentences with a bunsetsu that depends to the left: {len(found)}")
for size, sent, text, surfaces, heads, left in sorted(found)[:limit]:
    print(f"--- {sent}: {text}")
    for i, (s, h) in enumerate(zip(surfaces, heads)):
        mark = "  <-- left" if i in left else ""
        print(f"  {i} {s} -> {surfaces[h] if h >= 0 else '(root)'}{mark}")

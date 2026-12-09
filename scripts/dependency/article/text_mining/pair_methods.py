#!/usr/bin/env python3
"""The pairs of count_pairs.py by two methods, one line per source, for comparing them.

    python3 -I -B pair_methods.py <dictionary> <model> < <text> > <tsv>

The text is a file of make_lines.py; methods_summary.py reads the tsv files.

A source is a bunsetsu with nouns and a particle: its last case particle
(格助詞), or without one its last particle that is not a conjunctive one
(接続助詞, as the が of 逮捕したが). Per source:
line number, sentence, bunsetsu, phrase, particle, then for the parser and
for the nearest later bunsetsu with a verb: the predicate (`-` when the
method gives no bunsetsu with a verb) and `A` when that bunsetsu is right
after the source, `D` when it is not.
"""

import sys

from lindera import TokenizerBuilder

tokenizer = (
    TokenizerBuilder()
    .set_dictionary(sys.argv[1])
    .append_token_filter("japanese_dependency", {"model": sys.argv[2]})
    .build()
)

for number, line in enumerate(sys.stdin):
    chunks, order = {}, []
    for token in tokenizer.tokenize(line.strip()):
        dep, pos, kind = token.dependency, token.details[0], token.details[1]
        base = token.details[6] if len(token.details) > 6 else "*"
        base = token.surface if base == "*" else base
        key = (dep.sentence, dep.bunsetsu)
        if key not in chunks:
            chunks[key] = {
                "key": key,
                "noun": "",
                "particle": None,
                "word": None,
                "verb": False,
                "passive": False,
                "head": dep.head,
                "case": False,
            }
            order.append(chunks[key])
        chunk = chunks[key]
        if pos == "名詞" and dep.role != "function":
            chunk["noun"] += token.surface
        if pos == "動詞":
            chunk["verb"] = True
        if dep.role in ("head", "head_function"):
            chunk["word"] = base
        elif dep.role == "function" and kind == "格助詞":
            chunk["particle"], chunk["case"] = token.surface, True
        elif (
            dep.role == "function"
            and pos == "助詞"
            and kind != "接続助詞"
            and not chunk["case"]
        ):
            chunk["particle"] = token.surface
        if pos == "動詞" and kind == "接尾":
            chunk["passive"] = base in ("れる", "られる")
    for position, chunk in enumerate(order):
        if not chunk["noun"] or chunk["particle"] is None:
            continue
        later = [c for c in order[position + 1 :] if c["key"][0] == chunk["key"][0]]
        fields = [
            str(number),
            str(chunk["key"][0]),
            str(chunk["key"][1]),
            chunk["noun"],
            chunk["particle"],
        ]
        for target in (
            chunks.get((chunk["key"][0], chunk["head"])),
            next((c for c in later if c["verb"]), None),
        ):
            if target is None or not target["verb"] or target["word"] is None:
                fields += ["-", "-"]
            else:
                fields += [
                    target["word"] + ("(される)" if target["passive"] else ""),
                    "A" if later and target is later[0] else "D",
                ]
        print("\t".join(fields))

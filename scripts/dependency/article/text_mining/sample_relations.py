#!/usr/bin/env python3
"""Print a random sample of the relations of who_did_what.py, each with its sentence.

    python3 -I -B sample_relations.py <dictionary> <model> <count> <seed> <text file>...

A relation is a bunsetsu with nouns and a particle that depends on a bunsetsu
with a verb, as in who_did_what.py, with any particle. The article read the
30 of the seed 1205 over the article files of the six categories; its
answers are in judged/sample30.txt.
"""

import random
import sys
from pathlib import Path

from lindera import TokenizerBuilder

dictionary, model, count, seed = (
    sys.argv[1],
    sys.argv[2],
    int(sys.argv[3]),
    int(sys.argv[4]),
)
files = sys.argv[5:]
tokenizer = (
    TokenizerBuilder()
    .set_dictionary(dictionary)
    .append_token_filter("japanese_dependency", {"model": model})
    .build()
)

found = []
for path in files:
    for number, line in enumerate(Path(path).read_text(encoding="utf-8").split("\n")):
        line = line.strip()
        if number == 0 or not line or line.startswith("="):
            continue
        table, text = {}, {}
        for token in tokenizer.tokenize(line):
            first = token.details[0]
            dep = token.dependency
            key = (dep.sentence, dep.bunsetsu)
            one = table.setdefault(
                key,
                {
                    "nouns": [],
                    "surface": "",
                    "particle": None,
                    "head": dep.head,
                    "verbal": False,
                },
            )
            one["surface"] += token.surface
            text[dep.sentence] = text.get(dep.sentence, "") + token.surface
            if first == "名詞" and dep.role != "function":
                one["nouns"].append(token.surface)
            if first == "動詞":
                one["verbal"] = True
            if dep.role == "function" and first == "助詞":
                one["particle"] = token.surface
        for (sentence, _), one in table.items():
            if one["head"] is None or one["particle"] is None or not one["nouns"]:
                continue
            head = table.get((sentence, one["head"]))
            if head is None or not head["verbal"]:
                continue
            found.append(
                (Path(path).name, one["surface"], head["surface"], text[sentence])
            )

print(f"relations {len(found)}")
for number, (name, source, target, sentence) in enumerate(
    random.Random(seed).sample(found, count), 1
):
    print(f"{number}\t{source} -> {target}\t{sentence}")

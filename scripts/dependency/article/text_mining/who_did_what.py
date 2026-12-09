#!/usr/bin/env python3
"""Count who did what to whom in a set of texts, from the dependencies of Lindera.

    python3 -I -B who_did_what.py <dictionary> <model> <out directory> <text file>... < <words>

Each text file is read line by line (lines of headings `== ... ==` and the
first line, the title, are left out): the article files of a category, for
the count of the sentences of the chapter on text mining and for
category_pairs.py. For each bunsetsu the program keeps the
nouns of its content part joined (`phrase`), the base form of its head
(`word`), its particle (its last case particle, 格助詞, or without one its last
particle that is not a conjunctive one, 接続助詞),
and whether it ends in the suffix れる or られる (`passive`).

Writes `relations.tsv` (one line per dependency with a particle: file,
phrase, particle, predicate) and prints the counts (the first line has the
sentences), then, for each word of the standard input, the phrases that
depend on it.
"""

import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

from lindera import TokenizerBuilder

dictionary, model, out = sys.argv[1:4]
files = sys.argv[4:]
out = Path(out)
out.mkdir(parents=True, exist_ok=True)

tokenizer = (
    TokenizerBuilder()
    .set_dictionary(dictionary)
    .append_token_filter("japanese_dependency", {"model": model})
    .build()
)


def base(token):
    if token.is_unknown:
        return token.surface
    value = token.details[6] if len(token.details) > 6 else "*"
    return token.surface if value == "*" else value


def analyze(text):
    """The bunsetsu of a text: (sentence, number) -> phrase, word, particle, passive, head."""
    table = {}
    for token in tokenizer.tokenize(text):
        first = token.details[0]
        second = token.details[1] if len(token.details) > 1 else ""
        dep = token.dependency
        one = table.setdefault(
            (dep.sentence, dep.bunsetsu),
            {
                "nouns": [],
                "word": None,
                "particle": None,
                "suffixes": [],
                "head": dep.head,
                "verbal": False,
                "case": False,
            },
        )
        if first == "名詞" and dep.role != "function":
            one["nouns"].append(token.surface)
        if first == "動詞" and second == "接尾":
            one["suffixes"].append(base(token))
        if first == "動詞":
            one["verbal"] = True
        if dep.role in ("head", "head_function"):
            one["word"] = base(token)
        elif dep.role == "function" and second == "格助詞":
            one["particle"], one["case"] = token.surface, True
        elif (
            dep.role == "function"
            and first == "助詞"
            and second != "接続助詞"
            and not one["case"]
        ):
            one["particle"] = token.surface
    return table


def predicate(one):
    passive = bool(one["suffixes"]) and one["suffixes"][-1] in ("れる", "られる")
    return one["word"] + ("(される)" if passive else "")


started = time.time()
lines = sentences = bunsetsu = 0
relations = []  # file, phrase, particle, predicate
triples = Counter()  # (subject, object, predicate)
for path in files:
    name = Path(path).name
    for number, line in enumerate(Path(path).read_text(encoding="utf-8").split("\n")):
        line = line.strip()
        if number == 0 or not line or line.startswith("="):
            continue
        lines += 1
        table = analyze(line)
        bunsetsu += len(table)
        sentences += len({key[0] for key in table})
        dependents = defaultdict(list)
        for (sentence, _), one in table.items():
            if one["head"] is None or one["particle"] is None or not one["nouns"]:
                continue
            head = table.get((sentence, one["head"]))
            if head is None or head["word"] is None or not head["verbal"]:
                continue
            phrase = "".join(one["nouns"])
            relations.append((name, phrase, one["particle"], predicate(head)))
            dependents[(sentence, one["head"])].append((phrase, one["particle"]))
        for key, items in dependents.items():
            subjects = [
                phrase for phrase, particle in items if particle in ("が", "は")
            ]
            objects = [phrase for phrase, particle in items if particle == "を"]
            for subject in subjects:
                for target in objects:
                    triples[(subject, target, predicate(table[key]))] += 1
elapsed = time.time() - started

with open(out / "relations.tsv", "w", encoding="utf-8") as file:
    file.writelines("\t".join(row) + "\n" for row in relations)

print(
    f"files {len(files)}; lines {lines}; sentences {sentences}; bunsetsu {bunsetsu}; "
    f"relations {len(relations)}; seconds {elapsed:.1f}"
)

by_predicate = defaultdict(lambda: defaultdict(Counter))
for _, phrase, particle, word in relations:
    by_predicate[word][particle][phrase] += 1

print("\npredicates with the most dependents marked が or は, and を")
count = Counter()
for word, particles in by_predicate.items():
    count[word] = (
        sum(particles["が"].values())
        + sum(particles["は"].values())
        + sum(particles["を"].values())
    )
for word, n in count.most_common(40):
    print(f"  {word}\t{n}")

for word in sys.stdin.read().split():
    particles = by_predicate.get(word)
    if particles is None:
        print(f"\n{word}: none")
        continue
    subjects = particles["が"] + particles["は"]
    print(
        f"\n{word}: が・は {sum(subjects.values())}, を {sum(particles['を'].values())}, に {sum(particles['に'].values())}"
    )
    print("  が・は: " + ", ".join(f"{p} {n}" for p, n in subjects.most_common(12)))
    print("  を: " + ", ".join(f"{p} {n}" for p, n in particles["を"].most_common(12)))
    print("  に: " + ", ".join(f"{p} {n}" for p, n in particles["に"].most_common(8)))

print("\ntriples (が・は, を, predicate) seen most often")
for (subject, target, word), n in triples.most_common(40):
    print(f"  {n}\t{subject} / {target} / {word}")
print(f"triples {sum(triples.values())}; distinct {len(triples)}")

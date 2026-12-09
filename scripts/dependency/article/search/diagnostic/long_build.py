#!/usr/bin/env python3
"""The groups of the check with long sentences of the article.

    <venv>/bin/python -I -B long_build.py <dictionary> <groups.jsonl>

The frames below were fixed before anything was measured. A query is a short
sentence, `a が b を V1 た`, and its other word order. The two documents of a
search are permutations of the same words; the right one states the relation
of the query. Four kinds of documents:

- insertion: one clause, with words between the subject, the object and the verb,
- subjects: two clauses, whose subjects are exchanged in the other document,
- objects: two clauses, whose objects are exchanged in the other document
  (the first frame keeps the object next to its verb),
- relative: a relative clause, whose head is exchanged with the subject of
  the main clause in the other document.

The groups have the fields of groups.jsonl, so that score.py reads them:
`document_paraphrase` repeats `document` and is not used.
"""

import json
import sys

# a, b, the stem of V1, c, d, the stem of V2: verbs of one conjugation
# (stem + た, stem + て, the stem alone before a comma).
ITEMS = (
    ("犬", "猫", "追いかけ", "子供", "鳥", "見つけ"),
    ("警官", "泥棒", "捕まえ", "記者", "少年", "助け"),
    ("先生", "生徒", "褒め", "親", "子供", "迎え"),
    ("医者", "患者", "助け", "家族", "老人", "支え"),
    ("猫", "ネズミ", "捕まえ", "犬", "ウサギ", "追いかけ"),
    ("兄", "弟", "責め", "父", "妹", "褒め"),
    ("社長", "部下", "褒め", "課長", "新人", "育て"),
    ("選手", "監督", "信じ", "記者", "観客", "見つめ"),
    ("母", "娘", "迎え", "父", "息子", "育て"),
    ("猿", "鳥", "追いかけ", "熊", "魚", "捕まえ"),
)

# kind, name, the document, and the exchange that makes the other document
# and the other query.
FRAMES = (
    ("insertion", "insertion-1", "{a}が、近くにいた{b}を、何度も{v1}た。", ("a", "b")),
    (
        "insertion",
        "insertion-2",
        "{a}が、その日の朝に、{b}を急いで{v1}た。",
        ("a", "b"),
    ),
    (
        "insertion",
        "insertion-3",
        "その日、{a}がいつもの場所で{b}を何度も{v1}た。",
        ("a", "b"),
    ),
    (
        "subjects",
        "subjects-1",
        "{a}が昨日{b}を{v1}、{c}が今日{d}を{v2}た。",
        ("a", "c"),
    ),
    (
        "subjects",
        "subjects-2",
        "{a}がまず{b}を{v1}て、そのあと{c}がすぐに{d}を{v2}た。",
        ("a", "c"),
    ),
    (
        "subjects",
        "subjects-3",
        "{a}が昨日{b}を{v1}たが、{c}は今日{d}を{v2}た。",
        ("a", "c"),
    ),
    ("objects", "objects-1", "{a}が昨日{b}を{v1}、{c}が今日{d}を{v2}た。", ("b", "d")),
    (
        "objects",
        "objects-2",
        "{a}が昨日{b}を何度も{v1}て、{c}が今日{d}を一度だけ{v2}た。",
        ("b", "d"),
    ),
    (
        "objects",
        "objects-3",
        "{a}が{b}を昨日{v1}たが、{c}は{d}を今日{v2}た。",
        ("b", "d"),
    ),
    ("relative", "relative-1", "昨日{b}を{v1}た{a}を、{c}が今日{v2}た。", ("a", "c")),
    (
        "relative",
        "relative-2",
        "{b}を何度も{v1}た{a}は、今日{c}に{v2}られた。",
        ("a", "c"),
    ),
    ("relative", "relative-3", "{c}が、{b}を{v1}た{a}を{v2}た。", ("a", "c")),
)
QUERY = "{a}が{b}を{v1}た"
QUERY_EQUIVALENT = "{b}を{a}が{v1}た"


def groups():
    for kind, name, document, (one, other) in FRAMES:
        for number, item in enumerate(ITEMS, 1):
            fields = dict(zip(("a", "b", "v1", "c", "d", "v2"), item, strict=True))
            exchanged = dict(fields, **{one: fields[other], other: fields[one]})
            both = {"ab": fields, "ba": exchanged}
            group = {
                "id": f"{name}-{number:02}",
                "relation": kind,
                "pattern": name,
                "a": fields["a"],
                "b": fields["b"],
            }
            for key, template in (
                ("query", QUERY),
                ("query_equivalent", QUERY_EQUIVALENT),
                ("document", document),
                ("document_paraphrase", document),
            ):
                group[key] = {
                    direction: template.format(**values)
                    for direction, values in both.items()
                }
            yield group


def main() -> None:
    from lindera import TokenizerBuilder

    dictionary, out = sys.argv[1:3]
    tokenizer = TokenizerBuilder().set_dictionary(dictionary).build()

    def words(text):
        return [token.surface for token in tokenizer.tokenize(text)]

    problems = 0
    made = list(groups())
    for group in made:
        for key in ("document",):
            if sorted(words(group[key]["ab"])) != sorted(words(group[key]["ba"])):
                problems += 1
                print(
                    "words differ:",
                    group["id"],
                    key,
                    words(group[key]["ab"]),
                    words(group[key]["ba"]),
                )
    for item in ITEMS:
        for noun in (item[0], item[1], item[3], item[4]):
            if words(noun) != [noun]:
                problems += 1
                print("not one word:", noun, words(noun))
    with open(out, "w", encoding="utf-8") as file:
        for group in made:
            file.write(json.dumps(group, ensure_ascii=False) + "\n")
    print(f"groups: {len(made)}, problems: {problems}")


main()

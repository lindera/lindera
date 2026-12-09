#!/usr/bin/env python3
"""Queries of the form 「A が B を C した」 from the articles of Wikinews, with A and B as compound nouns.

    python -I -B compound_queries.py <dictionary> <model> <articles directory> <out tsv> <sentences tsv>

sentence_queries_strict.py with one change: A and B are the nouns in a row that end at the last
noun of their bunsetsu, joined (土砂災害警戒情報), as the argument `compound` of
`japanese_dependency_pair` joins them, where that script takes the last noun alone (情報). The
conditions are the same, so each query here has a query of that script: the TSV has it, with
its A and B, in three more columns, to leave out the queries that a reader left out there.

The conditions, as that script states them:

As sentence_queries.py, with the conditions that leave out the queries a reader judged to make
no sense (`sentence_first_judged.md`: 「容疑が入院をする」, 「機構が価格をする」, 「辞任が大臣を務める」
and so on). A triple is taken only when all of these hold:

- the bunsetsu of A is nouns (with prefixes) and one particle, the case particle が or the
  topic particle は, and nothing else but a mark at its end: no では or には, no が that joins
  two clauses;
- the bunsetsu of B is nouns (with prefixes) and the case particle を, in the same way (the
  nouns of A or of B may be in one pair of brackets, as 「土砂災害警戒情報」を);
- A and B are the last word of their bunsetsu before the particle, and that word is a common
  noun, a proper noun or a noun that takes する (no suffix as 者, no number, no 場合 or 明らか),
  with a kana or a kanji in it (no piece of a model number as A);
- the bunsetsu of C begins with a verb other than する, なる, ある, いる and できる, or with a
  noun that takes する followed by する, and the rest is auxiliaries and particles with no
  negation (ない, ぬ, ん), no passive or causative (れる, られる, せる, させる);
- the bunsetsu of C has exactly one dependent that ends with が or は after a noun (では and
  には are not counted), and exactly one that ends with を (a second one would make the query
  say something the sentence does not).

The query of a triple is `AがBをCした` when C is a noun (表明) and `AがBをC` when it is a verb
(破る). Writes one line for each distinct triple to the first TSV: the query, A, B, C, and the
titles of the articles that have it, joined by ` | `; and to the second, the query and the
first sentence it was taken from, for a reader to judge whether the query says what the
sentence says.
"""

import re
import sys
from collections import defaultdict
from pathlib import Path

from lindera import TokenizerBuilder

NOUNS = ("一般", "固有名詞", "サ変接続")
LIGHT = ("する", "なる", "ある", "いる", "できる")
REFUSED = ("ない", "ぬ", "ん", "れる", "られる", "せる", "させる")
JAPANESE = re.compile("[぀-ヿ㐀-鿿]")

tokenizer = (
    TokenizerBuilder()
    .set_dictionary(sys.argv[1])
    .append_token_filter("japanese_dependency", {"model": sys.argv[2]})
    .build()
)


def body(tokens):
    """The tokens of a bunsetsu without the marks at its end."""
    end = len(tokens)
    while end and tokens[end - 1]["pos"] == "記号":
        end -= 1
    return tokens[:end]


def last_particle(tokens):
    """が, は or を when the bunsetsu ends with it as a case or topic particle (は after a noun)."""
    tokens = body(tokens)
    if not tokens or tokens[-1]["pos"] != "助詞":
        return None
    if tokens[-1]["surface"] == "は" and (
        len(tokens) < 2 or tokens[-2]["pos"] == "助詞"
    ):
        return None
    surface, kind = tokens[-1]["surface"], tokens[-1]["kind"]
    if (surface, kind) in (("が", "格助詞"), ("は", "係助詞"), ("を", "格助詞")):
        return surface
    return None


def argument(tokens):
    """(the last noun, every noun and prefix joined) of a bunsetsu that is nouns and one particle, or None."""
    words = body(tokens)[:-1]
    if (
        len(words) > 2
        and words[0]["kind"] == "括弧開"
        and words[-1]["kind"] == "括弧閉"
    ):
        words = words[1:-1]
    if not words or any(token["pos"] not in ("名詞", "接頭詞") for token in words):
        return None
    noun = words[-1]
    if (
        noun["pos"] != "名詞"
        or noun["kind"] not in NOUNS
        or not JAPANESE.search(noun["surface"])
    ):
        return None
    # The compound as `japanese_dependency_pair` makes it: the nouns in a row that end at the
    # last noun, each with a letter or a digit (IPADIC tags an unknown symbol as a noun).
    run = []
    for token in reversed(words):
        if token["pos"] != "名詞" or not any(ch.isalnum() for ch in token["surface"]):
            break
        run.append(token["surface"])
    return noun["surface"], "".join(reversed(run))


def predicate(tokens):
    """(C, whether C is a noun) of a bunsetsu that is a verb, or a noun and する, or None."""
    tokens = body(tokens)
    if not tokens:
        return None
    first = tokens[0]
    if (
        first["pos"] == "動詞"
        and first["kind"] == "自立"
        and first["base"] not in LIGHT
    ):
        word, noun, rest = first["base"], False, tokens[1:]
    elif (
        first["pos"] == "名詞"
        and first["kind"] == "サ変接続"
        and len(tokens) > 1
        and tokens[1]["pos"] == "動詞"
        and tokens[1]["base"] == "する"
    ):
        word, noun, rest = first["surface"], True, tokens[2:]
    else:
        return None
    for token in rest:
        if token["base"] in REFUSED:
            return None
        if token["pos"] not in ("助動詞", "助詞") and not (
            token["pos"] == "動詞" and token["kind"] == "非自立"
        ):
            return None
    return word, noun


found = defaultdict(list)
first_sentence = {}
noun_verbs = set()
seen = set()
for path in sorted(Path(sys.argv[3]).glob("*/*.txt")):
    lines = path.read_text(encoding="utf-8").split("\n")
    if lines[0] in seen:
        continue
    seen.add(lines[0])
    for line in lines[1:]:
        chunks, texts = {}, defaultdict(str)
        for token in tokenizer.tokenize(line.strip()):
            dep = token.dependency
            base = token.details[6] if len(token.details) > 6 else "*"
            chunk = chunks.setdefault(
                (dep.sentence, dep.bunsetsu), {"tokens": [], "head": dep.head}
            )
            chunk["tokens"].append(
                {
                    "surface": token.surface,
                    "base": token.surface if base == "*" else base,
                    "pos": token.details[0],
                    "kind": token.details[1],
                }
            )
            texts[dep.sentence] += token.surface
        dependents = defaultdict(lambda: {"s": [], "o": []})
        for (sentence, _), chunk in chunks.items():
            particle = last_particle(chunk["tokens"])
            if particle and (sentence, chunk["head"]) in chunks:
                dependents[(sentence, chunk["head"])][
                    "o" if particle == "を" else "s"
                ].append(chunk["tokens"])
        for key, roles in dependents.items():
            if len(roles["s"]) != 1 or len(roles["o"]) != 1:
                continue
            verb = predicate(chunks[key]["tokens"])
            subject, target = argument(roles["s"][0]), argument(roles["o"][0])
            if not verb or not subject or not target:
                continue
            if verb[1]:
                noun_verbs.add(verb[0])
            triple = (subject[1], target[1], verb[0], subject[0], target[0])
            first_sentence.setdefault(triple, texts[key[0]])
            if lines[0] not in found[triple]:
                found[triple].append(lines[0])
with (
    open(sys.argv[4], "w", encoding="utf-8") as file,
    open(sys.argv[5], "w", encoding="utf-8") as sheet,
):
    for (subject, target, verb, head_subject, head_target), titles in sorted(
        found.items()
    ):
        ending = "した" if verb in noun_verbs else ""
        query = f"{subject}が{target}を{verb}{ending}"
        of_heads = f"{head_subject}が{head_target}を{verb}{ending}"
        file.write(
            "\t".join(
                (
                    query,
                    subject,
                    target,
                    verb,
                    " | ".join(titles),
                    of_heads,
                    head_subject,
                    head_target,
                )
            )
            + "\n"
        )
        sheet.write(
            f"{query}\t{first_sentence[(subject, target, verb, head_subject, head_target)]}\n"
        )
compound = sum(key[0] != key[3] or key[1] != key[4] for key in found)
print(
    f"articles {len(seen)}; distinct triples {len(found)}; with a compound {compound}; of distinct head triples {len({(k[3], k[4], k[2]) for k in found})}"
)

#!/usr/bin/env python3
"""Search the articles of Wikinews with sentences whose nouns are compounds, with and without compound pairs.

    /usr/bin/python3 -I -B compound_search.py <extension> <lindera-sqlite checkout> <lindera binary> \
        <dictionary> <model> <articles directory> <queries tsv> <left out> <out directory> [<scale>]

The queries are those of compound_queries.py (県が土砂災害警戒情報を発令した), without the ones
whose query of last nouns (県が情報を発令した) a reader left out (`<left out>`, left_out.txt,
one query a line). The `<lindera binary>` is the released command (7.4.0 has the argument
`compound` of `japanese_dependency_pair`); the extension (lindera-sqlite, as setup_search.sh
builds it) gives the words alone.

The ways to order the articles that have a word of the query:

- words: `-bm25()` of the words of the query joined by OR (FTS5);
- head: 1 more for each pair of the query that the article has, and 0.05 more for each pair
  with the particle, the pairs made of head words (`compound: none`), in the articles and in
  the query;
- compound: the same with `compound: dependent` in the articles and in the query;
- sent3: 2 more when one sentence of the article has the tokens of A, B and C, with no
  dependency analysis;
- compound+sent3: the points of both.

The pairs are those the binary gives for each line of an article (and for the query), so an
article has a pair when one of its lines has it. `<scale>` multiplies the points.

Two judgements: the right articles of a query are those it was made from, or those with a
sentence that has A, B and C (a verb without its last character) as strings. The second is
close to what `sent3` looks for, so the sheets are for a reader: for the queries whose first
article differs between two ways, the two articles (x and y, in an order that does not tell
the way) with their sentences that have two or more of A, B and C; `<sheet>.key` has the ways.

Writes to the directory search.tsv (one line for each query: the query, A, B, C, the first
article and the place of the right ones by each way and judgement), the two sheets, and
prints the counts.
"""

import hashlib
import sqlite3
import subprocess
import sys
from math import comb
from pathlib import Path

extension, checkout, binary = sys.argv[1], Path(sys.argv[2]), sys.argv[3]
dictionary, model, source = sys.argv[4], sys.argv[5], Path(sys.argv[6])
queries_path, left_out_path, out = (
    Path(sys.argv[7]),
    Path(sys.argv[8]),
    Path(sys.argv[9]),
)
SCALE = float(sys.argv[10]) if len(sys.argv) > 10 else 1.0
WAYS = ("words", "head", "compound", "sent3", "compound+sent3")
WEIGHTS = {"word": 1.0 * SCALE, "word_particle": 0.05 * SCALE}
out.mkdir(parents=True, exist_ok=True)

LEFT_OUT = set(left_out_path.read_text(encoding="utf-8").split())

articles = {}
for path in sorted(source.glob("*/*.txt")):
    title, _, text = path.read_text(encoding="utf-8").partition("\n")
    articles.setdefault(title, text.strip())
titles = list(articles)
texts = [articles[title] for title in titles]
numbers = {title: number for number, title in enumerate(titles, 1)}


def cut(text):
    """The sentences of a text."""
    return [
        sentence.strip()
        for sentence in text.replace("\n", "。").split("。")
        if sentence.strip()
    ]


def pairs_of(lines, form, compound):
    """The pairs the binary gives for each line: a list of sets."""
    arguments = f'{{"form":"{form}","compound":"{compound}"}}'
    result = subprocess.run(
        [
            binary,
            "tokenize",
            "--dict",
            dictionary,
            "--output",
            "wakati",
            "--token-filter",
            f'japanese_dependency:{{"model":"{model}"}}',
            "--token-filter",
            f"japanese_dependency_pair:{arguments}",
        ],
        input="".join(line + "\n" for line in lines),
        capture_output=True,
        text=True,
        check=True,
    )
    given = result.stdout.split("\n")
    if given and given[-1] == "":
        given.pop()
    assert len(given) == len(lines), (len(given), len(lines))
    return [set(line.split()) for line in given]


# The lines of the articles, and the article of each.
lines, of_line = [], []
for number, text in enumerate(texts, 1):
    for line in text.split("\n"):
        if line.strip():
            lines.append(line.strip())
            of_line.append(number)

rows = []
for line in queries_path.read_text(encoding="utf-8").splitlines():
    query, subject, target, verb, sources, of_heads, _, _ = line.split("\t")
    if of_heads in LEFT_OUT:
        continue
    rows.append(
        {
            "query": query,
            "a": subject,
            "b": target,
            "c": verb,
            "sources": sources,
            "heads": of_heads,
        }
    )

article_pairs, query_pairs = {}, {}
for compound in ("none", "dependent"):
    for form in ("word", "word_particle"):
        by_article = {}
        for number, pairs in zip(of_line, pairs_of(lines, form, compound)):
            by_article.setdefault(number, set()).update(pairs)
        article_pairs[(compound, form)] = by_article
        query_pairs[(compound, form)] = pairs_of(
            [row["query"] for row in rows], form, compound
        )

connection = sqlite3.connect(":memory:")
connection.enable_load_extension(True)
connection.load_extension(
    str(Path(extension).resolve()), entrypoint="lindera_fts5_tokenizer_init"
)
connection.enable_load_extension(False)
tokenize = f"\"lindera_tokenizer config '{checkout / 'examples' / 'ipadic.yml'}'\""
connection.executescript(
    f"""
    CREATE VIRTUAL TABLE words USING fts5(text, tokenize = {tokenize});
    CREATE VIRTUAL TABLE sentences USING fts5(text, tokenize = {tokenize});
    CREATE VIRTUAL TABLE query_words USING fts5(text, tokenize = {tokenize});
    CREATE VIRTUAL TABLE query_words_vocabulary USING fts5vocab(query_words, row);
    """
)
of_sentence = {}
for number, text in enumerate(texts, 1):
    connection.execute("INSERT INTO words (rowid, text) VALUES (?, ?)", (number, text))
    for sentence in cut(text):
        cursor = connection.execute(
            "INSERT INTO sentences (text) VALUES (?)", (sentence,)
        )
        of_sentence[cursor.lastrowid] = number
connection.commit()


def analyze(text):
    """The tokens that the index of the words makes of a text."""
    connection.execute("DELETE FROM query_words")
    connection.execute("INSERT INTO query_words (text) VALUES (?)", (text,))
    return [
        term
        for (term,) in connection.execute(
            "SELECT term FROM query_words_vocabulary ORDER BY term"
        )
    ]


def quoted(term):
    return '"' + term.replace('"', '""') + '"'


def ordered(scores):
    """The articles by their scores, best first, the lower number first among equals."""
    return sorted(scores, key=lambda name: (-scores[name], name))


def stem(verb):
    """A verb without its last character, to find its inflected forms as a string."""
    return verb[:-1] if len(verb) > 1 and verb[-1] in "うくぐすつぬぶむるい" else verb


def with_sentence(keys):
    """The articles with a sentence that has all of `keys` as strings."""
    return {
        number
        for number, text in enumerate(texts, 1)
        if all(key in text for key in keys)
        and any(all(key in sentence for key in keys) for sentence in cut(text))
    }


def in_one_sentence(tokens):
    """The articles with a sentence that has all of `tokens`."""
    match = " AND ".join(quoted(token) for token in sorted(set(tokens)))
    return {
        of_sentence[row]
        for (row,) in connection.execute(
            "SELECT rowid FROM sentences WHERE sentences MATCH ?", (match,)
        )
    }


kept = []
for index, row in enumerate(rows):
    correct = {
        numbers[title] for title in row["sources"].split(" | ") if title in numbers
    }
    terms = analyze(row["query"])
    if not terms:
        continue
    match = " OR ".join(quoted(term) for term in terms)
    words = dict(
        connection.execute(
            "SELECT rowid, -bm25(words) FROM words WHERE words MATCH ?", (match,)
        )
    )
    if not correct & set(words):
        continue
    scores = {way: dict(words) for way in WAYS}
    for compound, ways in (
        ("none", ("head",)),
        ("dependent", ("compound", "compound+sent3")),
    ):
        for form, weight in WEIGHTS.items():
            for pair in query_pairs[(compound, form)][index]:
                for number in words:
                    if pair in article_pairs[(compound, form)].get(number, ()):
                        for way in ways:
                            scores[way][number] += weight
    tokens = [analyze(part) for part in (row["a"], row["b"], row["c"])]
    if all(tokens):
        for number in in_one_sentence(tokens[0] + tokens[1] + tokens[2]):
            if number in words:
                for way in ("sent3", "compound+sent3"):
                    scores[way][number] += 2.0 * SCALE
    lists = {way: ordered(scores[way]) for way in WAYS}
    row["first"] = {way: lists[way][0] for way in WAYS}
    row["by_source"] = {
        way: min(lists[way].index(number) for number in correct if number in words) + 1
        for way in WAYS
    }
    same = with_sentence((row["a"], row["b"], stem(row["c"]))) & set(words)
    row["by_string"] = (
        {way: min(lists[way].index(number) for number in same) + 1 for way in WAYS}
        if same
        else None
    )
    row["right"] = len(same)
    row["top"] = (
        {way: [number in same for number in lists[way][:10]] for way in WAYS}
        if same
        else None
    )
    row["pairs"] = {
        compound: len(query_pairs[(compound, "word")][index])
        for compound in ("none", "dependent")
    }
    row["differs"] = (
        query_pairs[("none", "word")][index]
        != query_pairs[("dependent", "word")][index]
    )
    kept.append(row)

with open(out / "search.tsv", "w", encoding="utf-8") as file:
    for row in kept:
        cells = [row["query"], row["a"], row["b"], row["c"]] + [
            str(row["first"][way]) for way in WAYS
        ]
        cells += [str(row["by_source"][way]) for way in WAYS]
        cells += [
            str(row["by_string"][way]) if row["by_string"] else "-" for way in WAYS
        ]
        file.write("\t".join(cells) + "\n")

print(
    f"articles {len(titles)}; lines {len(lines)}; queries {len(rows)} of the file without those left out; searched {len(kept)}; scale {SCALE:g}"
)
print(
    f"queries whose pairs differ with the compound {sum(row['differs'] for row in kept)}"
)


def sign(judged, column, way, against):
    up = sum(row[column][way] < row[column][against] for row in judged)
    down = sum(row[column][way] > row[column][against] for row in judged)
    tail = sum(comb(up + down, k) for k in range(min(up, down) + 1)) / 2 ** (up + down)
    return (
        f"{way} against {against}: up {up}, down {down}, p = {min(1.0, 2 * tail):.2g}"
    )


for label, column in (
    ("the article of the query", "by_source"),
    ("a sentence with the three strings", "by_string"),
):
    for name, judged in (
        ("all", [row for row in kept if row[column]]),
        ("pairs differ", [row for row in kept if row[column] and row["differs"]]),
    ):
        print(f"right is {label}, {name}: queries {len(judged)}")
        for way in WAYS:
            places = [row[column][way] for row in judged]
            wrong = sum(p != 1 for p in places)
            print(
                f"  {way}: first article wrong {wrong} ({100 * wrong / len(judged):.1f}%); wrong articles above {sum(p - 1 for p in places)}"
            )
        for way, against in (
            ("head", "words"),
            ("compound", "words"),
            ("compound", "head"),
            ("compound", "sent3"),
            ("compound+sent3", "sent3"),
        ):
            print("  " + sign(judged, column, way, against))

judged = [row for row in kept if row["top"]]
print(
    f"right articles of a query (a sentence with the three strings): one {sum(row['right'] == 1 for row in judged)}, more {sum(row['right'] > 1 for row in judged)}"
)
for first in (1, 3, 5):
    least = sum(
        max(0, min(first, len(row["top"]["words"])) - row["right"]) for row in judged
    )
    counts = "; ".join(
        f"{way} {sum(row['top'][way][:first].count(False) for row in judged)}"
        for way in WAYS
    )
    print(
        f"wrong articles in the first {first} (no way can have fewer than {least}): {counts}"
    )


def sentences(number, keys):
    """The sentences of the article that have two or more of `keys` (one, when there is none)."""
    found = {}
    for sentence in cut(texts[number - 1]):
        count = sum(key in sentence for key in keys)
        if count:
            found.setdefault(count, []).append(sentence)
    best = [
        s for count in sorted(found, reverse=True) if count >= 2 for s in found[count]
    ]
    return best or found.get(1, [])[:3]


for one, other in (("head", "compound"), ("compound", "sent3")):
    differ = [row for row in kept if row["first"][one] != row["first"][other]]
    differ.sort(
        key=lambda row: hashlib.sha256(row["query"].encode("utf-8")).hexdigest()
    )
    name = f"sheet_{one}_{other}.txt"
    with (
        open(out / name, "w", encoding="utf-8") as file,
        open(out / (name + ".key"), "w", encoding="utf-8") as key,
    ):
        for count, row in enumerate(differ, 1):
            ways = sorted(
                (one, other),
                key=lambda way: hashlib.sha256(
                    f"{row['query']} {row['first'][way]}".encode()
                ).hexdigest(),
            )
            key.write(f"{count}\t{row['query']}\t{ways[0]}\t{ways[1]}\n")
            file.write(f"## {count} {row['query']}\n")
            for letter, way in zip("xy", ways):
                number = row["first"][way]
                file.write(f"- {letter}: {number} {titles[number - 1]}\n")
                for sentence in sentences(number, (row["a"], row["b"], stem(row["c"])))[
                    :4
                ]:
                    file.write(f"    {sentence[:200]}\n")
            file.write("\n")
    print(f"another first article, {one} and {other}: {len(differ)} ({name})")

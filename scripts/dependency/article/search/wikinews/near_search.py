#!/usr/bin/env python3
"""What an index of whole articles can do without sentences: all the words in the article, or near each other.

    /usr/bin/python3 -I -B near_search.py <extension> <lindera-sqlite checkout> <articles directory> \
        <queries tsv> <left out> [<out tsv>]

The queries and the judgements are those of compound_search.py (which has the dependency
pairs and the way `sent3`, with its index of sentences). Here are the ways that need nothing
but the FTS5 table of the articles:

- words: `-bm25()` of the words of the query joined by OR;
- all: 2 more when the article has every token of A, B and C (an AND);
- near3/N: 2 more when the article has every token of A, B and C within N tokens (NEAR of FTS5);
- near2/N: 1 more when it has the tokens of A and B within N tokens, 1 more for those of B and C.

Prints the count of the queries whose first article is wrong, by the two judgements, with the
points 1, 2 and 4 times as large. With `<out tsv>`, writes a line for each query, scale and way:
the query, the scale, the way, 1 when the first article is not one the query was made from, and
the number of the first article.
"""

import sqlite3
import sys
from pathlib import Path

extension, checkout, source = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
queries_path, left_out_path = Path(sys.argv[4]), Path(sys.argv[5])
WINDOWS = (8, 16, 32)
SCALES = (1.0, 2.0, 4.0)
WAYS = (
    ["words", "all"] + [f"near3/{w}" for w in WINDOWS] + [f"near2/{w}" for w in WINDOWS]
)

LEFT_OUT = set(left_out_path.read_text(encoding="utf-8").split())

articles = {}
for path in sorted(source.glob("*/*.txt")):
    title, _, text = path.read_text(encoding="utf-8").partition("\n")
    articles.setdefault(title, text.strip())
texts = list(articles.values())
numbers = {title: number for number, title in enumerate(articles, 1)}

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
    CREATE VIRTUAL TABLE query_words USING fts5(text, tokenize = {tokenize});
    CREATE VIRTUAL TABLE query_words_vocabulary USING fts5vocab(query_words, row);
    """
)
for number, text in enumerate(texts, 1):
    connection.execute("INSERT INTO words (rowid, text) VALUES (?, ?)", (number, text))
connection.commit()


def analyze(text):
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


def matching(expression):
    return {
        row
        for (row,) in connection.execute(
            "SELECT rowid FROM words WHERE words MATCH ?", (expression,)
        )
    }


def near(tokens, window):
    """The articles with all of `tokens` within `window` tokens (one token: the articles with it)."""
    tokens = sorted(set(tokens))
    if len(tokens) == 1:
        return matching(quoted(tokens[0]))
    return matching(f"NEAR({' '.join(quoted(token) for token in tokens)}, {window})")


def cut(text):
    return [
        sentence.strip()
        for sentence in text.replace("\n", "。").split("。")
        if sentence.strip()
    ]


def stem(verb):
    return verb[:-1] if len(verb) > 1 and verb[-1] in "うくぐすつぬぶむるい" else verb


def with_sentence(keys):
    return {
        number
        for number, text in enumerate(texts, 1)
        if all(key in text for key in keys)
        and any(all(key in sentence for key in keys) for sentence in cut(text))
    }


wrong = {
    (judgement, scale, way): 0
    for judgement in ("source", "string")
    for scale in SCALES
    for way in WAYS
}
judged = {"source": 0, "string": 0}
lines = []
for line in queries_path.read_text(encoding="utf-8").splitlines():
    query, subject, target, verb, sources, of_heads, _, _ = line.split("\t")
    if of_heads in LEFT_OUT:
        continue
    correct = {numbers[title] for title in sources.split(" | ") if title in numbers}
    terms = analyze(query)
    words = dict(
        connection.execute(
            "SELECT rowid, -bm25(words) FROM words WHERE words MATCH ?",
            (" OR ".join(quoted(t) for t in terms),),
        )
    )
    if not correct & set(words):
        continue
    a, b, c = analyze(subject), analyze(target), analyze(verb)
    bonus = {way: {} for way in WAYS}
    if a and b and c:
        for number in matching(
            " AND ".join(quoted(token) for token in sorted(set(a + b + c)))
        ):
            bonus["all"][number] = 2.0
        for window in WINDOWS:
            for number in near(a + b + c, window):
                bonus[f"near3/{window}"][number] = 2.0
            for left, right in ((a, b), (b, c)):
                for number in near(left + right, window):
                    bonus[f"near2/{window}"][number] = (
                        bonus[f"near2/{window}"].get(number, 0.0) + 1.0
                    )
    same = with_sentence((subject, target, stem(verb))) & set(words)
    judged["source"] += 1
    judged["string"] += bool(same)
    for scale in SCALES:
        for way in WAYS:
            first = min(
                words,
                key=lambda number: (
                    -(words[number] + scale * bonus[way].get(number, 0.0)),
                    number,
                ),
            )
            wrong[("source", scale, way)] += first not in correct
            lines.append(
                f"{query}\t{scale:g}\t{way}\t{int(first not in correct)}\t{first}\n"
            )
            if same:
                wrong[("string", scale, way)] += first not in same
for judgement in ("source", "string"):
    print(f"right is {judgement}: queries {judged[judgement]}")
    for way in WAYS:
        print(
            f"  {way}: "
            + ", ".join(
                f"x{scale:g} {wrong[(judgement, scale, way)]}" for scale in SCALES
            )
        )
if len(sys.argv) > 6:
    Path(sys.argv[6]).write_text("".join(lines), encoding="utf-8")

#!/usr/bin/env python3
"""Find each article of Wikinews by its title, with the words alone and with the dependency pairs.

    /usr/bin/python3 -I -B title_search.py <extension> <lindera-sqlite checkout> <articles directory> <out tsv> [<scale>]

The articles directory has one directory for each category, with one `<n>.txt` for each article
(the first line is the title), as fetch_wikipedia.py writes them; an article in two categories
is taken once. The index has the text of each article without its title, in three FTS5 tables
of the extension, with the configurations of lindera-sqlite: the words (`examples/ipadic.yml`),
the pairs (`resources/lindera-dependency-pairs.yml`) and the pairs with a particle
(`resources/lindera-dependency-pairs-particle.yml`).

Each title is a query, and its own article the one to find. As the example of Wikinews of
lindera-sqlite does (`examples/wikinews/search.py`), the words of the query, joined by OR, find
the articles, scored by `-bm25()`; with the pairs, an article gets 1 more for each pair of the
query that it has, and 0.05 more for each pair with the particle (times `scale`, when given, to
see how the result depends on the weights). Articles of the same score are ordered by their
number, both ways.

Writes one line for each query to the TSV: the number of the article, its place by the words,
its place with the pairs, the numbers of the pairs of the query and of those its article has,
the title, the title of the article that is first by the words, and the title of the one that
is first with the pairs. Prints how many places
went up and down, the share of the first places, the mean reciprocal rank, and the two-sided
exact binomial p of the ups against the downs (a sign test).
"""

import sqlite3
import sys
from math import comb
from pathlib import Path

extension, checkout, source, out = (
    sys.argv[1],
    Path(sys.argv[2]),
    Path(sys.argv[3]),
    Path(sys.argv[4]),
)
CONFIGS = {
    "words": checkout / "examples" / "ipadic.yml",
    "pairs": checkout / "resources" / "lindera-dependency-pairs.yml",
    "particles": checkout / "resources" / "lindera-dependency-pairs-particle.yml",
}
scale = float(sys.argv[5]) if len(sys.argv) > 5 else 1.0
WEIGHTS = {"pairs": 1.0 * scale, "particles": 0.05 * scale}

articles = {}
for path in sorted(source.glob("*/*.txt")):
    title, _, text = path.read_text(encoding="utf-8").partition("\n")
    articles.setdefault(title, text.strip())
titles = list(articles)

connection = sqlite3.connect(":memory:")
connection.enable_load_extension(True)
connection.load_extension(
    str(Path(extension).resolve()), entrypoint="lindera_fts5_tokenizer_init"
)
connection.enable_load_extension(False)
for name, config in CONFIGS.items():
    tokenize = f"\"lindera_tokenizer config '{config}'\""
    connection.executescript(
        f"""
        CREATE VIRTUAL TABLE {name} USING fts5(text, tokenize = {tokenize});
        CREATE VIRTUAL TABLE {name}_vocabulary USING fts5vocab({name}, instance);
        CREATE VIRTUAL TABLE query_{name} USING fts5(text, tokenize = {tokenize});
        CREATE VIRTUAL TABLE query_{name}_vocabulary USING fts5vocab(query_{name}, row);
        """
    )
for number, title in enumerate(titles, 1):
    for name in CONFIGS:
        connection.execute(
            f"INSERT INTO {name} (rowid, text) VALUES (?, ?)", (number, articles[title])
        )
connection.commit()


def analyze(name, query):
    """The tokens that the index `name` makes of `query`."""
    connection.execute(f"DELETE FROM query_{name}")
    connection.execute(f"INSERT INTO query_{name} (text) VALUES (?)", (query,))
    return [
        term
        for (term,) in connection.execute(
            f"SELECT term FROM query_{name}_vocabulary ORDER BY term"
        )
    ]


def place(scores, number):
    """The place of `number` among `scores`, best first, the lower number first among equals."""
    ranked = sorted(scores, key=lambda name: (-scores[name], name))
    return ranked.index(number) + 1, ranked[0]


rows = []
for number, title in enumerate(titles, 1):
    terms = analyze("words", title)
    if not terms:
        continue
    match = " OR ".join('"' + term.replace('"', '""') + '"' for term in terms)
    words = dict(
        connection.execute(
            "SELECT rowid, -bm25(words) FROM words WHERE words MATCH ?", (match,)
        )
    )
    if number not in words:
        continue
    scores, of_query, of_article = dict(words), 0, 0
    for name, weight in WEIGHTS.items():
        for pair in analyze(name, title):
            of_query += 1
            for (doc,) in connection.execute(
                f"SELECT DISTINCT doc FROM {name}_vocabulary WHERE term = ?", (pair,)
            ):
                if doc in scores:
                    scores[doc] += weight
                    of_article += doc == number
    by_words, first_by_words = place(words, number)
    by_pairs, first = place(scores, number)
    rows.append(
        (
            number,
            by_words,
            by_pairs,
            of_query,
            of_article,
            title,
            titles[first_by_words - 1],
            titles[first - 1],
        )
    )

with open(out, "w", encoding="utf-8") as file:
    file.writelines("\t".join(str(value) for value in row) + "\n" for row in rows)

up = sum(by_pairs < by_words for _, by_words, by_pairs, *_ in rows)
down = sum(by_pairs > by_words for _, by_words, by_pairs, *_ in rows)
tail = sum(comb(up + down, k) for k in range(min(up, down) + 1)) / 2 ** (up + down)
print(f"articles {len(titles)}; queries whose article the words find {len(rows)}")
print(
    f"queries with a pair {sum(row[3] > 0 for row in rows)}; whose article has a pair of the query {sum(row[4] > 0 for row in rows)}"
)
for label, index in (("words", 1), ("with the pairs", 2)):
    first = sum(row[index] == 1 for row in rows)
    mrr = sum(1 / row[index] for row in rows) / len(rows)
    print(
        f"{label}: first {first} ({100 * first / len(rows):.1f}%); in the first ten {sum(row[index] <= 10 for row in rows)}; MRR {mrr:.4f}"
    )
print(
    f"places up {up}; down {down}; same {len(rows) - up - down}; p = {min(1.0, 2 * tail):.2g}"
)

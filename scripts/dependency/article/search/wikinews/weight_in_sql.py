#!/usr/bin/env python3
"""Order the articles by the words and the dependency pairs in one SQL statement, with the weights as its parameters.

    /usr/bin/python3 -I -B weight_in_sql.py <extension> <lindera-sqlite checkout> <articles directory> \
        <queries tsv> <left out>

To see whether "how much the dependency counts" can be one number given to the search, with
nothing added outside of it. The configurations of the checkout of lindera-sqlite do not set
`compound`, so the pairs are those of head words; the queries are those of
compound_queries.py without the ones left out, as in compound_search.py.

Three FTS5 tables hold each article: its words, its pairs and its pairs with the particle (the
configurations of the checkout). A query is written into three small tables with the same
tokenizers, which is how SQLite is asked for the tokens of a text. Then ONE statement gives the
articles in order: `-bm25()` of the words joined by OR, and for each pair of the query that the
article has, `:pair` more, for each pair with the particle, `:particle` more. The pairs are
looked up in the vocabulary of the index (fts5vocab), since MATCH would read a string of pairs
as a phrase.

Prints, for each pair of weights, the count of the queries whose first article is not one the
query was made from, and the time of the statement.
"""

import sqlite3
import sys
import time
from pathlib import Path

extension, checkout, source = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
queries_path, left_out_path = Path(sys.argv[4]), Path(sys.argv[5])
CONFIGS = {
    "words": checkout / "examples" / "ipadic.yml",
    "pairs": checkout / "resources" / "lindera-dependency-pairs.yml",
    "particles": checkout / "resources" / "lindera-dependency-pairs-particle.yml",
}
WEIGHTS = ((0.0, 0.0), (0.5, 0.025), (1.0, 0.05), (2.0, 0.1), (4.0, 0.2))

STATEMENT = """
WITH hit AS (
    SELECT rowid AS id, -bm25(words) AS score
    FROM words
    WHERE words MATCH (
        SELECT group_concat('"' || replace(term, '"', '""') || '"', ' OR ') FROM query_words_vocabulary
    )
),
pair AS (
    SELECT doc, COUNT(DISTINCT term) AS found
    FROM pairs_vocabulary WHERE term IN (SELECT term FROM query_pairs_vocabulary) GROUP BY doc
),
particle AS (
    SELECT doc, COUNT(DISTINCT term) AS found
    FROM particles_vocabulary WHERE term IN (SELECT term FROM query_particles_vocabulary) GROUP BY doc
)
SELECT hit.id, hit.score + :pair * COALESCE(pair.found, 0) + :particle * COALESCE(particle.found, 0) AS total
FROM hit LEFT JOIN pair ON pair.doc = hit.id LEFT JOIN particle ON particle.doc = hit.id
ORDER BY total DESC, hit.id
LIMIT 1
"""

LEFT_OUT = set(left_out_path.read_text(encoding="utf-8").split())

articles = {}
for path in sorted(source.glob("*/*.txt")):
    title, _, text = path.read_text(encoding="utf-8").partition("\n")
    articles.setdefault(title, text.strip())
numbers = {title: number for number, title in enumerate(articles, 1)}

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
started = time.perf_counter()
for title, number in numbers.items():
    for name in CONFIGS:
        connection.execute(
            f"INSERT INTO {name} (rowid, text) VALUES (?, ?)", (number, articles[title])
        )
connection.commit()
print(f"articles {len(articles)}; indexed in {time.perf_counter() - started:.1f} s")

rows = []
for line in queries_path.read_text(encoding="utf-8").splitlines():
    query, _, _, _, sources, of_heads, _, _ = line.split("\t")
    if of_heads not in LEFT_OUT:
        rows.append(
            (
                query,
                {numbers[title] for title in sources.split(" | ") if title in numbers},
            )
        )

wrong = {weights: 0 for weights in WEIGHTS}
spent = {weights: 0.0 for weights in WEIGHTS}
searched = 0
for query, correct in rows:
    for name in CONFIGS:
        connection.execute(f"DELETE FROM query_{name}")
        connection.execute(f"INSERT INTO query_{name} (text) VALUES (?)", (query,))
    firsts = {}
    for weights in WEIGHTS:
        started = time.perf_counter()
        row = connection.execute(
            STATEMENT, {"pair": weights[0], "particle": weights[1]}
        ).fetchone()
        spent[weights] += time.perf_counter() - started
        firsts[weights] = row[0] if row else None
    if firsts[WEIGHTS[0]] is None:
        continue
    searched += 1
    for weights in WEIGHTS:
        wrong[weights] += firsts[weights] not in correct
print(f"queries {len(rows)}; searched {searched}")
for weights in WEIGHTS:
    print(
        f"pair {weights[0]:g}, particle {weights[1]:g}: first article wrong {wrong[weights]} "
        f"({100 * wrong[weights] / searched:.1f}%); {1000 * spent[weights] / len(rows):.1f} ms a query"
    )

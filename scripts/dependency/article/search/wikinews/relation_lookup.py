#!/usr/bin/env python3
"""Read who did what out of the index of the dependency pairs, without analyzing the articles again.

    /usr/bin/python3 -I -B relation_lookup.py <extension> <lindera-sqlite checkout> <articles directory> <pattern>...

Puts the articles of Wikinews (those of sentence_search.py) into one FTS5 table of the pairs
with a particle (`犬/が>追いかける`), as a search with the pairs has it. Each pair is one term
of the index, so the vocabulary of the index (`fts5vocab`) is a table of the relations: a term,
the articles that have it, and its occurrences.

Each `<pattern>` is a `LIKE` pattern of a term, such as `%/を>逮捕` (what was arrested) or
`容疑/を>%` (what was done with the charge). Prints the ten terms with the most occurrences,
and the titles of three articles of the first term (from the vocabulary of the instances, the
way a search finds the articles of a term).
"""

import sqlite3
import sys
import time
from pathlib import Path

extension, checkout, source = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
config = checkout / "resources" / "lindera-dependency-pairs-particle.yml"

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
tokenize = f"\"lindera_tokenizer config '{config}'\""
connection.executescript(
    f"""
    CREATE VIRTUAL TABLE pairs USING fts5(text, tokenize = {tokenize});
    CREATE VIRTUAL TABLE pairs_row USING fts5vocab(pairs, row);
    CREATE VIRTUAL TABLE pairs_instance USING fts5vocab(pairs, instance);
    """
)
started = time.perf_counter()
for number, title in enumerate(titles, 1):
    connection.execute(
        "INSERT INTO pairs (rowid, text) VALUES (?, ?)", (number, articles[title])
    )
connection.commit()
terms, occurrences = connection.execute(
    "SELECT count(*), sum(cnt) FROM pairs_row"
).fetchone()
print(
    f"articles {len(titles)}; terms {terms}; occurrences {occurrences}; indexing {time.perf_counter() - started:.1f} s"
)

for pattern in sys.argv[4:]:
    started = time.perf_counter()
    found = connection.execute(
        "SELECT term, doc, cnt FROM pairs_row WHERE term LIKE ? ORDER BY cnt DESC, term LIMIT 10",
        (pattern,),
    ).fetchall()
    total = connection.execute(
        "SELECT count(*), sum(cnt) FROM pairs_row WHERE term LIKE ?", (pattern,)
    ).fetchone()
    print(
        f"## {pattern}: terms {total[0]}, occurrences {total[1]}; {1000 * (time.perf_counter() - started):.1f} ms"
    )
    for term, documents, count in found:
        print(f"  {count} {term} (articles {documents})")
    if found:
        rows = connection.execute(
            "SELECT DISTINCT doc FROM pairs_instance WHERE term = ? LIMIT 3",
            (found[0][0],),
        ).fetchall()
        for (number,) in rows:
            print(f"    {found[0][0]}: {titles[number - 1]}")

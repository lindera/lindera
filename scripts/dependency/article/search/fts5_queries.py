#!/usr/bin/env python3
"""The chapter on search of the article: what the full-text searches find.

    LINDERA_CONFIG_FILE=<lindera.yml> python3 -I -B fts5_queries.py <liblindera_sqlite.so>

Puts the documents of the article in an FTS5 table with the Lindera tokenizer
(the extension of lindera-sqlite, IPADIC: the one setup_search.sh builds,
with resources/lindera.yml of its checkout) and prints, for each query of the
article, the documents it finds. There are two sets: the articles of the lead
of the chapter, and the five documents of its first section. The Python of
the system loads extensions into sqlite3; some builds of Python cannot.
"""

import sqlite3
import sys

SETS = [
    (
        "lead",
        ["銀行が商社を買収した。", "商社が銀行を買収した。", "商社を銀行が買収した。"],
        [("AND", "銀行 AND 商社 AND 買収"), ("phrase", '"銀行が商社を買収した"')],
    ),
    (
        "section",
        [
            "犬が猫を追いかけた。",
            "猫を犬が追いかけた。",
            "昨日、公園で犬が小さな猫を追いかけた。",
            "猫が犬を追いかけた。",
            "犬が吠えた。",
        ],
        [
            ("OR", "犬 OR 猫 OR 追いかけた"),
            ("AND", "犬 AND 猫 AND 追いかけた"),
            ("phrase", '"犬が猫を追いかけた"'),
        ],
    ),
]


def main() -> None:
    print("sqlite", sqlite3.sqlite_version)
    for name, documents, queries in SETS:
        connection = sqlite3.connect(":memory:")
        connection.enable_load_extension(True)
        connection.load_extension(sys.argv[1], entrypoint="lindera_fts5_tokenizer_init")
        connection.execute(
            "CREATE VIRTUAL TABLE articles USING fts5(content, tokenize='lindera_tokenizer')"
        )
        connection.executemany(
            "INSERT INTO articles(content) VALUES (?)", [(text,) for text in documents]
        )
        for way, query in queries:
            statement = (
                "SELECT content FROM articles WHERE articles MATCH ? ORDER BY rowid"
            )
            found = [row[0] for row in connection.execute(statement, (query,))]
            print(f"--- {name} {way}: {query}")
            for text in documents:
                print("  hit " if text in found else "  miss", text)
        connection.close()


main()

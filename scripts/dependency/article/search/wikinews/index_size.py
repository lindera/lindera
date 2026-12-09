#!/usr/bin/env python3
"""How much the FTS5 indexes of the dependency pairs add to a database of the articles of Wikinews.

    python -I -B index_size.py <extension> <lindera-sqlite checkout> <articles directory> <out directory>

The articles directory has one directory for each category, with one `<n>.txt` for each article
(the first line is the title), as fetch_wikipedia.py writes them. An article in two categories
is taken once. For each set of indexes, the script makes a database of its own in the out
directory, with the table `articles` and the FTS5 tables of the set, each with the articles as
its external content (it keeps no copy of the texts), as the example of Wikinews of
lindera-sqlite makes them:

- words: `examples/ipadic.yml` (the base forms of the content words),
- pairs: `resources/lindera-dependency-pairs.yml` (`首相>表明`),
- particles: `resources/lindera-dependency-pairs-particle.yml` (`首相/が>表明`).

Each index is optimized (merged into one segment) and the database vacuumed. Prints the size of
each file, the size over the database without an index, and, for each index, its distinct tokens
and its tokens.
"""

import sqlite3
import sys
from pathlib import Path

extension, checkout, source, out = (
    sys.argv[1],
    Path(sys.argv[2]),
    Path(sys.argv[3]),
    Path(sys.argv[4]),
)
out.mkdir(parents=True, exist_ok=True)

CONFIGS = {
    "words": checkout / "examples" / "ipadic.yml",
    "pairs": checkout / "resources" / "lindera-dependency-pairs.yml",
    "particles": checkout / "resources" / "lindera-dependency-pairs-particle.yml",
}
SETS = [(), ("words",), ("pairs",), ("particles",), ("words", "pairs", "particles")]

articles = {}
for path in sorted(source.glob("*/*.txt")):
    title, _, text = path.read_text(encoding="utf-8").partition("\n")
    articles.setdefault(title, text.strip())
characters = sum(len(title) + len(text) for title, text in articles.items())
print(f"articles {len(articles)}; characters {characters}")

sizes = {}
for names in SETS:
    label = "+".join(names) or "none"
    path = out / f"{label}.db"
    path.unlink(missing_ok=True)
    connection = sqlite3.connect(path)
    connection.enable_load_extension(True)
    connection.load_extension(
        str(Path(extension).resolve()), entrypoint="lindera_fts5_tokenizer_init"
    )
    connection.enable_load_extension(False)
    connection.execute(
        "CREATE TABLE articles (id INTEGER PRIMARY KEY, title TEXT NOT NULL, text TEXT NOT NULL)"
    )
    for name in names:
        connection.execute(
            f"CREATE VIRTUAL TABLE {name} USING fts5(title, text, content = 'articles', content_rowid = 'id', "
            f"tokenize = \"lindera_tokenizer config '{CONFIGS[name]}'\")"
        )
    for number, (title, text) in enumerate(articles.items(), 1):
        connection.execute(
            "INSERT INTO articles (id, title, text) VALUES (?, ?, ?)",
            (number, title, text),
        )
        for name in names:
            connection.execute(
                f"INSERT INTO {name} (rowid, title, text) VALUES (?, ?, ?)",
                (number, title, text),
            )
    for name in names:
        connection.execute(f"INSERT INTO {name} ({name}) VALUES ('optimize')")
    connection.commit()
    connection.execute("VACUUM")
    line = ""
    for name in names:
        connection.execute(
            f"CREATE VIRTUAL TABLE temp.vocabulary_{name} USING fts5vocab(main, {name}, row)"
        )
        distinct, tokens = connection.execute(
            f"SELECT count(*), sum(cnt) FROM temp.vocabulary_{name}"
        ).fetchone()
        line += f"; {name}: distinct {distinct}, tokens {tokens}"
    connection.close()
    sizes[label] = path.stat().st_size
    over = sizes[label] - sizes["none"]
    print(
        f"{label}: {sizes[label]} bytes; over none {over} ({100 * over / sizes['none']:.0f}%){line}"
    )

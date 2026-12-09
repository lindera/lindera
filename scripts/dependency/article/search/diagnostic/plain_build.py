#!/usr/bin/env python3
"""Two clauses side by side without a word between the subject and the object:
the groups of a small check of the article (2026-12-04).

    python3 -I -B plain_build.py <long_build.py> <groups.jsonl>

The items and the queries are those of long_build.py; the one frame is
`a が b を V1、c が d を V2 た。`, with the subjects exchanged (20 searches a
query) and with the objects exchanged. Score it with score.py (bm25,
pairs-particle) and proximity.py; the n-grams are counted as in long_overall.py.
"""

import json
import sys
from pathlib import Path

# The items and the queries of long_build.py, which is a script: its part before
# the function that writes the groups is run here, for its names.
names = {}
exec(  # noqa: S102
    compile(
        Path(sys.argv[1]).read_text(encoding="utf-8").split("def groups():")[0],
        "long_build.py",
        "exec",
    ),
    names,
)
FRAME = "{a}が{b}を{v1}、{c}が{d}を{v2}た。"
with open(sys.argv[2], "w", encoding="utf-8") as out:
    for kind, name, (one, other) in (
        ("subjects", "plain-subjects", ("a", "c")),
        ("objects", "plain-objects", ("b", "d")),
    ):
        for number, item in enumerate(names["ITEMS"], 1):
            fields = dict(zip(("a", "b", "v1", "c", "d", "v2"), item, strict=True))
            exchanged = dict(fields, **{one: fields[other], other: fields[one]})
            group = {
                "id": f"{name}-{number:02}",
                "relation": kind,
                "pattern": name,
                "a": fields["a"],
                "b": fields["b"],
            }
            for key, template in (
                ("query", names["QUERY"]),
                ("query_equivalent", names["QUERY_EQUIVALENT"]),
                ("document", FRAME),
                ("document_paraphrase", FRAME),
            ):
                group[key] = {
                    "ab": template.format(**fields),
                    "ba": template.format(**exchanged),
                }
            out.write(json.dumps(group, ensure_ascii=False) + "\n")

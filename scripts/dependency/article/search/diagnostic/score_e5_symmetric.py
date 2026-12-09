#!/usr/bin/env python3
"""The method `e5-query` for the diagnostic of the article: multilingual-e5-base
with `query: ` on both sides, which its card gives for symmetric tasks such as
semantic similarity. It runs score.py of the diagnostic of lindera-sqlite
(examples/python/direction, which pins the revisions of the models) with that
one method added.

    <venv>/bin/python -I -B score_e5_symmetric.py <score.py> e5-query <groups.jsonl> <out directory>
"""

import sys
from pathlib import Path

source = Path(sys.argv[1]).read_text(encoding="utf-8")
old_model = 'MODELS = {"e5": E5, '
old_prompt = '    "e5": {"query": "query: ", "document": "passage: "},\n'
assert source.count(old_model) == 1 and source.count(old_prompt) == 1
source = source.replace(old_model, old_model + '"e5-query": E5, ')
source = source.replace(
    old_prompt,
    old_prompt + '    "e5-query": {"query": "query: ", "document": "query: "},\n',
)
sys.argv = [sys.argv[1], *sys.argv[2:]]
# score.py of lindera-sqlite with the one method added, run as that script.
exec(compile(source, "score.py", "exec"))  # noqa: S102

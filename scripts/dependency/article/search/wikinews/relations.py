#!/usr/bin/env python3
"""The pairs with the particle of the articles of Wikinews, with and without `compound`, counted by pattern.

    python3 -I -B relations.py <lindera binary> <dictionary> <model> <articles directory>

Each line of an article goes through the binary (`japanese_dependency`, then
`japanese_dependency_pair` with `form: word_particle`). Prints, for `compound` none and
dependent, the count of the pairs and the most frequent words of a few patterns.
"""

import subprocess
import sys
from collections import Counter
from pathlib import Path

binary, dictionary, model, source = sys.argv[1:5]
seen, lines = set(), []
for path in sorted(Path(source).glob("*/*.txt")):
    title, _, text = path.read_text(encoding="utf-8").partition("\n")
    if title in seen:
        continue
    seen.add(title)
    lines += [line.strip() for line in text.strip().split("\n") if line.strip()]
for compound in ("none", "dependent"):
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
            f'japanese_dependency_pair:{{"form":"word_particle","compound":"{compound}"}}',
        ],
        input="".join(line + "\n" for line in lines),
        capture_output=True,
        text=True,
        check=True,
    )
    pairs = Counter(result.stdout.split())
    print(
        f"compound {compound}: articles {len(seen)}; lines {len(lines)}; pairs {sum(pairs.values())}; distinct {len(pairs)}"
    )
    for tail in ("/を>逮捕", "/を>獲得", "/が>発生", "/を>発令"):
        top = Counter(
            {pair[: -len(tail)]: n for pair, n in pairs.items() if pair.endswith(tail)}
        )
        print(
            f"  *{tail} ({sum(top.values())}, {len(top)} distinct): "
            + "、".join(f"{word} {n}" for word, n in top.most_common(8))
        )
    for head in ("容疑/を>", "気象庁/"):
        top = Counter(
            {pair[len(head) :]: n for pair, n in pairs.items() if pair.startswith(head)}
        )
        print(
            f"  {head}* ({sum(top.values())}): "
            + "、".join(f"{word} {n}" for word, n in top.most_common(6))
        )

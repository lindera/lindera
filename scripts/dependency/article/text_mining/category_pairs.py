#!/usr/bin/env python3
"""The pairs (noun phrase, が or を, predicate) that are frequent in one category and rare in the others.

    python3 -I -B category_pairs.py <directory> [<least count> [<least share>]]

Reads `<category>/relations.tsv` of each category of the directory (those of
who_did_what.py). Leaves out the phrases of
STOP and the predicates of LIGHT (words with little content). Prints, for each
category, the pairs seen `least count` times or more (8) of which the share
`least share` or more (0.7) is in the category, the most frequent first.
"""

import sys
from collections import Counter
from pathlib import Path

root = Path(sys.argv[1])
least = int(sys.argv[2]) if len(sys.argv) > 2 else 8
share = float(sys.argv[3]) if len(sys.argv) > 3 else 0.7

# The phrases with little content that the counts leave out.
STOP_WORDS = (
    "これ それ こと の もの ため よう 人 方 何 ところ 私 自分 あれ どれ 彼 彼女 今回 ここ そこ 的 とき 時 わけ ほう 中 点 うち "
    "皆さん みんな 誰 方々 人たち 僕 気 話 声 姿 様子 手 目 興味 人気 注目 必要 可能性 場合 内容 状態 感じ 意味 問題 話題"
)
STOP = set(STOP_WORDS.split())
LIGHT = {"する", "なる", "ある", "いる", "できる"}

total, per = Counter(), {}
for directory in sorted(p for p in root.iterdir() if p.is_dir()):
    count = Counter()
    with open(directory / "relations.tsv", encoding="utf-8") as lines:
        for line in lines:
            _, phrase, particle, word = line.rstrip("\n").split("\t")
            if particle in ("が", "を") and phrase not in STOP and word not in LIGHT:
                count[(phrase, particle, word)] += 1
    per[directory.name] = count
    total += count

print(
    f"categories {len(per)}; pairs {sum(total.values())}; distinct {len(total)}; stop phrases {len(STOP)}"
)
for name, count in per.items():
    items = sorted(
        (
            (n, key)
            for key, n in count.items()
            if n >= least and n / total[key] >= share
        ),
        reverse=True,
    )
    print(
        f"{name} ({len(items)}): "
        + "; ".join(f"{p}{q}>{w} {n}" for n, (p, q, w) in items[:16])
    )

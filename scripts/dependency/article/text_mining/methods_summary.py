#!/usr/bin/env python3
"""Compare the pairs of the parser with those of the nearest later verb, from the files of pair_methods.py.

    python3 -I -B methods_summary.py <directory of the tsv files> [<least count> [<least share>]]

Prints the pairs marked が or を of each method, how many are adjacent, how
often the two methods give the same predicate, the pairs by particle, and,
per category, the distinctive pairs (as category_pairs.py) of each method.
"""

import sys
from collections import Counter
from pathlib import Path

root = Path(sys.argv[1])
least = int(sys.argv[2]) if len(sys.argv) > 2 else 5
share = float(sys.argv[3]) if len(sys.argv) > 3 else 0.7
# The phrases with little content that the counts leave out.
STOP_WORDS = (
    "これ それ こと の もの ため よう 人 方 何 ところ 私 自分 あれ どれ 彼 彼女 今回 ここ そこ 的 とき 時 わけ ほう 中 点 うち "
    "皆さん みんな 誰 方々 人たち 僕 気 話 声 姿 様子 手 目 興味 人気 注目 必要 可能性 場合 内容 状態 感じ 意味 問題 話題"
)
STOP = set(STOP_WORDS.split())
LIGHT = {"する", "なる", "ある", "いる", "できる"}

total = Counter()
particles = Counter()
per = {"parser": {}, "nearest": {}}
for path in sorted(root.glob("*.tsv")):
    counts = {"parser": Counter(), "nearest": Counter()}
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            _, _, _, phrase, particle, word, near, word2, near2 = line.rstrip(
                "\n"
            ).split("\t")
            if word != "-":
                particles[particle] += 1
            if particle not in ("が", "を"):
                continue
            total["sources"] += 1
            if word != "-":
                total["parser"] += 1
                total["parser " + near] += 1
            if word2 != "-":
                total["nearest"] += 1
                total["nearest " + near2] += 1
            if word != "-" and word2 != "-":
                total["both"] += 1
                total["same" if (word, near) == (word2, near2) else "different"] += 1
            for method, w in (("parser", word), ("nearest", word2)):
                if w != "-" and phrase not in STOP and w not in LIGHT:
                    counts[method][(phrase, particle, w)] += 1
    for method, count in counts.items():
        per[method][path.stem] = count

print(" ".join(f"{k}={v}" for k, v in sorted(total.items())))
print(
    "pairs of the parser by particle: "
    + ", ".join(f"{p} {n}" for p, n in particles.most_common(8))
)
for method, categories in per.items():
    whole = Counter()
    for count in categories.values():
        whole += count
    print(f"--- {method}")
    for name, count in categories.items():
        items = sorted(
            (
                (n, key)
                for key, n in count.items()
                if n >= least and n / whole[key] >= share
            ),
            reverse=True,
        )
        print(
            f"{name} ({len(items)}): "
            + "; ".join(f"{p}{q}>{w} {n}" for n, (p, q, w) in items[:6])
        )

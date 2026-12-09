#!/usr/bin/env python3
"""The kept tries of speed_ab.sh, by version: the median over the tries of each speed, and B / A.

    python3 -I -B summarize_ab.py <out directory of speed_ab.sh>

A try has, for each version, one value of each speed (model_speed: the reading, the parsing of
the bunsetsu of the input, the chunking and the parsing; the command: the medians of tokenize
and of dependency parse; speed_baselines.py: the medians of Lindera, CaboCha and J.DepP, each of
CaboCha and J.DepP twice).
"""

import pathlib
import re
import statistics
import sys
from collections import defaultdict

PATTERNS = {
    "model_speed reading (us)": r"^reading: (\d+) microseconds",
    "model_speed parsing the bunsetsu (/s)": r"^parsing the bunsetsu of the input: (\d+)",
    "model_speed chunking and parsing (/s)": r"^chunking and parsing: (\d+)",
    "command tokenize, mecab (/s)": r"^tokenize \(mecab output\):.*median [0-9.]+ s \(([0-9,]+) sentences/s\)",
    "command dependency parse (/s)": r"^dependency parse:.*median [0-9.]+ s \(([0-9,]+) sentences/s\)",
    "from morphemes, Lindera (/s)": r"^lindera:.* ([0-9,]+) sentences per second",
    "from morphemes, CaboCha (/s)": r"^cabocha:.* ([0-9,]+) sentences per second",
    "from morphemes, J.DepP (/s)": r"^jdepp:.* ([0-9,]+) sentences per second",
}
values = defaultdict(lambda: defaultdict(list))
files = sorted(pathlib.Path(sys.argv[1]).glob("kept_*.txt"))
versions = []
for path in files:
    version = None
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("=== "):
            version = line[4:]
            if version not in versions:
                versions.append(version)
            continue
        for name, pattern in PATTERNS.items():
            match = re.search(pattern, line)
            if match and version:
                values[name][version].append(int(match.group(1).replace(",", "")))
print(f"kept tries: {len(files)}")
a, b = versions[:2]
print(f"{'':40} {a:>10} {b:>10}  B/A   (n)")
for name in PATTERNS:
    left, right = statistics.median(values[name][a]), statistics.median(values[name][b])
    print(
        f"{name:40} {left:>10,.0f} {right:>10,.0f}  {right / left:.3f} ({len(values[name][a])}, {len(values[name][b])})"
    )

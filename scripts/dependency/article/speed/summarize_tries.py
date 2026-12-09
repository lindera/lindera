#!/usr/bin/env python3
"""The kept tries of speed_tries.sh: the median of each speed and time over the tries.

    python3 -I -B summarize_tries.py <out directory of speed_tries.sh>

Prints one line for each value the article gives, with the number of values
the median is taken over (a try of the baselines gives two of each tool).
"""

import re
import statistics
import sys
from collections import defaultdict
from pathlib import Path

PATTERNS = {
    "model": [
        (r"^--- (hashed|exact)", None),
        (r"^reading: (\d+) microseconds", "reading (us)"),
        (
            r"^parsing the bunsetsu of the input: (\d+)",
            "parsing the bunsetsu of the input (/s)",
        ),
        (r"^chunking and parsing: (\d+)", "chunking and parsing (/s)"),
    ],
    "command": [
        (
            r"^tokenize \(mecab output\):.*median [0-9.]+ s \(([0-9,]+) sentences/s\)",
            "tokenize, mecab (/s)",
        ),
        (
            r"^tokenize \(wakati output\):.*median [0-9.]+ s \(([0-9,]+) sentences/s\)",
            "tokenize, wakati (/s)",
        ),
        (
            r"^dependency parse:.*median [0-9.]+ s \(([0-9,]+) sentences/s\)",
            "dependency parse (/s)",
        ),
    ],
    "baselines": [
        (
            r"^(lindera|cabocha|jdepp):.* ([0-9,]+) sentences per second",
            "from the morphemes (/s)",
        ),
    ],
    "train": [(r"^(chunker|parser) rc=0 seconds ([0-9.]+)", "seconds")],
    "eta": [(r"^(chunker-eta-1e-7) rc=0 seconds ([0-9.]+)", "seconds")],
    "embedding": [
        (r"^threads (\d+), batch (\d+): .*\(([0-9,]+) sentences/s\)", "sentences/s")
    ],
}
GINZA = r"^(\S+): \d+ texts, best of \d+: [0-9.]+ s, (\d+) texts per second"

values = defaultdict(list)
directory = Path(sys.argv[1])
for path in sorted(directory.glob("*.kept_*.txt")):
    part = path.name.split(".kept_")[0]
    label = ""
    for line in path.read_text(encoding="utf-8").splitlines():
        if part.startswith(("ginza", "electra")):
            match = re.match(GINZA, line)
            if match:
                values[(part, match[1], "texts/s")].append(float(match[2]))
            continue
        for pattern, name in PATTERNS.get(part, []):
            match = re.match(pattern, line)
            if not match:
                continue
            if name is None:
                label = match[1]
            elif part == "embedding":
                values[(part, f"threads {match[1]}, batch {match[2]}", name)].append(
                    float(match[3].replace(",", ""))
                )
            elif part in ("baselines", "train", "eta"):
                values[(part, match[1], name)].append(float(match[2].replace(",", "")))
            else:
                values[(part, label, name)].append(float(match[1].replace(",", "")))
for (part, label, name), numbers in sorted(values.items()):
    median = statistics.median(numbers)
    shown = f"{median:,.2f}" if median < 100 else f"{median:,.0f}"
    print(
        f"{part:12} {label:20} {name:40} {shown:>10}  (n {len(numbers)}, {min(numbers):,.6g} to {max(numbers):,.6g})"
    )

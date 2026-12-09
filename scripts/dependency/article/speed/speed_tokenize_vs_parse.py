#!/usr/bin/env python3
"""The time of the morphological analysis alone and of the morphological
analysis with the dependency parsing, with the released command of a version
and IPADIC, on the sentences of the test file of UD Japanese-GSD (the table of
the article that compares them with an embedding model). The time of a run
with one sentence (the start of the command: reading the dictionary and the
model) is subtracted.

    python3 -I -B speed_tokenize_vs_parse.py <release directory> <ja_gsd-ud-test.conllu> <work directory> <copies> <rounds>

The release directory is one of ../setup.sh; the article took 100 copies and
7 rounds on a quiet machine, and gives the medians.
"""

import os
import subprocess
import sys
import time
from pathlib import Path


def load():
    return Path("/proc/loadavg").read_text().split()[0]


release, conllu, work = sys.argv[1:4]
copies, rounds = int(sys.argv[4]), int(sys.argv[5])
print(f"release {release}")
binary = f"{release}/cli/lindera"
dictionary = f"{release}/dictionaries/ipadic"
model = f"{release}/dictionaries/dependency-ipadic/dependency.model"
with open(conllu, encoding="utf-8") as lines:
    sentences = [
        line[len("# text = ") :].rstrip("\n")
        for line in lines
        if line.startswith("# text = ")
    ]
os.makedirs(work, exist_ok=True)
big, small = f"{work}/sentences_x{copies}.txt", f"{work}/sentences_one.txt"
Path(big).write_text("\n".join(sentences * copies) + "\n", encoding="utf-8")
Path(small).write_text(sentences[0] + "\n", encoding="utf-8")
total = len(sentences) * copies
print(f"sentences {len(sentences)} x {copies} = {total}, load {load()}")
COMMANDS = {
    "tokenize (mecab output)": [binary, "tokenize", "--dict", dictionary],
    "tokenize (wakati output)": [
        binary,
        "tokenize",
        "--dict",
        dictionary,
        "--output",
        "wakati",
    ],
    "dependency parse": [
        binary,
        "dependency",
        "parse",
        "--dict",
        dictionary,
        "--model",
        model,
        "--line-as-sentence",
    ],
}


def run(command, path):
    start = time.perf_counter()
    with open(path, "rb") as source, open(os.devnull, "wb") as sink:
        subprocess.run(command, stdin=source, stdout=sink, check=True)
    return time.perf_counter() - start


for name, command in COMMANDS.items():
    start_up = min(run(command, small) for _ in range(rounds))
    times = sorted(run(command, big) for _ in range(rounds))
    best, median = times[0] - start_up, times[len(times) // 2] - start_up
    print(
        f"{name}: start {start_up * 1000:.1f} ms, best {best:.3f} s ({total / best:,.0f} sentences/s), median {median:.3f} s ({total / median:,.0f} sentences/s)"
    )
print(f"load after {load()}")

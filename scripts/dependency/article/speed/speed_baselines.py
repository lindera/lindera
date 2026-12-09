#!/usr/bin/env python3
"""The sentences per second of CaboCha, J.DepP and Lindera from the same
morphemes (the test file of UD Japanese-GSD, already tokenized with IPADIC),
chunking and parsing, on one core: the table of the article that compares the
three.

    python3 -I -B speed_baselines.py <release directory> <corpora directory> <work directory> <copies> <rounds> [<minutes to wait for a quiet machine>]

The release directory is one of ../setup.sh; the corpora directory is
scripts/dependency/data, with the tools of ../../build_baselines.sh in tools/
and the models and inputs of ../../baselines.sh in baselines/. The article took
100 copies and 7 rounds.

Each tool reads a file with the sentences <copies> times and writes its
output to a file. The time of a run with one sentence (the start of the
command: reading the models) is subtracted. The models of CaboCha and J.DepP
are those of baselines.sh (trained on the same sentences as the model of
Lindera); the commands are those baselines.sh evaluates them with.
"""

import subprocess
import sys
import time
from pathlib import Path

release, corpora, work = sys.argv[1:4]
copies, rounds = int(sys.argv[4]), int(sys.argv[5])
wait = int(sys.argv[6]) if len(sys.argv) > 6 else 0
tools = f"{corpora}/tools"
data = f"{corpora}/baselines"
print(f"release {release}")


def load():
    return Path("/proc/loadavg").read_text().split()[0]


def sentences(path):
    """The sentences of a file whose sentences end with a line EOS."""
    blocks, current = [], []
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            current.append(line)
            if line.rstrip("\n") == "EOS":
                blocks.append("".join(current))
                current = []
    return blocks


quiet = waited = 0
while wait and quiet < 3:
    quiet = quiet + 1 if float(load()) < 1.5 else 0
    if quiet >= 3:
        break
    if waited >= wait:
        sys.exit(f"QUIET_TIMEOUT after {waited} minutes: load {load()}")
    time.sleep(60)
    waited += 1
subprocess.run(["mkdir", "-p", work], check=True)
inputs = {}
for tool, path in (
    ("cabocha", f"{data}/cabocha/ja_gsd-ud-test.morphemes"),
    ("jdepp", f"{data}/jdepp/ja_gsd-ud-test.morphemes"),
):
    blocks = sentences(path)
    big, small = f"{work}/{tool}.x{copies}.txt", f"{work}/{tool}.one.txt"
    Path(big).write_text("".join(blocks * copies), encoding="utf-8")
    Path(small).write_text(blocks[0], encoding="utf-8")
    inputs[tool] = (big, small, len(blocks) * copies)
inputs["lindera"] = inputs["cabocha"]
COMMANDS = {
    "cabocha": [
        f"{tools}/bin/cabocha",
        "-I",
        "1",
        "-O",
        "4",
        "-f",
        "1",
        "-n",
        "0",
        "-P",
        "IPA",
        "-t",
        "UTF-8",
        "-m",
        f"{data}/cabocha/dep.model",
        "-M",
        f"{data}/cabocha/chunk.model",
    ],
    "jdepp": [
        f"{tools}/bin/jdepp",
        "-t",
        "1",
        "-I",
        "0",
        "-m",
        f"{data}/jdepp/model",
        "--",
        "--",
        "-s",
        "0.02",
        "-i",
        "5",
        "--",
        "-s",
        "0.005",
        "-i",
        "5",
    ],
    "lindera": [
        f"{release}/cli/lindera",
        "dependency",
        "parse",
        "-I",
        "morphemes",
        "--model",
        f"{release}/dictionaries/dependency-ipadic/dependency.model",
    ],
}


def run(tool, path):
    started = time.perf_counter()
    with open(path, "rb") as source, open(f"{work}/{tool}.out", "wb") as out:
        result = subprocess.run(
            COMMANDS[tool],
            stdin=source,
            stdout=out,
            stderr=subprocess.DEVNULL,
            check=False,
        )
    elapsed = time.perf_counter() - started
    if result.returncode != 0:
        sys.exit(f"{tool} ended with {result.returncode}")
    return elapsed


print(f"load {load()}, waited {waited} minutes, {time.strftime('%Y-%m-%d %H:%M')}")
for tool in ("lindera", "cabocha", "jdepp", "jdepp", "cabocha", "lindera"):
    big, small, total = inputs[tool]
    start = min(run(tool, small) for _ in range(5))
    times = sorted(run(tool, big) for _ in range(rounds))
    median = times[len(times) // 2]
    with open(f"{work}/{tool}.out", "rb") as lines:
        written = sum(line.rstrip(b"\n") == b"EOS" for line in lines)
    print(
        f"{tool}: sentences {total}, written {written}, start {start * 1000:.1f} ms, best {times[0]:.3f} s, median {median:.3f} s, "
        f"{total / (median - start):,.0f} sentences per second (median), load {load()}"
    )
print(f"load after {load()}")

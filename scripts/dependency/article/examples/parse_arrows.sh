#!/usr/bin/env bash
# The bunsetsu of sentences and their heads, as arrows, as the article shows
# them, with the released command of a release directory of ../setup.sh.
#
#     bash parse_arrows.sh <release directory> <sentence>...
set -u
release=$1
shift
here=$(dirname "$(readlink -f "$0")")
for text in "$@"; do
    echo "--- $text"
    printf '%s\n' "$text" | bash "$here/run.sh" "$release" dependency parse --dict DICT --model MODEL \
        | python3 -I -B -c '
import sys, unicodedata
rows = []
for line in sys.stdin:
    line = line.rstrip("\n")
    if line.startswith("* "):
        rows.append([line.split()[2], ""])
    elif line != "EOS":
        rows[-1][1] += line.split("\t")[0]
width = lambda s: sum(2 if unicodedata.east_asian_width(c) in "WF" else 1 for c in s)
longest = max(width(surface) for _, surface in rows)
for head, surface in rows:
    if head.startswith("-1"):
        print(surface)
    else:
        print(surface + " " * (longest - width(surface)) + " -> " + rows[int(head[:-1])][1])
'
done

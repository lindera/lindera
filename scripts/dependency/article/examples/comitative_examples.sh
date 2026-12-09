#!/usr/bin/env bash
# The error the article shows (友人と attached to 京都の): the bunsetsu, the
# heads, the scores and the part of speech of と for the sentence and for
# variants of it (#1528), with the released command of a release directory of
# ../setup.sh. The article shows the first sentence.
#
#     bash comitative_examples.sh <release directory>
set -u
release=$1
here=$(dirname "$(readlink -f "$0")")
for text in \
    '私は友人と京都の古い寺を訪ねた。' \
    '私は友人と寺を訪ねた。' \
    '私は友人と古い寺を訪ねた。' \
    '私は友人と京都を訪ねた。' \
    '私は友人と一緒に京都の古い寺を訪ねた。' \
    '私は京都の古い寺を友人と訪ねた。' \
    '友人と私は京都の古い寺を訪ねた。' \
    '私は妹と京都の古い寺を訪ねた。' \
    '私は東京と京都の古い寺を訪ねた。'; do
    echo "--- $text"
    printf '%s\n' "$text" | bash "$here/run.sh" "$release" dependency parse --dict DICT --model MODEL \
        | python3 -I -B -c '
import sys
rows = []
for line in sys.stdin:
    line = line.rstrip("\n")
    if line.startswith("* "):
        fields = line.split()
        rows.append([fields[1], fields[2], fields[4], "", ""])
    elif line != "EOS":
        surface, feature = line.split("\t")
        rows[-1][3] += surface
        if surface == "と":
            rows[-1][4] = ",".join(feature.split(",")[:2])
for number, head, score, surface, to in rows:
    target = "" if head.startswith("-1") else " -> " + rows[int(head[:-1])][3]
    note = f"   [と: {to}]" if to else ""
    print(f"  {number} {surface}{target}  {score}{note}")
'
done

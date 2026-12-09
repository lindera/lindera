#!/usr/bin/env bash
# The letters after the head in the lattice format: what the released command
# of a release directory of ../setup.sh prints for the example sentences of the four
# types of the Kyoto University Text Corpus. Only the lines of the bunsetsu
# and the surfaces are printed.
#
#     bash arc_type_examples.sh <release directory>
set -u
release=$1
here=$(dirname "$(readlink -f "$0")")
for text in \
    '太郎が本を読んだ。' \
    '太郎と花子が来た。' \
    '会社員、太郎が来た。' \
    'おじいさんは植木の手入れを、おばあさんは着物の洗濯をしていた。'; do
    echo "--- $text"
    printf '%s\n' "$text" | bash "$here/run.sh" "$release" dependency parse --dict DICT --model MODEL \
        | python3 -I -B -c '
import sys
rows = []
for line in sys.stdin:
    line = line.rstrip("\n")
    if line.startswith("* "):
        rows.append([line.split()[1], line.split()[2], ""])
    elif line != "EOS":
        rows[-1][2] += line.split("\t")[0]
for number, head, surface in rows:
    target = "" if head.startswith("-1") else " -> " + rows[int(head[:-1])][2]
    print(f"  {number} {head:4} {surface}{target}")
'
done

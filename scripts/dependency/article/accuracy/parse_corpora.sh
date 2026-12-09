#!/usr/bin/env bash
# What the released command of a version outputs on the sentences the
# accuracies of the article are counted on, and the counts of
# `lindera dependency evaluate`.
#
#     bash parse_corpora.sh <release directory> <corpora directory> <out directory>
#
# The release directory is one of ../setup.sh; the corpora directory is
# scripts/dependency/data, with gsd/ and pud/ (../../fetch_corpora.sh) and the
# lattice files of the answers in lattice/ (../../convert_corpora.sh). For GSD
# dev and test and for PUD, the out directory gets:
#
# - <name>.end.lattice and <name>.end.txt: the morphemes of the answer, the
#   bunsetsu and the heads by Lindera ("from the morphemes" in the article),
#   and what `evaluate` counts of it
# - <name>.given.lattice and <name>.given.txt: the bunsetsu of the answer, the
#   heads by Lindera ("from the bunsetsu of the answer")
#
# and, for the comparison with GiNZA, gsd-test.txt and pud.txt (the text of
# each sentence of the CoNLL-U file, one a line) with
# gsd-test.lindera.lattice and pud.lindera.lattice, parsed from that text,
# one line one sentence.
set -u
release=$1
corpora=$2
out=$3
here=$(dirname "$(readlink -f "$0")")
bin=$release/cli/lindera
dict=$release/dictionaries/ipadic
model=$release/dictionaries/dependency-ipadic/dependency.model
mkdir -p "$out"
"$bin" --version
for name in ja_gsd-ud-test ja_gsd-ud-dev ja_pud-ud-test; do
    gold=$corpora/lattice/$name.lattice
    for layer in end:morphemes given:bunsetsu; do
        kind=${layer%%:*}
        "$bin" dependency parse --model "$model" --input-layer "${layer#*:}" -i "$gold" -o "$out/$name.$kind.lattice"
        echo "$name $kind rc=$?"
        "$bin" dependency evaluate --gold "$gold" --system "$out/$name.$kind.lattice" > "$out/$name.$kind.txt" 2>&1
    done
done
for pair in gsd-test:gsd/ja_gsd-ud-test.conllu pud:pud/ja_pud-ud-test.conllu; do
    name=${pair%%:*}
    python3 -I -B "$here/ginza_compare.py" texts "$corpora/${pair#*:}" > "$out/$name.txt"
    "$bin" dependency parse --model "$model" --dict "$dict" --line-as-sentence \
        -i "$out/$name.txt" -o "$out/$name.lindera.lattice"
    echo "$name text rc=$?"
done
echo PARSE_DONE

#!/usr/bin/env bash
# The McNemar tests of the article: Lindera against CaboCha and against J.DepP,
# from the morphemes, on GSD dev and test and on PUD, by
# `lindera dependency evaluate --compare`.
#
#     bash mcnemar.sh <release directory> <corpora directory> <out directory of parse_corpora.sh>
#
# The outputs of CaboCha and J.DepP are those ../../baselines.sh leaves in
# <corpora directory>/baselines/{cabocha,jdepp}/<name>.end.lattice, on the same
# morphemes as Lindera's <name>.end.lattice of parse_corpora.sh. Each
# comparison goes to <out>/<name>.<tool>.compare.txt; the lines printed are the
# pairs of arcs with the exact p of the test (the p of the article, rounded).
set -u
release=$1
corpora=$2
out=$3
bin=$release/cli/lindera
for name in ja_gsd-ud-dev ja_gsd-ud-test ja_pud-ud-test; do
    for tool in cabocha jdepp; do
        "$bin" dependency evaluate --gold "$corpora/lattice/$name.lattice" \
            --system "$out/$name.end.lattice" \
            --compare "$corpora/baselines/$tool/$name.end.lattice" > "$out/$name.$tool.compare.txt" 2>&1
        echo "$name $tool rc=$? $(grep '^paired arcs' "$out/$name.$tool.compare.txt")"
    done
done
echo MCNEMAR_DONE

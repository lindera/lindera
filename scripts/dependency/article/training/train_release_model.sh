#!/usr/bin/env bash
# The section of the article on training: trains the IPADIC model with the
# released command of a version as the release does (convert, train-chunker,
# train-parser, with the defaults), and compares the file with the released
# model. The output of the two trainings gives the numbers of the article (the
# iterations, the feature strings and the weights, the instances, the sizes,
# the times).
#
#     bash train_release_model.sh <lindera command> <IPADIC dictionary> <released dependency.model> \
#         <directory of ja_gsd-ud-train.conllu> <work directory>
#
# With a release directory of ../setup.sh: <release>/cli/lindera,
# <release>/dictionaries/ipadic and
# <release>/dictionaries/dependency-ipadic/dependency.model; the corpus is
# scripts/dependency/data/gsd (../../fetch_corpora.sh).
set -uo pipefail
bin=$1
dict=$2
released=$3
corpus=$4
work=$5
mkdir -p "$work"

"$bin" --version
echo "--- convert"
env -C "$corpus" "$bin" dependency convert --dict "$dict" \
    --input ja_gsd-ud-train.conllu --output "$work/train.lattice" 2> "$work/convert.report"
echo "rc=$?"
tail -n 12 "$work/convert.report"

echo "--- train-chunker"
start=${EPOCHREALTIME/,/.}
"$bin" dependency train-chunker --input "$work/train.lattice" --output "$work/chunker.model" \
    > "$work/train-chunker.out" 2> "$work/train-chunker.log"
echo "rc=$?"
end=${EPOCHREALTIME/,/.}
cat "$work/train-chunker.out"
tail -n 6 "$work/train-chunker.log"
awk -v a="$start" -v b="$end" 'BEGIN { printf "wall seconds: %.1f\n", b - a }'

echo "--- train-parser"
start=${EPOCHREALTIME/,/.}
"$bin" dependency train-parser --input "$work/train.lattice" --chunker "$work/chunker.model" \
    --output "$work/dependency.model" > "$work/train-parser.out" 2> "$work/train-parser.log"
echo "rc=$?"
end=${EPOCHREALTIME/,/.}
cat "$work/train-parser.out"
tail -n 12 "$work/train-parser.log"
awk -v a="$start" -v b="$end" 'BEGIN { printf "wall seconds: %.1f\n", b - a }'

echo "--- instances"
"$bin" dependency instances --input "$work/train.lattice" --output "$work/instances.txt" 2> "$work/instances.log"
echo "rc=$?"
tail -n 3 "$work/instances.log"
wc -l < "$work/instances.txt"
grep -c '^+1 ' "$work/instances.txt" || true
grep -c '^-1 ' "$work/instances.txt" || true

echo "--- compare with the released model"
sha256sum "$work/dependency.model" "$released"
ls -l "$work/dependency.model" "$work/chunker.model" "$released"
echo TRAIN_DONE

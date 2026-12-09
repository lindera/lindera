#!/usr/bin/env bash
# The measurement of the chapter on search on JQaRA: the ways to add to the
# keyword search with FTS5 (eval-fts5/) and with Tantivy (eval-tantivy/), each
# with the dependency pairs, the number of words of the question in a
# candidate, and the proximity of the words. The weights are chosen on dev and
# measured on test, with the p-values of paired randomization tests.
#
#     bash run_jqara.sh <out directory>
#
# Needs what ../setup_search.sh makes: the checkout and the extension of
# lindera-sqlite, and the two splits of JQaRA. The programs are built into
# their own target/ directories. Each takes a few minutes.
set -u
out=$1
here=$(dirname "$(readlink -f "$0")")
data=$(readlink -f "$here/../../data")
jqara=$data/jqara
mkdir -p "$out"
for program in eval-fts5 eval-tantivy; do
    cargo build --release --manifest-path "$here/$program/Cargo.toml" > "$out/$program.build.log" 2>&1
    echo "$program build rc=$?"
done
LINDERA_SQLITE_DIR=$data/lindera-sqlite LINDERA_SQLITE_LIB_DIR=$data/target-sqlite/release \
    "$here/eval-fts5/target/release/proximity-eval" \
    "$jqara/dev-00000-of-00001.parquet" "$jqara/test-00000-of-00001.parquet" \
    > "$out/eval-fts5.out" 2> "$out/eval-fts5.err"
echo "eval-fts5 rc=$?"
"$here/eval-tantivy/target/release/proximity-eval-tantivy" \
    "$jqara/dev-00000-of-00001.parquet" "$jqara/test-00000-of-00001.parquet" \
    > "$out/eval-tantivy.out" 2> "$out/eval-tantivy.err"
echo "eval-tantivy rc=$?"
echo JQARA_DONE

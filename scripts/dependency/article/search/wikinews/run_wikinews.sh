#!/usr/bin/env bash
# The measurements of the chapter on search on the 1,704 articles of the
# Japanese Wikinews, into an out directory:
#
# - queries.tsv: the queries 「A が B を C した」 from the sentences of the
#   articles, A and B as compound nouns (compound_queries.py)
# - x1/, x2/, x4/: the searches with the points 1, 2 and 4 times as large
#   (compound_search.py): the words alone, the pairs of head words, the pairs
#   of compound nouns, the same sentence, and the sheets to read blind
# - near.tsv: the ways with the index of the articles alone (near_search.py),
#   paired.out (the sign tests against the pairs) and near_examples.out
# - weight_in_sql.out: the words and the pairs in one SQL statement
# - relations.out: the pairs of a few patterns, with and without `compound`
# - title_search.out: each article searched by its title
# - relation_lookup.txt: the vocabulary of the index of the pairs
# - index_size/: the databases with and without the indexes of the pairs
#
#     bash run_wikinews.sh <python with lindera> <release directory> <articles directory> <out directory> \
#         [<python that loads extensions into sqlite3, default /usr/bin/python3>]
#
# The articles directory is the one fetch_wikinews.py writes; the extension and
# the checkout of lindera-sqlite are those of ../setup_search.sh.
set -u
python=$1
release=$2
articles=$3
out=$4
sqlite_python=${5:-/usr/bin/python3}
here=$(dirname "$(readlink -f "$0")")
data=$(readlink -f "$here/../../data")
ext=$data/target-sqlite/release/liblindera_sqlite.so
checkout=$data/lindera-sqlite
bin=$release/cli/lindera
left=$here/left_out.txt
dict=$release/dictionaries/ipadic
model=$release/dictionaries/dependency-ipadic/dependency.model
mkdir -p "$out"
step() { echo "$1 rc=$2"; }

"$python" -I -B "$here/compound_queries.py" "$dict" "$model" "$articles" "$out/queries.tsv" "$out/queries_sentences.tsv" \
    > "$out/compound_queries.out" 2>&1
step compound_queries $?
for scale in 1 2 4; do
    mkdir -p "$out/x$scale"
    "$sqlite_python" -I -B "$here/compound_search.py" "$ext" "$checkout" "$bin" "$dict" "$model" "$articles" \
        "$out/queries.tsv" "$left" "$out/x$scale" "$scale" > "$out/x$scale/summary.txt" 2>&1
    step "compound_search x$scale" $?
done
"$sqlite_python" -I -B "$here/near_search.py" "$ext" "$checkout" "$articles" "$out/queries.tsv" "$left" "$out/near.tsv" \
    > "$out/near_search.out" 2>&1
step near_search $?
python3 -I -B "$here/paired.py" "$out" "$out/near.tsv" near3/32 > "$out/paired.out" 2>&1
step paired $?
python3 -I -B "$here/near_examples.py" "$out" "$out/near.tsv" "$articles" 2 > "$out/near_examples.out" 2>&1
step near_examples $?
"$sqlite_python" -I -B "$here/weight_in_sql.py" "$ext" "$checkout" "$articles" "$out/queries.tsv" "$left" \
    > "$out/weight_in_sql.out" 2>&1
step weight_in_sql $?
python3 -I -B "$here/relations.py" "$bin" "$dict" "$model" "$articles" > "$out/relations.out" 2>&1
step relations $?
"$sqlite_python" -I -B "$here/title_search.py" "$ext" "$checkout" "$articles" "$out/title_search.tsv" \
    > "$out/title_search.out" 2>&1
step title_search $?
"$sqlite_python" -I -B "$here/relation_lookup.py" "$ext" "$checkout" "$articles" \
    '%/を>逮捕' '容疑/を>%' '%/が>発生' '%/を>獲得' '気象庁/%' '%/を>発令' > "$out/relation_lookup.txt" 2>&1
step relation_lookup $?
rm -rf "$out/index_size"
"$sqlite_python" -I -B "$here/index_size.py" "$ext" "$checkout" "$articles" "$out/index_size" > "$out/index_size.out" 2>&1
step index_size $?
echo WIKINEWS_DONE

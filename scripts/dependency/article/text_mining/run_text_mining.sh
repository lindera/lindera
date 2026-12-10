#!/usr/bin/env bash
# The measurements of the chapter on text mining, into an out directory:
#
# - lines/: the text of each category (make_lines.py), and the counts of the
#   chapter: the articles without the ones in two categories, the characters
#   (not the line breaks), the times 容疑 is in the articles on incidents
# - count/: the pairs of the program of the article (count_pairs.py) for each
#   category, and the count of the pairs and of those whose verb is passive
# - relations/: who_did_what.py for each category (the sentences; who did what
#   for each verb of WORDS, the table of the article for 逮捕 in the articles
#   on incidents and for 呼びかける and 発令 in those on weather; the triples;
#   and the relations that category_pairs.py counts into category_pairs.out)
# - methods/: the pairs of the parser and of the nearest later verb
#   (pair_methods.py), which methods_summary.py counts into methods_summary.out
# - pair_accuracy.out: the pairs against the answers of GSD test and PUD
# - sample30.txt: the 30 relations the article read, and the count of the
#   answers of judged/sample30.txt
# - hard_cases.txt: the pairs of the six sentences the program counts badly
#
#     bash run_text_mining.sh <python with lindera> <release directory> <corpora directory> \
#         <articles directory> <out directory>
#
# The release directory and the Python are those of ../setup.sh; the corpora
# directory is scripts/dependency/data with the lattice files of the answers
# (../../convert_corpora.sh); the articles directory is the one
# ../search/wikinews/fetch_wikinews.py writes.
set -u
python=$1
release=$2
corpora=$3
articles=$4
out=$5
here=$(dirname "$(readlink -f "$0")")
dict=$release/dictionaries/ipadic
model=$release/dictionaries/dependency-ipadic/dependency.model
mkdir -p "$out/count" "$out/relations" "$out/methods"
step() { echo "$1 rc=$2"; }
WORDS="逮捕 呼びかける 発令"

"$python" -I -B "$here/make_lines.py" "$articles" "$out/lines"
step make_lines $?
echo "articles without the ones in two categories: $(cat "$articles"/*/titles.list | sort -u | wc -l)"
echo "characters, not the line breaks: $(cat "$out"/lines/*.txt | tr -d '\n' | wc -m)"
echo "容疑 in the articles on incidents: $(grep -o 容疑 "$out/lines/事件.txt" | wc -l)"

for file in "$out"/lines/*.txt; do
    name=$(basename "$file" .txt)
    "$python" -I -B "$here/count_pairs.py" "$dict" "$model" < "$file" > "$out/count/$name.txt"
    step "count_pairs $name" $?
    "$python" -I -B "$here/pair_methods.py" "$dict" "$model" < "$file" > "$out/methods/$name.tsv"
    step "pair_methods $name" $?
    echo "$WORDS" | "$python" -I -B "$here/who_did_what.py" "$dict" "$model" "$out/relations/$name" \
        "$articles/$name"/*.txt > "$out/relations/$name.out"
    step "who_did_what $name" $?
done
echo "sentences: $(head -q -n 1 "$out"/relations/*.out | sed -E 's/.*sentences ([0-9]+);.*/\1/' | paste -sd+ - | bc)"
echo "pairs: $(cat "$out"/count/*.txt | awk '{ n += $1 } END { print n }')," \
    "of them with a passive verb: $(grep -h '(される)$' "$out"/count/*.txt | awk '{ n += $1 } END { print n }')"

"$python" -I -B "$here/category_pairs.py" "$out/relations" 5 0.7 > "$out/category_pairs.out"
step category_pairs $?
"$python" -I -B "$here/methods_summary.py" "$out/methods" 5 0.7 > "$out/methods_summary.out"
step methods_summary $?
"$python" -I -B "$here/pair_accuracy.py" "$dict" "$model" \
    "$corpora/lattice/ja_gsd-ud-test.lattice" "$corpora/lattice/ja_pud-ud-test.lattice" > "$out/pair_accuracy.out"
step pair_accuracy $?

"$python" -I -B "$here/sample_relations.py" "$dict" "$model" 30 1205 "$articles"/*/*.txt > "$out/sample30.txt"
step sample_relations $?
echo "answers of the sample: $(cut -d' ' -f2 "$here/judged/sample30.txt" | sort | uniq -c | tr -s ' ' | paste -sd, -)"

for sentence in 男が警察に逮捕された。 警察は男を逮捕した。 男は容疑を認めなかった。 警察は男と女を逮捕した。 \
    逮捕された男は容疑を認めた。 男は殺人未遂容疑を認めた。; do
    printf '%s\t%s\n' "$sentence" "$(echo "$sentence" | "$python" -I -B "$here/count_pairs.py" "$dict" "$model" | paste -sd' ' -)"
done > "$out/hard_cases.txt"
step hard_cases $?
echo TEXT_MINING_DONE

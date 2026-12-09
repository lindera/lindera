#!/usr/bin/env bash
# The outputs the chapter on search shows, from the released command of one
# version, each into a file of its own:
#
# - pairs.out: the dependency pairs of the example sentences of the chapter,
#   without and with the particle (the form word and the form word_particle)
# - more_pairs.out: the pairs with the particle of the other sentences of the
#   chapter, each with its words (the lead of the chapter, the cases where the
#   pairs do not work)
# - passive.arrows: the bunsetsu of the active sentence and of the passive one
#
#     bash examples.sh <release directory> <out directory>
#
# The release directory is one of ../setup.sh. fts5_queries.py gives the
# searches of the chapter in SQLite FTS5.
set -u
release=$1
out=$2
here=$(dirname "$(readlink -f "$0")")
mkdir -p "$out"
pairs() { # <form> <text>
    printf '%s\n' "$2" | bash "$here/../examples/run.sh" "$release" tokenize --dict DICT --output wakati \
        --token-filter 'japanese_dependency:{"model":"MODEL"}' \
        --token-filter "japanese_dependency_pair:{\"form\":\"$1\"}"
}
words() { # <text>
    printf '%s\n' "$1" | bash "$here/../examples/run.sh" "$release" tokenize --dict DICT --output wakati
}

for text in \
    '犬が猫を追いかけた。' \
    '猫が犬を追いかけた。' \
    '猫を犬が追いかけた。' \
    '猫が犬に追いかけられた。' \
    '佐藤が鈴木に資料を送った。' \
    '倉庫から工場へ部品を運んだ。' \
    '不眠がストレスを引き起こした。' \
    '会議の後に食事をした。' \
    '電車はバスより速い。' \
    '田中は山本の上司だ。' \
    '猫を追いかけた犬' \
    '渋滞が原因で事故が起きた。' \
    '事故が原因で渋滞が起きた。' \
    '洗濯したのは掃除してからだ。' \
    '手術を検査の次に行った。'; do
    echo "$text"
    for form in word word_particle; do
        printf '  %-13s %s\n' "$form" "$(pairs "$form" "$text")"
    done
done > "$out/pairs.out"
echo "pairs rc=$?"

for text in \
    '犬が猫を追いかけた' \
    '昨日、公園で犬が小さな猫を追いかけた。' \
    '犬が吠えた。' \
    '掃除してから洗濯した。' \
    '洗濯したのは掃除してからだ。' \
    '検査の次に手術を行った。' \
    '犬が猫を追いかけなかった。' \
    '頭痛は治さずに放置した。' \
    '頭痛を治す薬'; do
    printf '%s\n%s\n%s\n' "$text" "$(pairs word_particle "$text")" "$(words "$text")"
done > "$out/more_pairs.out"
echo "more_pairs rc=$?"

bash "$here/../examples/parse_arrows.sh" "$release" '犬が猫を追いかけた。' '猫が犬に追いかけられた。' > "$out/passive.arrows"
echo "passive rc=$?"
echo SEARCH_EXAMPLES_DONE

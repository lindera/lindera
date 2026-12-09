#!/usr/bin/env bash
# The outputs the article shows in its chapters on using the parser and on how
# it works, from the released command and the Python package of one version.
#
#     bash examples.sh <release directory> <python of the venv> <out directory>
#
# The release directory and the venv are those of ../setup.sh. Each output
# goes to a file of its own in the out directory:
#
# - main.lattice, main.arrows: the example sentence of the article, parsed by
#   the command as the article writes it, and its bunsetsu as arrows
# - program.out: the Python program of the article (dependency.py)
# - steps.arrows: the sentence of the steps of the parser (彼は本を読んだと言う。)
# - crossing.lattice: the sentence whose arcs cross (レポートを、先生は、…)
# - two_sentences.lattice, one_line.lattice: two sentences on a line, cut
#   into two sentences, and kept as one with --line-as-sentence
# - broken_line.lattice, broken_line_filter.out: a sentence broken by a
#   newline, with the command and with the token filter
# - arc_types.out: the example sentences of the four letters of an arc
# - comitative.out: the sentence where 友人と is attached to 京都の, and its variants
# - commands.out: the commands of the article, as it writes them
set -u
release=$1
python=$2
out=$3
here=$(dirname "$(readlink -f "$0")")
mkdir -p "$out"
run() { bash "$here/run.sh" "$release" "$@"; }
parse() { # <name> <text>, with the options after the text
    local name=$1 text=$2
    shift 2
    printf '%s\n' "$text" | run dependency parse --dict DICT --model MODEL "$@" > "$out/$name.lattice"
    echo "$name rc=$?"
}

parse main '太郎は花子が読んでいる本を母に渡した。'
bash "$here/parse_arrows.sh" "$release" '太郎は花子が読んでいる本を母に渡した。' | tail -n +2 > "$out/main.arrows"
"$python" -I -B "$here/dependency.py" "$release/dictionaries/ipadic" \
    "$release/dictionaries/dependency-ipadic/dependency.model" > "$out/program.out"
echo "program rc=$?"
bash "$here/parse_arrows.sh" "$release" '彼は本を読んだと言う。' | tail -n +2 > "$out/steps.arrows"
parse crossing 'レポートを、先生は、明日までに出すように言った。'
parse two_sentences '雨が降った。試合は中止になった。'
parse one_line '雨が降った。試合は中止になった。' --line-as-sentence
printf '太郎は花子が読んでいる\n本を母に渡した。\n' | run dependency parse --dict DICT --model MODEL > "$out/broken_line.lattice"
echo "broken_line rc=$?"
"$python" -I -B "$here/broken_line_filter.py" "$release/dictionaries/ipadic" \
    "$release/dictionaries/dependency-ipadic/dependency.model" > "$out/broken_line_filter.out"
echo "broken_line_filter rc=$?"
bash "$here/arc_type_examples.sh" "$release" > "$out/arc_types.out"
echo "arc_types rc=$?"
bash "$here/comitative_examples.sh" "$release" > "$out/comitative.out"
echo "comitative rc=$?"
bash "$here/commands.sh" "$release" "$python" > "$out/commands.out" 2>&1
echo "commands rc=$?"
echo EXAMPLES_DONE

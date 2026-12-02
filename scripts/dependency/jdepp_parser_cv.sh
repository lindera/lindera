#!/usr/bin/env bash
# The parser of J.DepP in the folds of the cross-validation of
# parser_experiments.sh, with three of its algorithms: trained on
# fold<i>.train.lattice and run on the bunsetsu of fold<i>.test.lattice, for
# the 10 folds, with the morphemes of Lindera and IPADIC. What #1528 looked
# at for a decision that is not taken from left to right once.
#
# Usage: jdepp_parser_cv.sh [--tools <tools directory>] [<data directory>]
#   --tools  Where build_baselines.sh installed J.DepP. Defaults to
#            <data directory>/tools.
#   <data directory> defaults to scripts/dependency/data and holds lattice/
#   (convert_corpora.sh). The folds are those of parser_experiments.sh,
#   <data directory>/parser/folds, and are made when they are not there.
#   The outputs go to <data directory>/parser/cv/jdepp-<algorithm>:
#   system.lattice and gold.lattice, the ten folds joined, as the
#   cross-validation of a setting of lindera-dependency leaves them, so that
#   parser_experiment.py compare and to_bunsetsu.py compare pair them.
#
# The algorithms (`-p` of J.DepP): shift-reduce (0), what CaboCha and
# lindera-dependency do; backward (2), from the end of the sentence to its
# start; tournament (3), the head chosen among the candidates by matches of
# two. J.DepP is trained with the steps and the options of its own `make
# model` for its default classifier (2ndPolyFST), as in baselines.sh. One
# line per algorithm: the dependency accuracy at level 1 over the ten folds.
#
# It takes about a minute.
set -euo pipefail

here=$(dirname "$(readlink -f "$0")")
root=$(readlink -f "$here/../..")
tools=
data=$here/data
while [ $# -gt 0 ]; do
    case "$1" in
    --tools)
        tools=$2
        shift 2
        ;;
    -*)
        echo "unknown option $1" >&2
        exit 2
        ;;
    *)
        data=$1
        shift
        ;;
    esac
done
data=$(readlink -f "$data")
tools=$(readlink -f "${tools:-$data/tools}")
lattice=$data/lattice
work=$data/parser
format=(python3 -I -B "$here/jdepp_format.py")
jdepp=$tools/bin/jdepp

if [ ! -x "$jdepp" ]; then
    echo "$jdepp is not there; run build_baselines.sh" >&2
    exit 1
fi
if [ ! -f "$lattice/ja_gsd-ud-train.lattice" ]; then
    echo "$lattice/ja_gsd-ud-train.lattice is not there; run convert_corpora.sh" >&2
    exit 1
fi

cargo build --manifest-path "$root/Cargo.toml" --release -p lindera-cli
bin="$root/target/release/lindera"
if [ ! -d "$work/folds" ]; then
    mkdir -p "$work"
    "$bin" dependency split --input "$lattice/ja_gsd-ud-train.lattice" --folds 10 \
        --output-dir "$work/folds" > /dev/null
fi

# The options of J.DepP's `make model` for the classifier 2ndPolyFST.
learner=(-t 1 -d 2 -c 0.00005 -i 40 -p)
classifier=(-s 0.005 -i 5)
for algorithm in 0 2 3; do
    out=$work/cv/jdepp-$algorithm
    rm -rf "${out:?}"
    mkdir -p "$out"
    : > "$out/system.lattice"
    : > "$out/gold.lattice"
    for fold in 0 1 2 3 4 5 6 7 8 9; do
        train=$work/folds/fold$fold.train.lattice
        test=$work/folds/fold$fold.test.lattice
        model=$out/fold$fold.model
        mkdir -p "$model"
        "${format[@]}" input "$train" "$out/fold$fold.train.JDP"
        {
            "$jdepp" -t 0 -I 2 -p "$algorithm" -c "$out/fold$fold.train.JDP" -m "$model" \
                -- "${learner[@]}"
            "$jdepp" -t 3 -I 2 -p "$algorithm" -c "$out/fold$fold.train.JDP" -m "$model" \
                -- "${learner[@]}" -- -- "${classifier[@]}" -t 1
        } > "$out/fold$fold.learn.log" 2>&1
        "${format[@]}" input "$test" "$out/fold$fold.test.JDP"
        "$jdepp" -t 1 -I 2 -p "$algorithm" -v -1 -m "$model" -- -- -- "${classifier[@]}" \
            < "$out/fold$fold.test.JDP" > "$out/fold$fold.out" 2> "$out/fold$fold.log"
        "${format[@]}" parsed "$out/fold$fold.out" "$test" "$out/fold$fold.out.lattice"
        cat "$out/fold$fold.out.lattice" >> "$out/system.lattice"
        cat "$test" >> "$out/gold.lattice"
        rm -r "$model" "$out/fold$fold.train.JDP" "$out/fold$fold.test.JDP" \
            "$out/fold$fold.out" "$out/fold$fold.out.lattice"
    done
    "$bin" dependency evaluate --gold "$out/gold.lattice" --system "$out/system.lattice" \
        --json > "$out/evaluation.json"
    python3 -I -B - "$algorithm" "$out/evaluation.json" << 'EOF'
import json
import sys

with open(sys.argv[2], encoding="utf-8") as file:
    level1 = json.load(file)["dependency"]["level1"]
print(
    f"cv jdepp-{sys.argv[1]}: level 1 {100 * level1['ratio']:.2f}"
    f" ({level1['correct']}/{level1['total']})"
)
EOF
done

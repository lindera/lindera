#!/usr/bin/env bash
# Every speed and time of the article, each measured in short tries that are
# kept only when the machine was quiet before and after them: on a machine
# other work runs on, a long run started after waiting for a quiet moment is
# cut by the next job (speed_all.sh), while a try of a minute or two fits a
# quiet moment. The article gives the medians of the kept tries
# (summarize_tries.py).
#
#     bash speed_tries.sh <version> <corpora directory> <out directory> \
#         [<python with sentence-transformers> [<directory of the GiNZA venvs> [<tries to keep, default 3>]]]
#
# The release, corpora and model files are those of speed_all.sh. The GiNZA
# directory holds venv/ (ja_ginza) and venv_electra/ (ja_ginza_electra); the
# embedding model and GiNZA are left out without their arguments.
#
# A try waits until the CPUs are less than 2 % busy over 10 s, runs one part,
# and is kept (<part>.kept_<n>.txt) when the CPUs were less than 3 % busy
# over the 10 s after it (BEFORE_MAX and AFTER_MAX in the environment change
# the two). On 32 CPUs, 5 % is more than one core of other work, and it
# lowered the speeds of one core by up to a quarter. The parts, in turn until
# each has its tries:
# model (model_speed, 7 rounds, the two tables of the pairs), command
# (speed_tokenize_vs_parse.py, 543 sentences x 100, 3 rounds), baselines
# (speed_baselines.py, 542 x 100, 3 rounds), train (train-chunker and
# train-parser), eta (train-chunker --eta 1e-7), embedding
# (speed_embedding.py), and GiNZA with every component and without ner and
# morphologizer (one thread, ja_ginza the best of 3, ja_ginza_electra of 2).
# It gives up after 6 hours.
set -u
version=$1
corpora=$2
out=$3
embedding_python=${4:-}
ginza=${5:-}
keep=${6:-3}
here=$(dirname "$(readlink -f "$0")")
root=$(readlink -f "$here/../../../..")
release=$here/../data/release-$version
mkdir -p "$out"
cargo build --release --manifest-path "$root/scripts/dependency/model_speed/Cargo.toml" > "$out/model_speed.build.log" 2>&1 \
    || { echo "the build of model_speed failed: $out/model_speed.build.log"; exit 1; }
speed=$root/scripts/dependency/model_speed/target/release/model_speed
hashed=$release/dictionaries/dependency-ipadic/dependency.model
exact=$corpora/parser/full/speed-exact-f32/model
lattice=$corpora/lattice/ja_gsd-ud-test.lattice
conllu=$corpora/gsd/ja_gsd-ud-test.conllu
bin=$release/cli/lindera
train=$out/train.lattice
for file in "$speed" "$hashed" "$exact" "$lattice" "$conllu" "$bin"; do
    [ -f "$file" ] || { echo "MISSING $file"; exit 1; }
done
"$bin" dependency convert --dict "$release/dictionaries/ipadic" --input "$corpora/gsd/ja_gsd-ud-train.conllu" \
    --output "$train" 2> "$out/convert.report"
busy() {
    python3 -I -B -c '
import time
def snap():
    values = list(map(int, open("/proc/stat").readline().split()[1:]))
    return sum(values), values[3] + values[4]
x = snap(); time.sleep(10); y = snap()
print(round(100 * (1 - (y[1] - x[1]) / (y[0] - x[0]))))
'
}
timed() { # <label> <command>...
    local label=$1
    shift
    local start=${EPOCHREALTIME/,/.}
    "$@" > /dev/null 2>&1
    local rc=$?
    awk -v l="$label" -v r="$rc" -v x="$start" -v y="${EPOCHREALTIME/,/.}" 'BEGIN { printf "%s rc=%d seconds %.2f\n", l, r, y - x }'
}
run_part() {
    case "$1" in
    model)
        echo "--- hashed"
        "$speed" "$hashed" "$lattice" 7
        echo "--- exact"
        "$speed" "$exact" "$lattice" 7
        ;;
    command) python3 -I -B "$here/speed_tokenize_vs_parse.py" "$release" "$conllu" "$out/work" 100 3 ;;
    baselines) python3 -I -B "$here/speed_baselines.py" "$release" "$corpora" "$out/work" 100 3 ;;
    train)
        timed chunker "$bin" dependency train-chunker --input "$train" --output "$out/chunker.model"
        timed parser "$bin" dependency train-parser --input "$train" --chunker "$out/chunker.model" \
            --output "$out/dependency.model"
        cmp -s "$out/dependency.model" "$hashed" && echo "model SAME as the release" || echo "model DIFFERS"
        ;;
    eta)
        timed chunker-eta-1e-7 "$bin" dependency train-chunker --input "$train" \
            --output "$out/chunker-eta.model" --eta 1e-7 --max-iterations 100000
        ;;
    embedding)
        HF_HUB_OFFLINE=1 "$embedding_python" -I -B "$here/speed_embedding.py" "$conllu" \
            intfloat/multilingual-e5-base 2>&1 | grep -v -E 'Warning|Loading weights|Could not reach'
        ;;
    ginza | ginza_lean | electra | electra_lean)
        local venv=venv model=ja_ginza repeats=3 exclude=()
        case "$1" in electra*) venv=venv_electra model=ja_ginza_electra repeats=2 ;; esac
        case "$1" in *_lean) exclude=(ner,morphologizer) ;; esac
        OMP_NUM_THREADS=1 HF_HUB_OFFLINE=1 "$ginza/$venv/bin/python" -I -B "$here/../accuracy/ginza_compare.py" ginza \
            "$conllu" "$model" "$repeats" "${exclude[@]}" 2>&1 | grep -E 'best of|end to end'
        ;;
    esac
}
parts=(model command baselines train eta)
[ -n "$embedding_python" ] && parts+=(embedding)
[ -n "$ginza" ] && parts+=(ginza ginza_lean electra electra_lean)
declare -A kept
for part in "${parts[@]}"; do kept[$part]=0; done
deadline=$(($(date +%s) + 6 * 3600))
tried=0
while [ "$(date +%s)" -lt "$deadline" ]; do
    left=0
    for part in "${parts[@]}"; do
        [ "${kept[$part]}" -lt "$keep" ] || continue
        left=1
        before=$(busy)
        [ "$before" -lt "${BEFORE_MAX:-2}" ] || continue
        tried=$((tried + 1))
        file=$out/$part.try_$tried.txt
        { echo "busy before: $before%, $(date '+%Y-%m-%d %H:%M:%S')"; run_part "$part"; } > "$file" 2>&1
        after=$(busy)
        echo "busy after: $after%" >> "$file"
        if [ "$after" -lt "${AFTER_MAX:-3}" ]; then
            kept[$part]=$((kept[$part] + 1))
            mv "$file" "$out/$part.kept_${kept[$part]}.txt"
            echo "KEPT $part ${kept[$part]} (try $tried): busy $before% before, $after% after"
        else
            echo "REJECTED $part (try $tried): busy $before% before, $after% after"
        fi
    done
    [ "$left" -eq 1 ] || break
done
for part in "${parts[@]}"; do echo "$part: kept ${kept[$part]}"; done
echo TRIES_DONE

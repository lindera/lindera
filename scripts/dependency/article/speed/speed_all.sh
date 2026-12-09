#!/usr/bin/env bash
# Every speed and time of the article in one quiet run, with the release of
# one version. The tables of one section of the article are measured in the
# same run.
#
#     bash speed_all.sh <version> <corpora directory> <minutes to wait> [<python with sentence-transformers>]
#
# Needs data/release-<version> (../setup.sh); in the corpora directory
# (scripts/dependency/data): gsd/ (../../fetch_corpora.sh), lattice/
# (../../convert_corpora.sh), the model with a weight of four bytes for each
# pair, parser/full/speed-exact-f32/model (the stage `speed` of
# ../../parser_experiments.sh), and for CaboCha and J.DepP tools/ and
# baselines/ (../../build_baselines.sh and ../../baselines.sh). model_speed is
# built from ../../model_speed/ of this checkout.
#
# Waits until the load average of one minute is below 1.5 at three checks one
# minute apart, then, in this order:
# 1. model_speed (7 rounds) with the released model (weights of one byte in
#    2^22 buckets) and with the model with a weight of four bytes for each
#    pair, each once more in the reverse order;
# 2. the released command: tokenize and dependency parse (speed_tokenize_vs_parse.py);
# 3. the commands of CaboCha, J.DepP and Lindera from the same morphemes (speed_baselines.py);
# 4. the training of the release (../training/train_release_model.sh): the
#    chunker with its threads, the parser on one core, and the chunker with
#    --eta 1e-7 (the table of the stopping rule);
# 5. with the last argument, the embedding model (speed_embedding.py).
# Everything goes to data/out/speed-<version>/speed_all.out. The machine has to
# stay quiet for the whole run (about ten minutes); speed_ab.sh measures in
# short tries instead.
set -u
version=$1
corpora=$2
minutes=$3
embedding_python=${4:-}
here=$(dirname "$(readlink -f "$0")")
root=$(readlink -f "$here/../../../..")
release=$here/../data/release-$version
out=$here/../data/out/speed-$version
mkdir -p "$out"
log=$out/speed_all.out
cargo build --release --manifest-path "$root/scripts/dependency/model_speed/Cargo.toml" > "$out/model_speed.build.log" 2>&1 \
    || { echo "the build of model_speed failed: $out/model_speed.build.log" > "$log"; exit 1; }
speed=$root/scripts/dependency/model_speed/target/release/model_speed
hashed=$release/dictionaries/dependency-ipadic/dependency.model
exact=$corpora/parser/full/speed-exact-f32/model
lattice=$corpora/lattice/ja_gsd-ud-test.lattice
for file in "$speed" "$hashed" "$exact" "$lattice" "$release/cli/lindera"; do
    [ -f "$file" ] || { echo "MISSING $file" > "$log"; exit 1; }
done
load() { cut -d' ' -f1-3 /proc/loadavg; }
quiet=0
waited=0
while [ "$quiet" -lt 3 ]; do
    if awk -v value="$(cut -d' ' -f1 /proc/loadavg)" 'BEGIN { exit !(value < 1.5) }'; then quiet=$((quiet + 1)); else quiet=0; fi
    [ "$quiet" -ge 3 ] && break
    if [ "$waited" -ge "$minutes" ]; then echo "QUIET_TIMEOUT after $waited minutes: load $(load)" > "$log"; exit 1; fi
    sleep 60
    waited=$((waited + 1))
done
{
    echo "QUIET after $waited minutes: load $(load), $(date '+%Y-%m-%d %H:%M')"
    "$release/cli/lindera" --version
    for name in hashed exact exact hashed; do
        case "$name" in
        hashed) model=$hashed ;;
        exact) model=$exact ;;
        esac
        echo "--- model_speed, $name: load $(load)"
        "$speed" "$model" "$lattice" 7
    done
    echo "--- the released command: load $(load)"
    python3 -I -B "$here/speed_tokenize_vs_parse.py" "$release" "$corpora/gsd/ja_gsd-ud-test.conllu" "$out/work" 100 7
    echo "--- CaboCha, J.DepP and Lindera from the same morphemes: load $(load)"
    python3 -I -B "$here/speed_baselines.py" "$release" "$corpora" "$out/work" 100 7
    echo "--- the training: load $(load)"
    bash "$here/../training/train_release_model.sh" "$release/cli/lindera" "$release/dictionaries/ipadic" "$hashed" \
        "$corpora/gsd" "$out/train" | grep -E 'rc=|wall seconds|^seconds|dependency.model$'
    echo "--- the chunker with --eta 1e-7: load $(load)"
    start=${EPOCHREALTIME/,/.}
    "$release/cli/lindera" dependency train-chunker --input "$out/train/train.lattice" \
        --output "$out/train/chunker-eta-1e-7.model" --eta 1e-7 --max-iterations 100000 \
        > "$out/train/eta-1e-7.out" 2> "$out/train/eta-1e-7.log"
    echo "rc=$?"
    end=${EPOCHREALTIME/,/.}
    grep -E '^(iterations|weights|bytes)' "$out/train/eta-1e-7.out"
    awk -v a="$start" -v b="$end" 'BEGIN { printf "wall seconds: %.1f\n", b - a }'
    if [ -n "$embedding_python" ]; then
        echo "--- the embedding model: load $(load)"
        HF_HUB_OFFLINE=1 "$embedding_python" -I -B "$here/speed_embedding.py" "$corpora/gsd/ja_gsd-ud-test.conllu" \
            intfloat/multilingual-e5-base 2>&1 | grep -v Warning
    fi
    echo "load after: $(load)"
    echo ALL_DONE
} > "$log" 2>&1

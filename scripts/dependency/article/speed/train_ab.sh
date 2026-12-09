#!/usr/bin/env bash
# The time of the training of the release with the commands of two releases
# side by side, in tries that fit a quiet moment, as speed_ab.sh: the chunker
# with its threads and the parser on one core (the table of the training in
# the article), or with `eta` the chunker with --eta 1e-7 (the table of the
# stopping rule).
#
#     bash train_ab.sh <release directory A> <release directory B> <train.lattice> <out directory> \
#         [<tries to keep, default 4> [eta]]
#
# The release directories are those of ../setup.sh; train.lattice is the
# training data that ../training/train_release_model.sh converts (the same
# bytes for both versions, or the times are not comparable). A try waits
# until the CPUs are less than 5 % busy over 10 s, then trains with both (A
# first in the odd kept tries), and is kept when the CPUs were less than 10 %
# busy after it. Without `eta`, every model must be the same bytes as the
# released one. It gives up after 3 hours.
set -u
release_a=$1
release_b=$2
train=$3
out=$4
keep=${5:-4}
mode=${6:-release}
mkdir -p "$out"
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
    local end=${EPOCHREALTIME/,/.}
    awk -v l="$label" -v r="$rc" -v x="$start" -v y="$end" 'BEGIN { printf "%s rc=%d seconds %.2f\n", l, r, y - x }'
}
run_version() { # <name> <release directory>
    local bin=$2/cli/lindera
    local work=$out/work_$1
    mkdir -p "$work"
    echo "=== $1"
    if [ "$mode" = eta ]; then
        timed chunker-eta-1e-7 "$bin" dependency train-chunker --input "$train" \
            --output "$work/chunker-eta-1e-7.model" --eta 1e-7 --max-iterations 100000
        sha256sum "$work/chunker-eta-1e-7.model" | cut -c1-16
    else
        timed chunker "$bin" dependency train-chunker --input "$train" --output "$work/chunker.model"
        timed parser "$bin" dependency train-parser --input "$train" --chunker "$work/chunker.model" \
            --output "$work/dependency.model"
        if cmp -s "$work/dependency.model" "$2/dictionaries/dependency-ipadic/dependency.model"; then
            echo "model SAME as the release"
        else
            echo "model DIFFERS"
        fi
    fi
}
deadline=$(($(date +%s) + 180 * 60))
kept=0
tried=0
while [ "$kept" -lt "$keep" ] && [ "$(date +%s)" -lt "$deadline" ]; do
    before=$(busy)
    [ "$before" -lt 5 ] || continue
    tried=$((tried + 1))
    file=$out/try_$tried.txt
    {
        echo "busy before: $before%, $(date '+%H:%M:%S')"
        if [ $((kept % 2)) -eq 0 ]; then
            run_version A "$release_a"
            run_version B "$release_b"
        else
            run_version B "$release_b"
            run_version A "$release_a"
        fi
    } > "$file" 2>&1
    after=$(busy)
    echo "busy after: $after%" >> "$file"
    if [ "$after" -lt 10 ]; then
        kept=$((kept + 1))
        mv "$file" "$out/kept_$kept.txt"
        echo "KEPT $kept (try $tried): busy $before% before, $after% after"
    else
        echo "REJECTED try $tried: busy $before% before, $after% after"
    fi
done
echo "kept $kept of $tried tries"
echo TRAIN_AB_DONE

#!/usr/bin/env bash
# The speeds of two releases side by side, in short tries that fit a quiet
# moment of a machine other work runs on (a long run started after waiting for
# a quiet machine is cut by the next job). The article checked with this that
# 7.4.0 gives the speeds of 7.3.0, and 7.4.2 those of 7.4.0.
#
#     bash speed_ab.sh <release directory A> <release directory B> <model_speed A> <model_speed B> \
#         <corpora directory> <out directory> [<tries to keep, default 6>]
#
# The release directories are those of ../setup.sh. model_speed A and B are
# ../../model_speed/ built from the sources of each version (a checkout of its
# tag). The corpora directory is that of speed_all.sh.
#
# A try waits until the CPUs are less than 5 % busy over 10 s, then runs, for
# both versions (A first in the odd kept tries, B first in the even ones):
# model_speed with the released model (5 rounds), the command
# (speed_tokenize_vs_parse.py, 543 sentences x 20, 3 rounds), and the commands
# of CaboCha, J.DepP and Lindera from the same morphemes (speed_baselines.py,
# 542 sentences x 20, 3 rounds). CaboCha and J.DepP do not change with the
# version: they show the state of the machine. The try is kept when the CPUs
# were less than 10 % busy after it. It gives up after 3 hours.
# summarize_ab.py gives the medians and B / A.
set -u
release_a=$1
release_b=$2
speed_a=$3
speed_b=$4
corpora=$5
out=$6
keep=${7:-6}
here=$(dirname "$(readlink -f "$0")")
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
run_version() { # <name> <release directory> <model_speed>
    echo "=== $1"
    "$3" "$2/dictionaries/dependency-ipadic/dependency.model" "$corpora/lattice/ja_gsd-ud-test.lattice" 5 \
        | grep -E 'reading|parsing'
    python3 -I -B "$here/speed_tokenize_vs_parse.py" "$2" "$corpora/gsd/ja_gsd-ud-test.conllu" "$out/work" 20 3 \
        | grep -E '^(tokenize|dependency)'
    python3 -I -B "$here/speed_baselines.py" "$2" "$corpora" "$out/work" 20 3 | grep -E '^(lindera|cabocha|jdepp):'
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
            run_version A "$release_a" "$speed_a"
            run_version B "$release_b" "$speed_b"
        else
            run_version B "$release_b" "$speed_b"
            run_version A "$release_a" "$speed_a"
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
echo AB_DONE

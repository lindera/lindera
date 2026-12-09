#!/usr/bin/env bash
# The checks the article added to the diagnostic of lindera-sqlite
# (examples/python/direction of the checkout that ../setup_search.sh makes):
# the 300 groups of the diagnostic with the ways that need no parser, the
# groups of long sentences and of two clauses side by side, and the passive
# voice.
#
#     bash run_diagnostic.sh <python with lindera> <release directory> <out directory> [<python with sentence-transformers>]
#
# The first Python is the venv of ../../setup.sh; the release directory gives
# IPADIC and the model. With the last argument, the scores of the models
# (multilingual-e5-base, with `passage:` and with `query:` on both sides,
# ruri-v3-310m with and without its prefixes, and the reranker) are made too,
# from the local cache of Hugging Face; without it, the models are left out and
# so are the lines that read their scores. Every output goes to the out
# directory:
#
# - scores/, long/scores/, plain2/scores/: what score.py of the diagnostic writes
# - proximity.out, phrase.out, and.out, ngram.out: the ways without a parser on the 300 groups
# - passive/: the pairs with the passive voice put back to the active one
# - long/ and plain2/: the groups (long_build.py, plain_build.py), proximity.out,
#   ngram.out, and long/overall.out (long_overall.py, with the models)
set -u
python=$1
release=$2
out=$3
models_python=${4:-}
here=$(dirname "$(readlink -f "$0")")
direction=$(readlink -f "$here/../../data/lindera-sqlite/examples/python/direction")
score=$direction/score.py
groups=$direction/groups.jsonl
dict=$release/dictionaries/ipadic
model=$release/dictionaries/dependency-ipadic/dependency.model
[ -f "$score" ] || { echo "$score is not there; run ../setup_search.sh" >&2; exit 1; }
mkdir -p "$out/scores" "$out/long/scores" "$out/plain2/scores" "$out/passive"
lexical() { # <groups.jsonl> <scores directory> <method>...
    local file=$1 scores=$2
    shift 2
    for method in "$@"; do
        "$python" -I -B "$score" "$method" "$file" "$scores" "$dict" "$model" > "$scores/$method.log" 2>&1
        echo "$(basename "$(dirname "$scores")")/$method rc=$?"
    done
}
models() { # <groups.jsonl> <scores directory>
    [ -n "$models_python" ] || return 0
    for method in e5 ruri ruri-plain reranker; do
        HF_HUB_OFFLINE=1 "$models_python" -I -B "$score" "$method" "$1" "$2" > "$2/$method.log" 2>&1
        echo "$method rc=$?"
    done
}

echo "--- the 300 groups"
lexical "$groups" "$out/scores" bm25 pairs-word pairs-particle
models "$groups" "$out/scores"
if [ -n "$models_python" ]; then
    HF_HUB_OFFLINE=1 "$models_python" -I -B "$here/score_e5_symmetric.py" "$score" e5-query "$groups" "$out/scores" \
        > "$out/scores/e5-query.log" 2>&1
    echo "e5-query rc=$?"
fi
"$python" -I -B "$here/proximity.py" "$groups" "$dict" document document_paraphrase > "$out/proximity.out" 2>&1
"$python" -I -B "$here/phrase.py" "$out/scores/bm25.jsonl" "$dict" > "$out/phrase.out" 2>&1
"$python" -I -B "$here/and.py" "$out/scores/bm25.jsonl" "$dict" > "$out/and.out" 2>&1
python3 -I -B "$here/ngram.py" "$out/scores" > "$out/ngram.out" 2>&1
if [ -n "$models_python" ]; then
    "$python" -I -B "$here/passive.py" "$groups" "$out/scores" "$out/passive" "$dict" "$model" > "$out/passive/passive.out" 2>&1
    echo "passive rc=$?"
fi

echo "--- the long sentences"
"$python" -I -B "$here/long_build.py" "$dict" "$out/long/groups.jsonl" > "$out/long/build.out" 2>&1
lexical "$out/long/groups.jsonl" "$out/long/scores" bm25 pairs-word pairs-particle
models "$out/long/groups.jsonl" "$out/long/scores"
"$python" -I -B "$here/proximity.py" "$out/long/groups.jsonl" "$dict" document > "$out/long/proximity.out" 2>&1
[ -n "$models_python" ] && python3 -I -B "$here/long_overall.py" "$out/long/scores" > "$out/long/overall.out" 2>&1

echo "--- two clauses side by side"
"$python" -I -B "$here/plain_build.py" "$here/long_build.py" "$out/plain2/groups.jsonl" > "$out/plain2/build.out" 2>&1
lexical "$out/plain2/groups.jsonl" "$out/plain2/scores" bm25 pairs-particle
"$python" -I -B "$here/proximity.py" "$out/plain2/groups.jsonl" "$dict" document > "$out/plain2/proximity.out" 2>&1
python3 -I -B "$here/ngram.py" "$out/plain2/scores" > "$out/plain2/ngram.out" 2>&1
echo DIAGNOSTIC_DONE

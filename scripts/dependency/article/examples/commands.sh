#!/usr/bin/env bash
# The shell commands of the article, as it writes them, with the released
# command of one version first on the PATH and its Python package as
# `python`. The dictionary and the model are downloaded into the release
# directory (LINDERA_DICTIONARIES_DIR), not into the default place; the
# release directory of ../setup.sh has them already, and the commands say so.
#
#     bash commands.sh <release directory> <python of the venv>
#
# `pip install lindera` is left out: the venv of ../setup.sh has the package
# of the version.
set -u
release=$1
python=$2
here=$(dirname "$(readlink -f "$0")")
PATH=$(dirname "$(find "$release/cli" -type f -name lindera | head -1)"):$PATH
export LINDERA_DICTIONARIES_DIR=$release/dictionaries
unset LINDERA_DATA_DIR
python() { "$python" "$@"; }

DICT=$(lindera dictionary download ipadic)
MODEL=$(lindera dependency download ipadic)

echo '--- parse'
echo '太郎は花子が読んでいる本を母に渡した。' \
    | lindera dependency parse --dict "$DICT" --model "$MODEL"

echo '--- the program'
python "$here/dependency.py" "$DICT" "$MODEL"

echo '--- json'
echo '彼は赤い花を見た。' | lindera tokenize --dict "$DICT" --output json \
    --token-filter "japanese_dependency:{\"model\":\"$MODEL\"}"

echo '--- pairs'
echo '犬が猫を追いかけた。' | lindera tokenize --dict "$DICT" --output wakati \
    --token-filter "japanese_dependency:{\"model\":\"$MODEL\"}" \
    --token-filter 'japanese_dependency_pair:{"form":"word_particle"}'

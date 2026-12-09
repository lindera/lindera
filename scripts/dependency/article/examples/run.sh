#!/usr/bin/env bash
# Runs the released command of a release directory of ../setup.sh, with the
# dictionary and the model of that directory.
#
#     bash run.sh <release directory> <arguments of lindera>...
#
# The text is read from the standard input. In the arguments, DICT stands for
# the directory of the dictionary and MODEL for the model file.
set -u
release=$1
shift
bin=$(find "$release/cli" -type f -name lindera | head -1)
dict=$release/dictionaries/ipadic
model=$release/dictionaries/dependency-ipadic/dependency.model
export LINDERA_DICTIONARIES_DIR=$release/dictionaries
unset LINDERA_DATA_DIR
args=()
for one in "$@"; do
    one=${one//DICT/$dict}
    one=${one//MODEL/$model}
    args+=("$one")
done
"$bin" "${args[@]}"

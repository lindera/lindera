#!/usr/bin/env bash
# Prepares data/ for the scripts of the article: the released command of a
# version of Lindera for Linux x86_64, with the dictionary (IPADIC) and the
# dependency model that it downloads, and a venv with the Python package
# `lindera` of the same version.
#
#     bash scripts/dependency/article/setup.sh <version> [<python>]
#
# Writes data/release-<version>/ (cli/lindera, dictionaries/ipadic and
# dictionaries/dependency-ipadic) and data/venv-<version>/, made with <python>
# (python3 by default; the article used CPython 3.12). Nothing is installed
# elsewhere: the dictionary and the model go to the release directory, not to
# the default place of `lindera dictionary download`.
set -eu
version=$1
python=${2:-python3}
here=$(dirname "$(readlink -f "$0")")
release=$here/data/release-$version
venv=$here/data/venv-$version
mkdir -p "$release/cli" "$release/dictionaries"
zip=$release/lindera-x86_64-unknown-linux-gnu-$version.zip
[ -f "$zip" ] || curl -sSfL -o "$zip" \
    "https://github.com/lindera/lindera/releases/download/v$version/lindera-x86_64-unknown-linux-gnu-$version.zip"
unzip -o -q "$zip" -d "$release/cli"
bin=$release/cli/lindera
chmod +x "$bin"
"$bin" --version
export LINDERA_DICTIONARIES_DIR=$release/dictionaries
unset LINDERA_DATA_DIR
echo "dictionary: $("$bin" dictionary download ipadic)"
echo "model: $("$bin" dependency download ipadic)"
[ -x "$venv/bin/python" ] || "$python" -m venv "$venv"
"$venv/bin/python" -m pip install --quiet --disable-pip-version-check "lindera==$version"
"$venv/bin/python" -c 'import importlib.metadata as m; print("python package: lindera", m.version("lindera"))'
echo SETUP_DONE

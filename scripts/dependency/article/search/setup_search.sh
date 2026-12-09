#!/usr/bin/env bash
# The data of the chapter on search, into data/ of the article (ignored by
# git): lindera-sqlite at the commit the article measured with, its extension
# built against the version of Lindera of the article, and the two splits of
# JQaRA.
#
#     bash scripts/dependency/article/search/setup_search.sh [<version of Lindera, default 7.4.0>]
#
# Writes data/lindera-sqlite/ (the sources at commit 7ae60f6, whose
# requirement on lindera is pinned to the version), the extension in
# data/target-sqlite/release/liblindera_sqlite.so (with IPADIC and its model of
# dependencies embedded), and data/jqara/{dev,test}-00000-of-00001.parquet
# (https://huggingface.co/datasets/hotchpotch/JQaRA). The articles of
# Wikinews are fetched by wikinews/fetch_wikinews.py.
set -eu
version=${1:-7.4.0}
here=$(dirname "$(readlink -f "$0")")
data=$(readlink -f "$here/..")/data
commit=7ae60f698fbfc742af37dbdbd850b3862b574c72
checkout=$data/lindera-sqlite
mkdir -p "$data/jqara"
if [ ! -f "$checkout/Cargo.toml" ]; then
    mkdir -p "$checkout"
    curl -sSfL "https://github.com/lindera/lindera-sqlite/archive/$commit.tar.gz" \
        | tar -xz -C "$checkout" --strip-components=1
fi
# The sources ask for lindera "7.3.0", which accepts a later 7.x: pin the version of the article.
sed -i -E "s/^lindera = \"=?[0-9.]+\"$/lindera = \"=$version\"/" "$checkout/Cargo.toml"
grep -q "^lindera = \"=$version\"$" "$checkout/Cargo.toml"
# The checkout lies under the workspace of this repository: make it a workspace of its own.
grep -q '^\[workspace\]' "$checkout/Cargo.toml" || printf '\n[workspace]\n' >> "$checkout/Cargo.toml"
cargo build --release --features=embed-ipadic,embed-dependency-ipadic \
    --manifest-path "$checkout/Cargo.toml" --target-dir "$data/target-sqlite"
cargo tree --manifest-path "$checkout/Cargo.toml" --features=embed-ipadic,embed-dependency-ipadic \
    -i lindera --depth 0 | head -n 1
for split in dev test; do
    file=$data/jqara/$split-00000-of-00001.parquet
    [ -f "$file" ] || curl -sSfL -o "$file" \
        "https://huggingface.co/datasets/hotchpotch/JQaRA/resolve/main/data/$split-00000-of-00001.parquet"
done
ls -l "$data/target-sqlite/release/liblindera_sqlite.so" "$data/jqara"
echo SETUP_SEARCH_DONE

#!/usr/bin/env bash
#
# Checks that a directory holds the assets of a release, all of them and
# nothing else (#1413).
#
# release.yml builds the assets in separate jobs and gathers them in the
# `release-assets` job. This script runs there on all of them, before
# anything is uploaded, and on a dry run (workflow_dispatch) as well, so that
# a build that stops producing its asset, or produces another name, fails
# before the release exists. `release-assets` then uploads the dictionaries,
# the dependency models and the CLI archives to a draft release, and
# `release-binding-assets` uploads the archives of the C library and the PIE
# binaries once the crates are published (#1668). That job runs this script
# again on the names of the assets of the release, as empty files, so that
# it fails unless the release has every asset; the script reads no content.
#
# Usage:
#   scripts/check_release_assets.sh <dir> <version>
#
# Example:
#   scripts/check_release_assets.sh release-assets 7.0.0
#
# Expects, directly in <dir>:
#   - lindera-<dictionary>-<version>.zip for each official dictionary
#   - lindera-dependency-<dictionary>-<version>.zip, the model of
#     lindera-dependency for ipadic, unidic, unidic-cwj and unidic-csj
#   - lindera-<target>-<version>.zip for each target of the CLI
#   - lindera-c-<target>-<version>.zip, the C library, for each of the same
#     targets but the musl ones
#   - twenty-four PIE binaries, php_lindera-v<version>_php*.zip (the tag as PIE looks
#     it up; php_lindera-v<version>-dev_php*.zip on a dry run)
#
# The wheels, the sdist and the gem are no assets: PyPI and RubyGems have
# them (#1609). Any file this script does not expect fails the check.
#
# Prints one line per kind. The lists and counts follow the matrices of
# build-dictionary, build-dependency-model, build, build-lindera-c and
# build-php-binaries in release.yml: update them together.

set -euo pipefail

usage() {
  echo "Usage: $(basename "$0") <dir> <version>" >&2
  exit 1
}

if [ "$#" -ne 2 ]; then
  usage
fi

dir=$1
version=$2

if [ ! -d "$dir" ]; then
  echo "error: $dir is not a directory" >&2
  exit 1
fi

dictionaries="ipadic ipadic-neologd unidic unidic-cwj unidic-csj sudachidict jumandic ko-dic cc-cedict jieba"
# The dictionaries lindera-dependency has a model for.
models="ipadic unidic unidic-cwj unidic-csj"
targets="x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-unknown-linux-musl aarch64-unknown-linux-musl aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc aarch64-pc-windows-msvc"
pie_binaries=24

failed=0
expected=0

# Fails the check, after every kind has been reported.
fail() {
  echo "error: $1" >&2
  failed=1
}

# Checks that each of the named files exists.
check_files() {
  local kind=$1
  shift
  local found=0
  local name
  for name in "$@"; do
    expected=$((expected + 1))
    if [ -f "$dir/$name" ]; then
      found=$((found + 1))
    else
      fail "$kind: $name is missing"
    fi
  done
  echo "$kind: $found of $#"
}

# Checks that the files matching a pattern are as many as expected.
check_count() {
  local kind=$1
  local pattern=$2
  local want=$3
  local found
  found=$(find "$dir" -maxdepth 1 -type f -name "$pattern" | wc -l | tr -d ' ')
  expected=$((expected + want))
  if [ "$found" -ne "$want" ]; then
    fail "$kind: expected $want files matching $pattern, found $found"
  fi
  echo "$kind: $found of $want"
}

names=()
for dictionary in $dictionaries; do
  names+=("lindera-$dictionary-$version.zip")
done
check_files "dictionaries" "${names[@]}"
names=()
for dictionary in $models; do
  names+=("lindera-dependency-$dictionary-$version.zip")
done
check_files "dependency models" "${names[@]}"

names=()
for target in $targets; do
  names+=("lindera-$target-$version.zip")
done
check_files "CLI archives" "${names[@]}"

# The C library is built for the targets of the CLI but the musl ones.
names=()
for target in $targets; do
  case "$target" in
    *-musl) ;;
    *) names+=("lindera-c-$target-$version.zip") ;;
  esac
done
check_files "C library archives" "${names[@]}"

check_count "PIE binaries" "php_lindera-v${version}*_php*.zip" "$pie_binaries"

# Anything else would be uploaded to the release with the assets.
total=$(find "$dir" -mindepth 1 -maxdepth 1 | wc -l | tr -d ' ')
if [ "$total" -ne "$expected" ]; then
  fail "$dir holds $total entries, expected $expected"
  find "$dir" -mindepth 1 -maxdepth 1 | sort >&2
fi
echo "total: $total of $expected"

exit "$failed"

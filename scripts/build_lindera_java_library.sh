#!/usr/bin/env bash
#
# Builds the JNI library of lindera-java (the crate lindera-java, with its
# default features) for a target, as the jar of a release has it, and puts it
# where the jar carries it: <output dir>/<os>-<arch>/<library> (#1542).
#
# Usage:
#   scripts/build_lindera_java_library.sh <target> <output dir>
#
# Example:
#   scripts/build_lindera_java_library.sh x86_64-unknown-linux-gnu target/java-native
#
# On Linux the library needs glibc 2.34 or later, as the library of the C
# API: the highest version of GLIBC its symbols ask for is checked, and so
# are the libraries it links to (glibc's alone).
#
# Runs from the workspace root, on Linux, on macOS and on Windows (Git Bash),
# with the Rust target installed.

set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "Usage: $(basename "$0") <target> <output dir>" >&2
  exit 1
fi

target=$1
output=$2

# The directory of the platform in the jar (NativeLibrary.platform) and the
# name of the library, as Cargo names it.
case "$target" in
x86_64-unknown-linux-gnu) platform=linux-x86_64 file=liblindera_java.so ;;
aarch64-unknown-linux-gnu) platform=linux-aarch64 file=liblindera_java.so ;;
x86_64-apple-darwin) platform=macos-x86_64 file=liblindera_java.dylib ;;
aarch64-apple-darwin) platform=macos-aarch64 file=liblindera_java.dylib ;;
x86_64-pc-windows-msvc) platform=windows-x86_64 file=lindera_java.dll ;;
aarch64-pc-windows-msvc) platform=windows-aarch64 file=lindera_java.dll ;;
*)
  echo "error: the jar of lindera-java has no library for $target" >&2
  exit 1
  ;;
esac

# The output may be relative: it is read before the directory changes.
mkdir -p "$output"
output="$(cd "$output" && pwd)"
cd "$(dirname "${BASH_SOURCE[0]}")/.."

cargo build --locked --release -p lindera-java --target "$target"
built="target/$target/release/$file"
if [ ! -f "$built" ]; then
  echo "error: cargo built no $built" >&2
  exit 1
fi

case "$target" in
*-linux-gnu)
  # glibc 2.34 or later, as the library of the C API.
  objdump -p "$built" | awk '/NEEDED/ {print $2}'
  if objdump -p "$built" | awk '/NEEDED/ {print $2}' |
    grep -v -E '^(libc|libm|libgcc_s|libpthread|libdl|librt|ld-linux)'; then
    echo "error: $built links to a library that is not glibc's" >&2
    exit 1
  fi
  max="$(objdump -T "$built" | grep -o 'GLIBC_[0-9][0-9.]*' | sort -uV | tail -1)"
  echo "--- the highest GLIBC symbol version of $file: $max ---"
  if [ "$(printf '%s\n' "${max#GLIBC_}" 2.34 | sort -V | tail -1)" != 2.34 ]; then
    echo "error: $built needs $max, newer than glibc 2.34" >&2
    exit 1
  fi
  ;;
esac

mkdir -p "$output/$platform"
cp "$built" "$output/$platform/$file"
echo "--- $output/$platform/$file ---"

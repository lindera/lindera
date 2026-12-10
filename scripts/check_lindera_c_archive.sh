#!/usr/bin/env bash
#
# Checks an archive of lindera-c that scripts/build_lindera_c_archive.sh
# wrote, as a user gets it: it is extracted to a directory of its own, its
# files must be those of its target and nothing else, its pkg-config files
# must point to where it was extracted, and the examples are compiled and
# linked against its libraries and, when the machine can run the target,
# run (lindera-c/tests/archive) (#1538). On Linux and macOS, an example is
# also built with the flags of lindera-static.pc alone, and must run
# without the shared library (#1540).
#
# Usage:
#   scripts/check_lindera_c_archive.sh <archive> <target> <run|link>
#
# Example:
#   scripts/check_lindera_c_archive.sh dist/lindera-c-x86_64-unknown-linux-gnu-1.2.3.zip x86_64-unknown-linux-gnu run
#
# `run` builds the examples and runs them. `link` builds them and does not
# run them: for a target this machine cannot run (aarch64-pc-windows-msvc on
# an x86_64 runner).
#
# Needs CMake 3.22 or later, a C and a C++ compiler for the target, and
# Python 3 to extract the zip; on Linux, pkg-config too. Runs from the
# workspace root, on Linux, on macOS and on Windows (Git Bash, with the
# MSVC compiler).
#
# Environment:
#   CMAKE, CTEST  The commands to run. Default: cmake, ctest.
#   CC            The C compiler that builds the example with
#                 lindera-static.pc. Default: cc.

set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "Usage: $(basename "$0") <archive> <target> <run|link>" >&2
  exit 1
fi

archive=$1
target=$2
mode=$3

case "$mode" in
  run | link) ;;
  *)
    echo "error: the third argument is run or link: $mode" >&2
    exit 1
    ;;
esac
if [ ! -f "$archive" ]; then
  echo "error: $archive is not a file" >&2
  exit 1
fi

cmake="${CMAKE:-cmake}"
ctest="${CTEST:-ctest}"
# The first of python3 and python that runs as Python 3: on Windows, python3
# can be a stub that is found and runs nothing.
python=""
for candidate in python3 python; do
  if "$candidate" -c 'import sys; sys.exit(sys.version_info[0] != 3)' > /dev/null 2>&1; then
    python=$candidate
    break
  fi
done
if [ -z "$python" ]; then
  echo "error: Python 3 is needed to extract the zip" >&2
  exit 1
fi

# The archive is read before the directory changes: its path may be relative.
archive="$(cd "$(dirname "$archive")" && (pwd -W 2>/dev/null || pwd))/$(basename "$archive")"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
work="$root/target/capi/archive-check"
name="$(basename "$archive" .zip)"
prefix="$work/extracted/$name"

rm -rf "$work"
mkdir -p "$work/extracted"
"$python" - "$archive" "$work/extracted" <<'PYTHON'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as archive:
    archive.extractall(sys.argv[2])
PYTHON

# ── The files ───────────────────────────────────────────────────────────────
# One directory, named as the archive, with the files of the target and
# nothing else: what is in the archive is what a release ships.
case "$target" in
  *-pc-windows-msvc)
    libraries=(bin/lindera.dll lib/lindera.def lib/lindera.dll.lib lib/lindera.lib)
    ;;
  *-apple-darwin)
    libraries=(lib/liblindera.a lib/liblindera.dylib lib/pkgconfig/lindera-static.pc)
    ;;
  *-linux-gnu)
    libraries=(lib/liblindera.a lib/liblindera.so lib/pkgconfig/lindera-static.pc)
    ;;
  *)
    echo "error: no list of files for the target $target" >&2
    exit 1
    ;;
esac
export LC_ALL=C
expected="$(printf '%s\n' LICENSE README.md include/lindera.h lib/pkgconfig/lindera.pc "${libraries[@]}" | sort)"
if [ ! -d "$prefix" ]; then
  echo "error: the archive does not hold the directory $name" >&2
  ls "$work/extracted" >&2
  exit 1
fi
found="$(cd "$prefix" && find . -type f | sed 's|^\./||' | sort)"
entries="$(find "$work/extracted" -mindepth 1 -maxdepth 1 | wc -l | tr -d ' ')"
echo "--- $name ---"
echo "$found"
if [ "$found" != "$expected" ] || [ "$entries" -ne 1 ]; then
  echo "error: the files of $name are not those of $target ($entries entries at the top):" >&2
  echo "expected:"$'\n'"$expected" >&2
  exit 1
fi

# ── The pkg-config files ────────────────────────────────────────────────────
# `prefix` is the directory of the file, not the directory of the build.
case "$target" in
  *-pc-windows-msvc) pcs=(lindera.pc) ;;
  *) pcs=(lindera.pc lindera-static.pc) ;;
esac
for file in "${pcs[@]}"; do
  pc="$prefix/lib/pkgconfig/$file"
  # shellcheck disable=SC2016 # `${pcfiledir}` is for pkg-config, not the shell.
  if ! tr -d '\r' < "$pc" | grep -qxF 'prefix=${pcfiledir}/../..'; then
    echo "error: the prefix of $pc is not the directory of the archive:" >&2
    grep '^prefix=' "$pc" >&2 || true
    exit 1
  fi
done
# Where pkg-config is, it must give the directory the archive was extracted
# to. Not on Windows, whose programs are not built through pkg-config: the
# one a runner has is not asked.
case "$target" in
  *-pc-windows-msvc) with_pkg_config=0 ;;
  *) with_pkg_config=1 ;;
esac
if [ "$with_pkg_config" -eq 1 ] && command -v pkg-config > /dev/null 2>&1; then
  includedir="$(PKG_CONFIG_PATH="$prefix/lib/pkgconfig" pkg-config --variable=includedir lindera)"
  if [ ! -f "$includedir/lindera.h" ]; then
    echo "error: pkg-config gives $includedir, which has no lindera.h" >&2
    exit 1
  fi
  echo "--- pkg-config: includedir is $includedir ---"
fi

# ── The static library through pkg-config (Linux and macOS) ─────────────────
# An example built with the flags of lindera-static.pc and nothing else
# links liblindera.a, though the shared library is in the same directory:
# the program does not name the shared library, and runs without a
# variable that says where it is.
if [ "$with_pkg_config" -eq 1 ]; then
  if command -v pkg-config > /dev/null 2>&1; then
    mkdir -p "$work/static-pc"
    program="$work/static-pc/build_dictionary"
    read -r -a flags <<< "$(PKG_CONFIG_PATH="$prefix/lib/pkgconfig" pkg-config --cflags --libs lindera-static)"
    "${CC:-cc}" -o "$program" lindera-c/examples/build_dictionary.c "${flags[@]}"
    case "$target" in
      *-apple-darwin) needed="$(otool -L "$program")" ;;
      *) needed="$(objdump -p "$program" | grep NEEDED || true)" ;;
    esac
    if grep -q 'liblindera' <<< "$needed"; then
      echo "error: the program built with lindera-static.pc needs the shared library:" >&2
      echo "$needed" >&2
      exit 1
    fi
    if [ "$mode" = "run" ]; then
      fixture="$root/resources/connection_id_mapping"
      printed="$(env -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH "$program" \
        "$fixture/source" "$fixture/metadata.json" "$work/static-pc/built")"
      if ! grep -q '^EOS$' <<< "$printed"; then
        echo "error: the program built with lindera-static.pc did not print its tokens:" >&2
        echo "$printed" >&2
        exit 1
      fi
      echo "--- lindera-static.pc: built, without the shared library, and run ---"
    else
      echo "--- lindera-static.pc: built, without the shared library, and not run ---"
    fi
  else
    case "$target" in
      *-linux-gnu)
        echo "error: pkg-config is needed to check lindera-static.pc" >&2
        exit 1
        ;;
    esac
    echo "--- pkg-config is not installed: lindera-static.pc is not tried ---"
  fi
fi

# ── The install name (macOS) ────────────────────────────────────────────────
# A program records the name the library gives itself: with the path of the
# build it would look for the library where it was built.
case "$target" in
  *-apple-darwin)
    install_name="$(otool -D "$prefix/lib/liblindera.dylib" | tail -n 1)"
    if [ "$install_name" != "@rpath/liblindera.dylib" ]; then
      echo "error: the install name of liblindera.dylib is $install_name" >&2
      exit 1
    fi
    echo "--- install name: $install_name ---"
    ;;
esac

# ── The examples ────────────────────────────────────────────────────────────
configure=(-S lindera-c/tests/archive -B "$work/build" -DLINDERA_PREFIX="$prefix"
  -DCMAKE_BUILD_TYPE=Release)
case "$target" in
  aarch64-pc-windows-msvc)
    configure+=(-A ARM64)
    ;;
  x86_64-pc-windows-msvc)
    configure+=(-A x64)
    ;;
esac
if [ "$mode" = "link" ]; then
  configure+=(-DLINDERA_RUN=OFF)
fi
"$cmake" "${configure[@]}"
"$cmake" --build "$work/build" --config Release
if [ "$mode" = "run" ]; then
  "$ctest" --test-dir "$work/build" -C Release --output-on-failure
else
  echo "--- linked and not run: this machine does not run $target ---"
fi
echo "--- $name: checked ($mode) ---"

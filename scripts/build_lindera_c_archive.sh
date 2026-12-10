#!/usr/bin/env bash
#
# Builds the archive of lindera-c that a release ships for one target: the
# header, the libraries and the pkg-config file, as cargo-c installs them,
# in a zip that can be extracted anywhere (#1538).
#
# release.yml runs it for each target of its matrix, and regression.yml for
# the system of each of its runners, so that an archive that no longer builds
# shows before a release. scripts/check_lindera_c_archive.sh checks what it
# wrote.
#
# Usage:
#   scripts/build_lindera_c_archive.sh <target> <version> <output dir>
#
# Example:
#   scripts/build_lindera_c_archive.sh x86_64-unknown-linux-gnu 1.2.3 dist
#
# Writes <output dir>/lindera-c-<target>-<version>.zip, which holds one
# directory of that name:
#
#   include/lindera.h
#   lib/liblindera.so, liblindera.a            (Linux)
#   lib/liblindera.dylib, liblindera.a         (macOS)
#   bin/lindera.dll, lib/lindera.dll.lib, lib/lindera.lib, lib/lindera.def
#                                              (Windows)
#   lib/pkgconfig/lindera.pc
#   lib/pkgconfig/lindera-static.pc            (Linux and macOS)
#   LICENSE, README.md
#
# No archive is built for a musl target. A shared library is not built for
# it, and a program that links the static library needs an unwinder, which
# the musl C toolchain of a distribution does not always have: the archive
# would have to ship one. A library for musl is built from the sources.
#
# Two things are changed in what cargo-c installed, so that the directory
# works wherever it is extracted:
#
#   - `prefix` of lindera.pc, which cargo-c sets to the directory of the
#     build, becomes `${pcfiledir}/../..`: the directory the archive was
#     extracted to.
#   - The install name of liblindera.dylib, which is the path of the build,
#     becomes `@rpath/liblindera.dylib`.
#
# And one file is added for Linux and macOS: lindera-static.pc, the
# pkg-config file of the static library, which names liblindera.a by its
# path (scripts/write_lindera_static_pc.sh). With lindera.pc a linker takes
# the shared library, which is in the same directory.
#
# The libraries are those `cargo cinstall` builds from the sources, with the
# default features and no dictionary embedded.
#
# Needs cargo-c (`make setup-lindera-c-tools`), the Rust target, and Python
# 3 for the zip, which every runner has. Runs from the workspace root, on
# Linux, on macOS and on Windows (Git Bash).

set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "Usage: $(basename "$0") <target> <version> <output dir>" >&2
  exit 1
fi

target=$1
version=$2
out=$3

case "$target" in
  *-musl)
    echo "error: no archive of lindera-c is built for a musl target: $target" >&2
    exit 1
    ;;
esac

# The output directory is read before the directory changes: it may be
# relative.
mkdir -p "$out"
out="$(cd "$out" && (pwd -W 2>/dev/null || pwd))"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"

name="lindera-c-$target-$version"
target_dir="target/capi"
work="$root/$target_dir/archive"
stage="$work/$name"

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
  echo "error: Python 3 is needed to write the zip" >&2
  exit 1
fi

rm -rf "$work"
mkdir -p "$work"

# A release build with the default features (the training and the token
# filter japanese_dependency) and no embedded dictionary, as the command of
# a release is built.
cargo cinstall --locked --release -p lindera-c --target "$target" --target-dir "$target_dir" \
  --prefix "$stage" --libdir lib

# The pkg-config file: `prefix` is the directory the archive is extracted to.
pc="$stage/lib/pkgconfig/lindera.pc"
if ! grep -q '^prefix=' "$pc"; then
  echo "error: $pc has no prefix line" >&2
  exit 1
fi
# shellcheck disable=SC2016 # `${pcfiledir}` is for pkg-config, not the shell.
sed 's|^prefix=.*$|prefix=${pcfiledir}/../..|' "$pc" > "$pc.new"
mv "$pc.new" "$pc"

case "$target" in
  *-apple-darwin)
    install_name_tool -id @rpath/liblindera.dylib "$stage/lib/liblindera.dylib"
    scripts/write_lindera_static_pc.sh "$stage"
    ;;
  *-linux-gnu)
    scripts/write_lindera_static_pc.sh "$stage"
    ;;
  *-pc-windows-msvc)
    # cargo-c installs the debug information of the DLL too. An archive has
    # none, as the archive of the command has none.
    rm -f "$stage/bin/lindera.pdb"
    ;;
esac

cp LICENSE "$stage/LICENSE"
cp lindera-c/README.md "$stage/README.md"

# Python writes the zip on every system (the Windows runners have no zip
# command), with the files in a fixed order.
archive="$out/$name.zip"
rm -f "$archive"
"$python" - "$work" "$name" "$archive" <<'PYTHON'
import pathlib
import sys
import zipfile

work, name, archive = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
files = sorted(path for path in (work / name).rglob("*") if path.is_file())
with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as output:
    for path in files:
        output.write(path, path.relative_to(work).as_posix())
print(f"{archive}: {len(files)} files")
for path in files:
    print(f"  {path.relative_to(work).as_posix()}")
PYTHON

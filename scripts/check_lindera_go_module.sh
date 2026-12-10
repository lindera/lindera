#!/usr/bin/env bash
#
# Checks that a Go program uses lindera-go with the C library as the
# installation page says: from a module of its own, the example of the Quick
# Start (lindera-go/examples/tokenize) is built with the settings of the page
# and run with a dictionary (#1540).
#
# Usage:
#   scripts/check_lindera_go_module.sh <library> <target> <dictionary>
#
# Examples:
#   scripts/check_lindera_go_module.sh \
#     target/capi/dist/lindera-c-x86_64-unknown-linux-gnu-1.2.3.zip \
#     x86_64-unknown-linux-gnu \
#     target/capi/archive-check/build/output/shared/built
#   scripts/check_lindera_go_module.sh target/capi/stage x86_64-unknown-linux-gnu embedded://ipadic
#
# <library> is an archive of a release, which
# scripts/build_lindera_c_archive.sh wrote for the system this machine runs
# and which is extracted, or a directory the library is installed in, with
# the files of an archive (scripts/test_lindera_go.sh passes the one of the
# tests).
#
# <dictionary> is a directory that holds a built dictionary, or
# `embedded://<name>`. The library of an archive has no embedded dictionary:
# the check of the archive (scripts/check_lindera_c_archive.sh) builds the
# one of resources/connection_id_mapping where the first example shows. The
# text that is tokenized is 東京都, which both that dictionary and IPADIC
# read as 東京 and 都.
#
# The module of the program requires lindera-go at the version of the
# sources. By default it replaces it with the directory of this repository:
# before a release the version has no tag to fetch. With
# LINDERA_GO_SOURCE=proxy it fetches the version from the module proxy, as a
# user does, which the release workflow does once it has tagged the module.
#
# On Linux and macOS the program must not name the shared library (the
# package links the static one by default), and it runs with nothing set;
# it is then built a second time with the build tag lindera_dynamic, must
# name the shared library, and runs where the loader finds it
# (LD_LIBRARY_PATH on Linux, a run path on macOS). On Windows it links the
# DLL, which is found through PATH.
#
# Needs Go (the version of lindera-go/go.mod or later), a C compiler for cgo
# (on Windows, a MinGW gcc), Python 3 to extract the zip and, on Linux and
# macOS, pkg-config. Runs from the workspace root, on Linux, on macOS and on
# Windows (Git Bash).
#
# Environment:
#   GO                 The go command. Default: go.
#   LINDERA_GO_SOURCE  Where the module of lindera-go comes from: `checkout`
#                      (the directory of this repository) or `proxy` (the
#                      version of the sources, from GOPROXY). Default:
#                      checkout.
#   GOPROXY, GOSUMDB   With LINDERA_GO_SOURCE=proxy, the proxy and the
#                      checksum database. Default: those of the go command
#                      (proxy.golang.org and sum.golang.org).

set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "Usage: $(basename "$0") <archive> <target> <dictionary>" >&2
  exit 1
fi

archive=$1
target=$2
dictionary=$3
go="${GO:-go}"
source="${LINDERA_GO_SOURCE:-checkout}"
case "$source" in
  checkout | proxy) ;;
  *)
    echo "error: LINDERA_GO_SOURCE is $source, neither checkout nor proxy" >&2
    exit 1
    ;;
esac

if [ ! -f "$archive" ] && [ ! -d "$archive" ]; then
  echo "error: $archive is neither an archive nor a directory" >&2
  exit 1
fi
case "$dictionary" in
  embedded://*) ;;
  *)
    if [ ! -d "$dictionary" ]; then
      echo "error: $dictionary is not a directory" >&2
      exit 1
    fi
    ;;
esac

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

# The paths are read before the directory changes: they may be relative.
if [ -d "$archive" ]; then
  archive="$(cd "$archive" && (pwd -W 2>/dev/null || pwd))"
else
  archive="$(cd "$(dirname "$archive")" && (pwd -W 2>/dev/null || pwd))/$(basename "$archive")"
fi
case "$dictionary" in
  embedded://*) ;;
  *) dictionary="$(cd "$dictionary" && (pwd -W 2>/dev/null || pwd))" ;;
esac
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
work="$root/target/capi/go-module-check"
module="$work/tokenize"

rm -rf "$work"
mkdir -p "$work/extracted" "$module"
if [ -d "$archive" ]; then
  name="$(basename "$archive")"
  prefix="$archive"
else
  name="$(basename "$archive" .zip)"
  prefix="$work/extracted/$name"
  "$python" - "$archive" "$work/extracted" <<'PYTHON'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as archive:
    archive.extractall(sys.argv[2])
PYTHON
fi
if [ ! -f "$prefix/include/lindera.h" ]; then
  echo "error: $prefix has no include/lindera.h" >&2
  exit 1
fi

# ── The module of the program ───────────────────────────────────────────────
version="$(sed -n 's/^const ModuleVersion = "\(.*\)"$/\1/p' lindera-go/version.go | tr -d '\r')"
path="$(sed -n 's/^module \(.*\)$/\1/p' lindera-go/go.mod | tr -d '\r')"
go_version="$(sed -n 's/^go \(.*\)$/\1/p' lindera-go/go.mod | tr -d '\r')"
if [ -z "$version" ] || [ -z "$path" ] || [ -z "$go_version" ]; then
  echo "error: the version, the path or the Go version of lindera-go was not read" >&2
  exit 1
fi
cp lindera-go/examples/tokenize/main.go "$module/main.go"
cat > "$module/go.mod" <<EOF
module example.com/tokenize

go $go_version

require $path v$version
EOF
if [ "$source" = checkout ]; then
  echo "replace $path => $root/lindera-go" >> "$module/go.mod"
fi

# ── What the installation page tells a user to set ──────────────────────────
case "$target" in
  *-pc-windows-msvc)
    export CGO_CFLAGS="-I$prefix/include"
    export CGO_LDFLAGS="-L$prefix/bin"
    program="$module/tokenize.exe"
    ;;
  *-apple-darwin | *-linux-gnu)
    export PKG_CONFIG_PATH="$prefix/lib/pkgconfig"
    program="$module/tokenize"
    ;;
  *)
    echo "error: lindera-go is not set up for the target $target" >&2
    exit 1
    ;;
esac
# A build cache of its own: the go command does not rebuild a package when
# the library it links is another one, and the tests of lindera-go link the
# library of the tests.
export GOCACHE="$work/go-cache"
export GOFLAGS=-mod=mod
if [ "$source" = checkout ]; then
  # The module has no dependency to fetch.
  export GOPROXY=off
else
  # A module cache of its own, so that the version comes from the proxy and
  # not from a cache another check filled, which the next check can remove
  # (the go command makes the files of a module cache read-only).
  export GOMODCACHE="$work/go-mod-cache" GOFLAGS="-mod=mod -modcacherw"
fi

echo "--- $("$go" version), $target, lindera-go from the $source ---"
(cd "$module" && "$go" build -o "$program" .)

# ── The libraries the program names ─────────────────────────────────────────
case "$target" in
  *-apple-darwin) needed="$(otool -L "$program")" ;;
  *-linux-gnu) needed="$(objdump -p "$program" | grep NEEDED || true)" ;;
  *) needed="" ;;
esac
if grep -q 'liblindera' <<< "$needed"; then
  echo "error: the program needs the shared library, though the package links the static one by default:" >&2
  echo "$needed" >&2
  exit 1
fi

# ── Run ─────────────────────────────────────────────────────────────────────
case "$target" in
  *-pc-windows-msvc)
    # Windows finds a DLL through PATH.
    PATH="$(cd "$prefix/bin" && pwd):$PATH"
    export PATH
    ;;
esac
# Runs the program given, with the variables given before it, and checks what
# it prints: two tokens, each with its details, and the end. The details
# after the first fields are those of the dictionary.
tab="$(printf '\t')"
run_program() {
  local printed line
  local lines=()
  printed="$("$@" "$dictionary" 東京都 | tr -d '\r')"
  echo "$printed"
  while IFS= read -r line; do
    lines+=("$line")
  done <<< "$printed"
  if [ "${#lines[@]}" -ne 3 ] ||
    [[ "${lines[0]}" != "東京${tab}名詞,固有名詞,地域,一般,"* ]] ||
    [[ "${lines[1]}" != "都${tab}名詞,"* ]] ||
    [ "${lines[2]}" != "EOS" ]; then
    echo "error: the program did not print the tokens 東京 and 都 with their details, then EOS" >&2
    exit 1
  fi
}
run_program env -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH "$program"
echo "--- $name: a Go program was built with it and run ---"

# ── The shared library (Linux and macOS) ────────────────────────────────────
# The build tag lindera_dynamic links the shared library: the program names
# it, and runs where the loader finds it.
case "$target" in
  *-apple-darwin)
    # The library of an archive names itself @rpath/liblindera.dylib: the
    # program gets a run path to its directory.
    (cd "$module" && CGO_LDFLAGS="-Wl,-rpath,$prefix/lib" "$go" build -tags lindera_dynamic -o "$program-dynamic" .)
    needed="$(otool -L "$program-dynamic")"
    ;;
  *-linux-gnu)
    (cd "$module" && "$go" build -tags lindera_dynamic -o "$program-dynamic" .)
    needed="$(objdump -p "$program-dynamic" | grep NEEDED || true)"
    ;;
  *)
    exit 0
    ;;
esac
if ! grep -q 'liblindera' <<< "$needed"; then
  echo "error: the program built with the tag lindera_dynamic does not need the shared library:" >&2
  echo "$needed" >&2
  exit 1
fi
run_program env -u DYLD_LIBRARY_PATH LD_LIBRARY_PATH="$prefix/lib" "$program-dynamic"
echo "--- $name: with the tag lindera_dynamic, the program needs the shared library and runs ---"

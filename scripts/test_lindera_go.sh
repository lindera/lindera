#!/usr/bin/env bash
#
# Runs the tests of lindera-go, the Go binding, against the library of the C
# API as a user gets it: cargo-c builds lindera-c and installs the header and
# the libraries into a directory under target/capi, as
# scripts/test_lindera_c.sh does, and the go command builds the package
# against that directory (#1540).
#
# Usage:
#   scripts/test_lindera_go.sh
#
# It runs, in lindera-go:
#
#   - `go vet`;
#   - the tests under the race detector, with the static library on Linux
#     and macOS (the default of the package) and the DLL on Windows;
#   - on Linux and macOS, the tests once more with GOEXPERIMENT=cgocheck2,
#     which checks the rules of cgo on pointers, and GOGC=1, which collects
#     garbage all the time, so that an object of the library that is freed
#     too early is found; and once more with the shared library (the build
#     tag lindera_dynamic);
#   - the example of the Quick Start, built from a module of its own
#     (scripts/check_lindera_go_module.sh).
#
# A test that is skipped fails the run: here the library has everything the
# tests need, so a skip is a test that silently did not run.
#
# Needs cargo-c (`make setup-lindera-c-tools`), Go (the version of
# lindera-go/go.mod or later), a C compiler for cgo (on Windows, a MinGW gcc)
# and, on Linux and macOS, pkg-config. Runs from the workspace root, on
# Linux, on macOS and on Windows (Git Bash).
#
# Environment:
#   LINDERA_C_TEST_FEATURES  The features lindera-c is built with. They must
#                            have `test-hooks`, which a test calls, and
#                            `embed-ipadic`, the dictionary of the tests.
#                            Default: embed-ipadic,train,dependency,test-hooks.
#   GO                       The go command. Default: go.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

features="${LINDERA_C_TEST_FEATURES:-embed-ipadic,train,dependency,test-hooks}"
go="${GO:-go}"

for feature in test-hooks embed-ipadic; do
  case ",$features," in
  *,"$feature",*) ;;
  *)
    echo "error: LINDERA_C_TEST_FEATURES must have $feature: $features" >&2
    exit 1
    ;;
  esac
done

case "$(uname -s)" in
Linux) system=linux ;;
Darwin) system=macos ;;
MINGW* | MSYS* | CYGWIN*) system=windows ;;
*)
  echo "error: the tests of lindera-go are not set up for $(uname -s)" >&2
  exit 1
  ;;
esac

# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
target_dir="target/capi"
prefix="$root/$target_dir/stage"

# ── Install ─────────────────────────────────────────────────────────────────
# A debug build, as the C tests have. The directory is emptied first, so that
# a file an earlier run installed and this one does not is not found.
rm -rf "$prefix"
cargo cinstall --locked --debug -p lindera-c --features "$features" \
  --target-dir "$target_dir" --prefix "$prefix" --libdir lib

# ── How the package finds the library ───────────────────────────────────────
# What the installation page tells a user to set.
if [[ "$system" == "windows" ]]; then
  export CGO_CFLAGS="-I$prefix/include"
  export CGO_LDFLAGS="-L$prefix/bin"
  # The DLL is found through PATH when a test program starts.
  PATH="$(pwd)/$target_dir/stage/bin:$PATH"
  export PATH
  libraries=("$prefix/bin/lindera.dll")
else
  # The pkg-config file of the static library, which the archive of a
  # release has and cargo-c does not write.
  scripts/write_lindera_static_pc.sh "$prefix"
  export PKG_CONFIG_PATH="$prefix/lib/pkgconfig"
  libraries=("$prefix"/lib/liblindera.*)
fi

# The go command does not rebuild a package when the library it links has
# changed: the build cache is one of its own for each build of the library,
# and those of the earlier builds are removed.
key="$(cat "${libraries[@]}" | cksum | tr ' ' '-')"
cache="$root/$target_dir/go-cache"
mkdir -p "$cache"
for old in "$cache"/*; do
  if [[ -d "$old" && "$(basename "$old")" != "$key" ]]; then
    rm -rf "$old"
  fi
done
export GOCACHE="$cache/$key"

# The library is the one of the tests: it has the embedded IPADIC and the
# function of `test-hooks`, which the build tag lets the tests use.
tags=lindera_test_library
export GOFLAGS="-tags=$tags"

echo "--- $("$go" version), $system ---"

# ── go vet ──────────────────────────────────────────────────────────────────
(cd lindera-go && "$go" vet ./...)
echo "--- go vet: ok ---"

# ── The tests ───────────────────────────────────────────────────────────────
# Runs `go test` in lindera-go with the arguments after the name of the run.
go_test() {
  local name="$1"
  shift
  local log="$root/$target_dir/go-test-$name.log"
  if ! (cd lindera-go && "$go" test -count=1 -v "$@" ./...) > "$log" 2>&1; then
    cat "$log"
    echo "error: the tests of lindera-go failed ($name)" >&2
    exit 1
  fi
  if grep -q -e '--- SKIP' "$log"; then
    grep -e '--- SKIP' -A 1 "$log" >&2
    echo "error: a test of lindera-go was skipped ($name)" >&2
    exit 1
  fi
  echo "--- go test ($name): $(grep -c -e '--- PASS' "$log") passed ---"
}

go_test race -race

if [[ "$system" != "windows" ]]; then
  GOEXPERIMENT=cgocheck2 GOGC=1 go_test cgocheck

  # The shared library, which the loader finds through LD_LIBRARY_PATH on
  # Linux; on macOS the library cargo-c installed names its own path.
  LD_LIBRARY_PATH="$prefix/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
    go_test dynamic -tags "$tags,lindera_dynamic"
fi

# ── A program of its own ────────────────────────────────────────────────────
# The example of the Quick Start, built from a module of its own against the
# library that was installed and run with its embedded dictionary, as
# scripts/check_lindera_go_module.sh builds it against an archive of a
# release.
host="$(rustc -vV | sed -n 's/^host: //p')"
scripts/check_lindera_go_module.sh "$prefix" "$host" embedded://ipadic

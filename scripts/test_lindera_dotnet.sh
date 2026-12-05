#!/usr/bin/env bash
#
# Runs the tests of lindera-dotnet, the .NET binding, against the library of
# the C API as a user gets it: cargo-c builds lindera-c and installs the
# header and the libraries into a directory under target/capi, as
# scripts/test_lindera_c.sh does, and the tests load that library (#1541).
#
# Usage:
#   scripts/test_lindera_dotnet.sh
#
# It runs, in lindera-dotnet:
#
#   - the build of the library, the tests and the example, with the warnings
#     as errors (the trimming and Native AOT analyzers among them);
#   - the tests (xUnit on Microsoft.Testing.Platform), with the library next
#     to them, where .NET finds it as it finds the library of a program;
#   - the package: `dotnet pack` with the library of this machine, which a
#     project of its own adds and runs the example of the Quick Start with
#     (scripts/check_lindera_dotnet_package.sh).
#
# On Linux a test that is skipped fails the run: there the library and the
# machine have everything the tests need, so a skip is a test that silently
# did not run. Elsewhere the tests of the memory, which read /proc, skip.
#
# The library is installed in target/capi/stage-dotnet, of its own: the
# scripts of the C and Go tests empty target/capi/stage and install it
# again.
#
# Needs cargo-c (`make setup-lindera-c-tools`) and the .NET SDK 10 or later.
# Runs from the workspace root, on Linux, on macOS and on Windows (Git Bash).
#
# Environment:
#   LINDERA_C_TEST_FEATURES  The features lindera-c is built with. They must
#                            have `test-hooks`, which a test calls,
#                            `embed-ipadic`, the dictionary of the tests, and
#                            `dependency`, for the dependency of tokens.
#                            Default: embed-ipadic,train,dependency,test-hooks.
#   DOTNET                   The dotnet command. Default: dotnet.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

features="${LINDERA_C_TEST_FEATURES:-embed-ipadic,train,dependency,test-hooks}"
dotnet="${DOTNET:-dotnet}"

for feature in test-hooks embed-ipadic dependency; do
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
  echo "error: the tests of lindera-dotnet are not set up for $(uname -s)" >&2
  exit 1
  ;;
esac

# The tools send no telemetry and print no banner.
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
target_dir="target/capi"
prefix="$root/$target_dir/stage-dotnet"

# ── Install ─────────────────────────────────────────────────────────────────
# A debug build, as the C tests have. The directory is emptied first, so that
# a file an earlier run installed and this one does not is not found.
rm -rf "$prefix"
cargo cinstall --locked --debug -p lindera-c --features "$features" \
  --target-dir "$target_dir" --prefix "$prefix" --libdir lib

case "$system" in
linux) library="$prefix/lib/liblindera.so" ;;
macos) library="$prefix/lib/liblindera.dylib" ;;
windows) library="$prefix/bin/lindera.dll" ;;
esac
if [[ ! -f "$library" ]]; then
  echo "error: cargo-c installed no $library" >&2
  exit 1
fi

echo "--- dotnet $("$dotnet" --version), $system ---"

# ── Build ───────────────────────────────────────────────────────────────────
# The solution: the library, the tests (with the library of the C API copied
# next to them) and the example.
"$dotnet" build lindera-dotnet/Lindera.slnx -c Debug -p:LinderaNativeLibrary="$library"
echo "--- dotnet build: ok ---"

# ── The tests ───────────────────────────────────────────────────────────────
# `dotnet test` runs from lindera-dotnet, whose global.json selects
# Microsoft.Testing.Platform.
log="$root/$target_dir/dotnet-test.log"
if ! (cd lindera-dotnet && "$dotnet" test --project tests/Lindera.Tests/Lindera.Tests.csproj -c Debug --no-build) > "$log" 2>&1; then
  cat "$log"
  echo "error: the tests of lindera-dotnet failed" >&2
  exit 1
fi
# A number of the summary of the run. The output has the escapes of colors
# when the CI runs it, which are taken away first.
summary() { # <name>
  perl -pe 's/\e\[[0-9;]*m//g' "$log" | sed -n "s/^ *$1: *\([0-9][0-9]*\).*/\1/p" | tail -1
}
total="$(summary total)"
succeeded="$(summary succeeded)"
skipped="$(summary skipped)"
if [[ -z "$total" || -z "$succeeded" || -z "$skipped" ]]; then
  cat "$log"
  echo "error: no summary of the tests in $log" >&2
  exit 1
fi
if [[ "$system" == "linux" && "$skipped" != "0" ]]; then
  cat "$log"
  echo "error: $skipped tests of lindera-dotnet were skipped" >&2
  exit 1
fi
echo "--- dotnet test: $succeeded passed, $skipped skipped, of $total ---"

# ── The package ─────────────────────────────────────────────────────────────
# The example of the Quick Start, in a project of its own that adds the
# package made with the library that was installed, and run with its
# embedded dictionary, as scripts/check_lindera_dotnet_package.sh checks the
# package with an archive of a release.
host="$(rustc -vV | sed -n 's/^host: //p')"
scripts/check_lindera_dotnet_package.sh "$prefix" "$host" embedded://ipadic

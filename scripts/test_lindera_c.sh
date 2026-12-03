#!/usr/bin/env bash
#
# Runs the C tests of lindera-c (lindera-c/tests/c) against the library as a
# user gets it: cargo-c builds lindera-c and installs the header, the shared
# library, the static library and the pkg-config file into a directory under
# target/capi, and CMake compiles the tests against that directory and runs
# them with CTest, once with the shared library and once with the static one.
#
# Usage:
#   scripts/test_lindera_c.sh
#
# Needs cargo-c (`make setup-lindera-c-tools`), CMake 3.22 or later and a C
# and C++ compiler. Runs from the workspace root, on Linux, on macOS and on
# Windows (Git Bash, with the MSVC compiler).
#
# Environment:
#   LINDERA_C_TEST_FEATURES  The features lindera-c is built with. They must
#                            have `test-hooks`, which a test calls.
#                            Default: test-hooks.
#   LINDERA_C_SANITIZE       1 to build and run the tests a second time with
#                            AddressSanitizer and UndefinedBehaviorSanitizer
#                            (GCC and Clang). Default: 0.
#   LINDERA_C_VALGRIND       1 to build and run the tests once more under
#                            Valgrind (memcheck), which must be installed.
#                            Default: 0.
#   CMAKE, CTEST             The commands to run. Default: cmake, ctest.
#
# On Linux it also compares the symbols the shared library exports with
# lindera-c/abi/symbols.txt: the library must export the listed functions,
# those of `test-hooks` (lindera_test_*), and nothing else.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

features="${LINDERA_C_TEST_FEATURES:-test-hooks}"
sanitize="${LINDERA_C_SANITIZE:-0}"
valgrind="${LINDERA_C_VALGRIND:-0}"
cmake="${CMAKE:-cmake}"
ctest="${CTEST:-ctest}"

case ",$features," in
*,test-hooks,*) ;;
*)
  echo "error: LINDERA_C_TEST_FEATURES must have test-hooks: $features" >&2
  exit 1
  ;;
esac

# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
target_dir="target/capi"
prefix="$root/$target_dir/stage"

# ── Install ─────────────────────────────────────────────────────────────────
# A debug build: the tests look at what the functions do, not at their speed.
# The directory is emptied first, so that a file an earlier run installed and
# this one does not is not found by the tests.
rm -rf "$prefix"
cargo cinstall --locked --debug -p lindera-c --features "$features" \
  --target-dir "$target_dir" --prefix "$prefix" --libdir lib

echo "--- installed ---"
(cd "$prefix" && find . -type f | sort)

# ── The exported symbols (Linux) ────────────────────────────────────────────
if [[ "$(uname -s)" == "Linux" ]]; then
  export LC_ALL=C
  exported="$(nm -D --defined-only "$prefix/lib/liblindera.so" | awk '{ print $3 }' | sort)"
  listed="$(grep -v -e '^#' -e '^$' lindera-c/abi/symbols.txt | sort)"
  unexpected="$(comm -23 <(grep -v '^lindera_test_' <<<"$exported" || true) <(echo "$listed"))"
  missing="$(comm -13 <(echo "$exported") <(echo "$listed"))"
  if [[ -n "$unexpected" || -n "$missing" ]]; then
    echo "error: the symbols of liblindera.so are not those of lindera-c/abi/symbols.txt" >&2
    [[ -z "$unexpected" ]] || echo "exported and not listed:"$'\n'"$unexpected" >&2
    [[ -z "$missing" ]] || echo "listed and not exported:"$'\n'"$missing" >&2
    exit 1
  fi
  echo "--- symbols: $(grep -c '' <<<"$listed") listed, all exported, and nothing else but lindera_test_* ---"
fi

# ── Build and run the tests ─────────────────────────────────────────────────
# Runs the CMake project in the build directory $1, with the extra arguments
# of the configuration after it.
run_tests() {
  local build="$1"
  shift
  # What the tests of an earlier run wrote (a dictionary, a model, the files
  # of an export) is removed, so that a test does not pass on a file this
  # run did not write. The configuration makes the directories again.
  rm -rf "$build/output"
  "$cmake" -S lindera-c/tests/c -B "$build" -DLINDERA_PREFIX="$prefix" \
    -DCMAKE_BUILD_TYPE=Release "$@"
  "$cmake" --build "$build" --config Release
  "$ctest" --test-dir "$build" -C Release --output-on-failure
}

run_tests "$target_dir/c-tests"

if [[ "$sanitize" == "1" ]]; then
  echo "--- with AddressSanitizer and UndefinedBehaviorSanitizer ---"
  run_tests "$target_dir/c-tests-sanitize" -DLINDERA_SANITIZE=ON
fi

if [[ "$valgrind" == "1" ]]; then
  echo "--- under Valgrind ---"
  run_tests "$target_dir/c-tests-valgrind" -DLINDERA_VALGRIND=ON
fi

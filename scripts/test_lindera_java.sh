#!/usr/bin/env bash
#
# Runs the tests of lindera-java, the Java binding (#1542): cargo builds the
# JNI library of the binding (the crate lindera-java), and Maven runs the
# tests in Java and in Kotlin with that library, which the system property
# dev.lindera.library.file names.
#
# Usage:
#   scripts/test_lindera_java.sh
#
# It runs, in lindera-java:
#
#   - the tests of the Rust layer (`cargo test -p lindera-java`);
#   - the build of the Java library and of the tests, with the warnings as
#     errors, and the tests (JUnit, under -Xcheck:jni);
#   - the package: a jar with the library of this machine, which a project of
#     its own, in Java and in Kotlin, adds and runs
#     (scripts/check_lindera_java_package.sh).
#
# On Linux a test that is skipped fails the run: there the library and the
# machine have everything the tests need, so a skip is a test that silently
# did not run. Elsewhere the tests of the memory (LeakTest), which read
# /proc, skip.
#
# Needs Java 21 or later; the Maven Wrapper (lindera-java/mvnw) fetches
# Maven. Runs from the workspace root, on Linux, on macOS and on Windows
# (Git Bash).
#
# Environment:
#   LINDERA_JAVA_TEST_FEATURES  The features lindera-java is built with. They
#                               must have `test-hooks`, which the tests call,
#                               `embed-ipadic`, the dictionary of the tests,
#                               and `train` and `dependency`, which a test
#                               expects. Default:
#                               embed-ipadic,train,dependency,test-hooks.
#   LINDERA_JAVA_TEST_JVM_ARGS  Extra arguments of the JVM of the tests.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

features="${LINDERA_JAVA_TEST_FEATURES:-embed-ipadic,train,dependency,test-hooks}"

for feature in test-hooks embed-ipadic train dependency; do
  case ",$features," in
  *,"$feature",*) ;;
  *)
    echo "error: LINDERA_JAVA_TEST_FEATURES must have $feature: $features" >&2
    exit 1
    ;;
  esac
done

case "$(uname -s)" in
Linux) system=linux library_name=liblindera_java.so ;;
Darwin) system=macos library_name=liblindera_java.dylib ;;
MINGW* | MSYS* | CYGWIN*) system=windows library_name=lindera_java.dll ;;
*)
  echo "error: the tests of lindera-java are not set up for $(uname -s)" >&2
  exit 1
  ;;
esac

# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"

# ── The Rust layer ──────────────────────────────────────────────────────────
cargo test --locked -p lindera-java --features "$features"
echo "--- cargo test -p lindera-java: ok ---"

# ── The library ─────────────────────────────────────────────────────────────
# A debug build, as the tests of the other bindings have.
cargo build --locked -p lindera-java --features "$features"
library="$root/target/debug/$library_name"
if [[ ! -f "$library" ]]; then
  echo "error: cargo built no $library" >&2
  exit 1
fi

echo "--- $(java -version 2>&1 | head -1) ---"

# The Maven Wrapper downloads Maven once, without retrying: a failed download
# fails the build. Maven is fetched first, with a few attempts.
fetch_maven() {
  local attempt
  for attempt in 1 2 3; do
    if (cd lindera-java && ./mvnw -B -ntp -q --version) > /dev/null; then
      return 0
    fi
    echo "warning: the Maven Wrapper could not fetch Maven (attempt $attempt of 3)" >&2
    sleep 10
  done
  echo "error: the Maven Wrapper could not fetch Maven" >&2
  exit 1
}

fetch_maven

# ── The tests ───────────────────────────────────────────────────────────────
log="$root/target/java-test.log"
mkdir -p "$root/target"
if ! (cd lindera-java && ./mvnw -B -ntp clean verify \
  -Dlindera.library.file="$library" \
  -Dlindera.test.jvm.args="${LINDERA_JAVA_TEST_JVM_ARGS:-}") > "$log" 2>&1; then
  cat "$log"
  echo "error: the tests of lindera-java failed" >&2
  exit 1
fi
# The summary of the run: the last line "Tests run: N, Failures: 0, ...".
summary="$(perl -pe 's/\e\[[0-9;]*m//g' "$log" | sed -n 's/^\[[A-Z]*\] Tests run: \([0-9]*\), Failures: \([0-9]*\), Errors: \([0-9]*\), Skipped: \([0-9]*\)$/\1 \2 \3 \4/p' | tail -1)"
if [[ -z "$summary" ]]; then
  cat "$log"
  echo "error: no summary of the tests in $log" >&2
  exit 1
fi
read -r total failures errors skipped <<<"$summary"
if [[ "$total" == "0" || "$failures" != "0" || "$errors" != "0" ]] ||
  [[ "$system" == "linux" && "$skipped" != "0" ]]; then
  cat "$log"
  echo "error: of $total tests of lindera-java, $failures failed, $errors had errors and $skipped were skipped" >&2
  exit 1
fi
echo "--- mvn verify: $((total - skipped)) tests passed, $skipped skipped, of $total ---"

# ── The package ─────────────────────────────────────────────────────────────
# A jar with the library of this machine, which a project of its own, in
# Java and in Kotlin, adds and runs, as a user does with the jar of a
# release.
scripts/check_lindera_java_package.sh "$library" embedded://ipadic

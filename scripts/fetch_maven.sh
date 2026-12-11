#!/usr/bin/env bash
# Fetches Maven with the Maven Wrapper of lindera-java, with a few attempts.
# The wrapper downloads Maven once, without retrying: a failed download fails
# the build, so the scripts and the targets of the Makefile that run the
# wrapper run this first (#1646). Once Maven is there, it asks for nothing.
#
# Runs from any directory, on Linux, on macOS and on Windows (Git Bash).
#
#     scripts/fetch_maven.sh
set -uo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../lindera-java" || exit 1
for attempt in 1 2 3; do
  if ./mvnw -B -ntp -q --version > /dev/null; then
    exit 0
  fi
  echo "warning: the Maven Wrapper could not fetch Maven (attempt $attempt of 3)" >&2
  [ "$attempt" -lt 3 ] && sleep 10
done
echo "error: the Maven Wrapper could not fetch Maven" >&2
exit 1

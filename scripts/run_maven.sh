#!/usr/bin/env bash
# Runs the Maven Wrapper of lindera-java in a directory, with its output in a
# log, and runs it again when Maven could not download an artifact (#1670).
#
# Maven asks again when a repository answers 429, but not when it answers
# 404, which Maven Central did for a moment in a release run. It also records
# the 404 in the local repository: the same command run again fails without
# asking, unless it has -U. So a run that failed for want of an artifact is
# tried again, with -U, after a pause. Any other failure (a program that does
# not compile, a failed test) is not: it returns at once.
#
# Usage:
#   scripts/run_maven.sh <directory> <log> <arguments of Maven>...
#
# Example:
#   scripts/run_maven.sh lindera-java target/java-test.log clean verify
#
# Runs `lindera-java/mvnw -B -ntp <arguments>` in <directory> (relative to the
# current directory), writes the output of the last attempt to <log>, and
# exits with its status: the caller prints the log when it fails. Before each
# new attempt, the [ERROR] lines that show the download and a warning go to
# the standard error, so that the log of a job shows a download that failed
# even when the next attempt passed. The scripts run scripts/fetch_maven.sh
# first, which fetches Maven itself with a few attempts.
#
# Runs on Linux, on macOS and on Windows (Git Bash).
#
# Environment:
#   LINDERA_MAVEN_ATTEMPTS  The number of attempts (3 by default).
#   LINDERA_MAVEN_PAUSE     The seconds before the second attempt (30 by
#                           default); the pause before each further attempt
#                           grows by as much (60 before the third).
set -uo pipefail

if [ "$#" -lt 3 ]; then
  echo "Usage: $(basename "$0") <directory> <log> <arguments of Maven>..." >&2
  exit 1
fi

directory=$1
log=$2
shift 2
attempts="${LINDERA_MAVEN_ATTEMPTS:-3}"
pause="${LINDERA_MAVEN_PAUSE:-30}"
case "$attempts$pause" in *[!0-9]* | "")
  echo "error: LINDERA_MAVEN_ATTEMPTS and LINDERA_MAVEN_PAUSE must be numbers" >&2
  exit 1
  ;;
esac
if [ "$attempts" -lt 1 ]; then
  echo "error: LINDERA_MAVEN_ATTEMPTS must be 1 or more" >&2
  exit 1
fi
mvnw="$(cd "$(dirname "${BASH_SOURCE[0]}")/../lindera-java" && pwd)/mvnw"

# The [ERROR] lines of Maven 3.10 when an artifact could not be downloaded:
# a plugin or a dependency that was not found or not transferred, one whose
# failure the local repository recorded, and a POM that a POM needs.
download_failure='^\[ERROR\].*(could not be resolved|Could not resolve dependencies|Could not find artifact|Could not transfer artifact|during a previous attempt|Non-resolvable (parent|import) POM|Failed to read artifact descriptor)'

update=()
attempt=1
while :; do
  (cd "$directory" && "$mvnw" -B -ntp ${update[@]+"${update[@]}"} "$@") > "$log" 2>&1
  status=$?
  if [ "$status" -eq 0 ]; then
    exit 0
  fi
  if [ "$attempt" -ge "$attempts" ] || ! lines="$(grep -E "$download_failure" "$log")"; then
    exit "$status"
  fi
  wait=$((pause * attempt))
  printf '%s\n' "$lines" >&2
  echo "warning: Maven could not download an artifact (attempt $attempt of $attempts); trying again with -U in $wait seconds" >&2
  sleep "$wait"
  update=(-U)
  attempt=$((attempt + 1))
done

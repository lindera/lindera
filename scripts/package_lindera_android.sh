#!/usr/bin/env bash
#
# Makes the files of lindera-android that a release publishes to Maven Central
# (#1678), and checks the AAR (scripts/check_lindera_android_aar.sh).
#
# Usage:
#   scripts/package_lindera_android.sh <output dir>
#
# Example:
#   scripts/package_lindera_android.sh packages/android
#
# Writes in <output dir>, which is emptied of the files of other versions:
#
#   lindera-android-<version>.aar, -sources.jar, -javadoc.jar, .pom
#
# where <version> is that of the workspace (Cargo.toml).
#
# Needs a JDK (17 or later), cargo-ndk, the Rust targets of the four ABIs and
# the Android SDK (ANDROID_HOME) with what lindera-android/build.gradle.kts
# names. Runs from the workspace root.

set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "Usage: $(basename "$0") <output dir>" >&2
  exit 1
fi
mkdir -p "$1"
out="$(cd "$1" && pwd)"
cd "$(dirname "${BASH_SOURCE[0]}")/.."

version="$(grep -m1 -E '^version = "' Cargo.toml | sed -E 's/^version = "(.*)"/\1/')"
built="lindera-android/build/maven/dev/lindera/lindera-android/$version"
rm -rf lindera-android/build/maven "$out"/lindera-android-*
lindera-android/gradlew -p lindera-android --console=plain \
  publishReleasePublicationToBuildRepository
for suffix in .aar -sources.jar -javadoc.jar .pom; do
  if [ ! -f "$built/lindera-android-$version$suffix" ]; then
    ls -la "$built" >&2 || true
    echo "error: Gradle made no lindera-android-$version$suffix" >&2
    exit 1
  fi
  cp "$built/lindera-android-$version$suffix" "$out/"
done
scripts/check_lindera_android_aar.sh "$out/lindera-android-$version.aar"
echo "--- $out has the files of lindera-android $version ---"

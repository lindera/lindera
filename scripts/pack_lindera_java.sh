#!/usr/bin/env bash
#
# Makes the release of lindera-java for Maven Central (#1542): the jar with
# the native library of each platform, the jar of its sources, the jar of
# its Javadoc and its POM, in the layout of a Maven repository, which
# scripts/publish_lindera_java.sh signs and uploads.
#
# Usage:
#   scripts/pack_lindera_java.sh <native dir> <version> <output dir>
#
# Example:
#   scripts/pack_lindera_java.sh target/java-native 7.4.0 target/java-release
#
# <native dir> holds the libraries of the platforms, <os>-<arch>/<library>,
# as scripts/build_lindera_java_library.sh writes them. Every platform of the
# release must be there (LINDERA_JAVA_PLATFORMS, separated by spaces, names
# others, for a check on one machine). <version> must be the version of
# lindera-java/pom.xml, which scripts/bump-up-version.sh writes.
#
# The output is <output dir>/dev/lindera/lindera/<version>/ with
# lindera-<version>.jar, -sources.jar, -javadoc.jar and .pom.
#
# Needs Java 21 or later; the Maven Wrapper of lindera-java fetches Maven.

set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "Usage: $(basename "$0") <native dir> <version> <output dir>" >&2
  exit 1
fi

native=$1
version=$2
output=$3
platforms="${LINDERA_JAVA_PLATFORMS:-linux-x86_64 linux-aarch64 macos-x86_64 macos-aarch64 windows-x86_64 windows-aarch64}"

native="$(cd "$native" && (pwd -W 2>/dev/null || pwd))"
mkdir -p "$output"
output="$(cd "$output" && (pwd -W 2>/dev/null || pwd))"
cd "$(dirname "${BASH_SOURCE[0]}")/.."

pom_version="$(sed -n 's:^  <version>\(.*\)</version>$:\1:p' lindera-java/pom.xml | head -1)"
if [ "$pom_version" != "$version" ]; then
  echo "error: lindera-java/pom.xml is version $pom_version, not $version" >&2
  exit 1
fi

# Every platform of the release, and nothing else.
expected=""
for platform in $platforms; do
  case "$platform" in
  windows-*) file=lindera_java.dll ;;
  macos-*) file=liblindera_java.dylib ;;
  *) file=liblindera_java.so ;;
  esac
  if [ ! -f "$native/$platform/$file" ]; then
    find "$native"
    echo "error: there is no $platform/$file in $native" >&2
    exit 1
  fi
  expected="$expected$platform/$file"$'\n'
done
found="$(cd "$native" && find . -type f | sed 's:^\./::' | sort)"
if [ "$found" != "$(printf '%s' "$expected" | sort)" ]; then
  echo "$found"
  echo "error: $native has other files than the libraries of $platforms" >&2
  exit 1
fi

# The Maven Wrapper downloads Maven once, without retrying: Maven is fetched
# first, with a few attempts.
for attempt in 1 2 3; do
  if (cd lindera-java && ./mvnw -B -ntp -q --version) > /dev/null; then
    break
  fi
  if [ "$attempt" = 3 ]; then
    echo "error: the Maven Wrapper could not fetch Maven" >&2
    exit 1
  fi
  sleep 10
done

log="$output/pack.log"
(cd lindera-java && ./mvnw -B -ntp clean package source:jar-no-fork javadoc:jar \
  -DskipTests -Dlindera.native.dir="$native") > "$log" 2>&1 || {
  cat "$log"
  echo "error: the jars were not made" >&2
  exit 1
}

bundle="$output/dev/lindera/lindera/$version"
rm -rf "$output/dev"
mkdir -p "$bundle"
for suffix in "" -sources -javadoc; do
  jar="lindera-java/target/lindera-$version$suffix.jar"
  if [ ! -f "$jar" ]; then
    ls -la lindera-java/target
    echo "error: there is no $jar" >&2
    exit 1
  fi
  cp "$jar" "$bundle/"
done
cp lindera-java/pom.xml "$bundle/lindera-$version.pom"

# The jar has the library of each platform.
entries="$(jar tf "$bundle/lindera-$version.jar" | tr -d '\r')"
while IFS= read -r library; do
  [ -n "$library" ] || continue
  if ! grep -qx "dev/lindera/native/$library" <<< "$entries"; then
    echo "error: the jar has no dev/lindera/native/$library" >&2
    exit 1
  fi
done <<< "$expected"
ls -la "$bundle"
echo "--- $bundle ---"

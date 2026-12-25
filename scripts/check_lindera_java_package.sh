#!/usr/bin/env bash
#
# Checks that a program on the JVM uses the jar of lindera-java as the
# installation page says: the jar is made with the native library of this
# machine, a Maven project of its own adds it (one in Java, one in Kotlin),
# and the program loads the library from the jar and tokenizes (#1542).
#
# Usage:
#   scripts/check_lindera_java_package.sh <library> <dictionary>
#
# Example:
#   scripts/check_lindera_java_package.sh target/debug/liblindera_java.so embedded://ipadic
#
# <library> is the native library of lindera-java built for the system this
# machine runs (scripts/test_lindera_java.sh passes the one of the tests), or
# a directory of the libraries of the platforms, <os>-<arch>/<library>, as
# scripts/build_lindera_java_library.sh writes them, which must have the one
# of this machine: the jar carries them all.
# <dictionary> is a directory that holds a built dictionary, or
# `embedded://<name>` for one the library embeds.
#
# The program in Java is the example of the Quick Start
# (lindera-java/examples/tokenize/Tokenize.java), and the one in Kotlin
# tokenizes the same text. They tokenize the text of the example, which is in
# their sources: Java on Windows reads the arguments of a command line in the
# code page of the system, which may not have Japanese.
#
# The jar carries the library in dev/lindera/native/<os>-<arch>/, and the
# programs run with nothing set: the Java library copies the library out of
# the jar and loads it. Then the program runs with the settings that name a
# library of one's own: with a file that is not there it must fail and name
# the file, and with the library it must run.
#
# The jar is installed in a local repository of its own, which reads the
# other artifacts from the local repository of the user (~/.m2/repository)
# and writes nothing there. The check prints how many files of artifacts it
# downloaded into its own. Maven runs through scripts/run_maven.sh, which
# tries a run again when an artifact could not be downloaded.
#
# Needs Java 21 or later; the Maven Wrapper of lindera-java fetches Maven.
# Runs from the workspace root, on Linux, on macOS and on Windows (Git Bash).
#
# Environment:
#   LINDERA_JAVA_JAR     A jar made already (that of a release, which
#                        scripts/pack_lindera_java.sh made), which is checked
#                        and installed instead of one made here.
#   LINDERA_JAVA_SOURCE  `local` (the default: the jar made here or
#                        LINDERA_JAVA_JAR) or `central`: the jar of Maven
#                        Central, of the version of lindera-java/pom.xml, as a
#                        user gets it.
#   LINDERA_JAVA_TOKENS  `ipadic` (the default): the tokens of IPADIC, with
#                        their details; or `any`: tokens and EOS, for another
#                        dictionary (the small one of the check of a C archive).

set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "Usage: $(basename "$0") <library> <dictionary>" >&2
  exit 1
fi

library=$1
dictionary=$2
source="${LINDERA_JAVA_SOURCE:-local}"
tokens="${LINDERA_JAVA_TOKENS:-ipadic}"
if [ ! -f "$library" ] && [ ! -d "$library" ]; then
  echo "error: $library is neither a library nor a directory of libraries" >&2
  exit 1
fi
case "$source" in local | central) ;; *)
  echo "error: LINDERA_JAVA_SOURCE is $source, neither local nor central" >&2
  exit 1
  ;;
esac
case "$tokens" in ipadic | any) ;; *)
  echo "error: LINDERA_JAVA_TOKENS is $tokens, neither ipadic nor any" >&2
  exit 1
  ;;
esac

case "$(uname -s)" in
Linux) system=linux name=liblindera_java.so ;;
Darwin) system=macos name=liblindera_java.dylib ;;
MINGW* | MSYS* | CYGWIN*) system=windows name=lindera_java.dll ;;
*)
  echo "error: the jar of lindera-java has no library for $(uname -s)" >&2
  exit 1
  ;;
esac
case "$(uname -m)" in
x86_64 | amd64) arch=x86_64 ;;
aarch64 | arm64) arch=aarch64 ;;
*)
  echo "error: the jar of lindera-java has no library for $(uname -m)" >&2
  exit 1
  ;;
esac
platform="$system-$arch"

# The paths are read before the directory changes: they may be relative.
library="$(cd "$(dirname "$library")" && (pwd -W 2>/dev/null || pwd))/$(basename "$library")"
case "$dictionary" in
embedded://*) ;;
*) dictionary="$(cd "$dictionary" && (pwd -W 2>/dev/null || pwd))" ;;
esac
given_jar=""
if [ -n "${LINDERA_JAVA_JAR:-}" ]; then
  given_jar="$(cd "$(dirname "$LINDERA_JAVA_JAR")" && (pwd -W 2>/dev/null || pwd))/$(basename "$LINDERA_JAVA_JAR")"
fi
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
work="$root/target/java-package-check"
user_repository="$HOME/.m2/repository"
if command -v cygpath > /dev/null 2>&1; then
  user_repository="$(cygpath -m "$user_repository")"
fi

rm -rf "$work"
mkdir -p "$work/native/$platform" "$work/java/src/main/java" "$work/kotlin/src/main/kotlin/check"
if [ -d "$library" ]; then
  cp -R "$library"/. "$work/native/"
else
  cp "$library" "$work/native/$platform/$name"
fi
# The library of this machine, which the settings of a library of one's own
# name below.
library="$work/native/$platform/$name"
if [ ! -f "$library" ]; then
  find "$work/native"
  echo "error: there is no library for $platform" >&2
  exit 1
fi

# Maven with the local repository of the check, which reads what it lacks
# from that of the user first, with its output in a log. A run that could not
# download an artifact is tried again (scripts/run_maven.sh, #1670).
maven() { # <directory> <log> <arguments>...
  local directory=$1 log=$2
  shift 2
  scripts/run_maven.sh "$directory" "$log" \
    -Dmaven.repo.local="$work/repository" -Dmaven.repo.local.tail="$user_repository" "$@"
}

# The Maven Wrapper downloads Maven once, without retrying: a failed download
# fails the build. Maven is fetched first, with a few attempts.
scripts/fetch_maven.sh

# ── The jar ─────────────────────────────────────────────────────────────────
version="$(sed -n 's:^  <version>\(.*\)</version>$:\1:p' lindera-java/pom.xml | head -1)"
if [ -n "$given_jar" ]; then
  jar="$given_jar"
elif [ "$source" = local ]; then
  maven lindera-java "$work/package.log" clean package -DskipTests -Dlindera.native.dir="$work/native" || {
    cat "$work/package.log"
    echo "error: the jar was not made" >&2
    exit 1
  }
  jar="$root/lindera-java/target/lindera-$version.jar"
fi
if [ "$source" = central ]; then
  # The jar of Maven Central, which the projects below resolve: it is the
  # one that was checked before it was published.
  jar="$work/repository/dev/lindera/lindera/$version/lindera-$version.jar"
  echo "--- the jar lindera-$version comes from Maven Central ---"
else
if [ ! -f "$jar" ]; then
  echo "error: there is no $jar" >&2
  exit 1
fi

# The entries of the jar: the classes, the library of each platform of the
# native directory, and the manifest with the name of the module; nothing of
# the tests.
entries="$(jar tf "$jar" | tr -d '\r')"
expected=(dev/lindera/Lindera.class dev/lindera/Version.class)
while IFS= read -r file; do
  expected+=("dev/lindera/native/${file#"$work/native/"}")
done < <(find "$work/native" -type f | sort)
for entry in "${expected[@]}"; do
  if ! grep -qx "$entry" <<< "$entries"; then
    echo "$entries"
    echo "error: the jar has no $entry" >&2
    exit 1
  fi
done
if grep -q 'Test\|LoadProbe\|HeldObject' <<< "$entries"; then
  echo "$entries"
  echo "error: the jar has classes of the tests" >&2
  exit 1
fi
mkdir -p "$work/manifest"
(cd "$work/manifest" && jar xf "$jar" META-INF/MANIFEST.MF)
manifest="$(tr -d '\r' < "$work/manifest/META-INF/MANIFEST.MF")"
if ! grep -qx 'Automatic-Module-Name: dev.lindera' <<< "$manifest"; then
  echo "$manifest"
  echo "error: the manifest of the jar names no module dev.lindera" >&2
  exit 1
fi
echo "--- the jar lindera-$version has the libraries of $(find "$work/native" -type f | wc -l | tr -d ' ') platforms ---"

maven lindera-java "$work/install.log" org.apache.maven.plugins:maven-install-plugin:3.2.0:install-file \
  -Dfile="$jar" -DpomFile="$root/lindera-java/pom.xml" || {
  cat "$work/install.log"
  echo "error: the jar was not installed in $work/repository" >&2
  exit 1
}
fi

# ── The programs of their own ───────────────────────────────────────────────
# A project in Java and one in Kotlin, which add dev.lindera:lindera and print
# the version of the library; Maven copies their dependencies, and `java`
# runs them as a program is run, with the native access enabled.
project() { # <directory> <name> <extra build>
  cat > "$1/pom.xml" <<XML
<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>check</groupId>
  <artifactId>$2</artifactId>
  <version>1.0.0</version>
  <properties>
    <project.build.sourceEncoding>UTF-8</project.build.sourceEncoding>
    <maven.compiler.release>21</maven.compiler.release>
  </properties>
  <dependencies>
    <dependency>
      <groupId>dev.lindera</groupId>
      <artifactId>lindera</artifactId>
      <version>$version</version>
    </dependency>
$3
  </dependencies>
  <build>
    <plugins>
      <plugin>
        <groupId>org.apache.maven.plugins</groupId>
        <artifactId>maven-dependency-plugin</artifactId>
        <version>3.11.0</version>
      </plugin>
$4
    </plugins>
  </build>
</project>
XML
}
project "$work/java" check-java "" ""
cp lindera-java/examples/tokenize/Tokenize.java "$work/java/src/main/java/"
kotlin_version="$(sed -n 's:^    <kotlin.version>\(.*\)</kotlin.version>$:\1:p' lindera-java/pom.xml)"
project "$work/kotlin" check-kotlin "    <dependency>
      <groupId>org.jetbrains.kotlin</groupId>
      <artifactId>kotlin-stdlib</artifactId>
      <version>$kotlin_version</version>
    </dependency>" "      <plugin>
        <groupId>org.jetbrains.kotlin</groupId>
        <artifactId>kotlin-maven-plugin</artifactId>
        <version>$kotlin_version</version>
        <configuration>
          <jvmTarget>21</jvmTarget>
          <sourceDirs>
            <sourceDir>\${project.basedir}/src/main/kotlin</sourceDir>
          </sourceDirs>
        </configuration>
        <executions>
          <execution>
            <id>compile</id>
            <goals>
              <goal>compile</goal>
            </goals>
          </execution>
        </executions>
      </plugin>"
cat > "$work/kotlin/src/main/kotlin/check/Main.kt" <<'KOTLIN'
package check

import dev.lindera.TokenizerBuilder

fun main(args: Array<String>) {
    TokenizerBuilder().setDictionary(args[0]).use { builder ->
        builder.build().use { tokenizer ->
            // A String of Kotlin, not a String!: the package is @NullMarked.
            val surfaces: List<String> = tokenizer.tokenize("関西国際空港限定トートバッグ").map { it.surface() }
            println(surfaces.joinToString("/"))
        }
    }
}
KOTLIN

classpath_separator=":"
[ "$system" = windows ] && classpath_separator=";"
for language in java kotlin; do
  maven "$work/$language" "$work/$language.log" package dependency:copy-dependencies || {
    cat "$work/$language.log"
    echo "error: the program in $language did not build with the jar" >&2
    exit 1
  }
done

# What the check downloaded: the files of the artifacts in its local
# repository but the jar of Lindera, which it installed (or, from Maven
# Central, downloaded on purpose). The user repository is read where it is,
# so a job whose cache has what the check needs downloads none (#1670). The
# directories of Maven itself at the top (their names begin with a dot) are
# not counted: the list of the plugin prefixes of Maven Central (.meta/),
# which Maven fetches into the local repository of the check even when the
# user repository has it, and the files of its locks on Windows (.locks/).
downloaded="$(cd "$work/repository" && find . -type f ! -path './dev/lindera/*' ! -path './.*/*' |
  sed 's:^\./::' | sort)"
count=0
[ -n "$downloaded" ] && count="$(wc -l <<< "$downloaded" | tr -d ' ')"
echo "--- the check downloaded $count files of artifacts from the remote repositories ---"
if [ "$count" != 0 ]; then
  sed 's:/[^/]*$::' <<< "$downloaded" | sort -u
fi

# Runs the program in a language with the dictionary, with
# LINDERA_JAVA_LIBRARY_FILE set to a value (none when it is empty) and the
# arguments of the JVM given, and prints what it printed, the standard error
# with it. The standard output is UTF-8, which the console of Windows may not
# be by default.
run() { # <language> <LINDERA_JAVA_LIBRARY_FILE> <jvm arguments>...
  local language=$1 variable=$2
  shift 2
  local main=Tokenize
  [ "$language" = kotlin ] && main=check.MainKt
  local classpath="$work/$language/target/classes$classpath_separator$work/$language/target/dependency/*"
  local environment=(env -u LINDERA_JAVA_LIBRARY_FILE)
  [ -n "$variable" ] && environment=(env LINDERA_JAVA_LIBRARY_FILE="$variable")
  "${environment[@]}" java --enable-native-access=ALL-UNNAMED -Dstdout.encoding=UTF-8 "$@" \
    -Ddev.lindera.library.dir="$work/extracted" -cp "$classpath" "$main" "$dictionary" 2>&1 | tr -d '\r'
}

# What the example prints: each token with its details, then EOS, and
# nothing else (no warning of the JVM). With another dictionary than IPADIC,
# tokens of a surface and details, and EOS.
tab="$(printf '\t')"
tokens_printed() { # <printed>
  local line
  local lines=()
  while IFS= read -r line; do
    lines+=("$line")
  done <<< "$1"
  if [ "$tokens" = any ]; then
    [ "${#lines[@]}" -ge 2 ] && [ "${lines[${#lines[@]} - 1]}" = "EOS" ] || return 1
    for line in "${lines[@]:0:${#lines[@]}-1}"; do
      [[ "$line" == ?*"${tab}"?* ]] || return 1
    done
    return 0
  fi
  [ "${#lines[@]}" -eq 4 ] &&
    [[ "${lines[0]}" == "関西国際空港${tab}名詞,"* ]] &&
    [[ "${lines[1]}" == "限定${tab}名詞,"* ]] &&
    [[ "${lines[2]}" == "トートバッグ${tab}名詞,"* ]] &&
    [ "${lines[3]}" = "EOS" ]
}

# The library of the jar, with nothing set.
printed="$(run java "" || true)"
if ! tokens_printed "$printed"; then
  echo "$printed"
  echo "error: the example did not print the tokens with their details, then EOS, alone" >&2
  exit 1
fi
copies="$(find "$work/extracted" -name "$name" | wc -l | tr -d ' ')"
if [ "$copies" != "1" ]; then
  find "$work/extracted"
  echo "error: the library was copied out of the jar $copies times, not once" >&2
  exit 1
fi
echo "--- the example of the Quick Start added the jar, loaded its library and tokenized ---"

# Again: the copy is used again, not written anew.
copy="$(find "$work/extracted" -name "$name")"
touch -t 200001010000 "$copy"
printed="$(run java "" || true)"
if ! tokens_printed "$printed" || [ -n "$(find "$copy" -newer "$jar")" ]; then
  echo "$printed"
  ls -la "$(dirname "$copy")"
  echo "error: the second run did not load the copy of the first" >&2
  exit 1
fi
echo "--- a second run loaded the same copy ---"

printed="$(run kotlin "" || true)"
kotlin_printed=false
if [ "$tokens" = any ]; then
  [[ "$printed" == ?* && "$printed" != *$'\n'* && "$printed" != *Exception* ]] && kotlin_printed=true
elif [ "$printed" = "関西国際空港/限定/トートバッグ" ]; then
  kotlin_printed=true
fi
if [ "$kotlin_printed" != true ]; then
  echo "$printed"
  echo "error: the program in Kotlin did not print the surfaces of the tokens alone" >&2
  exit 1
fi
echo "--- a program in Kotlin added the jar and tokenized ---"

# A library of one's own: a file that is not there is an error that names
# it, by the system property and by the environment variable, and the
# library given runs.
missing="$work/no-such-library"
for printed in "$(run java "" -Ddev.lindera.library.file="$missing" || true)" \
  "$(run java "$missing" || true)"; do
  if tokens_printed "$printed" || ! grep -q "no-such-library" <<< "$printed"; then
    echo "$printed"
    echo "error: with a setting naming a file that is not there, the program did not fail naming it" >&2
    exit 1
  fi
done
printed="$(run java "$library" || true)"
if ! tokens_printed "$printed"; then
  echo "$printed"
  echo "error: the program did not run with LINDERA_JAVA_LIBRARY_FILE naming the library" >&2
  exit 1
fi
echo "--- dev.lindera.library.file and LINDERA_JAVA_LIBRARY_FILE choose the library ---"

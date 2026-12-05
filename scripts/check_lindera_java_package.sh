#!/usr/bin/env bash
#
# Checks that a program on the JVM uses the jar of lindera-java as the
# installation page says: the jar is made with the native library of this
# machine, a Maven project of its own adds it (one in Java, one in Kotlin),
# and the program loads the library from the jar (#1542).
#
# Usage:
#   scripts/check_lindera_java_package.sh <library>
#
# Example:
#   scripts/check_lindera_java_package.sh target/debug/liblindera_java.so
#
# <library> is the native library of lindera-java built for the system this
# machine runs (scripts/test_lindera_java.sh passes the one of the tests).
#
# The jar carries the library in dev/lindera/native/<os>-<arch>/, and the
# programs run with nothing set: the Java library copies the library out of
# the jar and loads it. Then the program runs with the settings that name a
# library of one's own: with a file that is not there it must fail and name
# the file, and with the library it must run.
#
# The jar is installed in a local repository of its own, which reads the
# other artifacts from the local repository of the user (~/.m2/repository)
# and writes nothing there.
#
# Needs Java 21 or later; the Maven Wrapper of lindera-java fetches Maven.
# Runs from the workspace root, on Linux, on macOS and on Windows (Git Bash).

set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "Usage: $(basename "$0") <library>" >&2
  exit 1
fi

library=$1
if [ ! -f "$library" ]; then
  echo "error: $library is not a file" >&2
  exit 1
fi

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

# The path is read before the directory changes: it may be relative.
library="$(cd "$(dirname "$library")" && (pwd -W 2>/dev/null || pwd))/$(basename "$library")"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
work="$root/target/java-package-check"
user_repository="$HOME/.m2/repository"
if command -v cygpath > /dev/null 2>&1; then
  user_repository="$(cygpath -m "$user_repository")"
fi

rm -rf "$work"
mkdir -p "$work/native/$platform" "$work/java/src/main/java/check" "$work/kotlin/src/main/kotlin/check"
cp "$library" "$work/native/$platform/$name"

# Maven with the local repository of the check, which reads what it lacks
# from that of the user first.
maven() { # <directory> <arguments>...
  local directory=$1
  shift
  (cd "$directory" && "$root/lindera-java/mvnw" -B -ntp \
    -Dmaven.repo.local="$work/repository" -Dmaven.repo.local.tail="$user_repository" "$@")
}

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

# ── The jar ─────────────────────────────────────────────────────────────────
maven lindera-java clean package -DskipTests -Dlindera.native.dir="$work/native" \
  > "$work/package.log" 2>&1 || {
  cat "$work/package.log"
  echo "error: the jar was not made" >&2
  exit 1
}
version="$(sed -n 's:^  <version>\(.*\)</version>$:\1:p' lindera-java/pom.xml | head -1)"
jar="lindera-java/target/lindera-$version.jar"
if [ ! -f "$jar" ]; then
  ls -la lindera-java/target
  echo "error: there is no $jar" >&2
  exit 1
fi

# The entries of the jar: the classes, the library of this machine, and the
# manifest with the name of the module; nothing of the tests.
entries="$(jar tf "$jar" | tr -d '\r')"
for entry in dev/lindera/Lindera.class dev/lindera/Version.class "dev/lindera/native/$platform/$name"; do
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
(cd "$work/manifest" && jar xf "$root/$jar" META-INF/MANIFEST.MF)
manifest="$(tr -d '\r' < "$work/manifest/META-INF/MANIFEST.MF")"
if ! grep -qx 'Automatic-Module-Name: dev.lindera' <<< "$manifest"; then
  echo "$manifest"
  echo "error: the manifest of the jar names no module dev.lindera" >&2
  exit 1
fi
echo "--- the jar lindera-$version has the library for $platform ---"

maven lindera-java org.apache.maven.plugins:maven-install-plugin:3.2.0:install-file \
  -Dfile="$root/$jar" -DpomFile="$root/lindera-java/pom.xml" > "$work/install.log" 2>&1 || {
  cat "$work/install.log"
  echo "error: the jar was not installed in $work/repository" >&2
  exit 1
}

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
cat > "$work/java/src/main/java/check/Main.java" <<'JAVA'
package check;

import dev.lindera.Lindera;

public final class Main {
  public static void main(String[] args) {
    System.out.println("Lindera " + Lindera.version());
  }
}
JAVA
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

import dev.lindera.Lindera

fun main() {
    // A String of Kotlin, not a String!: the package is @NullMarked.
    val version: String = Lindera.version()
    println("Lindera $version")
}
KOTLIN

classpath_separator=":"
[ "$system" = windows ] && classpath_separator=";"
for language in java kotlin; do
  maven "$work/$language" package dependency:copy-dependencies > "$work/$language.log" 2>&1 || {
    cat "$work/$language.log"
    echo "error: the program in $language did not build with the jar" >&2
    exit 1
  }
done

# Runs the program in a language, with LINDERA_JAVA_LIBRARY_FILE set to a
# value (none when it is empty) and the arguments of the JVM given, and prints
# what it printed, the standard error with it.
run() { # <language> <LINDERA_JAVA_LIBRARY_FILE> <jvm arguments>...
  local language=$1 variable=$2
  shift 2
  local main=check.Main
  [ "$language" = kotlin ] && main=check.MainKt
  local classpath="$work/$language/target/classes$classpath_separator$work/$language/target/dependency/*"
  local environment=(env -u LINDERA_JAVA_LIBRARY_FILE)
  [ -n "$variable" ] && environment=(env LINDERA_JAVA_LIBRARY_FILE="$variable")
  "${environment[@]}" java --enable-native-access=ALL-UNNAMED "$@" \
    -Ddev.lindera.library.dir="$work/extracted" -cp "$classpath" "$main" 2>&1 | tr -d '\r'
}

# The library of the jar, with nothing set: the program prints the version
# and nothing else (no warning of the JVM).
printed="$(run java "" || true)"
if [ "$printed" != "Lindera $version" ]; then
  echo "$printed"
  echo "error: the program in Java did not print the version $version alone" >&2
  exit 1
fi
copies="$(find "$work/extracted" -name "$name" | wc -l | tr -d ' ')"
if [ "$copies" != "1" ]; then
  find "$work/extracted"
  echo "error: the library was copied out of the jar $copies times, not once" >&2
  exit 1
fi
echo "--- a program in Java added the jar and loaded its library ---"

# Again: the copy is used again, not written anew.
copy="$(find "$work/extracted" -name "$name")"
touch -t 200001010000 "$copy"
printed="$(run java "" || true)"
if [ "$printed" != "Lindera $version" ] || [ -n "$(find "$copy" -newer "$jar")" ]; then
  echo "$printed"
  ls -la "$(dirname "$copy")"
  echo "error: the second run did not load the copy of the first" >&2
  exit 1
fi
echo "--- a second run loaded the same copy ---"

printed="$(run kotlin "" || true)"
if [ "$printed" != "Lindera $version" ]; then
  echo "$printed"
  echo "error: the program in Kotlin did not print the version $version alone" >&2
  exit 1
fi
echo "--- a program in Kotlin added the jar and loaded its library ---"

# A library of one's own: a file that is not there is an error that names
# it, by the system property and by the environment variable, and the
# library given runs.
missing="$work/no-such-library"
for printed in "$(run java "" -Ddev.lindera.library.file="$missing" || true)" \
  "$(run java "$missing" || true)"; do
  if [ "$printed" = "Lindera $version" ] || ! grep -q "no-such-library" <<< "$printed"; then
    echo "$printed"
    echo "error: with a setting naming a file that is not there, the program did not fail naming it" >&2
    exit 1
  fi
done
printed="$(run java "$library" || true)"
if [ "$printed" != "Lindera $version" ]; then
  echo "$printed"
  echo "error: the program did not run with LINDERA_JAVA_LIBRARY_FILE naming the library" >&2
  exit 1
fi
echo "--- dev.lindera.library.file and LINDERA_JAVA_LIBRARY_FILE choose the library ---"

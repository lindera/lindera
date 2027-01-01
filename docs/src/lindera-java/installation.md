# Installation

Lindera Java is the jar `dev.lindera:lindera`, which has the native library of the binding for each platform: adding the jar is all a program does.

## Prerequisites

- **Java 21 or later**: the classes are compiled for Java 21
- **A supported platform** (below)

## Adding the jar

From 7.4.0, the jar has a version for each release of Lindera, on Maven Central. With Maven:

```xml
<dependency>
  <groupId>dev.lindera</groupId>
  <artifactId>lindera</artifactId>
  <version>VERSION</version>
</dependency>
```

With Gradle (Kotlin DSL):

```kotlin
dependencies {
    implementation("dev.lindera:lindera:VERSION")
}
```

The version of the jar is the version of Lindera, and the jar has the native library of that version.

On Java 24 and later, a program enables the native access of the jar, or the JVM warns when the library is loaded:

```bash
java --enable-native-access=ALL-UNNAMED -cp app.jar:lindera.jar com.example.Main
```

On the module path, the module is `dev.lindera` (`--enable-native-access=dev.lindera`).

## Platforms

The jar has the native library for each of these platforms, and loads the one of the machine with nothing to set:

| Platform | Directory in the jar | Library |
| --- | --- | --- |
| Linux on x86_64 (glibc 2.34 or later) | `dev/lindera/native/linux-x86_64/` | `liblindera_java.so` |
| Linux on arm64 (glibc 2.34 or later) | `dev/lindera/native/linux-aarch64/` | `liblindera_java.so` |
| macOS on x86_64 | `dev/lindera/native/macos-x86_64/` | `liblindera_java.dylib` |
| macOS on arm64 | `dev/lindera/native/macos-aarch64/` | `liblindera_java.dylib` |
| Windows on x86_64 | `dev/lindera/native/windows-x86_64/` | `lindera_java.dll` |
| Windows on arm64 | `dev/lindera/native/windows-aarch64/` | `lindera_java.dll` |

The library for Linux needs glibc 2.34 or later: Ubuntu 22.04, Debian 12 and RHEL 9 have it. The library for Windows on arm64 is in the jar, and is not run by the tests of Lindera. The jar has no library for musl (Alpine Linux): there a program uses a library built from the sources (below). An Android app uses [Lindera Android](../lindera-android.md), which has the same classes, in place of the jar.

The first use of Lindera copies the library out of the jar, into a directory under `java.io.tmpdir` named after the version and the SHA-256 of the library, and loads it from there. Where the temporary directory does not allow a library to be loaded (mounted `noexec`), the system property `dev.lindera.library.dir` names another directory:

```bash
java -Ddev.lindera.library.dir=/var/lib/myapp/native ...
```

## A library of one's own

When the system property `dev.lindera.library.file`, or else the environment variable `LINDERA_JAVA_LIBRARY_FILE`, names a file, the jar loads the native library from that file instead of the one it has:

```bash
java -Ddev.lindera.library.file=/path/to/liblindera_java.so ...
# or
export LINDERA_JAVA_LIBRARY_FILE=/path/to/liblindera_java.so
```

It is for a platform the jar has no library for, and for a library built from the sources, with an embedded dictionary for example:

```bash
cargo build --release -p lindera-java --features embed-ipadic
# target/release/liblindera_java.so
```

A file that is not there, or cannot be loaded, is an `UnsatisfiedLinkError` that names it, and the jar does not fall back to its own library. The library must be of the version of the jar (see [Versions and features](../lindera-java.md#versions-and-features)).

The native library is that of the crate `lindera-java`, which is not the library of the C API (`LINDERA_LIBRARY_FILE` of [Lindera .NET](../lindera-dotnet/installation.md) names that one).

## Obtaining Dictionaries

The native library of the jar embeds no dictionary. A program loads one from a directory, or has its files in the resources of its own jar and loads them [from memory](./dictionary_management.md#dictionaries-in-memory).

Pre-built dictionaries are available on the [GitHub Releases](https://github.com/lindera/lindera/releases) page. Download and extract the dictionary archive; the archive holds one directory, `lindera-ipadic` for IPADIC:

```bash
# Example: download and extract the IPADIC dictionary
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d /path/to
```

The dictionary is then `/path/to/lindera-ipadic`, which is what a program passes to `setDictionary` or to `Dictionary.load`.

A native library built from the sources with an `embed-*` feature holds the dictionary, and a program names it as `embedded://<name>`, for example `embedded://ipadic` (see [A library of one's own](#a-library-of-ones-own)).

## Development

The Makefile has the targets of the binding:

```bash
make format-lindera-java      # cargo fmt, and google-java-format on the Java sources
make lint-lindera-java        # clippy, and fail when google-java-format would change a file
make test-lindera-java        # the JNI layer, the tests in Java and Kotlin, and the jar
make check-docs-lindera-java  # rustdoc of the JNI layer and Javadoc, with the warnings as errors
```

`make test-lindera-java` runs the unit tests of the JNI layer, builds its library with the features of the tests (`embed-ipadic,train,dependency,test-hooks`), and runs the tests in Java and in Kotlin with that library, under `-Xcheck:jni`, with the Maven Wrapper (`lindera-java/mvnw`). It then makes a jar with that library, which a Maven project of its own, in Java and in Kotlin, adds and runs (`scripts/test_lindera_java.sh`). It needs Java 21 or later; the wrapper fetches Maven.

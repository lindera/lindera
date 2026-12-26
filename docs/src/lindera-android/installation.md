# Installation

Lindera Android is the library `dev.lindera:lindera-android`, an AAR that has the classes and the native library: adding it is all an app does, besides getting a [dictionary](./dictionaries.md).

## Prerequisites

- **Android 8.0 (API level 26) or later** on the device
- **Java 17 or later** as the target of the app (`compileOptions`), which the classes are compiled for

## Adding the library

The library has a version for each release of Lindera after 7.4.3, on Maven Central. In the `build.gradle.kts` of the app:

```kotlin
dependencies {
    implementation("dev.lindera:lindera-android:VERSION")
}
```

An app uses this library, and not `dev.lindera:lindera`: the native libraries of that jar are for Linux, macOS and Windows.

## ABIs

The AAR has the native library of each ABI, with the training and the dependency parser:

| ABI | Devices | Size of the library, compressed |
| --- | --- | --- |
| `arm64-v8a` | 64-bit ARM, which most devices are | 2.4 MB |
| `armeabi-v7a` | 32-bit ARM | 2.1 MB |
| `x86_64` | Emulators, and ChromeOS | 2.6 MB |
| `x86` | Emulators of older versions of Android | 2.8 MB |

A device gets the library of its own ABI alone from an Android App Bundle. An app that is distributed as an APK can leave out the ABIs it does not need with `ndk { abiFilters += listOf("arm64-v8a") }` in its `defaultConfig`.

The 64-bit libraries support memory pages of 16 KB, which Android has from version 15.

The tests of Lindera run the libraries for `x86_64` and `x86` on emulators, and that for `arm64-v8a` on an emulator that translates it. The library for `armeabi-v7a` is built and checked, and not run.

## R8

R8 may shrink, optimize and rename the code of the app: the AAR carries the rules that keep what the native library finds by its name, and the app needs none for Lindera.

## From the sources

An AAR can be made in a checkout of the repository, for a change of one's own or for a library with other features. It needs a Rust toolchain, a JDK (17 or later) and the Android SDK, with `ANDROID_HOME` set to its directory and the platform, the build tools and the NDK that `lindera-android/build.gradle.kts` names installed.

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
cargo install --locked cargo-ndk --version 4.1.2
lindera-android/gradlew -p lindera-android publishToMavenLocal
```

An app that has `mavenLocal()` in its repositories then adds the library as above, with the version in the `Cargo.toml` of the repository. `-Plindera.abis=arm64-v8a` builds the library for that ABI alone (several are separated by commas), and `-Plindera.features=embed-ipadic` with that feature of the crate `lindera-java` besides the default ones.

## Development

The Makefile has the targets of the library:

```bash
make format-lindera-android      # google-java-format and ktfmt
make lint-lindera-android        # Android lint and the format, with the warnings as errors
make test-lindera-android        # the tests on the connected devices and emulators, and the AAR
make check-docs-lindera-android  # Javadoc, with the warnings as errors
```

They need what [building from the sources](#from-the-sources) needs, and `make test-lindera-android` a device or an emulator of API level 26 or later. It runs the tests of the library for each ABI a device can run, and those of the example (`scripts/test_lindera_android.sh`).

The Java sources of the library are those of `lindera-java/src/main/java`, which the jar and the AAR both compile, so they use nothing that Android lacks at API level 26: Android lint checks it. The classes that differ are `NativeLibrary`, which loads the native library, and `Cleaners`, which frees an object that is not closed: they are in `lindera-java/src/desktop/java` for the jar, and in `lindera-android/src/main/java` for the AAR.

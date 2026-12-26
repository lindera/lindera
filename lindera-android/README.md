# lindera-android

[Lindera](https://github.com/lindera/lindera), a morphological analysis engine for CJK text, for Android apps in Kotlin or Java: the library `dev.lindera:lindera-android`.

[日本語の README](README_ja.md)

The library is the Android build of [`lindera-java`](https://github.com/lindera/lindera/tree/main/lindera-java), with the same classes. It is experimental, needs Android 8.0 (API level 26) or later, and has a version for each release of Lindera after 7.4.3 on Maven Central:

```kotlin
dependencies {
    implementation("dev.lindera:lindera-android:VERSION")
}
```

It has the native library for `arm64-v8a`, `armeabi-v7a`, `x86_64` and `x86`, and no dictionary: the app puts one in its files, from its assets or from a [release](https://github.com/lindera/lindera/releases), as [Dictionaries in an App](https://lindera.github.io/lindera/lindera-android/dictionaries.html) shows.

## Usage

`directory` is the directory of the dictionary, such as `lindera-ipadic`:

```kotlin
Dictionary.load(directory.path).use { dictionary ->
    Tokenizer.create(dictionary).use { tokenizer ->
        for (token in tokenizer.tokenize("関西国際空港限定トートバッグ")) {
            println("${token.surface()}\t${token.details().joinToString(",")}")
        }
    }
}
```

## The directory

- `build.gradle.kts`: the build of the AAR, from the Java sources of `lindera-java` and its crate, which [cargo-ndk](https://github.com/bbqsrc/cargo-ndk) builds for each ABI.
- `src/main/java`: the two classes that differ from those of the desktop. `consumer-rules.pro`: the rules for R8.
- `src/androidTest`: the tests, which run on a device.
- `example`: an app that shows the tokens of what one types, with IPADIC from the release. `example-test`: its tests.

## Development

```bash
make test-lindera-android        # the tests on the connected devices and emulators, and the AAR
make lint-lindera-android        # Android lint, google-java-format and ktfmt
make format-lindera-android      # google-java-format and ktfmt
make check-docs-lindera-android  # Javadoc
```

[Installation](https://lindera.github.io/lindera/lindera-android/installation.html#from-the-sources) says what they need.

## Documentation

See [Lindera Android](https://lindera.github.io/lindera/lindera-android.html) in the documentation of Lindera.

## License

MIT

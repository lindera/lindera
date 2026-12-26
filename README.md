# Lindera

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT) [![Crates.io](https://img.shields.io/crates/v/lindera.svg)](https://crates.io/crates/lindera)

A morphological analysis library in Rust. This project is forked from [kuromoji-rs](https://github.com/fulmicoton/kuromoji-rs).

Lindera aims to build a library which is easy to install and provides concise APIs for various Rust applications.

## Documentation

- [English Documentation](https://lindera.github.io/lindera/)
- [Japanese Documentation (日本語ドキュメント)](https://lindera.github.io/lindera/ja/)

```toml
[dependencies]
lindera = "7"
```

> **Note:** Upgrading from v6? See the [migration guide](https://lindera.github.io/lindera/migration_v6_to_v7.html)
> for details.

Pre-built dictionaries are available from [GitHub Releases](https://github.com/lindera/lindera/releases).
Download a dictionary archive (e.g. `lindera-ipadic-*.zip`) and specify the path when loading.
When using the CLI, `lindera dictionary download ipadic` downloads and installs a dictionary automatically.

## Performance

Lindera tokenizes Japanese text (IPADIC) at roughly 10-20 MB/s single-threaded, depending on hardware and whether the Viterbi lattice is reused across calls. Run `make bench` to reproduce the benchmark suite (`lindera/benches/`) on your own machine; see [#875](https://github.com/lindera/lindera/issues/875) for detailed methodology and comparison numbers.

## C API

Lindera also provides a C API: a header (`lindera.h`) and a shared and a static library, for C and C++ and for the languages that call C. It is experimental, and built from source with [cargo-c](https://github.com/lu-zero/cargo-c):

```bash
cargo cinstall --release -p lindera-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
```

For more details, see the [lindera-c](lindera-c/) directory.

## Go Bindings

Lindera also provides Go bindings: a Go module over the C API, which it calls through cgo. It is experimental, and the module has a version for each release from 7.4.0:

```bash
go get github.com/lindera/lindera/lindera-go/v7
```

For more details, see the [lindera-go](lindera-go/) directory.

## .NET Bindings

Lindera also provides .NET bindings: the NuGet package `Lindera`, over the C API, with the native library for Linux, macOS and Windows on x64 and arm64. It is experimental, needs .NET 10 or later, and has a version for each release from 7.4.0:

```bash
dotnet add package Lindera
```

For more details, see the [lindera-dotnet](lindera-dotnet/) directory.

## Java Bindings

Lindera also provides Java bindings, for Java, Kotlin and the other languages of the JVM: the jar `dev.lindera:lindera`, through JNI, with the native library for Linux, macOS and Windows on x86_64 and arm64. It is experimental, needs Java 21 or later, and has a version for each release on Maven Central from 7.4.0:

```xml
<dependency>
  <groupId>dev.lindera</groupId>
  <artifactId>lindera</artifactId>
  <version>VERSION</version>
</dependency>
```

For more details, see the [lindera-java](lindera-java/) directory.

## Android Library

For Android apps in Kotlin or Java, Lindera provides the AAR `dev.lindera:lindera-android`, with the classes of the Java bindings and the native library for arm64-v8a, armeabi-v7a, x86_64 and x86. It is experimental, needs Android 8.0 (API level 26) or later, and has a version for each release after 7.4.3 on Maven Central:

```kotlin
dependencies {
    implementation("dev.lindera:lindera-android:VERSION")
}
```

For more details, see the [lindera-android](lindera-android/) directory.

## Python Bindings

Lindera also provides Python bindings. You can install it via pip:

```bash
pip install lindera
```

For more details, see the [lindera-python](lindera-python/) directory.

## Node.js Bindings

Lindera also provides Node.js bindings. You can install it via npm:

```bash
npm install lindera
```

For more details, see the [lindera-nodejs](lindera-nodejs/) directory.

## Ruby Bindings

Lindera also provides Ruby bindings. From v6.1.0 they install from RubyGems as `lindera`. The gem compiles its native extension during installation, so it needs a Rust toolchain and libclang:

```bash
gem install lindera
```

For more details, see the [lindera-ruby](lindera-ruby/) directory.

## PHP Bindings

Lindera also provides PHP bindings as a PHP extension. From v6.1.0 it is published on Packagist as `lindera/lindera` and installed with [PIE](https://github.com/php/pie):

```bash
pie install lindera/lindera
```

See the [lindera-php](lindera-php/) directory for details.

## WebAssembly Bindings

Lindera also provides WebAssembly bindings. You can install it via npm:

```bash
npm install lindera-wasm
```

The package is built with wasm-pack's `web` target and works in browsers
natively as well as with modern bundlers (Vite, Webpack 5).

For more details and a demo application, see the [lindera-wasm](lindera-wasm/) directory.

## License

MIT

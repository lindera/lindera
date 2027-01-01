# Lindera

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT) [![Crates.io](https://img.shields.io/crates/v/lindera.svg)](https://crates.io/crates/lindera)

Rust で実装された形態素解析ライブラリです。本プロジェクトは [kuromoji-rs](https://github.com/fulmicoton/kuromoji-rs) からフォークされました。

Lindera は、さまざまな Rust アプリケーションに対して、簡単にインストールでき、簡潔な API を提供するライブラリの構築を目指しています。

## ドキュメント

- [英語版ドキュメント](https://lindera.github.io/lindera/)
- [日本語版ドキュメント](https://lindera.github.io/lindera/ja/)

```toml
[dependencies]
lindera = "7"
```

> **注記:** v6 からアップグレードする場合は[移行ガイド](https://lindera.github.io/lindera/ja/migration_v6_to_v7.html)を参照してください。

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) からダウンロードできます。
辞書アーカイブ（例: `lindera-ipadic-*.zip`）をダウンロードし、読み込み時にパスを指定してください。
CLI では、`lindera dictionary download ipadic` が辞書を自動でダウンロードしてインストールします。

## 性能

Lindera は日本語のテキスト（IPADIC）を、1 スレッドでおよそ 10〜20 MB/s でトークナイズします。速さは、ハードウェアと、Viterbi のラティスを呼び出しをまたいで再利用するかどうかで変わります。`make bench` で、同じベンチマーク（`lindera/benches/`）を手元のマシンで流せます。測り方と比較の数値は [#875](https://github.com/lindera/lindera/issues/875) を参照してください。

## C の API

Lindera は C の API も提供しています。ヘッダー（`lindera.h`）と、共有ライブラリおよび静的ライブラリからなり、C と C++ のほか、C を呼び出せる言語から使えます。実験的な API で、[cargo-c](https://github.com/lu-zero/cargo-c) でソースからビルドします:

```bash
cargo cinstall --release -p lindera-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
```

詳細は [lindera-c](lindera-c/) ディレクトリを参照してください。

## Go バインディング

Lindera は Go バインディングも提供しています。C の API を cgo で呼び出す Go のモジュールです。実験的なバインディングで、7.4.0 から、リリースごとのバージョンがあります:

```bash
go get github.com/lindera/lindera/lindera-go/v7
```

詳細は [lindera-go](lindera-go/) ディレクトリを参照してください。

## .NET バインディング

Lindera は .NET バインディングも提供しています。C の API の上の NuGet のパッケージ `Lindera` で、Linux・macOS・Windows の x64 と arm64 のネイティブライブラリを持ちます。実験的なバインディングで、.NET 10 以降が必要です。7.4.0 から、リリースごとのバージョンがあります:

```bash
dotnet add package Lindera
```

詳細は [lindera-dotnet](lindera-dotnet/) ディレクトリを参照してください。

## Java バインディング

Lindera は Java バインディングも提供しています。Java、Kotlin などの JVM の言語から使う jar `dev.lindera:lindera` で、JNI を通して呼び出し、Linux・macOS・Windows の x86_64 と arm64 のネイティブライブラリを持ちます。実験的なバインディングで、Java 21 以降が必要です。7.4.0 から、リリースごとのバージョンが Maven Central にあります:

```xml
<dependency>
  <groupId>dev.lindera</groupId>
  <artifactId>lindera</artifactId>
  <version>VERSION</version>
</dependency>
```

詳細は [lindera-java](lindera-java/) ディレクトリを参照してください。

## Android ライブラリ

Kotlin と Java の Android アプリのために、AAR `dev.lindera:lindera-android` を提供しています。Java バインディングと同じクラスと、arm64-v8a・armeabi-v7a・x86_64・x86 のネイティブライブラリを持ちます。実験的なライブラリで、Android 8.0（API レベル 26）以降が必要です。7.5.0 から、リリースごとのバージョンが Maven Central にあります:

```kotlin
dependencies {
    implementation("dev.lindera:lindera-android:VERSION")
}
```

詳細は [lindera-android](lindera-android/) ディレクトリを参照してください。

## Python バインディング

Lindera は Python バインディングも提供しています。pip でインストールできます:

```bash
pip install lindera
```

詳細は [lindera-python](lindera-python/) ディレクトリを参照してください。

## Node.js バインディング

Lindera は Node.js バインディングも提供しています。npm でインストールできます:

```bash
npm install lindera
```

詳細は [lindera-nodejs](lindera-nodejs/) ディレクトリを参照してください。

## Ruby バインディング

Lindera は Ruby バインディングも提供しています。v6.1.0 以降は RubyGems から `lindera` としてインストールできます。gem はインストール時にネイティブ拡張をコンパイルするため、Rust ツールチェーンと libclang が必要です:

```bash
gem install lindera
```

詳細は [lindera-ruby](lindera-ruby/) ディレクトリを参照してください。

## PHP バインディング

Lindera は PHP 拡張として PHP バインディングも提供しています。v6.1.0 以降は Packagist に `lindera/lindera` として公開されており、[PIE](https://github.com/php/pie) でインストールできます:

```bash
pie install lindera/lindera
```

詳細は [lindera-php](lindera-php/) ディレクトリを参照してください。

## WebAssembly バインディング

Lindera は WebAssembly バインディングも提供しています。npm でインストールできます:

```bash
npm install lindera-wasm
```

パッケージは `web` ターゲットでビルドされており、ブラウザからネイティブ ES モジュールとして直接利用できるほか、モダンなバンドラー（Vite、Webpack 5 など）からも利用できます。

詳細とデモアプリケーションは [lindera-wasm](lindera-wasm/) ディレクトリを参照してください。

## ライセンス

MIT

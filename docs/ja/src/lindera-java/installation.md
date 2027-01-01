# インストール

Lindera Java は jar `dev.lindera:lindera` で、バインディングのネイティブライブラリをプラットフォームごとに持ちます。プログラムは jar を足すだけで使えます。

## 前提条件

- **Java 21 以降**: クラスは Java 21 向けにコンパイルしてある
- **対応するプラットフォーム**（下記）

## jar の追加

7.4.0 から、jar は Lindera のリリースごとの版で Maven Central にあります。Maven では次のように書きます。

```xml
<dependency>
  <groupId>dev.lindera</groupId>
  <artifactId>lindera</artifactId>
  <version>VERSION</version>
</dependency>
```

Gradle（Kotlin DSL）では次のように書きます。

```kotlin
dependencies {
    implementation("dev.lindera:lindera:VERSION")
}
```

jar の版は Lindera の版で、同じ版のネイティブライブラリを持ちます。

Java 24 以降では、jar のネイティブアクセスを有効にしないと、ライブラリを読み込むときに JVM が警告します。

```bash
java --enable-native-access=ALL-UNNAMED -cp app.jar:lindera.jar com.example.Main
```

モジュールパスでは、モジュールは `dev.lindera` です（`--enable-native-access=dev.lindera`）。

## プラットフォーム

jar は次のプラットフォームのネイティブライブラリを持ち、何も設定しなくても、動いているマシンのものを読み込みます。

| プラットフォーム | jar の中のディレクトリ | ライブラリ |
| --- | --- | --- |
| Linux の x86_64（glibc 2.34 以降） | `dev/lindera/native/linux-x86_64/` | `liblindera_java.so` |
| Linux の arm64（glibc 2.34 以降） | `dev/lindera/native/linux-aarch64/` | `liblindera_java.so` |
| macOS の x86_64 | `dev/lindera/native/macos-x86_64/` | `liblindera_java.dylib` |
| macOS の arm64 | `dev/lindera/native/macos-aarch64/` | `liblindera_java.dylib` |
| Windows の x86_64 | `dev/lindera/native/windows-x86_64/` | `lindera_java.dll` |
| Windows の arm64 | `dev/lindera/native/windows-aarch64/` | `lindera_java.dll` |

Linux のライブラリには glibc 2.34 以降が必要です（Ubuntu 22.04、Debian 12、RHEL 9 以降）。Windows の arm64 のライブラリは jar に入っていますが、Lindera のテストでは動かしていません。musl（Alpine Linux）のライブラリは jar にありません。そこでは、ソースからビルドしたライブラリを使います（下記）。Android のアプリは、jar の代わりに、同じクラスを持つ [Lindera Android](../lindera-android.md) を使います。

Lindera を初めて使うとき、jar からライブラリを `java.io.tmpdir` の下の、版とライブラリの SHA-256 で名前を決めたディレクトリに写し、そこから読み込みます。一時ディレクトリからライブラリを読み込めない（`noexec` でマウントしてある）ときは、システムプロパティ `dev.lindera.library.dir` で別のディレクトリを指定します。

```bash
java -Ddev.lindera.library.dir=/var/lib/myapp/native ...
```

## 自前のライブラリ

システムプロパティ `dev.lindera.library.file`、それがなければ環境変数 `LINDERA_JAVA_LIBRARY_FILE` がファイルを指すと、jar は自分のライブラリの代わりに、そのファイルのネイティブライブラリを読み込みます。

```bash
java -Ddev.lindera.library.file=/path/to/liblindera_java.so ...
# または
export LINDERA_JAVA_LIBRARY_FILE=/path/to/liblindera_java.so
```

jar にライブラリのないプラットフォームと、辞書を埋め込むなどしてソースからビルドしたライブラリのためのものです。

```bash
cargo build --release -p lindera-java --features embed-ipadic
# target/release/liblindera_java.so
```

ファイルがない、または読み込めないときは、そのファイルを書いた `UnsatisfiedLinkError` になり、jar のライブラリには戻りません。ライブラリは jar と同じ版でなければなりません（[版と feature](../lindera-java.md#版と-feature) を参照）。

このネイティブライブラリはクレート `lindera-java` のもので、C の API のライブラリではありません（[Lindera .NET](../lindera-dotnet/installation.md) の `LINDERA_LIBRARY_FILE` が指すのはそちらです）。

## 辞書の入手

jar のネイティブライブラリは辞書を埋め込んでいません。プログラムは、ディレクトリから辞書を読み込むか、自分の jar のリソースに辞書のファイルを入れて[メモリから](./dictionary_management.md#メモリ上の辞書)読み込みます。

ビルド済みの辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) のページにあります。辞書のアーカイブをダウンロードして展開します。アーカイブはディレクトリを 1 つ持ち、IPADIC なら `lindera-ipadic` です：

```bash
# 例: IPADIC 辞書をダウンロードして展開する
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d /path/to
```

辞書は `/path/to/lindera-ipadic` になり、プログラムはこれを `setDictionary` や `Dictionary.load` に渡します。

`embed-*` の feature 付きでソースからビルドしたネイティブライブラリは辞書を持ち、プログラムは `embedded://<name>`（例えば `embedded://ipadic`）で指します（[自前のライブラリ](#自前のライブラリ)を参照）。

## 開発

Makefile にバインディングのターゲットがあります。

```bash
make format-lindera-java      # cargo fmt と、Java のソースへの google-java-format
make lint-lindera-java        # clippy と、google-java-format がファイルを変えるなら失敗
make test-lindera-java        # JNI の層、Java と Kotlin のテスト、jar
make check-docs-lindera-java  # JNI の層の rustdoc と Javadoc（警告をエラーにする）
```

`make test-lindera-java` は、JNI の層の単体テストを流し、その層のライブラリをテストの feature（`embed-ipadic,train,dependency,test-hooks`）でビルドして、そのライブラリで Java と Kotlin のテストを `-Xcheck:jni` つきで、Maven Wrapper（`lindera-java/mvnw`）で流します。続けて、そのライブラリを入れた jar を作り、独立した Maven のプロジェクト（Java と Kotlin）がそれを足して動かします（`scripts/test_lindera_java.sh`）。Java 21 以降が要ります。Maven は wrapper が取ってきます。

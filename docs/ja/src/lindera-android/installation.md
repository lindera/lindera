# インストール

Lindera Android はライブラリ `dev.lindera:lindera-android` です。クラスとネイティブライブラリを持つ AAR なので、アプリはこれを足し、[辞書](./dictionaries.md)を用意するだけで使えます。

## 前提条件

- 端末が **Android 8.0（API レベル 26）以降**
- アプリの対象（`compileOptions`）が **Java 17 以降**: クラスは Java 17 向けにコンパイルしてある

## ライブラリの追加

ライブラリは、7.4.3 より後の Lindera のリリースごとの版で Maven Central にあります。アプリの `build.gradle.kts` に次のように書きます。

```kotlin
dependencies {
    implementation("dev.lindera:lindera-android:VERSION")
}
```

アプリでは `dev.lindera:lindera` ではなく、このライブラリを使います。`dev.lindera:lindera` の jar のネイティブライブラリは、Linux・macOS・Windows のものです。

## ABI

AAR は、学習と係り受け解析を含むネイティブライブラリを ABI ごとに持ちます。

| ABI | 端末 | ライブラリの大きさ（圧縮後） |
| --- | --- | --- |
| `arm64-v8a` | 64 ビットの ARM。ほとんどの端末 | 2.4 MB |
| `armeabi-v7a` | 32 ビットの ARM | 2.1 MB |
| `x86_64` | エミュレーターと ChromeOS | 2.6 MB |
| `x86` | 古い Android のエミュレーター | 2.8 MB |

Android App Bundle で配ると、端末にはその端末の ABI のライブラリだけが届きます。APK で配るアプリは、`defaultConfig` に `ndk { abiFilters += listOf("arm64-v8a") }` と書いて、要らない ABI を外せます。

64 ビットのライブラリは、Android 15 からある 16 KB のメモリページに対応しています。

Lindera のテストは、`x86_64` と `x86` のライブラリをエミュレーターで動かし、`arm64-v8a` のライブラリを、命令を変換するエミュレーターで動かしています。`armeabi-v7a` のライブラリは、ビルドして検査していますが、動かしていません。

## R8

R8 でアプリのコードを縮小、最適化、改名できます。ネイティブライブラリが名前で探すものを残す規則は AAR に入っているので、Lindera のための規則をアプリに書く必要はありません。

## ソースから

手元で変更したライブラリや、別の feature のライブラリが必要なときは、リポジトリのチェックアウトで AAR を作れます。Rust ツールチェーン、JDK（17 以降）、Android SDK が必要です。`ANDROID_HOME` に SDK のディレクトリを設定し、`lindera-android/build.gradle.kts` に書いてある platform、build tools、NDK を入れておきます。

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
cargo install --locked cargo-ndk --version 4.1.2
lindera-android/gradlew -p lindera-android publishToMavenLocal
```

リポジトリに `mavenLocal()` を加えたアプリに、上と同じように足します。版は、リポジトリの `Cargo.toml` のものです。`-Plindera.abis=arm64-v8a` を付けると、その ABI だけをビルドします（複数ならカンマで区切ります）。`-Plindera.features=embed-ipadic` を付けると、クレート `lindera-java` の既定の feature に、その feature を加えてビルドします。

## 開発

Makefile にライブラリのターゲットがあります。

```bash
make format-lindera-android      # google-java-format と ktfmt
make lint-lindera-android        # Android lint と書式の検査。警告はエラー
make test-lindera-android        # つないだ端末とエミュレーターでのテストと、AAR
make check-docs-lindera-android  # Javadoc。警告はエラー
```

[ソースからのビルド](#ソースから)に必要なものが要ります。`make test-lindera-android` には、API レベル 26 以降の端末かエミュレーターも要ります。ライブラリのテストを端末が動かせる ABI ごとに流し、例のアプリのテストも流します（`scripts/test_lindera_android.sh`）。

ライブラリの Java のソースは `lindera-java/src/main/java` で、jar と AAR の両方がコンパイルします。そのため、API レベル 26 の Android に無いものは使いません。Android lint がこれを検査します。違うクラスは、ネイティブライブラリを読み込む `NativeLibrary` と、閉じなかったオブジェクトを解放する `Cleaners` の 2 つです。jar のものは `lindera-java/src/desktop/java` に、AAR のものは `lindera-android/src/main/java` にあります。

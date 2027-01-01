# lindera-android

CJK テキストの形態素解析エンジン [Lindera](https://github.com/lindera/lindera) の、Android アプリ（Kotlin・Java）のためのライブラリ `dev.lindera:lindera-android` です。

[English README](README.md)

[`lindera-java`](https://github.com/lindera/lindera/tree/main/lindera-java) を Android 向けにビルドしたもので、クラスは同じです。実験的なライブラリで、Android 8.0（API レベル 26）以降で動きます。7.5.0 から、Lindera のリリースごとの版が Maven Central にあります。

```kotlin
dependencies {
    implementation("dev.lindera:lindera-android:VERSION")
}
```

`arm64-v8a`、`armeabi-v7a`、`x86_64`、`x86` のネイティブライブラリを持ち、辞書は持ちません。アプリが、辞書を assets に入れるか、[リリース](https://github.com/lindera/lindera/releases)からダウンロードします。方法は[アプリで使う辞書](https://lindera.github.io/lindera/ja/lindera-android/dictionaries.html)にあります。

## 使い方

`directory` は、`lindera-ipadic` などの辞書のディレクトリです。

```kotlin
Dictionary.load(directory.path).use { dictionary ->
    Tokenizer.create(dictionary).use { tokenizer ->
        for (token in tokenizer.tokenize("関西国際空港限定トートバッグ")) {
            println("${token.surface()}\t${token.details().joinToString(",")}")
        }
    }
}
```

## ディレクトリ

- `build.gradle.kts`: AAR のビルド。`lindera-java` の Java のソースと、[cargo-ndk](https://github.com/bbqsrc/cargo-ndk) が ABI ごとにビルドするクレートから作る
- `src/main/java`: デスクトップと違う 2 つのクラス。`consumer-rules.pro`: R8 の規則
- `src/androidTest`: 端末の上で動くテスト
- `example`: 入力したテキストのトークンを、リリースの IPADIC で表示するアプリ。`example-test`: そのテスト

## 開発

```bash
make test-lindera-android        # つないだ端末とエミュレーターでのテストと、AAR
make lint-lindera-android        # Android lint、google-java-format、ktfmt
make format-lindera-android      # google-java-format と ktfmt
make check-docs-lindera-android  # Javadoc
```

必要なものは[インストール](https://lindera.github.io/lindera/ja/lindera-android/installation.html#ソースから)にあります。

## ドキュメント

Lindera のドキュメントの [Lindera Android](https://lindera.github.io/lindera/ja/lindera-android.html) を参照してください。

## ライセンス

MIT

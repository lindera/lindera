# クイックスタート

Android アプリでテキストをトークナイズする方法を示します。ライブラリを[インストール](./installation.md)し、アプリの [assets](./dictionaries.md#assets-から) のディレクトリ `lindera-ipadic` に辞書を置いてあるものとします。

## Kotlin

assets はファイルではないので、まず辞書をアプリのファイルに写します。[アプリで使う辞書](./dictionaries.md#assets-から)の関数 `dictionaryOfAssets` を使います。[写さずに読み込む](./dictionaries.md#写さずに読み込む)こともできますが、使うメモリが増えます。写したら、そのパスで辞書を読み込みます。

```kotlin
val directory = dictionaryOfAssets(context, "lindera-ipadic")
Dictionary.load(directory.path).use { dictionary ->
    Tokenizer.create(dictionary).use { tokenizer ->
        for (token in tokenizer.tokenize("関西国際空港限定トートバッグ")) {
            println("${token.surface()}\t${token.details().joinToString(",")}")
        }
    }
}
```

出力:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
```

## Java

```java
try (Dictionary dictionary = Dictionary.load(directory.getPath());
    Tokenizer tokenizer = Tokenizer.create(dictionary)) {
  for (Token token : tokenizer.tokenize("関西国際空港限定トートバッグ")) {
    System.out.println(token.surface() + "\t" + String.join(",", token.details()));
  }
}
```

## フィルターを使う

`TokenizerBuilder` も辞書のパスを受け取り、[テキスト処理パイプライン](../lindera-java/text_processing_pipeline.md)のフィルターを使えます。

```kotlin
val tokenizer =
    TokenizerBuilder().use { builder ->
        builder
            .setDictionary(directory.path)
            .appendCharacterFilter("unicode_normalize", """{"kind": "nfkc"}""")
            .appendTokenFilter("japanese_base_form")
            .appendTokenFilter("lowercase")
            .build()
    }
```

このトークナイザーでは、`Ｌｉｎｄｅｒａを読んだ` の表層は `lindera`、`を`、`読む`、`だ` になります。

フィルターのオブジェクトを先に作り、同じメソッドに渡すこともできます。

```kotlin
val normalize = CharacterFilter.create("unicode_normalize", """{"kind": "nfkc"}""")
val stopTags = TokenFilter.create("japanese_stop_tags", """{"tags": ["助詞,連体化"]}""")
val tokenizer =
    TokenizerBuilder().use { builder ->
        builder
            .setDictionary(directory.path)
            .appendCharacterFilter(normalize)
            .appendTokenFilter(stopTags)
            .build()
    }
stopTags.close()
normalize.close()
```

このトークナイザーでは、`㍿の本` の表層は `株式会社`、`本` になります。トークナイザーは、渡されたフィルターをその後は必要としないので、フィルターを先に閉じてもかまいません。

## アプリでの使い方

辞書を写したり assets から直接読み込んだりするのにも、長いテキストをトークナイズするのにも時間がかかるので、メインスレッドの外で行ってください。トークナイザーは 1 回だけ作り、使う間は保持します。`close()` で解放します。

[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)などの Lindera の警告は、ログにタグ `lindera` で出ます。`adb logcat -s lindera` で見られます。

[`lindera-android/example`](https://github.com/lindera/lindera/tree/main/lindera-android/example) は、入力したテキストのトークンを表示する、Jetpack Compose のアプリです。ViewModel は辞書を読み込み（初回は[リリースからダウンロード](./dictionaries.md#リリースから)します）、テキストが変わるたびにトークナイズします。

```kotlin
// Loading a dictionary and tokenizing a long text take a while: not on the main thread.
viewModelScope.launch(Dispatchers.IO) {
    val tokenizer = load {
        ensureActive()
        state = Loading(it)
    }
    // `use` closes the tokenizer when the app ends.
    tokenizer?.use {
        // The last text alone counts, however fast one types.
        snapshotFlow { text }
            .conflate()
            .collect { text ->
                val start = System.nanoTime()
                val tokens = tokenizer.tokenize(text)
                state = Result(tokens, System.nanoTime() - start)
            }
    }
}
```

例を動かすには、[ソースからのビルド](./installation.md#ソースから)に必要なものを用意し、端末かエミュレーターをつないで次を実行します。

```bash
lindera-android/gradlew -p lindera-android :example:installRelease
adb shell am start -n dev.lindera.example/.MainActivity
```

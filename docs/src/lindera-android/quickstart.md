# Quick Start

This guide shows how to tokenize text in an Android app, with the library [installed](./installation.md) and a dictionary in the directory `lindera-ipadic` of the [assets](./dictionaries.md#from-the-assets) of the app.

## In Kotlin

An asset is not a file, so the app first copies the dictionary to its files, with the function `dictionaryOfAssets` of [Dictionaries in an App](./dictionaries.md#from-the-assets). (It can also load the dictionary [without a copy](./dictionaries.md#without-a-copy), which takes more memory.) It then loads the dictionary by its path:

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

Expected output:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
```

## In Java

```java
try (Dictionary dictionary = Dictionary.load(directory.getPath());
    Tokenizer tokenizer = Tokenizer.create(dictionary)) {
  for (Token token : tokenizer.tokenize("関西国際空港限定トートバッグ")) {
    System.out.println(token.surface() + "\t" + String.join(",", token.details()));
  }
}
```

## With filters

A `TokenizerBuilder` takes the path of the dictionary too, with the filters of the [Text Processing Pipeline](../lindera-java/text_processing_pipeline.md):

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

With this tokenizer, the surfaces of `Ｌｉｎｄｅｒａを読んだ` are `lindera`, `を`, `読む` and `だ`.

A filter can also be made first, as an object, and given to the same methods:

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

With this tokenizer, the surfaces of `㍿の本` are `株式会社` and `本`. The tokenizer does not need the filters afterwards, so they can be closed before it.

## In an app

Copying a dictionary or loading it from the assets takes a while, and tokenizing a long text too: do them off the main thread. Make a tokenizer once, and keep it as long as the app needs it; `close()` frees it.

The warnings of Lindera, for example about a [mistake in a configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration), are in the log with the tag `lindera`: `adb logcat -s lindera` shows them.

[`lindera-android/example`](https://github.com/lindera/lindera/tree/main/lindera-android/example) is an app, with Jetpack Compose, that shows the tokens of what one types. Its view model loads the dictionary, which it [downloads from a release](./dictionaries.md#from-a-release) the first time, and tokenizes the text whenever it changes:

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

To run the example, with a device or an emulator connected and what [building from the sources](./installation.md#from-the-sources) needs:

```bash
lindera-android/gradlew -p lindera-android :example:installRelease
adb shell am start -n dev.lindera.example/.MainActivity
```

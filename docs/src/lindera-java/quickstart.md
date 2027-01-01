# Quick Start

This guide shows how to tokenize text from a Java program with Lindera Java.

## Basic Tokenization

The program below is `lindera-java/examples/tokenize/Tokenize.java`. It builds a tokenizer through a builder, tokenizes a text, and prints each token with its details:

```java
// Tokenizes a text and prints each token with its details, one per line, as
// `lindera tokenize` does.
//
//     java --enable-native-access=ALL-UNNAMED Tokenize <dictionary> [<text>]
//
// <dictionary> is the path of a directory that holds a built dictionary, or
// "embedded://<name>" for a dictionary the native library was built with.

import dev.lindera.LinderaException;
import dev.lindera.Token;
import dev.lindera.Tokenizer;
import dev.lindera.TokenizerBuilder;

public final class Tokenize {
  public static void main(String[] args) {
    if (args.length < 1) {
      System.err.println("usage: Tokenize <dictionary> [<text>]");
      System.exit(2);
    }
    String dictionary = args[0];
    String text = args.length > 1 ? args[1] : "関西国際空港限定トートバッグ";

    // A builder collects the settings; the tokenizer is built from them.
    // try-with-resources closes both, which frees the memory of the library.
    try (TokenizerBuilder builder = new TokenizerBuilder().setDictionary(dictionary);
        Tokenizer tokenizer = builder.build()) {
      // The tokens are Java values: there is nothing to free after them.
      for (Token token : tokenizer.tokenize(text)) {
        System.out.println(token.surface() + "\t" + String.join(",", token.details()));
      }
      System.out.println("EOS");
    } catch (LinderaException e) {
      System.err.println(e.kind() + ": " + e.getMessage());
      System.exit(1);
    }
  }
}
```

Put it in `src/main/java` of a Maven project that has the jar (see [Installation](./installation.md)), and run it with the native access enabled and the path of a dictionary:

```bash
cd tokenize
mvn -q package dependency:copy-dependencies
java --enable-native-access=ALL-UNNAMED -cp "target/classes:target/dependency/*" Tokenize /path/to/lindera-ipadic
```

On Windows, the separator of the class path is `;`, and `-Dstdout.encoding=UTF-8` prints the Japanese text on a console that is not UTF-8.

> **Note:** Download a pre-built dictionary from [GitHub Releases](https://github.com/lindera/lindera/releases) and specify the path to the extracted directory.

Expected output:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

A second argument is the text:

```bash
java --enable-native-access=ALL-UNNAMED -cp "target/classes:target/dependency/*" Tokenize /path/to/lindera-ipadic 東京都に住む
```

```text
東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー
都	名詞,接尾,地域,*,*,*,都,ト,ト
に	助詞,格助詞,一般,*,*,*,に,ニ,ニ
住む	動詞,自立,*,*,五段・マ行,基本形,住む,スム,スム
EOS
```

## What the program does

1. **It builds a tokenizer.** A builder collects the settings (here the dictionary alone), and `build` makes the tokenizer, which loads the dictionary. `build` throws when the dictionary cannot be loaded.
2. **It tokenizes.** `tokenize` returns the tokens as a list of Java values. There is nothing to free after the tokens.
3. **It closes the tokenizer and the builder.** `try` with resources calls `close`, which frees the memory of the library they hold.

A failure of the library is a `LinderaException`. The program prints its kind and the message of the library:

```text
PARSE: LinderaError(kind=Parse, source=failed to build tokenizer: LinderaError(kind=Io, source=Dictionary path does not exist: /no/such/dictionary))
```

## Accessing Token Properties

A token has its place in the text and the fields of its word in the dictionary:

```java
Token token = tokenizer.tokenize("東京都").get(0);
System.out.println("Surface: " + token.surface());
System.out.println("Range: " + token.start() + " " + token.end());
System.out.println("Byte range: " + token.byteStart() + " " + token.byteEnd());
System.out.println("Position: " + token.position());
System.out.println("Unknown: " + token.isUnknown());
System.out.println("Details: " + token.details().size());
System.out.println("Part of speech: " + token.details().get(0));
```

For the first token of `東京都` with IPADIC, this prints:

```text
Surface: 東京
Range: 0 2
Byte range: 0 6
Position: 0
Unknown: false
Details: 9
Part of speech: 名詞
```

`wordId` is the ID of the word in the dictionary, `positionLength` the number of positions the token spans (1, unless a filter merged or split tokens), and `dependency` what the token filter `japanese_dependency` wrote, or empty without it.

`start` and `end` index the Java string, whose characters outside the Basic Multilingual Plane take two code units, and `byteStart` and `byteEnd` are offsets in its UTF-8:

```java
String text = "😀東京";
for (Token t : tokenizer.tokenize(text)) {
  System.out.println(
      text.substring(t.start(), t.end())
          + " " + t.start() + ".." + t.end()
          + " bytes " + t.byteStart() + ".." + t.byteEnd());
}
```

```text
😀 0..2 bytes 0..4
東京 2..4 bytes 4..10
```

## Filters

Character filters and token filters are appended to the builder, by name, with their arguments as a JSON object or as a map of values, or without arguments:

```java
try (TokenizerBuilder builder = new TokenizerBuilder()
        .setDictionary("embedded://ipadic")
        .appendCharacterFilter("unicode_normalize", "{\"kind\": \"nfkc\"}")
        .appendTokenFilter("lowercase");
    Tokenizer tokenizer = builder.build()) {
  // ...
}
```

With these two, `ＬＩＮＤＥＲＡ` is one token, `lindera`. (`embedded://ipadic` names the dictionary a native library was built with; with the library of the jar it is the path of a directory.)

## Threads

One tokenizer serves the threads of a program: their calls of `tokenize` run in parallel, and the tokenizer does not have to be made again for each of them:

```java
try (TokenizerBuilder builder = new TokenizerBuilder().setDictionary("embedded://ipadic");
    Tokenizer tokenizer = builder.build()) {
  IntStream.range(0, texts.length)
      .parallel()
      .forEach(i -> counts[i] = tokenizer.tokenize(texts[i]).size());
}
```

See [Lindera Java](../lindera-java.md#threads).

## Kotlin

Kotlin uses the same classes; `use` closes the builder and the tokenizer:

```kotlin
TokenizerBuilder().setDictionary("/path/to/lindera-ipadic").use { builder ->
    builder.build().use { tokenizer ->
        for (token in tokenizer.tokenize("関西国際空港限定トートバッグ")) {
            println("${token.surface()}\t${token.details().joinToString(",")}")
        }
    }
}
```

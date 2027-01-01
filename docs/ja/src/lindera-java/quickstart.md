# クイックスタート

このガイドでは、Lindera Java を使って Java のプログラムからテキストをトークナイズする方法を示します。

## 基本的なトークナイズ

次のプログラムは `lindera-java/examples/tokenize/Tokenize.java` です。ビルダーでトークナイザーを作り、テキストをトークナイズして、各トークンを詳細とともに出力します。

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

jar を持つ Maven のプロジェクト（[インストール](./installation.md)を参照）の `src/main/java` に置き、ネイティブアクセスを有効にして、辞書のパスを付けて実行します。

```bash
cd tokenize
mvn -q package dependency:copy-dependencies
java --enable-native-access=ALL-UNNAMED -cp "target/classes:target/dependency/*" Tokenize /path/to/lindera-ipadic
```

Windows では、クラスパスの区切りは `;` です。UTF-8 でないコンソールでは、`-Dstdout.encoding=UTF-8` を付けると日本語が出ます。

> **注意:** ビルド済みの辞書を [GitHub Releases](https://github.com/lindera/lindera/releases) からダウンロードし、展開したディレクトリのパスを指定してください。

期待される出力:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

2 つ目の引数はテキストです。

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

## プログラムがしていること

1. **トークナイザーを作ります。** ビルダーが設定（ここでは辞書だけ）を集め、`build` がトークナイザーを作り、辞書を読み込みます。辞書を読み込めないと、`build` が例外を投げます。
2. **トークナイズします。** `tokenize` はトークンを Java の値のリストで返します。トークンの後に解放するものはありません。
3. **トークナイザーとビルダーを閉じます。** リソース付きの `try` が `close` を呼び、それらが持つライブラリのメモリを解放します。

ライブラリの失敗は `LinderaException` になります。プログラムは、その種類とライブラリの文言を出力します。

```text
PARSE: LinderaError(kind=Parse, source=failed to build tokenizer: LinderaError(kind=Io, source=Dictionary path does not exist: /no/such/dictionary))
```

## トークンのプロパティ

トークンは、テキストの中での位置と、辞書の語の欄を持ちます。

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

IPADIC で `東京都` の最初のトークンなら、次のように出ます。

```text
Surface: 東京
Range: 0 2
Byte range: 0 6
Position: 0
Unknown: false
Details: 9
Part of speech: 名詞
```

`wordId` は辞書の語の ID、`positionLength` はトークンがまたがる位置の数（フィルターがトークンをまとめたり分けたりしなければ 1）、`dependency` はトークンフィルター `japanese_dependency` が書いたもので、そのフィルターがなければ空です。

`start` と `end` は Java の文字列の添字です。基本多言語面の外の文字は 2 つのコード単位を取ります。`byteStart` と `byteEnd` は UTF-8 での位置です。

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

## フィルター

文字フィルターとトークンフィルターは、名前と引数でビルダーに足します。引数は JSON のオブジェクトか値の `Map` で渡し、要らなければ省けます。

```java
try (TokenizerBuilder builder = new TokenizerBuilder()
        .setDictionary("embedded://ipadic")
        .appendCharacterFilter("unicode_normalize", "{\"kind\": \"nfkc\"}")
        .appendTokenFilter("lowercase");
    Tokenizer tokenizer = builder.build()) {
  // ...
}
```

この 2 つで、`ＬＩＮＤＥＲＡ` は 1 つのトークン `lindera` になります。（`embedded://ipadic` は、その辞書を埋め込んでビルドしたネイティブライブラリでの名前です。jar のライブラリでは、ディレクトリのパスを指定します。）

## スレッド

1 つのトークナイザーが、プログラムのスレッドに使えます。各スレッドの `tokenize` は並列に動き、スレッドごとにトークナイザーを作り直す必要はありません。

```java
try (TokenizerBuilder builder = new TokenizerBuilder().setDictionary("embedded://ipadic");
    Tokenizer tokenizer = builder.build()) {
  IntStream.range(0, texts.length)
      .parallel()
      .forEach(i -> counts[i] = tokenizer.tokenize(texts[i]).size());
}
```

[Lindera Java](../lindera-java.md#スレッド) を参照してください。

## Kotlin

Kotlin も同じクラスを使います。`use` がビルダーとトークナイザーを閉じます。

```kotlin
TokenizerBuilder().setDictionary("/path/to/lindera-ipadic").use { builder ->
    builder.build().use { tokenizer ->
        for (token in tokenizer.tokenize("関西国際空港限定トートバッグ")) {
            println("${token.surface()}\t${token.details().joinToString(",")}")
        }
    }
}
```

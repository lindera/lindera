# テキスト処理パイプライン

トークナイザーは、トークナイズの前にテキストを、後にトークンを変えられます。文字フィルターはテキストに、トークンフィルターはトークンにかかります。Lindera Java では、フィルターを `TokenizerBuilder` に足し、足した順にかかります。

```text
Input Text
  --> Character Filters (preprocessing)
  --> Tokenization
  --> Token Filters (postprocessing)
  --> Output Tokens
```

> [!NOTE]
> このページは、よく使うフィルターを例として示すもので、すべての一覧では**ありません**。
> `lindera-analysis` が持つ文字フィルターとトークンフィルターの全体と、その引数と例は、
> [フィルター](../lindera-analysis/filters.md)を参照してください。

## フィルターの追加

| `TokenizerBuilder` のメソッド | すること |
| --- | --- |
| `appendCharacterFilter(String kind)`、`appendCharacterFilter(String kind, String argsJson)`、`appendCharacterFilter(String kind, Map<String, ?> args)` | 文字フィルターを足す |
| `appendTokenFilter(String kind)`、`appendTokenFilter(String kind, String argsJson)`、`appendTokenFilter(String kind, Map<String, ?> args)` | トークンフィルターを足す |

`kind` はフィルターの名前です。引数は、JSON のオブジェクトのテキストで渡します。

```java
try (TokenizerBuilder builder = new TokenizerBuilder()
        .setDictionary("embedded://ipadic")
        .appendTokenFilter("japanese_stop_tags", "{\"tags\": [\"助詞,係助詞\", \"助動詞\"]}");
    Tokenizer tokenizer = builder.build()) {
  System.out.println(tokenizer.tokenize("東京は晴れです").stream()
      .map(Token::surface).collect(Collectors.joining(" / ")));
}
```

これは `東京 / 晴れ` を出力します。（`embedded://ipadic` は、その辞書を埋め込んでビルドしたネイティブライブラリでの名前です。jar のライブラリでは、ディレクトリのパスを指定します。）

Java のテキストブロックを使うと、引用符をエスケープせずに JSON を書けます。

```java
.appendTokenFilter("japanese_stop_tags", """
    {"tags": ["助詞,係助詞", "助動詞"]}
    """)
```

値の `Map` で渡すこともできます。

```java
.appendTokenFilter("japanese_stop_tags", Map.of("tags", List.of("助詞,係助詞", "助動詞")))
```

値には、文字列、数、真偽値、null と、これらのリスト、配列、`Map` を使えます。jar が自分で JSON に書くので、JSON のライブラリは要りません。プログラムのクラスのオブジェクトなど、ほかの型の値は `IllegalArgumentException` になります。そのときは、使っているライブラリ（Jackson、Gson）で JSON にして、テキストで渡してください。

正しくない JSON や、オブジェクトでない JSON は、その場で種類 `INVALID_ARGUMENT` の `LinderaException` になります。フィルターでない名前や、フィルターが処理できない引数は、`build` がトークナイザーを作るときに失敗します。

[`Tokenizer.create`](./tokenizer_api.md#辞書からのトークナイザー) で作ったトークナイザーにはフィルターがありません。フィルターのあるトークナイザーはビルダーで作ります。

## フィルターをオブジェクトで渡す

フィルターのオブジェクト（`CharacterFilter` と `TokenFilter`）を先に作り、同じメソッドに渡すこともできます。

```java
try (CharacterFilter normalize =
        CharacterFilter.create("unicode_normalize", Map.of("kind", "nfkc"));
    TokenFilter stopTags =
        TokenFilter.create("japanese_stop_tags", Map.of("tags", List.of("助詞,連体化")));
    TokenizerBuilder builder = new TokenizerBuilder()
        .setDictionary("embedded://ipadic")
        .appendCharacterFilter(normalize)
        .appendTokenFilter(stopTags);
    Tokenizer tokenizer = builder.build()) {
  System.out.println(tokenizer.tokenize("㍿の本").stream()
      .map(Token::surface).collect(Collectors.joining(" / ")));
}
```

期待される出力:

```text
株式会社 / 本
```

トークナイザーは、名前で指定したフィルターも、オブジェクトで渡したフィルターも、追加した順に適用します。1 つのビルダーで両方を使えます。1 つのオブジェクトを、複数のビルダーに渡すこともできます。

フィルターでない名前と、フィルターが処理できない引数（`unicode_normalize` に無い `kind` など）は、オブジェクトを作るときに失敗します。名前で指定したフィルターでは、`build` がトークナイザーを作るときに失敗します。フィルターが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

オブジェクトは、トークナイザーなしで適用することもできます。[フィルターを単独で使う](#フィルターを単独で使う)を参照してください。

## 文字フィルター

文字フィルターは、トークナイズの前に入力のテキストを変えます。最後の列は、IPADIC でフィルターがテキストに対してすることです。

| フィルター | 引数 | すること | 例 |
| --- | --- | --- | --- |
| `unicode_normalize` | `{"kind": "nfkc"}` | Unicode の正規化（`nfc`、`nfkc`、`nfd`、`nfkd`）をかける | `Ｌｉｎｄｅｒａ` が `Lindera` |
| `mapping` | `{"mapping": {"リンデラ": "Lindera"}}` | 表のキーの文字列を、その値に置き換える | `リンデラは` が `Lindera` / `は` |
| `japanese_iteration_mark` | `{"normalize_kanji": true, "normalize_kana": true}` | 踊り字を、それが繰り返す文字に置き換える | `時々` が `時時` |

## トークンフィルター

トークンフィルターは、トークナイズの後にトークンを変えたり除いたりします。最後の列は、IPADIC でフィルターがテキストのトークンに対してすることです。

| フィルター | 引数 | すること | 例 |
| --- | --- | --- | --- |
| `lowercase` | なし | トークンの表層を小文字にする | `Lindera` が `lindera` |
| `japanese_base_form` | なし | 活用した形を、辞書の詳細にある基本形に置き換える | `食べ` / `た` が `食べる` / `た` |
| `japanese_stop_tags` | `{"tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"]}` | 品詞がタグのどれかであるトークンを除く | `東京` / `は` / `晴れ` / `です` が `東京` / `晴れ` |
| `japanese_keep_tags` | `{"tags": ["名詞,一般"]}` | 品詞がタグのどれかであるトークンだけを残す | `形態素` / `解析` / `を` / `行う` が `形態素` |
| `japanese_katakana_stem` | `{"min": 3}` | `min` 文字より長いカタカナのトークンの、末尾の長音記号を除く | `ライブラリー` が `ライブラリ` |

> [!NOTE]
> タグは、コンマで区切った 4 つの階層にそろえ（足りない階層は `*` で埋める）、各トークンの品詞の
> 4 つの詳細と完全に一致するかで比べます。詳細は、辞書のスキーマの `part_of_speech` という欄
> （その欄がなければ最初の詳細）から数えます。そのため、`助詞` だけでは IPADIC の助詞のトークン
> （必ず `助詞,係助詞` のような下位の分類を持つ）に一致しません。`助動詞` だけなら、助動詞は下位の
> 分類を持たない（`助動詞,*,*,*`）ので一致します。

表層を書き換えるトークンフィルター（`lowercase`、`japanese_base_form`）は、`start()` と `end()` を元のテキストの範囲のままにします。そのときは、範囲と表層が一致しません。

## パイプライン全体の例

次の例は、2 つの文字フィルターと 3 つのトークンフィルターを 1 つのパイプラインにまとめたものです。

```java
try (TokenizerBuilder builder = new TokenizerBuilder()
        .setDictionary("embedded://ipadic")
        // Full-width letters become half-width (NFKC).
        .appendCharacterFilter("unicode_normalize", "{\"kind\": \"nfkc\"}")
        // Iteration marks become the characters they repeat.
        .appendCharacterFilter(
            "japanese_iteration_mark",
            "{\"normalize_kanji\": true, \"normalize_kana\": true}")
        // An inflected word becomes its base form.
        .appendTokenFilter("japanese_base_form")
        // Particles, auxiliary verbs and punctuation are removed.
        .appendTokenFilter(
            "japanese_stop_tags",
            """
            {"tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"]}
            """)
        // Letters become lower case.
        .appendTokenFilter("lowercase");
    Tokenizer tokenizer = builder.build()) {
  for (Token token : tokenizer.tokenize("Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。")) {
    System.out.println(token.surface() + "\t" + String.join(",", token.details()));
  }
  System.out.println("EOS");
}
```

期待される出力:

```text
lindera	名詞,固有名詞,組織,*,*,*,*,*,*
形態素	名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ
解析	名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ
行う	動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
ライブラリ	名詞,一般,*,*,*,*,ライブラリ,ライブラリ,ライブラリ
EOS
```

このパイプラインでは:

1. `unicode_normalize` が全角の文字を半角にします（NFKC の正規化）
2. `japanese_iteration_mark` が踊り字を解きます
3. `japanese_base_form` が活用したトークンを基本形にします
4. `japanese_stop_tags` が助詞、助動詞、句読点を除きます
5. `lowercase` がアルファベットを小文字にそろえます

上のコードは jar のテスト（`lindera-java/src/test/java/dev/lindera/PipelineTest.java` の `theCompletePipeline`）で、その出力を確かめています。表のフィルターも、同じテストのクラスで確かめています。

## フィルターを単独で使う

`CharacterFilter` と `TokenFilter` は、オブジェクトとしてのフィルターです。1 つずつ適用して途中の結果を見たり、フィルターの間に独自の処理を入れたりできます。同じオブジェクトをビルダーに足すこともできます。

```java
String text = "㍿リンデラの本を読んだ。";
try (Dictionary dictionary = Dictionary.load("embedded://ipadic");
    Tokenizer tokenizer = Tokenizer.create(dictionary);
    CharacterFilter normalize =
        CharacterFilter.create("unicode_normalize", Map.of("kind", "nfkc"));
    TokenFilter baseForm = TokenFilter.create("japanese_base_form");
    TokenFilter stopTags = TokenFilter.create(
        "japanese_stop_tags",
        Map.of("tags", List.of("助詞,連体化", "助詞,格助詞,一般", "助動詞", "記号,句点")))) {
  // The character filter runs on the text, a tokenizer without
  // filters splits it, and the token filters run on the tokens.
  FilteredText filtered = normalize.apply(text);
  List<Token> tokens = tokenizer.tokenize(filtered.text());
  tokens = baseForm.apply(tokens, dictionary);
  tokens = stopTags.apply(tokens, dictionary);

  // The offsets of the tokens are those of the filtered text.
  for (Token token : tokens) {
    int start = filtered.correctStartOffset(token.start());
    int end = filtered.correctEndOffset(token.end());
    System.out.println(
        token.surface() + "\t" + start + "-" + end + "\t" + text.substring(start, end));
  }
}
```

期待される出力:

```text
株式会社	0-1	㍿
リンデラ	1-5	リンデラ
本	6-7	本
読む	8-10	読ん
```

フィルターでない名前や、フィルターが処理できない引数は、トークナイザーを作るときではなく、フィルターを作るときに失敗します。

トークンの位置は、フィルターを適用したテキストでの位置です。`㍿` が `株式会社` に変わっているので、フィルターを適用する前のテキストでの位置に直します。トークンの始まりは `correctStartOffset`、終わりは `correctEndOffset` で直します。位置は、トークンフィルターを適用した後に直してください。文字フィルターが複数あるときは、最後に適用したものから順に直します。

`TokenFilter.apply` には、トークンの辞書を渡します。フィルターが、詳細の欄の名前を決めるスキーマを読むためです。`apply` は新しいトークンを返し、渡したトークンは変わりません。

同じオブジェクトを `TokenizerBuilder` に渡すと（[フィルターをオブジェクトで渡す](#フィルターをオブジェクトで渡す)）、上と同じトークンが得られます。位置はトークナイザーが直すので、元のテキストでの位置になります。

1 つのフィルターは、何度でも、同時に複数のスレッドからも、複数のビルダーでも使えます。ビルダーとトークナイザーは、渡されたフィルターや辞書をその後は必要としないので、先に閉じてもかまいません。

上のコードは jar のテスト（`PipelineTest.java` の `filtersOnTheirOwn`）で、その出力を確かめています。ほかの言語での名前は、[各言語のフィルタ](../concepts/filters_in_each_language.md)にあります。

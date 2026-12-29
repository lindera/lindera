# テキスト処理パイプライン

トークナイザーは、トークナイズの前にテキストを、トークナイズの後にトークンを変えられます。文字フィルタはテキストに、トークンフィルタはトークンに働きます。Lindera .NET では、フィルタを `TokenizerBuilder` に足し、フィルタは足した順に働きます。

```text
Input Text
  --> Character Filters (preprocessing)
  --> Tokenization
  --> Token Filters (postprocessing)
  --> Output Tokens
```

> [!NOTE]
> このページは、よく使うフィルタを例として示すだけで、すべての一覧では**ありません**。
> `lindera-analysis` が持つ文字フィルタとトークンフィルタの、引数と例を含むすべての一覧は
> [フィルタ](../lindera-analysis/filters.md) を参照してください。

## フィルタの追加

| `TokenizerBuilder` のメソッド | すること |
| --- | --- |
| `AppendCharacterFilter(string kind, string? argsJson = null)`、`AppendCharacterFilter(string kind, IReadOnlyDictionary<string, object?> args)` | 文字フィルタを足す |
| `AppendTokenFilter(string kind, string? argsJson = null)`、`AppendTokenFilter(string kind, IReadOnlyDictionary<string, object?> args)` | トークンフィルタを足す |

`kind` はフィルタの名前です。引数は、JSON のオブジェクトを文字列で渡すか、引数が無ければ null にします：

```csharp
using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    .AppendTokenFilter("japanese_stop_tags", """{"tags": ["助詞,係助詞", "助動詞"]}""");
using Tokenizer tokenizer = builder.Build();
Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("東京は晴れです").Select(t => t.Surface)));
```

これは `東京 / 晴れ` を表示します（`embedded://ipadic` はライブラリが埋め込んだ辞書を指します。パッケージのライブラリでは、ディレクトリのパスを渡します）。

引数は、値の辞書でも渡せます：

```csharp
using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    .AppendTokenFilter("japanese_stop_tags", new Dictionary<string, object?>
    {
        ["tags"] = new[] { "助詞,係助詞", "助動詞" },
    });
```

値にできるのは、文字列、数、真偽値、null と、これらのリストか辞書です。`System.Text.Json` の `JsonElement` と `JsonNode` も渡せます。パッケージはこれらを反射なしで JSON にするので、トリミングや Native AOT でビルドするプログラムでも使えます。プログラムのクラスのオブジェクトなど、ほかの型の値は `ArgumentException` になります。その場合は、`System.Text.Json` で JSON にした文字列を渡してください。

正しくない JSON は、その場で種類 `InvalidArgument` の `LinderaException` になります。フィルタではない名前や、フィルタが処理できない引数は、`Build` がトークナイザーを作るときに失敗します。

[`Tokenizer.Create`](./tokenizer_api.md#辞書からのトークナイザー) で作ったトークナイザーはフィルタを持ちません。フィルタ付きのトークナイザーはビルダーで作ります。

## フィルタをオブジェクトで渡す

フィルタのオブジェクト（`CharacterFilter` と `TokenFilter`）を先に作り、同じメソッドに渡すこともできます：

```csharp
using var normalize = new CharacterFilter("unicode_normalize", """{"kind": "nfkc"}""");
using var stopTags = new TokenFilter("japanese_stop_tags", """{"tags": ["助詞,連体化"]}""");

using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    .AppendCharacterFilter(normalize)
    .AppendTokenFilter(stopTags);
using Tokenizer tokenizer = builder.Build();
Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("㍿の本").Select(t => t.Surface)));
```

期待される出力：

```text
株式会社 / 本
```

トークナイザーは、名前で指定したフィルタも、オブジェクトで渡したフィルタも、追加した順に適用します。1 つのビルダーで両方を使えます。1 つのオブジェクトを、複数のビルダーに渡すこともできます。

フィルタでない名前と、フィルタが処理できない引数（`unicode_normalize` に無い `kind` など）は、オブジェクトを作るときに失敗します。名前で指定したフィルタでは、`Build` がトークナイザーを作るときに失敗します。フィルタが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

オブジェクトは、トークナイザーなしで適用することもできます。[フィルタを単独で使う](#フィルタを単独で使う)を参照してください。

## 文字フィルタ

文字フィルタは、トークナイズの前にテキストを変えます。最後の列は、IPADIC で、フィルタがテキストをどう変えるかです。

| フィルタ | 引数 | すること | 例 |
| --- | --- | --- | --- |
| `unicode_normalize` | `{"kind": "nfkc"}` | Unicode の正規化（`nfc`、`nfkc`、`nfd`、`nfkd`）をかける | `Ｌｉｎｄｅｒａ` が `Lindera` になる |
| `mapping` | `{"mapping": {"リンデラ": "Lindera"}}` | 表のキーの文字列を、その値で置き換える | `リンデラは` が `Lindera` / `は` になる |
| `japanese_iteration_mark` | `{"normalize_kanji": true, "normalize_kana": true}` | 踊り字を、繰り返す文字に置き換える | `時々` が `時時` になる |

## トークンフィルタ

トークンフィルタは、トークナイズの後にトークンを変えたり除いたりします。最後の列は、IPADIC で、フィルタがテキストのトークンをどう変えるかです。

| フィルタ | 引数 | すること | 例 |
| --- | --- | --- | --- |
| `lowercase` | なし | トークンの表層を小文字にする | `Lindera` が `lindera` になる |
| `japanese_base_form` | なし | 活用形を、辞書の詳細にある基本形に置き換える | `食べ` / `た` が `食べる` / `た` になる |
| `japanese_stop_tags` | `{"tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"]}` | 品詞がタグのどれかであるトークンを除く | `東京` / `は` / `晴れ` / `です` が `東京` / `晴れ` になる |
| `japanese_keep_tags` | `{"tags": ["名詞,一般"]}` | 品詞がタグのどれかであるトークンだけを残す | `形態素` / `解析` / `を` / `行う` が `形態素` になる |
| `japanese_katakana_stem` | `{"min": 3}` | `min` 文字より長いカタカナのトークンの、末尾の長音記号を除く | `ライブラリー` が `ライブラリ` になる |

> [!NOTE]
> タグはちょうど 4 階層のカンマ区切りに正規化され（足りない階層は `*` で埋める）、
> 各トークンの品詞の 4 つの詳細と完全に一致するかで比べます。比べ始めるのは、辞書のスキーマで
> `part_of_speech` という名前の項目（無ければ最初の詳細）です。そのため、`助詞` だけでは
> IPADIC の助詞のトークン（必ず `助詞,係助詞` のような下位分類を持つ）に一致しません。
> 一方、`助動詞` だけは一致します。助動詞には下位分類が無い（`助動詞,*,*,*`）ためです。

表層を書き換えるトークンフィルタ（`lowercase`、`japanese_base_form`）を使っても、`Start` と `End` は元のテキストの範囲のままなので、その範囲は表層と一致しません。

## パイプラインの完全な例

次の例は、2 つの文字フィルタと 3 つのトークンフィルタを 1 つのパイプラインにまとめます：

```csharp
using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    // Full-width letters become half-width (NFKC).
    .AppendCharacterFilter("unicode_normalize", """{"kind": "nfkc"}""")
    // Iteration marks become the characters they repeat.
    .AppendCharacterFilter("japanese_iteration_mark", """{"normalize_kanji": true, "normalize_kana": true}""")
    // An inflected word becomes its base form.
    .AppendTokenFilter("japanese_base_form")
    // Particles, auxiliary verbs and punctuation are removed.
    .AppendTokenFilter("japanese_stop_tags", """
        {"tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"]}
        """)
    // Letters become lower case.
    .AppendTokenFilter("lowercase");
using Tokenizer tokenizer = builder.Build();

foreach (Token token in tokenizer.Tokenize("Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。"))
{
    Console.WriteLine($"{token.Surface}\t{string.Join(',', token.Details)}");
}
Console.WriteLine("EOS");
```

期待される出力：

```text
lindera	名詞,固有名詞,組織,*,*,*,*,*,*
形態素	名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ
解析	名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ
行う	動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
ライブラリ	名詞,一般,*,*,*,*,ライブラリ,ライブラリ,ライブラリ
EOS
```

このパイプラインでは：

1. `unicode_normalize` が全角の文字を半角にする（NFKC 正規化）
2. `japanese_iteration_mark` が踊り字を解く
3. `japanese_base_form` が活用したトークンを基本形にする
4. `japanese_stop_tags` が助詞、助動詞、句読点を除く
5. `lowercase` がアルファベットを小文字にそろえる

上のコードはパッケージのテスト（`lindera-dotnet/tests/Lindera.Tests/DocsExamplesTests.cs` の `The_complete_pipeline`）で、出力を確かめています。表のフィルタは `PipelineTests.cs` が確かめています。

## フィルタを単独で使う

`CharacterFilter` と `TokenFilter` は、オブジェクトとしてのフィルタです。1 つずつ適用して途中の結果を見たり、フィルタの間に独自の処理を入れたりできます。同じオブジェクトをビルダーに追加することもできます。

```csharp
using Dictionary dictionary = Dictionary.Load("embedded://ipadic");

using var normalize = new CharacterFilter("unicode_normalize", new Dictionary<string, object?> { ["kind"] = "nfkc" });
using var baseForm = new TokenFilter("japanese_base_form");
using var stopTags = new TokenFilter("japanese_stop_tags", new Dictionary<string, object?>
{
    ["tags"] = new[] { "助詞,連体化", "助詞,格助詞,一般", "助動詞", "記号,句点" },
});
```

フィルタに無い名前と、フィルタが処理できない引数は、トークナイザーを作るときではなく、ここで失敗します。

```csharp
// The character filter runs on the text, a tokenizer without
// filters splits it, and the token filters run on the tokens.
string text = "㍿リンデラの本を読んだ。";
FilteredText filtered = normalize.Apply(text);
using Tokenizer tokenizer = Tokenizer.Create(dictionary);
IReadOnlyList<Token> tokens = tokenizer.Tokenize(filtered.Text);
tokens = baseForm.Apply(tokens, dictionary);
tokens = stopTags.Apply(tokens, dictionary);

// The offsets of the tokens are those of the filtered text.
foreach (Token token in tokens)
{
    int start = filtered.CorrectStartOffset(token.Start);
    int end = filtered.CorrectEndOffset(token.End);
    Console.WriteLine($"{token.Surface}\t{start}-{end}\t{text[start..end]}");
}
```

期待される出力：

```text
株式会社	0-1	㍿
リンデラ	1-5	リンデラ
本	6-7	本
読む	8-10	読ん
```

トークンの位置は、フィルタを適用したテキストでの位置です。`㍿` が `株式会社` に変わっているので、フィルタを適用する前のテキストでの位置に直します。トークンの始まりは `CorrectStartOffset`、終わりは `CorrectEndOffset` で直します。位置は、トークンフィルタを適用した後に直してください。文字フィルタが複数あるときは、最後に適用したものから順に直します。

`TokenFilter.Apply` には、トークンの辞書を渡します。フィルタが、詳細情報のフィールドの名前を決めるスキーマを読むためです。`Apply` は新しいトークンを返し、渡したトークンは変わりません。

同じオブジェクトを `TokenizerBuilder` に渡すと（[フィルタをオブジェクトで渡す](#フィルタをオブジェクトで渡す)）、上と同じトークンが得られます。位置はトークナイザーが直すので、元のテキストでの位置になります。

1 つのフィルタは、何度でも、同時に複数のスレッドからも、複数のビルダーでも使えます。ビルダーとトークナイザーは、渡されたフィルタや辞書をその後は必要としないので、先に破棄してもかまいません。

上のコードはパッケージのテスト（`DocsExamplesTests.cs` の `Filters_on_their_own`）で、出力を確かめています。

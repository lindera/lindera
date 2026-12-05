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
| `AppendCharacterFilter(string kind, string? argsJson = null)` | 文字フィルタを足す |
| `AppendTokenFilter(string kind, string? argsJson = null)` | トークンフィルタを足す |

`kind` はフィルタの名前、`argsJson` は引数の JSON のオブジェクトで、引数が無ければ null です：

```csharp
using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    .AppendTokenFilter("japanese_stop_tags", """{"tags": ["助詞,係助詞", "助動詞"]}""");
using Tokenizer tokenizer = builder.Build();
Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("東京は晴れです").Select(t => t.Surface)));
```

これは `東京 / 晴れ` を表示します（`embedded://ipadic` はライブラリが埋め込んだ辞書を指します。パッケージのライブラリでは、ディレクトリのパスを渡します）。

プログラムが値で持つ引数は、`System.Text.Json` で JSON にできます：

```csharp
string args = System.Text.Json.JsonSerializer.Serialize(new Dictionary<string, string[]>
{
    ["tags"] = ["助詞,係助詞", "助動詞"],
});
using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    .AppendTokenFilter("japanese_stop_tags", args);
```

パッケージが .NET の値ではなく JSON の文字列を受けるのは、任意の値を JSON にするには反射が要り、トリミングと Native AOT ではそれが使えないためです。トリミングや Native AOT でビルドするプログラムは、ソース生成の `JsonSerializerContext` で JSON を作るか、文字列で書きます。

正しくない JSON は、その場で種類 `InvalidArgument` の `LinderaException` になります。フィルタではない名前や、フィルタが受けない引数は、`Build` がトークナイザーを作るときに失敗します。

[`Tokenizer.Create`](./tokenizer_api.md#辞書からのトークナイザー) で作ったトークナイザーはフィルタを持ちません。フィルタ付きのトークナイザーはビルダーで作ります。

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
lindera    名詞,固有名詞,組織,*,*,*,*,*,*
形態素    名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ
解析    名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ
行う    動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
ライブラリ    名詞,一般,*,*,*,*,ライブラリ,ライブラリ,ライブラリ
EOS
```

このパイプラインでは：

1. `unicode_normalize` が全角の文字を半角にする（NFKC 正規化）
2. `japanese_iteration_mark` が踊り字を解く
3. `japanese_base_form` が活用したトークンを基本形にする
4. `japanese_stop_tags` が助詞、助動詞、句読点を除く
5. `lowercase` がアルファベットを小文字にそろえる

上のコードはパッケージのテスト（`lindera-dotnet/tests/Lindera.Tests/DocsExamplesTests.cs` の `The_complete_pipeline`）で、出力を確かめています。表のフィルタは `PipelineTests.cs` が確かめています。

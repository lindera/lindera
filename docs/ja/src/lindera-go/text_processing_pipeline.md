# テキスト処理パイプライン

トークナイザーは、トークナイズの前にテキストを、後にトークンを変えられます。文字フィルタはテキストに、トークンフィルタはトークンに働きます。Lindera Go では、フィルタを `TokenizerBuilder` に追加します。フィルタは、追加した順に実行されます。

```text
Input Text
  --> Character Filters (preprocessing)
  --> Tokenization
  --> Token Filters (postprocessing)
  --> Output Tokens
```

> [!NOTE]
> このページではよく使われる一部のフィルタのみを例として紹介しています。**これが全リストではありません。**
> `lindera-analysis` が提供する全フィルタ（パラメータ・使用例を含む）の正式なカタログについては[フィルタ](../lindera-analysis/filters.md)を参照してください。

## フィルタの追加

| `TokenizerBuilder` のメソッド | 内容 |
| --- | --- |
| `AppendCharacterFilter(kind string, args any)` | 文字フィルタを追加する |
| `AppendTokenFilter(kind string, args any)` | トークンフィルタを追加する |

`kind` はフィルタの名前で、`args` はその引数です。引数なしは `nil` で、引数があるときは、`encoding/json` が JSON のオブジェクトにする Go の値を渡します。マップのほかに、`json` タグ付きの構造体も渡せます。

```go
type stopTags struct {
	Tags []string `json:"tags"`
}
tokenizer, err := lindera.NewTokenizerBuilder().
	SetDictionary("embedded://ipadic").
	AppendTokenFilter("japanese_stop_tags", stopTags{Tags: []string{"助詞,係助詞", "助動詞"}}).
	Build()
```

このフィルタがあると、`東京は晴れです` は `東京` / `晴れ` になります。（`embedded://ipadic` は、ライブラリに埋め込まれた辞書を指す名前です。リリースのライブラリでは、ここにディレクトリのパスを渡します。）

`json.RawMessage` は、中の JSON のテキストがそのまま引数になります。引数をテキストで持っているプログラムは、これを使います。Go の文字列は、JSON の文字列になるので、引数になりません。JSON の文字列を引数に取るフィルタはありません。

メソッドはビルダーを返します。ビルダーは最初のエラーを保持し、`Build` がそのエラーを返します。JSON にできない引数と、JSON のオブジェクトでない引数は、そのようなエラーになり、種類は `KindInvalidArgument` です。フィルタでない名前と、フィルタが処理できない引数は、`Build` がトークナイザーを作るときに失敗します。

[`NewTokenizer`](./tokenizer_api.md#辞書からのトークナイザー) で作ったトークナイザーにはフィルタがありません。フィルタ付きのトークナイザーは、ビルダーで作ります。

## フィルタをオブジェクトで渡す

フィルタのオブジェクト（`CharacterFilter` と `TokenFilter`）を先に作り、ビルダーに渡すこともできます。オブジェクトを渡すメソッドは、名前が別です。`AppendCharacterFilterInstance` と `AppendTokenFilterInstance` を使います：

```go
normalize, err := lindera.NewCharacterFilter("unicode_normalize", map[string]any{"kind": "nfkc"})
if err != nil {
	log.Fatal(err)
}
defer normalize.Close()
stopTags, err := lindera.NewTokenFilter("japanese_stop_tags", map[string]any{"tags": []string{"助詞,連体化"}})
if err != nil {
	log.Fatal(err)
}
defer stopTags.Close()

tokenizer, err := lindera.NewTokenizerBuilder().
	SetDictionary("embedded://ipadic").
	AppendCharacterFilterInstance(normalize).
	AppendTokenFilterInstance(stopTags).
	Build()
if err != nil {
	log.Fatal(err)
}
defer tokenizer.Close()
tokens, err := tokenizer.Tokenize("㍿の本")
if err != nil {
	log.Fatal(err)
}
for _, token := range tokens {
	fmt.Println(token.Surface)
}
```

期待される出力：

```text
株式会社
本
```

トークナイザーは、名前で指定したフィルタも、オブジェクトで渡したフィルタも、追加した順に適用します。1 つのビルダーで両方を使えます。1 つのオブジェクトを、複数のビルダーに渡すこともできます。

フィルタでない名前と、フィルタが処理できない引数（`unicode_normalize` に無い `kind` など）は、オブジェクトを作るときに失敗します。名前で指定したフィルタでは、`Build` がトークナイザーを作るときに失敗します。フィルタが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

オブジェクトは、トークナイザーなしで適用することもできます。[フィルタを単独で使う](#フィルタを単独で使う)を参照してください。

## 文字フィルタ

文字フィルタはトークナイズ前に入力テキストを変換します。最後の列は、IPADIC で、フィルタがテキストをどう変えるかの例です。

| フィルタ | 引数 | 内容 | 例 |
| --- | --- | --- | --- |
| `unicode_normalize` | `map[string]any{"kind": "nfkc"}` | Unicode の正規化形式（`nfc`、`nfkc`、`nfd`、`nfkd` のどれか）を適用する | `Ｌｉｎｄｅｒａ` が `Lindera` になる |
| `mapping` | `map[string]any{"mapping": map[string]string{"リンデラ": "Lindera"}}` | テーブルのキーにあたる文字列を、その値に置き換える | `リンデラは` が `Lindera` / `は` になる |
| `japanese_iteration_mark` | `map[string]any{"normalize_kanji": true, "normalize_kana": true}` | 日本語の踊り字（繰り返し記号）を、繰り返す文字に置き換える | `時々` が `時時` になる |

## トークンフィルタ

トークンフィルタはトークナイズ後にトークンを変換または除去します。最後の列は、IPADIC で、フィルタがテキストのトークンをどう変えるかの例です。

| フィルタ | 引数 | 内容 | 例 |
| --- | --- | --- | --- |
| `lowercase` | `nil` | トークンの表層形を小文字に変換する | `Lindera` が `lindera` になる |
| `japanese_base_form` | `nil` | 辞書の詳細情報を使って、活用形を基本形（辞書形）に置き換える | `食べ` / `た` が `食べる` / `た` になる |
| `japanese_stop_tags` | `map[string]any{"tags": []string{"助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"}}` | 品詞がタグのどれかに一致するトークンを除去する | `東京` / `は` / `晴れ` / `です` が `東京` / `晴れ` になる |
| `japanese_keep_tags` | `map[string]any{"tags": []string{"名詞,一般"}}` | 品詞がタグのどれかに一致するトークンだけを残す | `形態素` / `解析` / `を` / `行う` が `形態素` になる |
| `japanese_katakana_stem` | `map[string]any{"min": 3}` | `min` 文字より長いカタカナのトークンから、末尾の長音記号を除去する | `ライブラリー` が `ライブラリ` になる |

> [!NOTE]
> タグは 4 階層のカンマ区切りに正規化され（不足分は `*` で補完）、各トークンの品詞詳細 4 つ（辞書スキーマで `part_of_speech` という名前のフィールドから始まる 4 つ。スキーマにそのフィールドが無い場合は先頭の詳細から）と完全一致で比較されます。
> IPADIC の助詞トークンは必ず `助詞,係助詞` のようにサブカテゴリを持つため、`助詞` 単独では一致しません。
> 一方、助動詞はサブカテゴリを持たないため（`助動詞,*,*,*`）、`助動詞` 単独で一致します。

## パイプラインの完全な例

次の例は、2 つの文字フィルタと 3 つのトークンフィルタを、1 つのパイプラインに組み合わせています：

```go
tokenizer, err := lindera.NewTokenizerBuilder().
	SetDictionary("embedded://ipadic").
	// Full-width letters become half-width (NFKC).
	AppendCharacterFilter("unicode_normalize", map[string]any{"kind": "nfkc"}).
	// Iteration marks become the characters they repeat.
	AppendCharacterFilter("japanese_iteration_mark", map[string]any{"normalize_kanji": true, "normalize_kana": true}).
	// An inflected word becomes its base form.
	AppendTokenFilter("japanese_base_form", nil).
	// Particles, auxiliary verbs and punctuation are removed.
	AppendTokenFilter("japanese_stop_tags", map[string]any{
		"tags": []string{"助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"},
	}).
	// Letters become lower case.
	AppendTokenFilter("lowercase", nil).
	Build()
if err != nil {
	log.Fatal(err)
}
defer tokenizer.Close()

tokens, err := tokenizer.Tokenize("Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。")
if err != nil {
	log.Fatal(err)
}
for _, token := range tokens {
	fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
}
fmt.Println("EOS")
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

1. `unicode_normalize` が全角文字を半角に変換（NFKC 正規化）
2. `japanese_iteration_mark` が踊り字を展開
3. `japanese_base_form` が活用形のトークンを基本形に変換
4. `japanese_stop_tags` が助詞（格助詞・係助詞・連体化）・助動詞・句読点を除去
5. `lowercase` がアルファベットを小文字に正規化

上のコードは、パッケージの Example（`lindera-go/example_test.go` の `Example_pipeline`）です。`go test` がこれを実行し、出力を照合します。

## フィルタを単独で使う

`CharacterFilter` と `TokenFilter` は、オブジェクトとしてのフィルタです。1 つずつ適用して途中の結果を見たり、フィルタの間に独自の処理を入れたりできます。同じオブジェクトをビルダーに追加することもできます。

```go
dictionary, err := lindera.LoadDictionary("embedded://ipadic")
if err != nil {
	log.Fatal(err)
}
defer dictionary.Close()

normalize, err := lindera.NewCharacterFilter("unicode_normalize", map[string]any{"kind": "nfkc"})
if err != nil {
	log.Fatal(err)
}
defer normalize.Close()
baseForm, err := lindera.NewTokenFilter("japanese_base_form", nil)
if err != nil {
	log.Fatal(err)
}
defer baseForm.Close()
stopTags, err := lindera.NewTokenFilter("japanese_stop_tags", map[string]any{
	"tags": []string{"助詞,連体化", "助詞,格助詞,一般", "助動詞", "記号,句点"},
})
if err != nil {
	log.Fatal(err)
}
defer stopTags.Close()
```

フィルタに無い名前と、フィルタが処理できない引数は、トークナイザーを作るときではなく、ここで失敗します。

```go
// The character filter runs on the text, a tokenizer without filters
// splits it, and the token filters run on the tokens.
text := "㍿リンデラの本を読んだ。"
filtered, err := normalize.Apply(text)
if err != nil {
	log.Fatal(err)
}
tokenizer, err := lindera.NewTokenizer(dictionary)
if err != nil {
	log.Fatal(err)
}
defer tokenizer.Close()
tokens, err := tokenizer.Tokenize(filtered.Text)
if err != nil {
	log.Fatal(err)
}
for _, filter := range []*lindera.TokenFilter{baseForm, stopTags} {
	tokens, err = filter.Apply(tokens, dictionary)
	if err != nil {
		log.Fatal(err)
	}
}
// The offsets of the tokens are those of the filtered text.
for _, token := range tokens {
	start, end := filtered.CorrectStartOffset(token.ByteStart), filtered.CorrectEndOffset(token.ByteEnd)
	fmt.Printf("%s\t%d-%d\t%s\n", token.Surface, start, end, text[start:end])
}
```

期待される出力：

```text
株式会社	0-3	㍿
リンデラ	3-15	リンデラ
本	18-21	本
読む	24-30	読ん
```

トークンの位置は、フィルタを適用したテキストでの位置です。`㍿` が `株式会社` に変わっているので、`CorrectStartOffset` と `CorrectEndOffset` で、フィルタを適用する前のテキストでの位置に直します。位置は、トークンフィルタを適用した後に直してください。文字フィルタが複数あるときは、最後に適用したものから順に直します。

`TokenFilter.Apply` には、トークンの辞書を渡します。フィルタが、詳細情報のフィールドの名前を決めるスキーマを読むためです。`Apply` は新しいトークンを返し、渡したトークンは変わりません。

同じオブジェクトを `TokenizerBuilder` に渡すと（[フィルタをオブジェクトで渡す](#フィルタをオブジェクトで渡す)）、上と同じトークンが得られます。位置はトークナイザーが直すので、元のテキストでの位置になります。

1 つのフィルタは、何度でも、同時に複数の goroutine からも、複数のビルダーでも使えます。ビルダーとトークナイザーは、渡されたフィルタや辞書をその後は必要としないので、先に閉じてもかまいません。

上のコードは、パッケージの Example（`lindera-go/example_test.go` の `Example_filters`）です。`go test` がこれを実行し、出力を照合します。

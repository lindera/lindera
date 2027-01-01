# Tokenizer API

パッケージ `lindera` の、トークナイズのための型と関数です。辞書とユーザー辞書、モード、ビルダー、トークナイザー、トークンを扱います。これらに共通する決まり（オブジェクトを誰が閉じるか、エラーの返し方、goroutine からの使い方）は、[Lindera Go](../lindera-go.md#パッケージの動き) にあります。

このページの例は、辞書 `embedded://ipadic` を読み込みます。これはライブラリに埋め込まれた辞書を指す名前で、リリースのライブラリでは、ここにディレクトリのパスを渡します。

## バージョンと feature

| 名前 | 内容 |
| --- | --- |
| `ModuleVersion` | モジュールのバージョン。文字列の定数 |
| `Version() string` | プログラムが実行時に使っているライブラリのバージョン |
| `HasFeature(name string) bool` | ライブラリがその feature 付きでビルドされたか。`"train"`、`"dependency"`、`"embed-<dictionary>"`、`"embed-dependency-<dictionary>"` のどれか。feature でない名前には `false` |

## Dictionary

読み込んだ辞書です。

| 関数・メソッド | 内容 |
| --- | --- |
| `LoadDictionary(uri string) (*Dictionary, error)` | `uri` の辞書を読み込む |
| `(*Dictionary).Name() string` | 辞書のメタデータに記録された名前（`"ipadic"`） |
| `(*Dictionary).Encoding() string` | メタデータに記録された文字エンコーディング（`"UTF-8"`） |
| `(*Dictionary).Close() error` | 辞書を解放する |

`uri` に指定できるのは、ビルド済み辞書のディレクトリのパスか、ライブラリに埋め込まれた辞書を指す `embedded://<name>`（たとえば `embedded://ipadic`）です。`LoadDictionary` は、パスが存在しないときは種類が `KindIO` のエラーで、ライブラリがその埋め込みの辞書付きでビルドされていないときは種類が `KindDictionary` のエラーで失敗します。`go:embed` で埋め込んだファイルのように、辞書のファイルをメモリに持つプログラムは、`LoadDictionaryFromBytes` で読み込みます（[メモリ上の辞書](./dictionary_management.md#メモリ上の辞書) を参照）。

読み込んだ辞書からは、[`NewTokenizer`](#辞書からのトークナイザー) でトークナイザーを作れます。ユーザー辞書も、読み込んだ辞書に対して読み込みます。辞書から作ったトークナイザーは、その後その辞書を必要としません。辞書のメタデータの全体（`Metadata` メソッド）とスキーマ、辞書のビルドは、[辞書管理](./dictionary_management.md) にあります。

## UserDictionary

ユーザー辞書です。辞書の語に、プログラムが語を足します。

| 関数・メソッド | 内容 |
| --- | --- |
| `LoadUserDictionaryFor(uri string, dictionary *Dictionary) (*UserDictionary, error)` | `uri` のファイルを `dictionary` 用に読み込む |
| `(*UserDictionary).Close() error` | ユーザー辞書を解放する |

`uri` はファイルのパスです。`.csv` のファイルは、辞書のメタデータでビルドされ、辞書の連接コスト行列と照合されます。`.bin` のファイルは、前にビルドしたユーザー辞書です。CSV の中に辞書が持てない行があると呼び出しは失敗し、メッセージに行と表層形が入ります（`line 2 (surface: '東武スカイツリーライン')`）。

いちばん簡単な CSV の 1 行は、表層形、品詞、読みです。

```csv
東京スカイツリー,カスタム名詞,トウキョウスカイツリー
```

ユーザー辞書は、トークナイザーを作るときに渡します。トークナイザーはそのコピーを持ちます。

```go
userDictionary, err := lindera.LoadUserDictionaryFor(file, dictionary)
if err != nil {
	log.Fatal(err)
}
defer userDictionary.Close()

tokenizer, err := lindera.NewTokenizer(dictionary, lindera.WithUserDictionary(userDictionary))
if err != nil {
	log.Fatal(err)
}
defer tokenizer.Close()

tokens, err := tokenizer.Tokenize("東京スカイツリーの最寄り駅")
if err != nil {
	log.Fatal(err)
}
for _, token := range tokens {
	fmt.Printf("%s\t%s\n", token.Surface, token.Details[0])
}
```

上の行があると、`東京スカイツリー` は 1 つのトークンになり、最初の詳細情報は `カスタム名詞` になります。

```text
東京スカイツリー	カスタム名詞
の	助詞
最寄り駅	名詞
```

ユーザー辞書を `.bin` のファイルにビルドする方法と、辞書の代わりにメタデータで読み込む方法（`LoadUserDictionary`）は、[辞書管理](./dictionary_management.md#ユーザー辞書のビルド) にあります。[メモリから](./dictionary_management.md#メモリ上の辞書)読み込む関数も、同じページにあります。

## Penalty と Mode

トークナイザーは、normal モードか decompose モードで動きます。decompose モードは、長い語よりも、その語を構成する短い語を優先します。decompose モードにはペナルティがあります。しきい値より文字数の多い語には、超えた 1 文字ごとにペナルティのコストが加わり、漢字だけの語には専用のしきい値とペナルティがあります。

`Penalty` は構造体です。

| フィールド | 型 | デフォルト | 内容 |
| --- | --- | --- | --- |
| `KanjiPenaltyLengthThreshold` | `int` | 2 | 漢字だけの語にペナルティがかかり始める文字数 |
| `KanjiPenaltyLengthPenalty` | `int32` | 3000 | その語の、しきい値を超えた 1 文字ごとのコスト |
| `OtherPenaltyLengthThreshold` | `int` | 7 | それ以外の語にペナルティがかかり始める文字数 |
| `OtherPenaltyLengthPenalty` | `int32` | 1700 | その語の、しきい値を超えた 1 文字ごとのコスト |

`Mode` は値です。作った後に変わることはなく、ライブラリのメモリも持ちません。ゼロ値は normal モードです。

| 関数 | 戻り値 |
| --- | --- |
| `DefaultPenalty() (Penalty, error)` | デフォルトの値のペナルティ。値はライブラリが決めている |
| `NormalMode() Mode` | normal モード |
| `DecomposeMode() Mode` | デフォルトのペナルティの decompose モード |
| `DecomposeModeWithPenalty(penalty Penalty) Mode` | 指定したペナルティの decompose モード |
| `ParseMode(name string) (Mode, error)` | 名前（`"normal"` か `"decompose"`。後者はデフォルトのペナルティ）に当たるモード。それ以外の名前には、種類が `KindInvalidArgument` のエラー |

| `Mode` のメソッド | 戻り値 |
| --- | --- |
| `String() string` | `"normal"` か `"decompose"` |
| `IsNormal() bool`、`IsDecompose() bool` | そのモードかどうか |
| `Penalty() (Penalty, bool)` | decompose モードのペナルティ。normal モードにはペナルティが無く、`false` |
| `Equal(other Mode) bool` | 2 つのモードが、どちらも normal か、同じペナルティの decompose か |

```go
mode, err := lindera.ParseMode("decompose")
if err != nil {
	log.Fatal(err)
}
fmt.Println(mode, mode.IsDecompose(), mode.Equal(lindera.DecomposeMode()))

penalty, ok := mode.Penalty()
fmt.Println(ok, penalty.KanjiPenaltyLengthThreshold, penalty.KanjiPenaltyLengthPenalty)
fmt.Println(penalty.OtherPenaltyLengthThreshold, penalty.OtherPenaltyLengthPenalty)

_, ok = lindera.NormalMode().Penalty()
fmt.Println(lindera.NormalMode(), ok)
```

```text
decompose true true
true 2 3000
7 1700
normal false
```

正しくないペナルティ（負のしきい値）は、モードを使う所で報告されます。`NewTokenizer` は失敗し、ビルダーはそのエラーを保持します。そのようなモードは、どのモードとも等しくありません。

IPADIC では、`関西国際空港限定トートバッグ` は次のようになります。

| モード | トークン |
| --- | --- |
| Normal | `関西国際空港` / `限定` / `トートバッグ` |
| Decompose（デフォルトのペナルティ） | `関西` / `国際` / `空港` / `限定` / `トートバッグ` |
| Decompose（`OtherPenaltyLengthThreshold` が 4、`OtherPenaltyLengthPenalty` が 3000） | `関西` / `国際` / `空港` / `限定` / `トー` / `トバッグ` |
| Decompose（2 つのペナルティが 0） | `関西国際空港` / `限定` / `トートバッグ` |

3 行目は、次のトークナイザーです。

```go
penalty, err := lindera.DefaultPenalty()
if err != nil {
	log.Fatal(err)
}
// A word that is not of kanji alone is long over 4 characters.
penalty.OtherPenaltyLengthThreshold = 4
penalty.OtherPenaltyLengthPenalty = 3000

tokenizer, err := lindera.NewTokenizerBuilder().
	SetDictionary("embedded://ipadic").
	SetMode(lindera.DecomposeModeWithPenalty(penalty)).
	Build()
```

## TokenizerBuilder

ビルダーは、トークナイザーの設定を集めます。ビルダーは、一度に 1 つの goroutine から使います。

### 作成と解放

| 関数・メソッド | 内容 |
| --- | --- |
| `NewTokenizerBuilder() *TokenizerBuilder` | デフォルトの設定か、環境変数 [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) が指すファイルの設定のビルダーを作る |
| `NewTokenizerBuilderFromFile(path string) (*TokenizerBuilder, error)` | YAML の設定ファイルからビルダーを作る |
| `NewTokenizerBuilderFromConfig(config any) (*TokenizerBuilder, error)` | 環境変数を読まずに、値で渡した設定からビルダーを作る |
| `(*TokenizerBuilder).Close() error` | ビルダーを解放する。ビルダーが作ったトークナイザーは、ビルダーを必要としない |

`config` の内容は、[設定ファイル](../lindera-analysis/configuration.md)と同じです。`nil` を渡すと、何も設定していないビルダーになります。設定があるときは、`encoding/json` が JSON のオブジェクトにする Go の値（マップか、`json` タグ付きの構造体）を渡します。ライブラリの中では、環境によってトークンが変わらないように、`NewTokenizerBuilder` ではなくこれを使ってください。

```go
builder, err := lindera.NewTokenizerBuilderFromConfig(map[string]any{
	"segmenter":     map[string]any{"mode": "normal", "dictionary": "embedded://ipadic"},
	"token_filters": []any{map[string]any{"kind": "lowercase"}},
})
```

設定か、その中の `segmenter` が JSON のオブジェクトでないときは、種類 `KindInvalidArgument` のエラーになります。辞書・モード・フィルタの間違いは、`Build` が報告します。綴りの違うキーなど、そのほかの間違いは、標準エラー出力に警告が出ます。詳しくは[コードで渡す設定](../lindera-analysis/configuration.md#コードで渡す設定)と[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

### 設定

次のメソッドはどれも、呼び出しを続けて書けるように、ビルダーを返します。エラーは返しません。ビルダーは最初のエラーを保持し、その後のメソッドは何もせず、`Build` がそのエラーを返します。

| メソッド | 設定する内容 |
| --- | --- |
| `SetDictionary(uri string)` | 辞書。パスか `embedded://<name>`。トークナイザーを作るときに読み込まれる |
| `SetDictionaryInstance(dictionary *Dictionary)` | 読み込んだ辞書。前に設定した辞書を置き換える |
| `SetMode(mode Mode)` | モード。デフォルトは normal モード |
| `SetUserDictionary(uri string)` | ユーザー辞書。`.csv` か `.bin` のファイルのパス。トークナイザーを作るときに読み込まれる |
| `SetUserDictionaryInstance(userDictionary *UserDictionary)` | 読み込んだユーザー辞書。前に設定したユーザー辞書を置き換える。ビルダーの辞書に合わせて読み込んだものを渡す |
| `SetSpacePenalty(penalty any)` | 左側空白ペナルティ（韓国語）。`nil` はデフォルト（辞書が同梱するルールがあれば、それ）、`false` はペナルティなし、`true` は辞書のルール（辞書が同梱している必要がある）、`encoding/json` が `{"rules":[{"pos":["JKS"],"cost":6000}]}` のようなオブジェクトにする値は、そのルール |
| `SetSpacePenaltyJSON(text string)` | 同じ設定を JSON のテキストで渡す。`null` と空のテキストはデフォルト |
| `SetKeepWhitespace(keep bool)` | 出力に空白トークンを含めるか。残した空白はラティスにも残るため、ほかのトークンがデフォルトの出力と変わることがある |
| `SetSkipWhitespace(skip bool)` | 空白をラティス上で読み飛ばすか。`true` は、MeCab と同様に空白の前後の語を直接接続する。`false` は、空白を独立したノードとしてラティスに残す（出力からは引き続き除外される）。空白トークンを残すときは効果がない |
| `ResetSkipWhitespace()` | その設定を取り消し、辞書のデフォルト（SudachiDict 以外は読み飛ばす）に戻す |
| `SetBreakCharacters(characters string)` | 区切り文字。未知語は区切り文字とほかの文字の境目をまたがず、decompose モードでは辞書の語もまたがない。空のテキストはこの規則を無効にし、MeCab と同じ分割になる |
| `ResetBreakCharacters()` | その設定を取り消し、デフォルト（`・`）に戻す |
| `AppendCharacterFilter(kind string, args any)` | 文字フィルタを追加する |
| `AppendTokenFilter(kind string, args any)` | トークンフィルタを追加する |
| `AppendCharacterFilterInstance(filter *CharacterFilter)` | オブジェクトとして作った[文字フィルタ](#characterfilter)を追加する |
| `AppendTokenFilterInstance(filter *TokenFilter)` | オブジェクトとして作った[トークンフィルタ](#tokenfilter)を追加する |

`kind` はフィルタの名前で、`args` はその引数です。引数なしは `nil` で、引数があるときは、`encoding/json` が JSON のオブジェクトにする Go の値（マップか、`json` タグ付きの構造体）を渡します。フィルタは、追加した順に実行されます。フィルタでない名前と、フィルタが処理できない引数は、トークナイザーを作るときに報告されます。フィルタが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。フィルタの使い方の例は[テキスト処理パイプライン](./text_processing_pipeline.md)に、すべてのフィルタとその引数の一覧は[フィルタ](../lindera-analysis/filters.md)にあります。

名前が `Instance` で終わるメソッドは、プログラムが作ったオブジェクトを受け取ります。オブジェクトは、ビルダーやトークナイザーより先に閉じても、ほかのビルダーに渡してもかまいません。オブジェクトがない（`nil`）ときは種類 `KindInvalidArgument` のエラーが、閉じたオブジェクトのときは `ErrClosed` が、ビルダーのエラーになります。

IPADIC では、区切り文字と空白の読み飛ばしは次のように働きます。

| テキスト | 設定 | トークン |
| --- | --- | --- |
| `レノン・ジョン` | デフォルト（`・` が区切り文字） | `レノン` / `・` / `ジョン` |
| `レノン・ジョン` | `SetBreakCharacters("")` | `レノン・ジョン` |
| `Google が 新しい` | デフォルト（空白を読み飛ばす） | `が` は助詞（`助詞`） |
| `Google が 新しい` | `SetSkipWhitespace(false)` | `が` は接続詞（`接続詞`） |

### ビルド

| メソッド | 内容 |
| --- | --- |
| `Build() (*Tokenizer, error)` | 設定からトークナイザーを作る |
| `Err() error` | 設定のメソッドの最初のエラー。無ければ `nil` |

`Build` はビルダーを変更しないので、もう一度トークナイザーを作れます。作ったトークナイザーは、その後ビルダーを必要としません。`Build` は、設定のエラーがあれば最初のものを返します。辞書が設定されていないとき、辞書を読み込めないとき、設定やフィルタが正しくないときにも失敗します。

## Tokenizer

### 辞書からのトークナイザー

`NewTokenizer(dictionary *Dictionary, opts ...TokenizerOption) (*Tokenizer, error)` は、読み込んだ辞書から、ビルダーを使わずにトークナイザーを作ります。渡さなくてもよい設定は、オプションで渡します。

| オプション | 設定する内容 |
| --- | --- |
| `WithMode(mode Mode)` | モード。デフォルトは normal モード |
| `WithUserDictionary(userDictionary *UserDictionary)` | ユーザー辞書。`nil` はユーザー辞書なしで、これがデフォルト |
| `WithSpacePenalty(penalty any)` | 左側空白ペナルティ。`SetSpacePenalty` と同じ形式で渡す。デフォルトは、辞書が同梱するルールがあれば、それ |
| `WithSpacePenaltyJSON(text string)` | 同じ設定を JSON のテキストで渡す。形式は `SetSpacePenaltyJSON` と同じ |

トークナイザーは、辞書とユーザー辞書から必要なものを受け取ります。プログラムは、トークナイザーを閉じる前でも後でも、これらを閉じられます。

この方法で作ったトークナイザーにはフィルタがありません。フィルタ付きのトークナイザーは、ビルダーで作ります。

```go
dictionary, err := lindera.LoadDictionary("embedded://ipadic")
if err != nil {
	log.Fatal(err)
}
defer dictionary.Close()

tokenizer, err := lindera.NewTokenizer(dictionary, lindera.WithMode(lindera.DecomposeMode()))
if err != nil {
	log.Fatal(err)
}
defer tokenizer.Close()
```

`NewTokenizer` は、辞書が無い（`nil`）ときは種類が `KindInvalidArgument` のエラーで、閉じた辞書や閉じたユーザー辞書には `ErrClosed` で失敗します。

### トークナイズ

| メソッド | 内容 |
| --- | --- |
| `Tokenize(text string) ([]Token, error)` | テキストをトークナイズし、トークンをテキストの順に返す |
| `Close() error` | トークナイザーを解放する。トークナイズ中の呼び出しが終わるのを待つ |

```go
tokens, err := tokenizer.Tokenize(text)
if err != nil {
	return err
}
for _, token := range tokens {
	fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
}
```

トークンは Go の値です。ライブラリの結果は、`Tokenize` が戻る前に解放されます。トークンの無いテキストは、トークンを 1 つも返しません。`Tokenize` は、UTF-8 でないテキストには種類が `KindInvalidArgument` のエラーで、`Close` の後は `ErrClosed` で失敗します。

1 つのトークナイザーを、複数の goroutine から同時にトークナイズに使えます。呼び出しは並列に処理されます。[Lindera Go](../lindera-go.md#goroutine) を参照してください。

### そのほかの形

| メソッド | 引数 | 戻り値 |
| --- | --- | --- |
| `Tokenize` | `text string` | `[]Token` |
| `TokenizeSurfaces` | `text string` | `[]SurfaceToken` |
| `TokenizeNBest` | `text string`、`n int`、`opts ...NBestOption` | `[]NBestResult` |
| `TokenizeBatch` | `texts []string`、`opts ...BatchOption` | `[][]Token` |
| `TokenizeSurfacesBatch` | `texts []string`、`opts ...BatchOption` | `[][]SurfaceToken` |
| `TokenizeNBestBatch` | `texts []string`、`n int`、`opts ...NBestBatchOption` | `[][]NBestResult` |

どのメソッドも、2 つ目の戻り値として `error` を返します。オプションは次のとおりです。

| オプション | 対象 | 内容 |
| --- | --- | --- |
| `WithUnique()` | N-best | 前に出たものと語の境界が同じトークナイズを除く |
| `WithCostThreshold(threshold int64)` | N-best | 最良のものより、`threshold` を超えて高いコストのトークナイズを除く |
| `WithMaxThreads(n int)` | 複数のテキスト | 呼び出しが使うスレッドの最大数。0 はシステムが報告するスレッド数で、これがデフォルト |

`TokenizeNBestBatch` は、両方のオプションを取ります。

**表層形だけ。** `TokenizeSurfaces` は、各トークンの表層形と位置を、詳細情報なしで返します。語だけが必要で品詞は要らないプログラム向けの、速い方法です。表層形は、`Tokenize` が返すものと同じです。

```go
surfaces, err := tokenizer.TokenizeSurfaces("関西国際空港限定トートバッグ")
if err != nil {
	log.Fatal(err)
}
for _, surface := range surfaces {
	fmt.Println(surface.Surface, surface.ByteStart, surface.ByteEnd)
}
```

```text
関西国際空港 0 18
限定 18 24
トートバッグ 24 42
```

**N-best。** `TokenizeNBest` は、最大 `n` 個のトークナイズを、最良のものから順に、それぞれのコストと一緒に返します。最初のものは、`Tokenize` が返すトークナイズです。

```go
results, err := tokenizer.TokenizeNBest("東京都に住む", 3, lindera.WithUnique())
if err != nil {
	log.Fatal(err)
}
for _, result := range results {
	var surfaces []string
	for _, token := range result.Tokens {
		surfaces = append(surfaces, token.Surface)
	}
	fmt.Println(result.Cost, strings.Join(surfaces, " "))
}
```

```text
6327 東京 都 に 住む
11287 東 京都 に 住む
20019 東 京 都 に 住む
```

`WithUnique` が無いと、このテキストの 3 番目のトークナイズは、1 番目と同じ語の並びで、詳細情報だけが違うものになります。

**複数のテキスト。** 一括の形は、それぞれのテキストを、1 つのテキスト用の形と同じようにトークナイズします。処理はライブラリのスレッドで行い、テキストの順に、テキストごとのリストを 1 つずつ返します。その順で最初に失敗したテキストが呼び出しを失敗させ、メッセージにそのテキストの番号が入ります（`texts[2] is not valid UTF-8`）。

```go
texts := []string{"関西国際空港限定トートバッグ", "東京都に住む"}
batch, err := tokenizer.TokenizeBatch(texts, lindera.WithMaxThreads(2))
if err != nil {
	log.Fatal(err)
}
for i, tokens := range batch {
	fmt.Println(texts[i], len(tokens))
}
```

```text
関西国際空港限定トートバッグ 3
東京都に住む 4
```

テキストは 1 つずつ別の呼び出しとしてトークナイズされます。文書の行のスライスを渡すと、行ごとのトークンが返り、文書全体を 1 つのテキストとしたトークンにはなりません。短いスライスは 1 スレッドで動き（1 スレッドには 16 KiB 以上の入力が必要です）、ユーザー辞書があるときは、スレッドごとにそのコピーを持ちます。

スレッドで進むのは、テキストのトークナイズと、トークンを結果に詰める処理です。Go の値への写しは、呼び出した goroutine で進みます。入力が大きいときは、1 回の一括より、goroutine ごとに `Tokenize` を呼ぶほうが CPU を使えます。[Lindera Go](../lindera-go.md#goroutine) を参照してください。

一括の処理は、それ自体が複数のスレッドで進みます。そのため、1 つのトークナイザーの一括の呼び出しは、1 つずつ順に進みます。ほかの一括の処理中に始めた呼び出しは、その終わりを待ちます。1 つのテキストをトークナイズする呼び出しは、一括の処理を待ちません。

### Token

| フィールド | 型 | 内容 |
| --- | --- | --- |
| `Surface` | `string` | 表層形 |
| `ByteStart` | `int` | テキストでの開始バイト位置 |
| `ByteEnd` | `int` | テキストでの終了バイト位置（この位置を含まない） |
| `Position` | `int` | トークンの並びの中での位置。0 から |
| `PositionLength` | `int` | トークンが占める位置の数。ふつうは 1 で、トークンフィルタが複数のトークンから作ったトークンと、部分と一緒に残したトークンでは 2 以上になる |
| `Details` | `[]string` | 詳細情報。辞書でのその語のフィールド（品詞、読みなど） |
| `WordID` | `uint32` | 辞書での語の ID |
| `Unknown` | `bool` | 語が辞書に無いかどうか |
| `Dependency` | `*Dependency` | トークンの係り受け。トークンフィルタ `japanese_dependency` が書き込んでいなければ `nil` |

辞書に無い語の詳細情報は、未知語の定義の中の、その語に当たる行です（IPADIC でのカタカナの語なら `名詞,一般,*,*,*,*,*,*,*`）。

1 つのテキストのトークンの文字列は、結果のバイト列の 1 つのコピーの一部です。そのため、文字列を 1 つ持ち続けると、そのテキストのバイト列が残ります。`strings.Clone` で、単独の文字列にできます。一括では、テキストごとに別のコピーを持ちます。N-best のトークナイズも、1 つごとに別のコピーを持ちます。

### SurfaceToken と NBestResult

| `SurfaceToken` のフィールド | 型 | 内容 |
| --- | --- | --- |
| `Surface` | `string` | 表層形 |
| `ByteStart` | `int` | テキストでの開始バイト位置 |
| `ByteEnd` | `int` | テキストでの終了バイト位置（この位置を含まない） |

| `NBestResult` のフィールド | 型 | 内容 |
| --- | --- | --- |
| `Tokens` | `[]Token` | このトークナイズのトークン |
| `Cost` | `int64` | そのコスト。低いほど良い |

### Dependency

トークンフィルタ `japanese_dependency` が書き込む内容です。トークンの文節と、その文節の係り先の文節を表します。フィルタとモデルについては、[トークンフィルター](../lindera-dependency/token_filter.md)を参照してください。

| フィールド | 型 | 内容 |
| --- | --- | --- |
| `Score` | `float64` | 文節を係り先に付けた判断のスコア |
| `Sentence` | `int` | テキストの中での文の番号。0 から |
| `Bunsetsu` | `int` | 文の中での、そのトークンの文節の番号。0 から |
| `Head` | `int` | その文節の係り先の文節の番号。文の最後の文節では `NoHead` |
| `Role` | `BunsetsuRole` | 文節の中でのトークンの役割。`RoleHead`、`RoleFunction`、`RoleHeadFunction`、`RoleOther` のどれか |

`BunsetsuRole` の `String` メソッドは、役割の名前を返します。`"head"`、`"function"`、`"head_function"`、`"other"` のどれかです。

フィルタは、モデルファイルのパスを引数に取ります。`AppendTokenFilter("japanese_dependency", map[string]any{"model": "/path/to/ipadic.model"})` のように渡します。

## CharacterFilter

単独で使える文字フィルタです。組み合わせて使うプログラムの例は、[フィルタを単独で使う](./text_processing_pipeline.md#フィルタを単独で使う)にあります。

| 関数・メソッド | 内容 |
| --- | --- |
| `NewCharacterFilter(kind string, args any) (*CharacterFilter, error)` | 名前と引数からフィルタを作る。どちらも `AppendCharacterFilter` に渡すものと同じ |
| `(*CharacterFilter).Apply(text string) (FilteredText, error)` | フィルタをテキストに適用する |
| `(*CharacterFilter).Close() error` | フィルタを解放する。使用中の呼び出しが終わるのを待つ |

`NewCharacterFilter` は、文字フィルタに無い名前と、フィルタが処理できない引数で失敗します。`Apply` は、UTF-8 でないテキストでは種類 `KindInvalidArgument` のエラーで、`Close` の後では `ErrClosed` で失敗します。

フィルタは、作った後に変わりません。1 つのフィルタを、いくつのテキストにも、同時に複数の goroutine からも、複数のビルダーでも使えます。

### FilteredText

文字フィルタをテキストに適用した結果です。Go の値なので、閉じる必要はなく、元のフィルタも必要としません。

| フィールド・メソッド | 型 | 内容 |
| --- | --- | --- |
| `Text` | `string` | フィルタを適用したテキスト |
| `CorrectStartOffset(offset int)` | `int` | `Text` でのトークンの始まりが、フィルタを適用する前のテキストのどこに当たるか。どちらも、トークンの `ByteStart` と同じくバイト単位。負の位置は 0、末尾より後ろの位置は末尾として扱う |
| `CorrectEndOffset(offset int)` | `int` | 同じことを、トークンの終わりを直すときに使う。2 つの結果が違うのは、フィルタが文字を消したところ（[トークンの始まりと終わり](../concepts/filters_in_each_language.md#トークンの始まりと終わり)を参照） |

```go
filtered, err := normalize.Apply("㍿の本")
if err != nil {
	log.Fatal(err)
}
// The end of 株式会社, and that of ㍿.
end := len("株式会社")
fmt.Println(filtered.Text, end, filtered.CorrectEndOffset(end))
```

これは `株式会社の本 12 3` を出力します。`株式会社` は適用した後のテキストの 0〜12 バイト、`㍿` は適用する前のテキストの 0〜3 バイトです。

## TokenFilter

単独で使えるトークンフィルタです。`CharacterFilter` と同じく、作った後に変わりません。

| 関数・メソッド | 内容 |
| --- | --- |
| `NewTokenFilter(kind string, args any) (*TokenFilter, error)` | 名前と引数からフィルタを作る。どちらも `AppendTokenFilter` に渡すものと同じ |
| `(*TokenFilter).Apply(tokens []Token, dictionary *Dictionary) ([]Token, error)` | テキストの順に並んだトークンにフィルタを適用し、結果のトークンを返す |
| `(*TokenFilter).Close() error` | フィルタを解放する。使用中の呼び出しが終わるのを待つ |

`NewTokenFilter` は、トークンフィルタに無い名前と、フィルタが処理できない引数で失敗します。`japanese_dependency` の `model` のようなファイルを読み込めないときも失敗します。

`dictionary` は、トークンの辞書です。フィルタは、詳細情報のフィールドの名前を決めるスキーマと、辞書の名前を読みます。語は引きません。渡したトークンは変わらず、返されるトークンは、渡したトークンと何も共有しません。

渡すトークンは、トークナイザーの結果でも、プログラムが作ったトークンでもかまいません。

```go
tokens := []lindera.Token{
	{Surface: "東京", ByteStart: 0, ByteEnd: 6, Position: 0, Details: []string{"名詞", "固有名詞", "地域", "一般"}},
	{Surface: "は", ByteStart: 6, ByteEnd: 9, Position: 1, Details: []string{"助詞", "係助詞", "*", "*"}},
}
tokens, err = stopTags.Apply(tokens, dictionary)
if err != nil {
	log.Fatal(err)
}
```

`stopTags` がタグ `助詞,係助詞` の `japanese_stop_tags` のとき、`東京` だけが残ります。プログラムがトークンを作るときの規則は、次のとおりです。

- 書かなかったフィールドは、ゼロ値になる。`PositionLength` の 0 は、1 として扱う
- 文字列は UTF-8 にし、数は負にしない（係り受けの `Head` に入れる `NoHead` を除く）。`ByteEnd` は `ByteStart` より小さくしない。フィルタは、位置が表層形の長さと合わなくても、そのまま引き継ぐ

この規則に反するトークンや、`Role` が定数のどれでもないトークンがあると、種類 `KindInvalidArgument` のエラーで失敗します。辞書がない（`nil`）ときも同じです。閉じたフィルタと閉じた辞書では、`ErrClosed` で失敗します。

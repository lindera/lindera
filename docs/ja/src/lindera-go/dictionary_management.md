# 辞書管理

パッケージ `lindera` の、辞書そのものを扱う関数と型です。辞書とユーザー辞書のビルド、メモリからの読み込み、辞書のメタデータ、スキーマを扱います。トークナイザーのための辞書の読み込みは、[トークナイザー API](./tokenizer_api.md#dictionary) にあります。型に共通する決まり（オブジェクトを誰が閉じるか、エラーの返し方、goroutine からの使い方）は、[Lindera Go](../lindera-go.md#パッケージの動き) にあります。

## 辞書のビルド

| 関数 | 内容 |
| --- | --- |
| `BuildDictionary(inputDir, outputDir string, metadata *Metadata, opts ...BuildOption) error` | ソースファイルから辞書をビルドする |
| `WithContextIDFreq(path string)` | `BuildDictionary` のオプション。文脈 ID の頻度表のパス |

`BuildDictionary` は、`lindera dictionary build` と同じように、ソースファイルから辞書をビルドします。`inputDir` はソースファイル（CSV のレキシコン、`matrix.def`、`char.def`、`unk.def`）のディレクトリで、`outputDir` は辞書を書き出すディレクトリです。このディレクトリは、無ければ作られます。`metadata` は、ソースファイルの読み方を決めます。ふつうは、辞書の `metadata.json` から `LoadMetadata` で読み込みます。

`WithContextIDFreq` は、文脈 ID の頻度表（辞書クレートの `context_id_freq.txt` など）をビルドに渡します。頻度表は、メタデータが `connection_id_mapping` を有効にしているときだけ読まれます。ko-dic と UniDic の `metadata.json` が、これを有効にしています。このときビルドは、連接コスト行列の文脈 ID を、参照される頻度の順に付け替えます。頻度には頻度表の件数を使い、頻度表が無ければエントリの件数を使います。付け替えで変わるのはトークナイズの速さで、結果は変わりません。

呼び出しは、`metadata` が `nil` のとき種類が `KindInvalidArgument` のエラーで、ソースのディレクトリか頻度表を読めないとき種類が `KindIO` のエラーで失敗します。メッセージは `Failed to build dictionary:` で始まります。

次の例は、メタデータを読み、辞書をビルドして読み込み、その辞書でテキストをトークナイズします。リポジトリには、テスト用の小さな辞書のソースがあります。エントリは `東京` の 1 つです：

```go
source := filepath.Join("..", "resources", "connection_id_mapping")
output, err := os.MkdirTemp("", "lindera")
if err != nil {
	log.Fatal(err)
}
defer os.RemoveAll(output)

// The metadata says how the source files are read: their encoding and
// the fields of their rows.
metadata, err := lindera.LoadMetadata(filepath.Join(source, "metadata.json"))
if err != nil {
	log.Fatal(err)
}
schema, err := metadata.DictionarySchema()
if err != nil {
	log.Fatal(err)
}
fmt.Println(metadata.Name(), metadata.Encoding(), schema.FieldCount())

if err := lindera.BuildDictionary(filepath.Join(source, "source"), output, metadata); err != nil {
	log.Fatal(err)
}

// The directory that was written is a dictionary like any other.
dictionary, err := lindera.LoadDictionary(output)
if err != nil {
	log.Fatal(err)
}
defer dictionary.Close()
tokenizer, err := lindera.NewTokenizer(dictionary)
if err != nil {
	log.Fatal(err)
}
defer tokenizer.Close()

tokens, err := tokenizer.Tokenize("東京都")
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
connection_id_mapping UTF-8 13
東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
都	名詞,一般,*,*,*,*,*,*,*
EOS
```

このコードは、パッケージの Example（`lindera-go/example_test.go` の `ExampleBuildDictionary`）です。`go test` がディレクトリ `lindera-go` でこれを実行し、出力を照合します。

## ユーザー辞書のビルド

| 関数 | 内容 |
| --- | --- |
| `BuildUserDictionaryFor(inputFile, outputFile string, dictionary *Dictionary) error` | 辞書に対して、CSV ファイルからユーザー辞書をビルドし、ファイルに書き出す |
| `BuildUserDictionary(inputFile, outputFile string, metadata *Metadata) error` | 同じことを、メタデータで行う |
| `LoadUserDictionary(uri string, metadata *Metadata) (*UserDictionary, error)` | ユーザー辞書をメタデータで読み込む |

`BuildUserDictionaryFor` と `BuildUserDictionary` は、CSV ファイル `inputFile` からユーザー辞書をビルドし、`outputFile` に書き出します。ユーザー辞書を読み込む関数は、ファイルの読み方を拡張子で決めるので、`outputFile` は `.bin` で終わる名前にします。書き出す先のディレクトリは、無ければ作られます。

| 関数 | ビルドに使うもの | 行の文脈 ID |
| --- | --- | --- |
| `BuildUserDictionaryFor` | `dictionary` のメタデータ | CSV をビルドするときに、辞書の連接コスト行列と照合する。行列の外の行があると、呼び出しは種類が `KindParse` のエラーで失敗し、メッセージに行と表層形が入り（`line 2 (surface: '東武スカイツリーライン')`）、ファイルは書かれない |
| `BuildUserDictionary` | `metadata`。`nil` はデフォルトのメタデータ | ここでは照合しない。トークナイザーが、そのユーザー辞書で作られるときに照合し、行列の外のエントリを単語 ID で示す |

どちらも、CSV を読めないとき種類が `KindIO` のエラーで失敗します。メッセージは `Failed to build user dictionary:` で始まります。

`LoadUserDictionary` は、ユーザー辞書（`.csv` か `.bin` のファイル）をメタデータで読み込みます。[`LoadUserDictionaryFor`](./tokenizer_api.md#userdictionary) が辞書に対して読み込むのと対になる関数です。`BuildUserDictionary` と同じく、CSV の文脈 ID は照合しません。`metadata` が `nil` のときは、種類が `KindInvalidArgument` のエラーで失敗します。読み込んだ辞書があるときは、名前が `For` で終わる 2 つの関数を使います：

```go
// The file that is written ends with .bin: a user dictionary is
// loaded by what its name ends with.
bin := filepath.Join(directory, "userdic.bin")
if err := lindera.BuildUserDictionaryFor(csv, bin, dictionary); err != nil {
	log.Fatal(err)
}
userDictionary, err := lindera.LoadUserDictionaryFor(bin, dictionary)
if err != nil {
	log.Fatal(err)
}
defer userDictionary.Close()
```

## メモリ上の辞書

この節の関数を使うには、7.5.0 より後のリリースが必要です。

| 関数 | 内容 |
| --- | --- |
| `LoadDictionaryFromBytes(files map[string][]byte) (*Dictionary, error)` | 辞書を、ファイルの中身から読み込む |
| `LoadUserDictionaryFromBytesFor(csv []byte, dictionary *Dictionary) (*UserDictionary, error)` | CSV ファイルの中身から、辞書に対してユーザー辞書を読み込む |
| `LoadUserDictionaryFromBytes(csv []byte, metadata *Metadata) (*UserDictionary, error)` | 同じことを、メタデータで行う |
| `LoadUserDictionaryBinFromBytes(bin []byte) (*UserDictionary, error)` | `.bin` ファイルの中身から、ユーザー辞書を読み込む |

辞書のファイルはあっても、それを置いたディレクトリが無いプログラムがあります。ファイルがプログラムに埋め込まれている（`go:embed`）場合や、アーカイブやオブジェクトストレージの中にある場合です。`LoadDictionaryFromBytes` は、ビルド済み辞書のディレクトリでの名前をキーにして、各ファイルの中身を受け取ります。名前は `metadata.json`、`char_def.bin`、`matrix.mtx`、`dict.trie`、`dict.valsidx`、`dict.vals`、`dict.wordsidx`、`dict.words`、`unk.bin` です。`NOTICE.txt` などのほかのファイルは無視されるので、ディレクトリのファイルをすべて渡せます。

次のプログラムは `lindera-go/examples/embed/main.go` です。ディレクトリ `dictionary` を埋め込み、`embed.FS` からマップを作って辞書を読み込み、テキストをトークナイズします：

```go
// Tokenizes a text with a dictionary that is embedded in the program, and
// prints each token with its details, one per line.
//
//	embed [<text>]
//
// The directory dictionary has the files of a built dictionary when the
// program is compiled: the program then needs no file when it runs. In the
// repository of Lindera the directory has only a README.md, so the files are
// put there first. <text> is UTF-8.
package main

import (
	"embed"
	"fmt"
	"io/fs"
	"os"
	"path"
	"strings"

	"github.com/lindera/lindera/lindera-go/v7"
)

//go:embed dictionary
var embedded embed.FS

func main() {
	text := "関西国際空港限定トートバッグ"
	if len(os.Args) > 1 {
		text = os.Args[1]
	}
	if err := tokenize(text); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

// loadDictionary loads a dictionary from the files of a directory of fsys.
func loadDictionary(fsys fs.FS, directory string) (*lindera.Dictionary, error) {
	entries, err := fs.ReadDir(fsys, directory)
	if err != nil {
		return nil, err
	}
	// The content of each file by its name, without the directory. The
	// files a dictionary does not have, such as README.md, are ignored.
	files := make(map[string][]byte, len(entries))
	for _, entry := range entries {
		content, err := fs.ReadFile(fsys, path.Join(directory, entry.Name()))
		if err != nil {
			return nil, err
		}
		files[entry.Name()] = content
	}
	return lindera.LoadDictionaryFromBytes(files)
}

func tokenize(text string) error {
	dictionary, err := loadDictionary(embedded, "dictionary")
	if err != nil {
		return err
	}
	defer dictionary.Close()

	// The dictionary is one like any other.
	tokenizer, err := lindera.NewTokenizer(dictionary)
	if err != nil {
		return err
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize(text)
	if err != nil {
		return err
	}
	for _, token := range tokens {
		fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
	}
	fmt.Println("EOS")
	return nil
}
```

`github.com/lindera/lindera/lindera-go/v7` を require するモジュールに、このプログラムをコピーします。ライブラリはインストールしておきます（[インストール](./installation.md)を参照）。隣のディレクトリ `dictionary` に辞書のファイルを置いて、ビルドします：

```bash
mkdir -p dictionary
cp /path/to/lindera-ipadic/* dictionary/
go build -o embed .
./embed
```

期待される出力：

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

辞書はプログラムの中にあるので、実行するときに辞書のファイルは要りません。

ライブラリは中身をコピーします。呼び出しが返ったら、プログラムは中身を書き換えることも、手放すこともできます。

ディレクトリがある場合は [`LoadDictionary`](./tokenizer_api.md#dictionary) を使ってください。大きなファイルをメモリマップするので、使う部分だけが読み込まれます。バイト列から読み込んだ辞書は、全体がメモリに載ります。v7.5.0 の IPADIC の辞書では 47.5 MB です。呼び出しの間は、マップの中身もメモリにあります。`embed.FS` から読んだ中身は、埋め込まれたファイルのコピーです。この辞書を使って Linux（x86_64）で測ると、使うメモリの最大値は、上のプログラムで約 157 MB、ディレクトリから辞書を読み込む[クイックスタート](./quickstart.md)のプログラムで約 17 MB でした。

ユーザー辞書は 1 つのファイルで、形式ごとに関数があります：

| 関数 | 読み込むもの | 行の文脈 ID |
| --- | --- | --- |
| `LoadUserDictionaryFromBytesFor` | CSV ファイルの中身。`dictionary` のメタデータでビルドする | 辞書の連接コスト行列と照合する。エラーのメッセージに、行と表層形が入る |
| `LoadUserDictionaryFromBytes` | CSV ファイルの中身。`metadata` でビルドする。`metadata` は `nil` にできない | ここでは照合しない。トークナイザーが、そのユーザー辞書で作られるときに照合する |
| `LoadUserDictionaryBinFromBytes` | `BuildUserDictionaryFor` か `BuildUserDictionary` が書き出した `.bin` ファイルの中身 | ここでは照合しない。トークナイザーが、そのユーザー辞書で作られるときに照合する |

```go
csv := []byte("東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n")
userDictionary, err := lindera.LoadUserDictionaryFromBytesFor(csv, dictionary)
if err != nil {
	log.Fatal(err)
}
defer userDictionary.Close()
```

ライブラリは、これらの中身も、必要な分をコピーします。

| 種類 | どんなとき |
| --- | --- |
| `KindInvalidArgument` | `metadata` か `dictionary` が `nil` か、ファイルの名前が UTF-8 でない |
| `KindDictionary` | 辞書のファイルが足りない。メッセージに、その名前が入る |
| `KindParse` | 辞書の[フォーマットバージョン](../lindera-dictionary/architecture.md#辞書フォーマットバージョン)が、ライブラリの読めるものと違う。または、中身を読めない（辞書のファイルが途中で切れている、ユーザー辞書の CSV でない、など）。辞書のファイルのときは、メッセージにその名前が入る |
| `KindBuild` | ユーザー辞書の CSV に、同じ表層形の行が 255 行を超えてある |

後の 3 つのメッセージは、`Failed to load dictionary from bytes:` か `Failed to load user dictionary from bytes:` で始まります。

## Metadata

辞書のメタデータです。辞書の `metadata.json` の内容にあたります。

| 関数・メソッド | 内容 |
| --- | --- |
| `NewMetadata() (*Metadata, error)` | デフォルトの値のメタデータを作る |
| `LoadMetadata(path string) (*Metadata, error)` | 辞書の `metadata.json` のような JSON ファイルから、メタデータを読み込む |
| `(*Dictionary).Metadata() (*Metadata, error)` | 読み込んだ辞書のメタデータのコピー |

`LoadMetadata` は、ファイルを読めないときは種類が `KindIO` のエラーで、中身がメタデータの JSON でないときは種類が `KindParse` のエラーで失敗します。辞書のメタデータはコピーです。辞書はそのコピーを必要とせず、コピーより先に閉じられます。

`Metadata` には `Close` がありません。どこからも参照されなくなったときに解放されます。一度に 1 つの goroutine から使います。

それぞれの値に、読み出すメソッドと、設定するメソッド `Set<Value>` があります。設定するメソッドは `error` を返します。

| 値 | 型 | デフォルト | 内容 |
| --- | --- | --- | --- |
| `Name` | `string` | `default` | 辞書の名前 |
| `Encoding` | `string` | `UTF-8` | ソースファイルの文字エンコーディング |
| `DefaultWordCost` | `int16` | -10000 | コストを持たない、ユーザー辞書の簡易形式のエントリのコスト |
| `DefaultLeftContextID` | `uint16` | 1288 | ユーザー辞書の簡易形式のエントリの左文脈 ID |
| `DefaultRightContextID` | `uint16` | 1288 | ユーザー辞書の簡易形式のエントリの右文脈 ID |
| `DefaultFieldValue` | `string` | `*` | ユーザー辞書の簡易形式のエントリに無いフィールドの値 |
| `FlexibleCSV` | `bool` | `false` | CSV ファイルの行ごとに列の数が違ってもよいか |
| `SkipInvalidCostOrID` | `bool` | `false` | コストか文脈 ID が不正な行を、ビルドが失敗せずに読み飛ばすか |

```go
metadata, err := lindera.NewMetadata()
if err != nil {
	log.Fatal(err)
}
fmt.Println(metadata.Name(), metadata.Encoding(), metadata.DefaultWordCost())

if err := metadata.SetName("my-dictionary"); err != nil {
	log.Fatal(err)
}
if err := metadata.SetDefaultWordCost(-5000); err != nil {
	log.Fatal(err)
}
fmt.Println(metadata.Name(), metadata.DefaultWordCost())

// The schema of the user dictionaries: the fields of a simple entry.
schema, err := metadata.UserDictionarySchema()
if err != nil {
	log.Fatal(err)
}
fmt.Println(schema.Fields())
```

```text
default UTF-8 -10000
my-dictionary -5000
[surface reading pronunciation]
```

メタデータの 2 つのスキーマと、メタデータが同梱する左側空白ペナルティのルールは、次のメソッドで扱います：

| メソッド | 内容 |
| --- | --- |
| `DictionarySchema() (*Schema, error)` | 辞書のスキーマ（レキシコンの行のフィールド）のコピー |
| `SetDictionarySchema(schema *Schema) error` | 辞書のスキーマを設定する。メタデータがそのコピーを持つ |
| `UserDictionarySchema() (*Schema, error)` | ユーザー辞書のスキーマ（簡易形式のエントリのフィールド。デフォルトは `surface`、`reading`、`pronunciation`）のコピー |
| `SetUserDictionarySchema(schema *Schema) error` | ユーザー辞書のスキーマを設定する。メタデータがそのコピーを持つ |
| `SpacePenaltyJSON() string` | メタデータが同梱する左側空白ペナルティのルール。JSON のテキスト |

スキーマを設定する 2 つのメソッドは、スキーマが無い（`nil`）とき、種類が `KindInvalidArgument` のエラーで失敗します。

`SpacePenaltyJSON` は、ルールを JSON のテキスト（`{"rules":[{"pos":["JKS"],"cost":6000}]}`）で返します。[`SetSpacePenaltyJSON`](./tokenizer_api.md#設定) と `WithSpacePenaltyJSON` に渡せる形です。ko-dic 以外のメタデータのように、ルールの無いメタデータには、空の文字列を返します。

ファイルから読み込んだメタデータは、ここでは設定できない設定も保持します。左側空白ペナルティのルール、`skip_whitespace`、`connection_id_mapping`、`skip_invalid_encoding`、ソースファイルの形式です。そのメタデータでビルドした辞書は、`lindera dictionary build` がビルドするのと同じ辞書になります。

## Schema

辞書のスキーマです。エントリのフィールドの名前を、CSV の列の順に持ちます。スキーマは、作った後は変わらず、複数の goroutine から同時に使えます。`Metadata` と同じく、`Close` はありません。

| 関数 | 内容 |
| --- | --- |
| `NewSchema(fields []string) (*Schema, error)` | フィールドの名前からスキーマを作る |
| `DefaultSchema() (*Schema, error)` | デフォルトのスキーマを作る |

デフォルトのスキーマは、13 個のフィールドを持ちます。フィールドは `surface`、`left_context_id`、`right_context_id`、`cost`、`major_pos`、`pos_detail_1`、`pos_detail_2`、`pos_detail_3`、`conjugation_type`、`conjugation_form`、`base_form`、`reading`、`pronunciation` です。

スキーマの最初の 4 つのフィールドは、名前が何であっても、表層形、左文脈 ID、右文脈 ID、コストです。その後のフィールドは、辞書ごとのカスタムフィールドで、トークンが詳細情報として返すものです。

| メソッド | 戻り値 |
| --- | --- |
| `FieldCount() int` | フィールドの数 |
| `Fields() []string` | フィールドの名前 |
| `CustomFields() []string` | 最初の 4 つより後のフィールドの名前 |
| `FieldName(index int) (string, bool)` | 指定した位置のフィールドの名前。スキーマに無い位置には `false` |
| `FieldIndex(name string) (int, bool)` | その名前のフィールドの位置。スキーマにその名前のフィールドが無ければ `false` |
| `Field(name string) (FieldDefinition, bool)` | その名前のフィールドの定義。スキーマにその名前のフィールドが無ければ `false` |
| `ValidateRecord(record []string) error` | 1 つのエントリ（CSV の 1 行）の値を、スキーマと照合する |

```go
schema, err := lindera.NewSchema([]string{"surface", "left_context_id", "right_context_id", "cost", "pos", "reading"})
if err != nil {
	log.Fatal(err)
}
// The fields after the first four are what a token gives as its
// details.
fmt.Println(schema.CustomFields())

index, ok := schema.FieldIndex("reading")
fmt.Println(index, ok)

field, ok := schema.Field("cost")
fmt.Println(field.Index, field.Name, field.Type, ok)

// A row of a CSV is checked against the schema.
err = schema.ValidateRecord([]string{"東京", "1", "2"})
fmt.Println(errors.Is(err, lindera.ErrValidation), err)
```

```text
[pos reading]
5 true
3 cost cost true
true lindera: validation: CSV row has 3 fields but schema requires 6 fields
```

`ValidateRecord` は、値の数がスキーマのフィールドの数より少ないときと、スキーマのフィールドの値が空のとき（`Field reading is missing or empty`）に、種類が `KindValidation` のエラーで失敗します。文脈 ID とコストは、空白だけの値も認めません。スキーマのフィールドより後ろの値は、照合しません。

## FieldDefinition と FieldType

`FieldDefinition` は、スキーマの 1 つのフィールドの定義で、構造体です。

| フィールド | 型 | 内容 |
| --- | --- | --- |
| `Index` | `int` | スキーマの中でのフィールドの位置。0 から数える |
| `Name` | `string` | フィールドの名前 |
| `Type` | `FieldType` | フィールドの種類 |
| `Description` | `string` | フィールドの説明。スキーマが返す定義には、説明が無い |

`FieldType` は次の定数のどれかで、`String` メソッドが名前を返します。

| 定数 | 名前 | フィールド |
| --- | --- | --- |
| `FieldTypeSurface` | `surface` | 1 つ目。語の表層形 |
| `FieldTypeLeftContextID` | `left_context_id` | 2 つ目。左文脈 ID |
| `FieldTypeRightContextID` | `right_context_id` | 3 つ目。右文脈 ID |
| `FieldTypeCost` | `cost` | 4 つ目。語のコスト |
| `FieldTypeCustom` | `custom` | 4 つ目より後のすべてのフィールド |

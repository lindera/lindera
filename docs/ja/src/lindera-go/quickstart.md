# クイックスタート

このガイドでは、Lindera Go を使用して Go のプログラムからテキストをトークナイズする方法を紹介します。

## 基本的なトークナイズ

次のプログラムは `lindera-go/examples/tokenize/main.go` です。ビルダーでトークナイザーを作り、テキストをトークナイズして、各トークンを詳細情報と一緒に表示します：

```go
// Tokenizes a text and prints each token with its details, one per line, as
// `lindera tokenize` does.
//
//	tokenize <dictionary> [<text>]
//
// <dictionary> is the path of a directory that holds a built dictionary, or
// "embedded://<name>" for a dictionary the library was built with. <text> is
// UTF-8.
package main

import (
	"fmt"
	"os"
	"strings"

	"github.com/lindera/lindera/lindera-go/v7"
)

func main() {
	if len(os.Args) < 2 {
		fmt.Fprintln(os.Stderr, "usage: tokenize <dictionary> [<text>]")
		os.Exit(2)
	}
	text := "関西国際空港限定トートバッグ"
	if len(os.Args) > 2 {
		text = os.Args[2]
	}
	if err := tokenize(os.Args[1], text); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func tokenize(dictionary, text string) error {
	// A builder collects the settings; the tokenizer is built from them.
	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary(dictionary).
		Build()
	if err != nil {
		return err
	}
	defer tokenizer.Close()

	// The tokens are Go values: there is nothing to free after them.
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

`github.com/lindera/lindera/lindera-go/v7` を require するモジュールの中で、ライブラリをインストールした状態で（[インストール](./installation.md)を参照）ビルドし、辞書のパスを渡して実行します：

```bash
export PKG_CONFIG_PATH="$PWD/lindera-c-x86_64-unknown-linux-gnu-<version>/lib/pkgconfig"
go build -o tokenize .
./tokenize /path/to/lindera-ipadic
```

> **注意:** ビルド済み辞書を [GitHub Releases](https://github.com/lindera/lindera/releases) からダウンロードし、展開したディレクトリのパスを指定してください。

期待される出力：

```text
関西国際空港    名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定    名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ    名詞,一般,*,*,*,*,*,*,*
EOS
```

2 つ目の引数はテキストです：

```bash
./tokenize /path/to/lindera-ipadic 東京都に住む
```

```text
東京    名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー
都      名詞,接尾,地域,*,*,*,都,ト,ト
に      助詞,格助詞,一般,*,*,*,に,ニ,ニ
住む    動詞,自立,*,*,五段・マ行,基本形,住む,スム,スム
EOS
```

## プログラムがしていること

1. **トークナイザーを作る。** ビルダーが設定（ここでは辞書だけ）を集め、`Build` がトークナイザーを作ります。ビルダーのメソッドは続けて書けます。失敗した設定は、`Build` が報告します。
2. **トークナイズする。** `Tokenize` は、トークンを Go の値のスライスで返します。ライブラリの結果は `Tokenize` が戻る前に解放されるので、トークンの後に解放するものはありません。
3. **トークナイザーを閉じる。** `Close` が、トークナイザーが持つライブラリのメモリを解放します。

失敗しうる呼び出しは、どれも `error` を返します。プログラムは、失敗の種類とライブラリのメッセージが入ったエラーを表示します：

```text
lindera: parse: LinderaError(kind=Parse, source=failed to build tokenizer: LinderaError(kind=Io, source=Dictionary path does not exist: /no/such/dictionary))
```

## トークンのプロパティへのアクセス

トークンは構造体で、テキストの中の位置と、辞書の語のフィールドを持ちます：

```go
token := tokens[0]
fmt.Println("Surface:", token.Surface)
fmt.Println("Byte range:", token.ByteStart, token.ByteEnd)
fmt.Println("Position:", token.Position)
fmt.Println("Unknown:", token.Unknown)
fmt.Println("Details:", len(token.Details))
fmt.Println("Part of speech:", token.Details[0])
```

IPADIC での `東京都` の最初のトークンでは、次のように出力されます：

```text
Surface: 東京
Byte range: 0 6
Position: 0
Unknown: false
Details: 9
Part of speech: 名詞
```

`WordID` は辞書の中の語の ID です。`Dependency` は、トークンフィルタ `japanese_dependency` が書き込んだ内容で、このフィルタが無いときは `nil` です。

## フィルタ

文字フィルタとトークンフィルタは、ビルダーに追加します。引数は、JSON のオブジェクトになる Go の値（マップか、`json` タグ付きの構造体）で渡します。引数が無いときは `nil` です：

```go
tokenizer, err := lindera.NewTokenizerBuilder().
	SetDictionary("embedded://ipadic").
	AppendCharacterFilter("unicode_normalize", map[string]any{"kind": "nfkc"}).
	AppendTokenFilter("lowercase", nil).
	Build()
```

この 2 つがあると、`ＬＩＮＤＥＲＡ` は 1 つのトークン `lindera` になります。（`embedded://ipadic` は、ライブラリに埋め込まれた辞書の指定です。リリースのライブラリでは、ディレクトリのパスを渡します。）

[テキスト処理パイプライン](./text_processing_pipeline.md)に、ほかのフィルタと、複数のフィルタを組み合わせたパイプラインの例があります。

## goroutine

1 つのトークナイザーを、プログラムの複数の goroutine から使えます。`Tokenize` の呼び出しは並列に処理され、goroutine ごとにトークナイザーを作り直す必要はありません。[Lindera Go](../lindera-go.md#goroutine) を参照してください。

## API の残りの部分

[トークナイザー API](./tokenizer_api.md) に、モード、ユーザー辞書、読み込んだ辞書から作るトークナイザーと、トークナイズのそのほかの形（表層形だけ、上位 N 個のトークナイズ、複数のテキストを 1 回の呼び出しで）があります。[辞書管理](./dictionary_management.md) に、辞書とユーザー辞書のビルド、メタデータ、スキーマがあり、[学習](./training.md) に、コーパスからの辞書の学習があります。

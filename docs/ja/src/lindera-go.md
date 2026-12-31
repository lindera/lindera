# Lindera Go

Lindera Go は、Lindera 形態素解析エンジンの Go バインディングです。モジュール `github.com/lindera/lindera/lindera-go/v7` のパッケージ `lindera` が、Lindera の C の API（[Lindera C](./lindera-c.md)）を cgo で呼び出します。

> [!NOTE]
> このバインディングは、呼び出す C の API（[Lindera C](./lindera-c.md)）と同じく実験的です。C の API のすべてを持ち、トークナイズ、辞書のメタデータとスキーマの読み書き、辞書のビルド、コーパスからの辞書の学習、係り受けのモデルの学習ができます。

## 特徴

- **多言語対応**: 日本語（IPADIC、IPADIC NEologd、UniDic、JUMAN、SudachiDict）、韓国語（ko-dic）、中国語（CC-CEDICT、Jieba）のテキストをトークナイズ
- **モードとユーザー辞書**: normal モードと、ペナルティ付きの decompose モード。辞書の語に、プログラムが語を足せる
- **N-best と一括のトークナイズ**: テキストの上位 N 個のトークナイズと、複数のテキストを 1 回の呼び出しでライブラリのスレッドに任せるトークナイズ
- **テキスト処理パイプライン**: 文字フィルタとトークンフィルタを組み合わせる。引数は Go の値で渡す。単独でも適用できる
- **辞書管理**: 辞書とユーザー辞書をソースファイルからビルドし、メモリから読み込み、辞書のメタデータとスキーマを読む
- **学習**: アノテーション付きコーパスから辞書を学習する。設定は `lindera dictionary train` と同じ。係り受けのモデルの区切りと解析器も学習する
- **係り受け解析**: トークンフィルタ `japanese_dependency` が、各トークンの文節と係り先を書き込む
- **Go の値としてのトークン**: トークナイズの結果は構造体のスライスで返り、解放するものがない
- **goroutine での並列処理**: 複数の goroutine が、1 つのトークナイザーで同時にトークナイズできる
- **1 つの実行ファイル**: デフォルトでは静的ライブラリをリンクするので、プログラムは単体で動く

## モジュールとライブラリ

モジュールは Go のコードだけです。モジュールが呼び出すライブラリは [Lindera C](./lindera-c.md) のもので、リリースにシステムごとのアーカイブがあり、モジュールとは別にインストールします（[インストール](./lindera-go/installation.md)）。モジュールとライブラリのバージョンは、どちらも Lindera のバージョンです。あるバージョンのモジュールは、同じバージョンのライブラリと組み合わせて使います。

## パッケージの動き

### オブジェクトの寿命

`Dictionary`、`UserDictionary`、`Tokenizer`、`TokenizerBuilder`、`CharacterFilter`、`TokenFilter` はライブラリのメモリを持ち、`Close` で解放します。どこからも参照されなくなったものは、ガベージコレクターが見つけたときに解放されますが、数多く作るプログラムは、使い終えたものを閉じます。`Close` の後の呼び出しは `ErrClosed` で失敗し、2 回目の `Close` は何もしません。

`Metadata` と `Schema` が持つメモリは小さく、`Close` はありません。どこからも参照されなくなったときに解放されます。

結果のトークンと、文字フィルタの結果の `FilteredText` は、Go の値です。トークンの文字列は、結果のバイト列の 1 つのコピーの一部なので、文字列を 1 つ持ち続けると、そのテキストのバイト列が残ります。`strings.Clone` で、単独の文字列にできます。

### エラー

ライブラリの失敗は `*Error` で、失敗の種類（`Kind`）とメッセージ（`Message`）を持ちます。種類ごとに、`errors.Is` で見分けるためのエラーがあります。

| 種類 | エラー | 意味 |
| --- | --- | --- |
| `KindInvalidArgument` | `ErrInvalidArgument` | 引数が正しくない |
| `KindDictionary` | `ErrDictionary` | 辞書が見つからない、読み込めない、または解決できない |
| `KindBuild` | `ErrBuild` | トークナイザーなどの部品を組み立てられない |
| `KindIO` | `ErrIO` | 入出力の操作が失敗した |
| `KindParse` | `ErrParse` | データを解析またはデコードできない |
| `KindValidation` | `ErrValidation` | スキーマまたはレコードが正しくない |
| `KindRuntime` | `ErrRuntime` | ほかのどれにも当たらない失敗 |
| `KindPanic` | `ErrPanic` | ライブラリが panic した（ライブラリのバグ） |

```go
_, err := lindera.LoadDictionary("/no/such/dictionary")
fmt.Println(errors.Is(err, lindera.ErrIO))

var e *lindera.Error
if errors.As(err, &e) {
	fmt.Println(e.Kind)
}
```

これは `true` と `io` を出力します。失敗がどの種類になるかは、C の API の状態と同じく、Lindera 自身のエラーの分類に従います。

`TokenizerBuilder` の設定のメソッドは、呼び出しを続けて書けるように、ビルダーを返し、エラーを返しません。ビルダーは最初のエラーを保持し、その後のメソッドは何もせず、`Build` がそのエラーを返します（`Err` も同じエラーを返します）。

### オプション

関数に渡さなくてもよい設定は、オプションで渡します。オプションは `With...` という関数が返す値で、`lindera.NewTokenizer(dictionary, lindera.WithMode(mode))` のように、必須の引数の後ろに並べます。オプションを渡さなければ、関数はライブラリのデフォルトどおりに動きます。

### goroutine

1 つの `Tokenizer` を、複数の goroutine から同時にトークナイズに使えます。呼び出しは並列に処理されます。ライブラリのトークナイザーは一度に 1 つの呼び出しを処理するので、`Tokenizer` はそのコピーを持ちます。コピーは辞書を共有します。空いているコピーがないときに新しく作り、その数はプログラムが使う CPU の数（トークナイザーを作ったときの `GOMAXPROCS`）までです。それを超える呼び出しは、コピーが空くのを待ちます。`Close` は、処理中の呼び出しが終わるのを待ちます。

複数のテキストを 1 回の呼び出しでトークナイズするメソッド（`TokenizeBatch` など）は、ライブラリのスレッドで処理します。そのため、1 つのトークナイザーの一括の呼び出しは、1 つずつ順に進みます。

`Dictionary`、`UserDictionary`、`Schema`、`CharacterFilter`、`TokenFilter` は、どれも 1 つを複数の goroutine から同時に使えます。`TokenizerBuilder` と `Metadata` は中身を変えるものなので、一度に 1 つの goroutine から使います。

### バージョン

`lindera.ModuleVersion` はモジュールのバージョン、`lindera.Version()` はプログラムが実行時に使っているライブラリのバージョンです。インターフェースが違うヘッダー（`lindera.h`）や、モジュールより古いバージョンのヘッダーでは、パッケージはコンパイルできません。実行時に、パッケージをビルドしたときのものと合わない共有ライブラリが使われると、辞書の読み込みとトークナイザーの作成が `ErrIncompatibleLibrary` で失敗します。

`lindera.HasFeature` で、ライブラリがある feature（`"train"`、`"dependency"`、`"embed-ipadic"` など）付きでビルドされたかを調べられます。

## ドキュメント

- [インストール](./lindera-go/installation.md) -- ライブラリのインストールと、モジュールを使うプログラムのビルド
- [クイックスタート](./lindera-go/quickstart.md) -- トークナイズするプログラム
- [トークナイザー API](./lindera-go/tokenizer_api.md) -- 辞書、モード、ビルダー、トークナイザー、トークン
- [辞書管理](./lindera-go/dictionary_management.md) -- 辞書のビルド、メモリからの読み込み、メタデータ、スキーマ
- [テキスト処理パイプライン](./lindera-go/text_processing_pipeline.md) -- 文字フィルタとトークンフィルタ
- [学習](./lindera-go/training.md) -- コーパスからの辞書の学習と、係り受けのモデルの学習

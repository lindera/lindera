# 学習

パッケージ `lindera` の、アノテーション付きコーパスから辞書を学習する関数です。`lindera dictionary train` と `lindera dictionary export` にあたります。学習は 3 つの手順で進みます。

1. `Train` が、シード辞書とコーパスからモデル（CRF）を学習し、ファイルに書き出します。
2. `ExportModel` が、モデルから辞書のソースファイルを書き出します。
3. [`BuildDictionary`](./dictionary_management.md#辞書のビルド) が、ソースファイルから辞書をビルドします。

エラーの返し方は、[Lindera Go](../lindera-go.md#エラー) にあります。

## feature の train

学習には、ライブラリの feature の `train` が要ります。この feature は、デフォルトのビルド（Lindera C の [Feature フラグ](../lindera-c/installation.md#feature-フラグ)を参照）にも、リリースのアーカイブにも入っています。この feature なしでビルドしたライブラリも、同じ関数を持ちます。その場合、`Train` と `ExportModel` は種類が `KindRuntime` のエラーで失敗します。プログラムは、`lindera.HasFeature("train")` でどちらのライブラリかを調べられます。

## モデルの学習

`Train(files TrainFiles, opts ...TrainOption) error` は、ファイルからモデルを学習し、出力ファイルに書き出します。呼び出しは、学習が終わると戻ります。

`TrainFiles` は、学習が読む 6 つのファイルと、書き出す 1 つのファイルのパスの構造体です。どれも必要です。

| フィールド | 内容 |
| --- | --- |
| `Seed` | シード辞書。辞書の出発点になる語の CSV |
| `Corpus` | 学習コーパス。語とその素性をアノテーションしたテキスト |
| `CharDef` | 文字定義（`char.def`） |
| `UnkDef` | 未知語定義（`unk.def`） |
| `FeatureDef` | 素性定義（`feature.def`）。モデルが学習する素性のテンプレート |
| `RewriteDef` | 書き換え規則（`rewrite.def`） |
| `Output` | 学習が書き出すモデルファイル。ディレクトリは、無ければ作られる |

そのほかの設定はオプションで、デフォルトがあります。

| オプション | デフォルト | 内容 |
| --- | --- | --- |
| `WithLambda(lambda float64)` | 1.0 | 正則化係数。有限で 0 以上。0 は、どの種類でも正則化なし。L2 では MeCab の `-c C` が `1 / C` にあたるので、1.0 は MeCab の `-c 1.0` |
| `WithMaxIter(n int)` | 100 | 最大の反復回数。1 以上。目的関数が収束すれば、それより前に止まる（`WithEta` を参照） |
| `WithMaxThreads(n int)` | 0 | 最大のスレッド数。0 は、マシンの CPU の数。トークナイザーの一括の処理のオプションと同じもの |
| `WithRegularization(regularization Regularization)` | `RegularizationL2` | 正則化の種類。`RegularizationL1`、`RegularizationL2`、`RegularizationElasticNet` のどれか |
| `WithElasticNetL1Ratio(ratio float64)` | 0.5 | Elastic Net の正則化の L1 の比。0 から 1。0 は L2 だけ、1 は L1 だけ。`RegularizationElasticNet` のときだけ使う |
| `WithEta(eta float64)` | 5e-5 | 収束判定の許容誤差。有限で 0 以上。目的関数の相対的な変化が 3 回続けてこれを下回ると、最大の反復回数より前に止まる。0 は判定なし |

`Regularization` は、ライブラリが受け取る名前（`"l1"`、`"l2"`、`"elasticnet"`）で、`lindera dictionary train --regularization` も同じ名前を受け取ります。ライブラリは `elastic_net` と `elastic-net` も受け取り、大文字と小文字は区別しません。

| 失敗する場合 | エラーの種類 |
| --- | --- |
| `TrainFiles` のファイルが空（`seed is not set`）、またはオプションが範囲の外。メッセージに範囲が入る（`lambda must be a finite number >= 0, got -0.5`） | `KindInvalidArgument` |
| 入力ファイルが存在しない（`corpus file does not exist: /path/to/corpus.txt`）、またはモデルを書き出せない | `KindIO` |
| ファイルを読み込めない、または学習が失敗する | `KindRuntime` |

設定とファイルは学習を始める前に確かめるので、範囲の外の値や、無いファイルは、すぐに失敗します。

Lindera 6 のデフォルトの設定（係数 0.01 の L1、収束判定なし）で学習するときのオプションは、`WithRegularization(lindera.RegularizationL1)`、`WithLambda(0.01)`、`WithEta(0)` です。

学習は、ほかのバインディングの学習の関数と同じく、進み具合をプロセスの標準出力に書き（`Training with 3 examples...`、`Model saved to /tmp/model.dat`）、反復ごとの 1 行を標準エラー出力に書きます。書くのは Go ではなくライブラリなので、`os.Stdout` を通りません。

## 辞書のソースファイルの書き出し

`ExportModel(model, outputDir string, opts ...ExportOption) error` は、モデルから辞書のソースファイルを、ディレクトリ `outputDir` に書き出します。書き出すのは `lex.csv`、`matrix.def`、`unk.def`、`char.def`、`feature.def`、`rewrite.def`、`left-id.def`、`right-id.def` です。`model` は、`Train` が書き出したファイルです。

オプション `WithMetadataFile(path string)` は、`metadata.json` のパスを渡します。関数はそれをモデルの値（`default_word_cost` と、モデルの学習の条件を記録する `model_info` の節）で更新し、ほかのファイルと一緒に書き出します。書き出したディレクトリは、そのまま辞書にビルドできます。

呼び出しは、モデルかメタデータが存在しないとき種類が `KindIO` のエラーで（`Model file does not exist: /path/to/model.dat`）、ファイルがモデルでないときと、ファイルを書き出せないとき種類が `KindRuntime` のエラーで失敗します。書き出したファイルの一覧は、ライブラリが標準出力に書きます。

## コーパスからトークナイザーまで

次の例は、モデルを学習し、辞書のソースファイルを書き出し、辞書をビルドして、その辞書でテキストをトークナイズします。リポジトリには、テスト用の小さな学習のファイルがあります：

```go
training := filepath.Join("..", "resources", "training")
output, err := os.MkdirTemp("", "lindera")
if err != nil {
	log.Fatal(err)
}
defer os.RemoveAll(output)

// The training writes its progress to the standard output and to the
// standard error of the process.
model := filepath.Join(output, "model.dat")
err = lindera.Train(lindera.TrainFiles{
	Seed:       filepath.Join(training, "seed.csv"),
	Corpus:     filepath.Join(training, "corpus.txt"),
	CharDef:    filepath.Join(training, "char.def"),
	UnkDef:     filepath.Join(training, "unk.def"),
	FeatureDef: filepath.Join(training, "feature.def"),
	RewriteDef: filepath.Join(training, "rewrite.def"),
	Output:     model,
}, lindera.WithMaxThreads(1))
if err != nil {
	log.Fatal(err)
}

// The source files of a dictionary, with the metadata.json, which the
// export updates with the values of the model.
source := filepath.Join(output, "source")
err = lindera.ExportModel(model, source, lindera.WithMetadataFile(filepath.Join(training, "metadata.json")))
if err != nil {
	log.Fatal(err)
}

metadata, err := lindera.LoadMetadata(filepath.Join(source, "metadata.json"))
if err != nil {
	log.Fatal(err)
}
dictionary := filepath.Join(output, "dictionary")
if err := lindera.BuildDictionary(source, dictionary, metadata); err != nil {
	log.Fatal(err)
}

tokenizer, err := lindera.NewTokenizerBuilder().
	SetDictionary(dictionary).
	Build()
if err != nil {
	log.Fatal(err)
}
defer tokenizer.Close()
tokens, err := tokenizer.Tokenize("これは外国人参政権です。")
if err != nil {
	log.Fatal(err)
}
for _, token := range tokens {
	fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
}
fmt.Println("EOS")
```

学習と書き出しは、まず進み具合を書きます。その行は、マシンによって変わります。プログラムが出力するのは、トークンです：

```text
これ    名詞,代名詞,一般,*,*,*,これ,コレ,コレ
は    助詞,係助詞,*,*,*,*,は,ハ,ワ
外国    名詞,一般,*,*,*,*,外国,ガイコク,ガイコク
人    名詞,接尾,一般,*,*,*,人,ジン,ジン
参政    名詞,サ変接続,*,*,*,*,参政,サンセイ,サンセイ
権    名詞,接尾,一般,*,*,*,権,ケン,ケン
です    助動詞,*,*,*,特殊・デス,基本形,です,デス,デス
。    記号,句点,*,*,*,*,。,。,。
EOS
```

このコードは、パッケージの Example（`lindera-go/example_test.go` の `ExampleTrain`）です。`go test` がディレクトリ `lindera-go` でこれを実行し、出力を照合します。

# 学習

パッケージ `lindera` の、アノテーション付きコーパスから辞書を学習する関数です。`lindera dictionary train` と `lindera dictionary export` にあたります。学習は 3 つの手順で進みます。

1. `Train` が、シード辞書とコーパスからモデル（CRF）を学習し、ファイルに書き出します。
2. `ExportModel` が、モデルから辞書のソースファイルを書き出します。
3. [`BuildDictionary`](./dictionary_management.md#辞書のビルド) が、ソースファイルから辞書をビルドします。

エラーの返し方は、[Lindera Go](../lindera-go.md#エラー) にあります。

## feature の train

学習には、ライブラリの feature の `train` が要ります。この feature は、デフォルトのビルド（Lindera C の [Feature フラグ](../lindera-c/installation.md#feature-フラグ)を参照）にも、リリースのアーカイブにも入っています。この feature なしでビルドしたライブラリも、同じ関数を持ちます。その場合、`Train`・`ExportModel`・`TrainChunker`・`TrainParser` は種類が `KindRuntime` のエラーで失敗します。プログラムは、`lindera.HasFeature("train")` でどちらのライブラリかを調べられます。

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
| `WithMaxThreads(n int)` | 0 | 最大のスレッド数。0 は、マシンの CPU の数。トークナイザーの一括の処理と `TrainChunker` のオプションと同じもの |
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

## 係り受けのモデルの学習

`TrainChunker` と `TrainParser` は、[係り受けのモデル](../lindera-dependency/model_file.md)の区切りと解析器を、`lindera dependency train-chunker` と `train-parser` と同じように学習します。[C の API](../lindera-c/training.md#係り受けのモデルの学習) を通してコマンドと同じ手順を呼ぶので、同じ学習データとオプションなら同じモデルファイルになります。学習データはラティス形式のファイルで、[`lindera dependency convert`](../lindera-dependency/training_data.md) がコーパスから作ります。学習は 2 段で進みます。

1. `TrainChunker(input, output string, opts ...ChunkerOption) error` が区切りを学習し、区切りだけのモデルファイルを書きます。
2. `TrainParser(input, output string, opts ...ParserOption) error` が解析器を学習し、`WithChunker` を渡すと区切りのモデルファイルに足します。渡さなければ、解析器だけのモデルファイルを書きます。

トークンフィルター `japanese_dependency` には両方が要ります。呼び出しは学習が終わってから戻ります。

区切りの学習のオプションです。

| オプション | 既定 | 意味 |
| --- | --- | --- |
| `WithDependencyDictionary(name string)` | `"ipadic"` | `"ipadic"`・`"unidic"`・`"unidic-cwj"`・`"unidic-csj"` のどれかで、小文字。モデルが対象とする辞書で、学習はそのスキーマと既定の値を使う。`TrainParser` のオプションでもある |
| `WithTemplate(path string)` | 辞書のもの | 素性のテンプレートのファイル。CRF++ の形式 |
| `WithColumns(columns string)` | 辞書のもの | テンプレートが読む列。`"surface,pos,cform"` の形 |
| `WithRegularization(regularization Regularization)` | `RegularizationL1` | `RegularizationL1` か `RegularizationL2` |
| `WithLambda(lambda float64)` | 0.5、UniDic の 3 つは 0.25 | 正則化の係数。0 以上の有限の数 |
| `WithMaxIter(n int)` | 1000 | 反復の上限。1 以上 |
| `WithEta(eta float64)` | 5e-5 | 収束判定の許容値。0 以上の有限の数。0 で判定を止める |
| `WithMaxThreads(n int)` | 0 | スレッドの数。0 は、マシンの CPU の数。モデルはこれに依らない |
| `WithSentencesOnly()` | なし | 文だけで学習し、文から作るテキストを足さない |

`WithRegularization`・`WithLambda`・`WithMaxIter`・`WithEta`・`WithMaxThreads` は `Train` のオプションでもあり、既定の値はそれぞれの学習のものです。

解析器の学習のオプションです。

| オプション | 既定 | 意味 |
| --- | --- | --- |
| `WithChunker(path string)` | なし | 同じ辞書の区切りのモデルファイル。書き出すモデルファイルはこれを元にする |
| `WithFeatures(groups string)` | `agree` を除くすべての組 | 素性の組。`distance`・`source`・`target`・`left`・`right`・`children`・`gap`・`after`・`agree` をコンマで区切る |
| `WithAlgorithm(algorithm Algorithm)` | `AlgorithmDCD` | `AlgorithmDCD`（双対座標降下法。CaboCha の学習）か `AlgorithmPA`（passive-aggressive。J.DepP の学習） |
| `WithCost(cost float64)` | `AlgorithmDCD` は 0.0015、`AlgorithmPA` は 0.001 | 1 つの学習の判定が重みに足す量の上限。0 より大きい有限の数 |
| `WithIterations(n int)` | 10 | `AlgorithmPA` のとき、学習の判定を回る回数。1 以上 |
| `WithAveraged()` | なし | `AlgorithmPA` のとき、判定ごとの重みを平均する |
| `WithPairs(pairs Pairs)` | `PairsHashed` | `PairsHashed`（ペアが共有する決まった大きさの表）か `PairsExact`（ペアごとに重み） |
| `WithMinSupport(n int)` | 1 | `PairsExact` のとき、ペアが重みを持つのに現れるべき学習の判定の数 |
| `WithBits(bits int)` | 22 | `PairsHashed` のとき、表は 2^bits 個の重みを持つ。1〜30 |
| `WithMinCount(n int)` | 1 | 素性を使うのに要る、その素性を含む学習の判定の数 |
| `WithPairThreshold(threshold float64)` | 0 | `PairsExact` のとき、重みがこれより 0 に近いペアを外す。0 以上の有限の数 |
| `WithQuantization(quantization Quantization)` | `QuantizationI8` | ファイルの中の重み。`QuantizationF32` はそのまま、`QuantizationI16` と `QuantizationI8` は整数と倍率 |
| `WithSeed(seed uint64)` | 1 | `AlgorithmDCD` のとき、判定を回る順の種 |

各オプションの意味は、コマンドの同じ名前のオプションと同じです。[区切り](../lindera-dependency/chunking.md#モデルを学習する)と[係り受けの解析](../lindera-dependency/parsing.md#モデルを学習する)を見てください。`Algorithm`・`Pairs`・`Quantization` の値は、コマンドが受ける名前（`"dcd"`・`"hashed"`・`"i8"` など）です。

| 失敗の原因 | エラーの種類 |
| --- | --- |
| パスが空（`output is not set`）、オプションが範囲の外（`bits must be an integer from 1 to 30, got 31`）、テンプレートを解析できない、区切りのモデルファイルが別の辞書のもの・区切りを持たない | `KindInvalidArgument` |
| ファイルを開けない・読めない・書けない（`cannot open /path/to/train.lattice: No such file or directory (os error 2)`） | `KindIO` |
| 学習データで学習できない。ライブラリが feature の `train` なしでビルドされている | `KindRuntime` |

ライブラリは、コマンドが表示する要約をプロセスの標準エラーに書きます。区切りの学習では、最適化の反復ごとの行も書きます。

次のプログラムは、区切りと解析器を 1 つのモデルファイルに学習し、トークンフィルター `japanese_dependency` とそのモデルでテキストをトークンに分けます。

```go
// The repository has the training data of the tests of the bindings,
// with the features of IPADIC.
training := filepath.Join("..", "resources", "dependency", "training", "train.lattice")
output, err := os.MkdirTemp("", "lindera")
if err != nil {
	log.Fatal(err)
}
defer os.RemoveAll(output)

// The training of the chunker writes a model file with the chunker
// alone, and the training of the parser adds the parser to it. The
// trainings write their summaries to the standard error of the process.
chunker := filepath.Join(output, "chunker.bin")
if err := lindera.TrainChunker(training, chunker, lindera.WithMaxThreads(1)); err != nil {
	log.Fatal(err)
}
model := filepath.Join(output, "model.bin")
if err := lindera.TrainParser(training, model, lindera.WithChunker(chunker)); err != nil {
	log.Fatal(err)
}

tokenizer, err := lindera.NewTokenizerBuilder().
	SetDictionary("embedded://ipadic").
	AppendTokenFilter("japanese_dependency", map[string]string{"model": model}).
	Build()
if err != nil {
	log.Fatal(err)
}
defer tokenizer.Close()
tokens, err := tokenizer.Tokenize("彼は本を読んだ。")
if err != nil {
	log.Fatal(err)
}
// Each token: its surface, the number of its bunsetsu, the number of
// the bunsetsu that one depends on (- for the last), and its role.
for _, token := range tokens {
	head := "-"
	if token.Dependency.Head != lindera.NoHead {
		head = fmt.Sprint(token.Dependency.Head)
	}
	fmt.Printf("%s\t%d\t%s\t%s\n", token.Surface, token.Dependency.Bunsetsu, head, token.Dependency.Role)
}
```

バインディングのテストの学習データ `resources/dependency/training/train.lattice` では、各トークンの文節、係り先（最後の文節は `-`）、役割を表示します。

```text
彼	0	2	head
は	0	2	function
本	1	2	head
を	1	2	function
読ん	2	-	head
だ	2	-	function
。	2	-	other
```

このコードは、パッケージの Example（`lindera-go/example_test.go` の `ExampleTrainParser`）です。`go test` がディレクトリ `lindera-go` でこれを実行し、出力を照合します。

コーパスから学習データを作る `convert`、モデルを測る `evaluate`、交差検証のために分ける `split`、解析器の学習事例を書き出す `instances`、CaboCha のモデルを変換する `convert-cabocha` は、[コマンドラインツール](../lindera-dependency/command_line.md)だけにあります。

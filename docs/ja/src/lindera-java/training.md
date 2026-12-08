# 学習

アノテーション付きコーパスから辞書を学習する、パッケージ `dev.lindera` のクラスです。`lindera dictionary train` と `lindera dictionary export` と同じことをします。学習は 3 つの段で進みます。

1. `Trainer.train` が、種の語彙とコーパスからモデル（CRF）を学習し、ファイルに書きます。
2. `Trainer.exportModel` が、モデルから辞書のソースファイルを書きます。
3. [`DictionaryBuilder.build`](./dictionary_management.md#辞書のビルド) が、ソースファイルから辞書をビルドします。

エラーの投げ方は [Lindera Java](../lindera-java.md#エラー) にあります。

## feature train

学習には、ネイティブライブラリの feature `train` が要ります。jar のライブラリは持っています。それなしでビルドしたライブラリも同じメソッドを持ちますが、`train`・`exportModel`・`trainChunker`・`trainParser` は種類 `RUNTIME` の `LinderaException` を投げます。`Lindera.hasFeature("train")` で、どちらのライブラリかが分かります。

## モデルの学習

`Trainer.train(TrainFiles files)` と `Trainer.train(TrainFiles files, TrainOptions options)` は、ファイルからモデルを学習し、出力のファイルに書きます。学習が終わると戻ります。

`TrainFiles` は、学習が読む 6 つのファイルと、書く 1 つのファイルのパスのレコードです。

| 要素 | 中身 |
| --- | --- |
| `seed` | 種の語彙。辞書が始まる語の CSV |
| `corpus` | 学習のコーパス。語とその素性を付けたテキスト |
| `charDef` | 文字の定義（`char.def`） |
| `unkDef` | 未知語の定義（`unk.def`） |
| `featureDef` | 素性の定義（`feature.def`）。モデルが学ぶ素性のテンプレート |
| `rewriteDef` | 書き換えの規則（`rewrite.def`） |
| `output` | 学習が書くモデルのファイル |

ほかの設定は `TrainOptions.builder()` で作り、既定の値があります。

| セッター | 既定 | 中身 |
| --- | --- | --- |
| `lambda(double)` | 1.0 | 正則化の係数。有限で 0 以上。0 はどの種類でも正則化をしない |
| `maxIterations(long)` | 100 | 反復の最大の数。1 以上。目的関数が収束すれば早く止まる（`eta` を参照） |
| `maxThreads(int)` | 0 | スレッドの最大の数。0 はマシンの CPU の数 |
| `regularization(Regularization)` | `L2` | 正則化の種類。`Regularization.L1`、`L2`、`ELASTIC_NET` |
| `elasticNetL1Ratio(double)` | 0.5 | Elastic Net の L1 の割合。0 から 1。`ELASTIC_NET` のときだけ使う |
| `eta(double)` | 5e-5 | 収束の判定の許容幅。有限で 0 以上。0 は判定をしない |

| 失敗すること | 投げるもの |
| --- | --- |
| 負の `maxIterations` や `maxThreads` | ビルダーからの `IllegalArgumentException` |
| `TrainFiles` のファイルが空のパス（`seed is not set`）、または設定が範囲の外。文言に範囲がある（`lambda must be a finite number >= 0, got -0.5`） | 種類 `INVALID_ARGUMENT` の `LinderaException` |
| 入力のファイルがない（`corpus file does not exist: /path/to/corpus.txt`）、またはモデルを書けない | 種類 `IO` の `LinderaException` |
| ファイルを読み込めない、または学習が失敗する | 種類 `RUNTIME` の `LinderaException` |

設定とファイルは学習の前に確かめるので、範囲の外の値やないファイルは、すぐに失敗します。

学習は、ほかのバインディングの学習と同じく、進み具合をプロセスの標準出力に、反復ごとの行を標準エラーに書きます。書くのはネイティブライブラリで、Java ではないので、`System.out` を通りません。

## 辞書のソースファイルの書き出し

`Trainer.exportModel(Path model, Path outputDir)` と `Trainer.exportModel(Path model, Path outputDir, ExportOptions options)` は、モデルから辞書のソースファイルを、ディレクトリ `outputDir` に書きます。`lex.csv`、`matrix.def`、`unk.def`、`char.def`、`feature.def`、`rewrite.def`、`left-id.def`、`right-id.def` です。

`ExportOptions.builder().metadataFile(Path)` は `metadata.json` のパスです。メソッドはそれをモデルの値で更新し、ほかのファイルと一緒に書くので、ディレクトリはそのまま辞書にビルドできます。

モデルやメタデータがないときは種類 `IO`（`Model file does not exist: /path/to/model.dat`）の、ファイルがモデルでないときやファイルを書けないときは種類 `RUNTIME` の `LinderaException` を投げます。

## コーパスからトークナイザーまで

次の例は、モデルを学習し、辞書のソースファイルを書き出し、辞書をビルドして、テキストをトークナイズします。`training` はリポジトリの `resources/training` で、テストが使う小さな学習のファイルです。

```java
// The training writes its progress to the standard output and to the standard error.
Path model = output.resolve("model.dat");
Trainer.train(
    new TrainFiles(
        training.resolve("seed.csv"),
        training.resolve("corpus.txt"),
        training.resolve("char.def"),
        training.resolve("unk.def"),
        training.resolve("feature.def"),
        training.resolve("rewrite.def"),
        model),
    TrainOptions.builder().maxThreads(1).build());

// The source files of a dictionary, with the metadata.json, which the export updates with the
// values of the model.
Path source = output.resolve("source");
Trainer.exportModel(
    model,
    source,
    ExportOptions.builder().metadataFile(training.resolve("metadata.json")).build());

Path dictionary = output.resolve("dictionary");
try (Metadata metadata = Metadata.load(source.resolve("metadata.json"))) {
  DictionaryBuilder.build(source, dictionary, metadata);
}

try (TokenizerBuilder builder = new TokenizerBuilder().setDictionary(dictionary.toString());
    Tokenizer tokenizer = builder.build()) {
  for (Token token : tokenizer.tokenize("これは外国人参政権です。")) {
    System.out.println(token.surface() + "\t" + String.join(",", token.details()));
  }
  System.out.println("EOS");
}
```

学習と書き出しが、まず進み具合を書きます。その行はマシンによって変わります。プログラムが出力するのはトークンです。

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

## 係り受けのモデルの学習

`Trainer.trainChunker` と `Trainer.trainParser` は、[係り受けのモデル](../lindera-dependency/model_file.md)の区切りと解析器を、`lindera dependency train-chunker` と `train-parser` と同じように学習します。`lindera-binding` を通してコマンドと同じ手順を呼ぶので、同じ学習データと設定なら同じモデルファイルになります。学習データはラティス形式のファイルで、[`lindera dependency convert`](../lindera-dependency/training_data.md) がコーパスから作ります。学習は 2 段で進みます。

1. `Trainer.trainChunker(Path input, Path output, ChunkerTrainOptions options)` が区切りを学習し、区切りだけのモデルファイルを書きます。
2. `Trainer.trainParser(Path input, Path output, ParserTrainOptions options)` が解析器を学習し、`chunker` を設定すると区切りのモデルファイルに足します。設定しなければ、解析器だけのモデルファイルを書きます。

トークンフィルター `japanese_dependency` には両方が要ります。呼び出しは学習が終わってから戻ります。どちらのメソッドにも設定を受けない形があり、コマンドの既定の値で学習します。設定は `ChunkerTrainOptions.builder()` と `ParserTrainOptions.builder()` で作り、設定しないものは既定の値になります。

`ChunkerTrainOptions.Builder` の設定です。

| メソッド | 既定 | 意味 |
| --- | --- | --- |
| `dictionary(String)` | `ipadic` | `ipadic`・`unidic`・`unidic-cwj`・`unidic-csj` のどれかで、小文字。モデルが対象とする辞書で、学習はそのスキーマと既定の値を使う |
| `template(Path)` | 辞書のもの | 素性のテンプレートのファイル。CRF++ の形式 |
| `columns(String)` | 辞書のもの | テンプレートが読む列。`surface,pos,cform` の形 |
| `regularization(Regularization)` | `Regularization.L1` | `Regularization.L1` か `Regularization.L2` |
| `lambda(double)` | 0.5、UniDic の 3 つは 0.25 | 正則化の係数。0 以上の有限の数 |
| `maxIterations(long)` | 1000 | 反復の上限。1 以上 |
| `eta(double)` | 0.00005 | 収束判定の許容値。0 以上の有限の数。0 で判定を止める |
| `maxThreads(int)` | 0 | スレッドの数。0 は、システムのプロセッサーの数。モデルはこれに依らない |
| `sentencesOnly(boolean)` | `false` | 文だけで学習し、文から作るテキストを足さない |

`ParserTrainOptions.Builder` の設定です。

| メソッド | 既定 | 意味 |
| --- | --- | --- |
| `chunker(Path)` | なし | 同じ辞書の区切りのモデルファイル。書き出すモデルファイルはこれを元にする |
| `dictionary(String)` | `ipadic` | モデルが対象とする辞書。区切りと同じ |
| `features(String)` | `agree` を除くすべての組 | 素性の組。`distance`・`source`・`target`・`left`・`right`・`children`・`gap`・`after`・`agree` をコンマで区切る |
| `algorithm(ParserAlgorithm)` | `DUAL_COORDINATE_DESCENT` | `DUAL_COORDINATE_DESCENT`（CaboCha の学習）か `PASSIVE_AGGRESSIVE`（J.DepP の学習） |
| `cost(double)` | `DUAL_COORDINATE_DESCENT` は 0.0015、`PASSIVE_AGGRESSIVE` は 0.001 | 1 つの学習の判定が重みに足す量の上限。0 より大きい有限の数 |
| `iterations(int)` | 10 | `PASSIVE_AGGRESSIVE` のとき、学習の判定を回る回数。1 以上 |
| `averaged(boolean)` | `false` | `PASSIVE_AGGRESSIVE` のとき、判定ごとの重みを平均する |
| `pairs(ParserPairs)` | `HASHED` | `HASHED`（ペアが共有する決まった大きさの表）か `EXACT`（ペアごとに重み） |
| `minSupport(int)` | 1 | `EXACT` のとき、ペアが重みを持つのに現れるべき学習の判定の数 |
| `bits(int)` | 22 | `HASHED` のとき、表は 2^bits 個の重みを持つ。1〜30 |
| `minCount(int)` | 1 | 素性を使うのに要る、その素性を含む学習の判定の数 |
| `pairThreshold(double)` | 0 | `EXACT` のとき、重みがこれより 0 に近いペアを外す。0 以上の有限の数 |
| `quantization(ParserQuantization)` | `I8` | ファイルの中の重み。`F32` はそのまま、`I16` と `I8` は整数と倍率 |
| `seed(long)` | 1 | `DUAL_COORDINATE_DESCENT` のとき、判定を回る順の種 |

各設定の意味は、コマンドの同じ名前のオプションと同じです。[区切り](../lindera-dependency/chunking.md#モデルを学習する)と[係り受けの解析](../lindera-dependency/parsing.md#モデルを学習する)を見てください。

| 失敗の原因 | 例外 |
| --- | --- |
| パスか設定が null | `NullPointerException` |
| ビルダーに設定した数・スレッドの数・種が負 | `IllegalArgumentException` |
| 設定が範囲の外（`bits must be an integer from 1 to 30, got 31`）、テンプレートを解析できない、区切りのモデルファイルが別の辞書のもの・区切りを持たない | 種類 `INVALID_ARGUMENT` の `LinderaException` |
| ファイルを開けない・読めない・書けない（`cannot open /path/to/train.lattice: No such file or directory (os error 2)`） | 種類 `IO` の `LinderaException` |
| 学習データで学習できない。ライブラリが feature の `train` なしでビルドされている | 種類 `RUNTIME` の `LinderaException` |

ライブラリは、コマンドが表示する要約を標準エラーに書きます。区切りの学習では、最適化の反復ごとの行も書きます。

次の例は、区切りと解析器を 1 つのモデルファイルに学習し、トークンフィルター `japanese_dependency` とそのモデルでテキストをトークンに分けます。`training` はバインディングのテストの学習データ `resources/dependency/training/train.lattice`、`output` はディレクトリ、`json` は文字列を JSON で書く関数です。

```java
// The training of the chunker writes a model file with the chunker alone, and the training
// of the parser adds the parser to it. The trainings write their summaries to the standard
// error.
Path chunker = output.resolve("chunker.bin");
Trainer.trainChunker(training, chunker, ChunkerTrainOptions.builder().maxThreads(1).build());
Path model = output.resolve("model.bin");
Trainer.trainParser(training, model, ParserTrainOptions.builder().chunker(chunker).build());

try (TokenizerBuilder builder =
        new TokenizerBuilder()
            .setDictionary("embedded://ipadic")
            .appendTokenFilter("japanese_dependency", "{\"model\": " + json(model.toString()) + "}");
    Tokenizer tokenizer = builder.build()) {
  // Each token: its surface, the number of its bunsetsu, the number of the bunsetsu that one
  // depends on (- for the last), and its role.
  for (Token token : tokenizer.tokenize("彼は本を読んだ。")) {
    Dependency dependency = token.dependency().orElseThrow();
    OptionalInt head = dependency.head();
    System.out.println(
        String.join(
            "\t",
            token.surface(),
            Integer.toString(dependency.bunsetsu()),
            head.isPresent() ? Integer.toString(head.getAsInt()) : "-",
            dependency.role().toString()));
  }
}
```

各トークンの文節、係り先（最後の文節は `-`）、役割を表示します。

```text
彼	0	2	HEAD
は	0	2	FUNCTION
本	1	2	HEAD
を	1	2	FUNCTION
読ん	2	-	HEAD
だ	2	-	FUNCTION
。	2	-	OTHER
```

バインディングのテストが同じ手順を実行し、この表示を照合します（`lindera-java/src/test/java/dev/lindera/DependencyTrainerTest.java` の `fromTrainingDataToTheDependenciesOfAText`）。

コーパスから学習データを作る `convert`、モデルを測る `evaluate`、交差検証のために分ける `split`、解析器の学習事例を書き出す `instances`、CaboCha のモデルを変換する `convert-cabocha` は、[コマンドラインツール](../lindera-dependency/command_line.md)だけにあります。

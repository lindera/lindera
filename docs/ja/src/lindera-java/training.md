# 学習

アノテーション付きコーパスから辞書を学習する、パッケージ `dev.lindera` のクラスです。`lindera dictionary train` と `lindera dictionary export` と同じことをします。学習は 3 つの段で進みます。

1. `Trainer.train` が、種の語彙とコーパスからモデル（CRF）を学習し、ファイルに書きます。
2. `Trainer.exportModel` が、モデルから辞書のソースファイルを書きます。
3. [`DictionaryBuilder.build`](./dictionary_management.md#辞書のビルド) が、ソースファイルから辞書をビルドします。

エラーの投げ方は [Lindera Java](../lindera-java.md#エラー) にあります。

## feature train

学習には、ネイティブライブラリの feature `train` が要ります。jar のライブラリは持っています。それなしでビルドしたライブラリも同じメソッドを持ちますが、`train` と `exportModel` は種類 `RUNTIME` の `LinderaException` を投げます。`Lindera.hasFeature("train")` で、どちらのライブラリかが分かります。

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

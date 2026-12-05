# 学習

パッケージ `Lindera` の、アノテーション付きコーパスから辞書を学習する型です。`lindera dictionary train` と `lindera dictionary export` にあたります。学習は 3 つの手順で進みます。

1. `Trainer.Train` が、シード辞書とコーパスからモデル（CRF）を学習し、ファイルに書き出します。
2. `Trainer.ExportModel` が、モデルから辞書のソースファイルを書き出します。
3. [`DictionaryBuilder.Build`](./dictionary_management.md#辞書のビルド) が、ソースファイルから辞書をビルドします。

例外の投げ方は、[Lindera .NET](../lindera-dotnet.md#エラー) にあります。

## feature の train

学習には、ライブラリの feature の `train` が要ります。この feature は、デフォルトのビルド（Lindera C の [Feature フラグ](../lindera-c/installation.md#feature-フラグ)を参照）にも、リリースのアーカイブにも入っています。この feature なしでビルドしたライブラリも、同じ関数を持ちます。その場合、`Train` と `ExportModel` は種類が `Runtime` の `LinderaException` を投げます。プログラムは、`LinderaLibrary.HasFeature("train")` でどちらのライブラリかを調べられます。

## モデルの学習

`Trainer.Train(TrainFiles files, TrainOptions? options = null)` は、ファイルからモデルを学習し、出力ファイルに書き出します。呼び出しは、学習が終わると戻ります。

`TrainFiles` は、学習が読む 6 つのファイルと、書き出す 1 つのファイルのパスを、`required` のプロパティで持ちます。どれも必要です。

| プロパティ | 内容 |
| --- | --- |
| `Seed` | シード辞書。辞書の出発点になる語の CSV |
| `Corpus` | 学習コーパス。語とその素性をアノテーションしたテキスト |
| `CharDef` | 文字定義（`char.def`） |
| `UnkDef` | 未知語定義（`unk.def`） |
| `FeatureDef` | 素性定義（`feature.def`）。モデルが学習する素性のテンプレート |
| `RewriteDef` | 書き換え規則（`rewrite.def`） |
| `Output` | 学習が書き出すモデルファイル。ディレクトリは、無ければ作られる |

そのほかの設定は `TrainOptions` のプロパティで、デフォルトがあります。

| プロパティ | デフォルト | 内容 |
| --- | --- | --- |
| `Lambda` | 1.0 | 正則化係数。有限で 0 以上。0 は、どの種類でも正則化なし。L2 では MeCab の `-c C` が `1 / C` にあたるので、1.0 は MeCab の `-c 1.0` |
| `MaxIterations` | 100 | 最大の反復回数。1 以上。目的関数が収束すれば、それより前に止まる（`Eta` を参照） |
| `MaxThreads` | 0 | 最大のスレッド数。0 は、マシンの CPU の数 |
| `Regularization` | `Regularization.L2` | 正則化の種類。`Regularization.L1`、`Regularization.L2`、`Regularization.ElasticNet` のどれか |
| `ElasticNetL1Ratio` | 0.5 | Elastic Net の正則化の L1 の比。0 から 1。0 は L2 だけ、1 は L1 だけ。`Regularization.ElasticNet` のときだけ使う |
| `Eta` | 5e-5 | 収束判定の許容誤差。有限で 0 以上。目的関数の相対的な変化が 3 回続けてこれを下回ると、最大の反復回数より前に止まる。0 は判定なし |

設定しないプロパティ（null、`MaxThreads` では 0）は、ライブラリのデフォルトのままです。パッケージは `Regularization` を、ライブラリが受け取る名前（`l1`、`l2`、`elasticnet`）でライブラリに渡します。`lindera dictionary train --regularization` も同じ名前を受け取ります。

| 失敗する場合 | 投げるもの |
| --- | --- |
| `MaxIterations` か `MaxThreads` が負、または `Regularization` が列挙型の値でない | `ArgumentOutOfRangeException`。ライブラリを呼ぶ前に投げる |
| `TrainFiles` のファイルが null か空（`seed is not set`）、またはオプションが範囲の外。メッセージに範囲が入る（`lambda must be a finite number >= 0, got -0.5`） | 種類が `InvalidArgument` の `LinderaException` |
| 入力ファイルが存在しない（`corpus file does not exist: /path/to/corpus.txt`）、またはモデルを書き出せない | 種類が `IO` の `LinderaException` |
| ファイルを読み込めない、または学習が失敗する | 種類が `Runtime` の `LinderaException` |

設定とファイルは学習を始める前に確かめるので、範囲の外の値や、無いファイルは、すぐに失敗します。

Lindera 6 のデフォルトの設定（係数 0.01 の L1、収束判定なし）で学習するときのオプションは、`Regularization = Regularization.L1`、`Lambda = 0.01`、`Eta = 0` です。

学習は、ほかのバインディングの学習の関数と同じく、進み具合をプロセスの標準出力に書き（`Training with 3 examples...`、`Model saved to /tmp/model.dat`）、反復ごとの 1 行を標準エラー出力に書きます。書くのは .NET ではなくライブラリなので、`Console.Out` を通りません。

## 辞書のソースファイルの書き出し

`Trainer.ExportModel(string model, string outputDir, ExportOptions? options = null)` は、モデルから辞書のソースファイルを、ディレクトリ `outputDir` に書き出します。書き出すのは `lex.csv`、`matrix.def`、`unk.def`、`char.def`、`feature.def`、`rewrite.def`、`left-id.def`、`right-id.def` です。`model` は、`Train` が書き出したファイルです。

`ExportOptions.MetadataFile` は、`metadata.json` のパスです。メソッドはそれをモデルの値（`default_word_cost` と、モデルの学習の条件を記録する `model_info` の節）で更新し、ほかのファイルと一緒に書き出します。書き出したディレクトリは、そのまま辞書にビルドできます。

呼び出しは、モデルかメタデータが存在しないとき（`Model file does not exist: /path/to/model.dat`）は種類が `IO` の、ファイルがモデルでないときと、ファイルを書き出せないときは種類が `Runtime` の `LinderaException` を投げます。書き出したファイルの一覧は、ライブラリが標準出力に書きます。

## コーパスからトークナイザーまで

次の例は、モデルを学習し、辞書のソースファイルを書き出し、辞書をビルドして、その辞書でテキストをトークナイズします。リポジトリの `resources/training` には、テスト用の小さな学習のファイルがあります：

```csharp
// The training writes its progress to the standard output and
// to the standard error of the process.
string model = Path.Combine(output, "model.dat");
Trainer.Train(new TrainFiles
{
    Seed = Path.Combine(training, "seed.csv"),
    Corpus = Path.Combine(training, "corpus.txt"),
    CharDef = Path.Combine(training, "char.def"),
    UnkDef = Path.Combine(training, "unk.def"),
    FeatureDef = Path.Combine(training, "feature.def"),
    RewriteDef = Path.Combine(training, "rewrite.def"),
    Output = model,
}, new TrainOptions { MaxThreads = 1 });

// The source files of a dictionary, with the metadata.json,
// which the export updates with the values of the model.
string source = Path.Combine(output, "source");
Trainer.ExportModel(model, source, new ExportOptions { MetadataFile = Path.Combine(training, "metadata.json") });

string dictionary = Path.Combine(output, "dictionary");
using (Metadata metadata = Metadata.Load(Path.Combine(source, "metadata.json")))
{
    DictionaryBuilder.Build(source, dictionary, metadata);
}

using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary(dictionary);
using Tokenizer tokenizer = builder.Build();
foreach (Token token in tokenizer.Tokenize("これは外国人参政権です。"))
{
    Console.WriteLine($"{token.Surface}\t{string.Join(',', token.Details)}");
}
Console.WriteLine("EOS");
```

学習と書き出しが、先に進み具合を書きます。その行はマシンによって変わります。プログラムが書くのは、トークンです：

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

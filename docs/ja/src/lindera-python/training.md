# 学習

Lindera Python は、アノテーション付きコーパスからカスタム CRF ベースの形態素解析モデルを学習する機能をサポートしています。この機能には `train` feature が必要です。

## 前提条件

`train` feature を有効にして lindera-python をビルドします（デフォルトで有効）：

```bash
maturin develop --features train
```

## モデルの学習

`lindera.train()` を使用して、種辞書とアノテーション付きコーパスから CRF モデルを学習します。このページの関数は、サブモジュールの `lindera.trainer` にもあります。`import lindera.trainer` や `from lindera.trainer import train` と書くには、7.5.0 より後のリリースが必要です。

```python
import lindera

lindera.train(
    seed="resources/training/seed.csv",
    corpus="resources/training/corpus.txt",
    char_def="resources/training/char.def",
    unk_def="resources/training/unk.def",
    feature_def="resources/training/feature.def",
    rewrite_def="resources/training/rewrite.def",
    output="/tmp/model.dat",
    lambda_=1.0,
    max_iter=100,
    max_threads=4,
)
```

### 学習パラメータ

| パラメータ | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `seed` | `str` | 必須 | 種辞書ファイルのパス（CSV 形式） |
| `corpus` | `str` | 必須 | アノテーション付き学習コーパスのパス |
| `char_def` | `str` | 必須 | 文字定義ファイルのパス（char.def） |
| `unk_def` | `str` | 必須 | 未知語定義ファイルのパス（unk.def） |
| `feature_def` | `str` | 必須 | 素性定義ファイルのパス（feature.def） |
| `rewrite_def` | `str` | 必須 | 書き換えルール定義ファイルのパス（rewrite.def） |
| `output` | `str` | 必須 | 学習済みモデルファイルの出力パス |
| `lambda_` | `float` | `1.0` | 正則化係数（有限の 0 以上の値）。`0` でどの種類でも正則化を無効にします。L2 では MeCab の `-c C` が `1 / C` にあたり、1.0 は MeCab の `-c 1.0` |
| `max_iter` | `int` | `100` | 最大学習イテレーション数（1 以上）。目的関数が収束すると、それより前に止まります（`eta` を参照） |
| `max_threads` | `int` または `None` | `None` | スレッド数（1 以上。None = CPU コア数を自動検出） |
| `regularization` | `str` | `"l2"` | 正則化の種類。`lindera dictionary train --regularization` と同じく `"l1"`・`"l2"`・`"elasticnet"` のいずれかで、大文字・小文字は区別しません（`"elastic_net"`・`"elastic-net"` も Elastic Net を選びます） |
| `elastic_net_l1_ratio` | `float` | `0.5` | Elastic Net 正則化の L1 の比率（0 以上 1 以下）。`0` は L2 のみ、`1` は L1 のみを使用します。`"elasticnet"` のときだけ使います |
| `eta` | `float` | `5e-5` | 収束判定の許容値（有限の 0 以上の値）。目的関数の相対変化が 3 回続けてこの値を下回ると、`max_iter` より前に止まります。`0` で判定を無効にします |

設定の値は、ファイルを読む前に検査されます。知らない `regularization` や、範囲の外の `lambda_`・`elastic_net_l1_ratio`・`eta` は `ValueError` になります。v6 のデフォルトの設定で学習するには（最初のライン探索が変わったので、モデルは v6 と一致しません。[#1290](https://github.com/lindera/lindera/issues/1290)）、`regularization="l1"` と `lambda_=0.01` を渡し、`max_iter` だけで止めるには `eta=0` も渡します。

### 進捗の出力

`lindera.train()` は進捗を標準出力に、L-BFGS のイテレーションごとに 1 行（`iter: 1, cost: 0.5948643217470097, best_cost: 0.5948643217470097, gamma: 0.47689090558496994` など）を標準エラーに書きます。`lindera.export()` は作ったファイルを標準出力に書きます。ブロッキングのストリームと同じように書きます。ストリームが一杯のあいだは行を受け取るまで待ち、読み手が終わったパイプのように、もう受け取れないストリームへの行は捨てて学習を続けます（[#1312](https://github.com/lindera/lindera/issues/1312)）。子プロセスで学習するプログラムは、子の両方のストリームを読み続けてください。読まないと学習が待ち続けます。

## 学習済みモデルのエクスポート

学習後、`lindera.export()` を使用してモデルを辞書ソースファイルにエクスポートします：

```python
import lindera

lindera.export(
    model="/tmp/model.dat",
    output="/tmp/dictionary_source",
    metadata="resources/training/metadata.json",
)
```

### エクスポートパラメータ

| パラメータ | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `model` | `str` | 必須 | 学習済みモデルファイルのパス（.dat） |
| `output` | `str` | 必須 | 辞書ソースファイルの出力ディレクトリ |
| `metadata` | `str` または `None` | `None` | ベースとなる metadata.json ファイルのパス |

エクスポートにより、出力ディレクトリに以下のファイルが作成されます。[`lindera dictionary export`](../lindera-cli/commands.md#export) が作成するファイルと同じです：

- `lex.csv` -- 学習済みコスト付きのレキシコンエントリー
- `matrix.def` -- 連接コスト行列
- `unk.def` -- 未知語定義
- `char.def` -- 文字カテゴリ定義（学習済みモデルからコピー）
- `feature.def` -- 素性テンプレート定義（学習済みモデルからコピー）
- `rewrite.def` -- 素性リライトルール（学習済みモデルからコピー）
- `left-id.def` -- 左文脈IDから素性文字列へのマッピング
- `right-id.def` -- 右文脈IDから素性文字列へのマッピング
- `metadata.json` -- 更新されたメタデータ（`metadata` パラメータ指定時）

モデルファイルは、このバージョンの学習で作ったものである必要があります。それより前のバージョンで書かれたモデルファイル（7.0.0 より前に書かれたものはすべて該当）は拒否され、`lindera.export()` は学習のやり直しを求めるエラーで失敗します。そうしたモデルは `lindera.train()` で学習し直してください。

## 完全なワークフロー

カスタム辞書の学習と使用の完全なワークフロー：

```python
import lindera

# Step 1: Train the CRF model
lindera.train(
    seed="resources/training/seed.csv",
    corpus="resources/training/corpus.txt",
    char_def="resources/training/char.def",
    unk_def="resources/training/unk.def",
    feature_def="resources/training/feature.def",
    rewrite_def="resources/training/rewrite.def",
    output="/tmp/model.dat",
    lambda_=1.0,
    max_iter=100,
)

# Step 2: Export to dictionary source files
lindera.export(
    model="/tmp/model.dat",
    output="/tmp/dictionary_source",
    metadata="resources/training/metadata.json",
)

# Step 3: Build the dictionary from exported source files
metadata = lindera.Metadata.from_json_file("/tmp/dictionary_source/metadata.json")
lindera.build_dictionary("/tmp/dictionary_source", "/tmp/dictionary", metadata)

# Step 4: Use the trained dictionary
tokenizer = (
    lindera.TokenizerBuilder()
    .set_dictionary("/tmp/dictionary")
    .set_mode(lindera.Mode.normal())
    .build()
)

tokens = tokenizer.tokenize("形態素解析のテスト")
for token in tokens:
    print(f"{token.surface}\t{','.join(token.details)}")
```

## 係り受けのモデルの学習

`lindera.train_chunker` と `lindera.train_parser` は、[係り受けのモデル](../lindera-dependency/model_file.md)の区切りと解析器を学習します。[`lindera dependency train-chunker` と `train-parser`](../lindera-dependency/chunking.md#モデルを学習する) と同じ手順を呼ぶので、同じ学習データと設定なら同じモデルファイルになります。学習データはラティス形式のファイルで、[`lindera dependency convert`](../lindera-dependency/training_data.md) がコーパスから作ります。設定はキーワード引数で渡します。

```python
import lindera

# The chunker: a model file with the chunker alone.
lindera.train_chunker(input="resources/dependency/training/train.lattice", output="/tmp/chunker.bin")

# The parser, added to the model file of the chunker.
lindera.train_parser(
    input="resources/dependency/training/train.lattice",
    output="/tmp/model.bin",
    chunker="/tmp/chunker.bin",
)

# The token filter japanese_dependency reads the model.
tokenizer = (
    lindera.TokenizerBuilder()
    .set_dictionary("/path/to/lindera-ipadic")
    .append_token_filter("japanese_dependency", {"model": "/tmp/model.bin"})
    .build()
)
```

区切りの学習は、区切りだけのモデルファイルを書きます。解析器の学習は、区切りのモデルファイル（`chunker`）を渡すとそこに解析器を足し、渡さなければ解析器だけのモデルファイルを書きます。トークンフィルター `japanese_dependency` には両方が要ります。

### 区切りの設定

| 名前 | 既定 | 意味 |
| --- | --- | --- |
| `input` | 必須 | 学習データ。ラティス形式 |
| `output` | 必須 | 書き出すモデルファイル |
| `dictionary` | `ipadic` | `ipadic`・`unidic`・`unidic-cwj`・`unidic-csj` のどれか。モデルが対象とする辞書で、学習はそのスキーマと既定の値を使う |
| `template` | 辞書のもの | テンプレートのファイル |
| `columns` | 辞書のもの | テンプレートが読む列。`surface,pos,cform` の形 |
| `regularization` | `l1` | `l1` か `l2` |
| `lambda_` | 0.5（UniDic は 0.25） | 正則化の係数。0 以上の有限の数 |
| `max_iterations` | 1000 | 反復の上限。1 以上 |
| `eta` | 0.00005 | 収束判定の許容値。0 以上の有限の数。0 で判定を止める |
| `threads` | CPU の数 | スレッドの数。1 以上。モデルはこれに依らない |
| `sentences_only` | false | 文だけで学習し、文から作るテキストを足さない |

### 解析器の設定

| 名前 | 既定 | 意味 |
| --- | --- | --- |
| `input` | 必須 | 学習データ。ラティス形式で、各文節の係り先を持つ |
| `output` | 必須 | 書き出すモデルファイル |
| `chunker` | なし | 同じ辞書の区切りのモデルファイル。書き出すモデルファイルはこれを元にする |
| `dictionary` | `ipadic` | モデルが対象とする辞書。区切りと同じ |
| `features` | `agree` を除くすべての組 | 素性の組 |
| `algorithm` | `dcd` | `dcd`（双対座標降下法）か `pa`（passive-aggressive） |
| `cost` | `dcd` は 0.0015、`pa` は 0.001 | 1 つの判定が重みに足す量の上限。0 より大きい有限の数 |
| `iterations` | 10 | `pa` のとき、回る回数。1 以上 |
| `averaged` | false | `pa` のとき、重みを平均する |
| `pairs` | `hashed` | `hashed`（決まった大きさの表）か `exact`（ペアごとに重み） |
| `min_support` | 1 | `exact` のとき、ペアが現れるべき判定の数 |
| `bits` | 22 | `hashed` のとき、表のビット数。1〜30 |
| `min_count` | 1 | 素性を使うのに要る、その素性を含む学習の判定の数 |
| `pair_threshold` | 0 | `exact` のとき、重みがこれより 0 に近いペアを外す。0 以上の有限の数 |
| `quantization` | `i8` | `i8`・`i16`・`f32` のどれか。ファイルの中の重み |
| `seed` | 1 | `dcd` のとき、判定を回る順の種 |

各設定の意味は、コマンドの同じ名前のオプションと同じです。[区切り](../lindera-dependency/chunking.md#モデルを学習する)と[係り受けの解析](../lindera-dependency/parsing.md#モデルを学習する)を見てください。

### エラー

次のエラーは `ValueError` です。受け付けない設定（ファイルを読む前に出す）、読めない・書けないファイル、別の辞書の・区切りの無い区切りのモデルファイル、学習できない学習データ。型の違う引数では `TypeError`、負の整数や大きすぎる整数では `OverflowError` になります。[エラーハンドリング](./tokenizer_api.md#エラーハンドリング)を参照してください。

### 出力

コマンドが表示する要約を、標準エラーに書きます。区切りの学習では、最適化の反復ごとの行も標準エラーに書きます。

### コマンドラインツールに残るもの

コーパスから学習データを作る `convert`、モデルを測る `evaluate`、交差検証のために分ける `split`、解析器の学習事例を書き出す `instances`、CaboCha のモデルを変換する `convert-cabocha` は、[コマンドラインツール](../lindera-dependency/command_line.md)だけにあります。

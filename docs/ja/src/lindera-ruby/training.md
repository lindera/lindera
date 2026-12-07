# 学習

Lindera Ruby は、アノテーション付きコーパスからカスタム CRF ベースの形態素解析モデルを学習する機能をサポートしています。この機能には `train` feature が必要です。

## 前提条件

`train` feature を有効にして lindera-ruby をビルドします：

```bash
LINDERA_FEATURES="embed-ipadic,train" bundle exec rake compile
```

## モデルの学習

`Lindera.train` を使用して、種辞書とアノテーション付きコーパスから CRF モデルを学習します：

```ruby
require 'lindera'

Lindera.train(
  'resources/training/seed.csv',
  'resources/training/corpus.txt',
  'resources/training/char.def',
  'resources/training/unk.def',
  'resources/training/feature.def',
  'resources/training/rewrite.def',
  '/tmp/model.dat',
  1.0,    # lambda (regularization coefficient)
  100,    # max_iter
  nil     # max_threads (nil = auto-detect)
)
```

### 学習パラメータ

最初の 7 つは必須の位置引数です。`lambda`・`max_iter`・`max_threads` はその後ろの省略できる位置引数で、正則化の種類・Elastic Net の比率・`eta` はキーワード引数です。`nil` を渡すか引数を省くと、デフォルトになります：

| 順番 | パラメータ | 型 | 説明 |
| --- | --- | --- | --- |
| 1 | seed | `String` | 種辞書ファイルのパス（CSV 形式） |
| 2 | corpus | `String` | アノテーション付き学習コーパスのパス |
| 3 | char_def | `String` | 文字定義ファイルのパス（char.def） |
| 4 | unk_def | `String` | 未知語定義ファイルのパス（unk.def） |
| 5 | feature_def | `String` | 素性定義ファイルのパス（feature.def） |
| 6 | rewrite_def | `String` | 書き換えルール定義ファイルのパス（rewrite.def） |
| 7 | output | `String` | 学習済みモデルファイルの出力パス |
| 8 | lambda | `Float` または `nil` | 正則化係数（有限の 0 以上の値）。`0` でどの種類でも正則化を無効にします。デフォルトは 1.0。L2 では MeCab の `-c C` が `1 / C` にあたり、1.0 は MeCab の `-c 1.0` |
| 9 | max_iter | `Integer` または `nil` | 最大学習イテレーション数（1 以上）。デフォルトは 100。目的関数が収束すると、それより前に止まります（`eta:` を参照） |
| 10 | max_threads | `Integer` または `nil` | スレッド数（1 以上。`nil` = CPU コア数を自動検出） |
| キーワード | regularization: | `String` または `nil` | 正則化の種類。デフォルトは `'l2'`。`lindera dictionary train --regularization` と同じく `'l1'`・`'l2'`・`'elasticnet'` のいずれかで、大文字・小文字は区別しません（`'elastic_net'`・`'elastic-net'` も Elastic Net を選びます） |
| キーワード | elastic_net_l1_ratio: | `Float` または `nil` | Elastic Net 正則化の L1 の比率（0 以上 1 以下）。`0` は L2 のみ、`1` は L1 のみを使用します。デフォルトは 0.5。`'elasticnet'` のときだけ使います |
| キーワード | eta: | `Float` または `nil` | 収束判定の許容値（有限の 0 以上の値）。デフォルトは 5e-5。目的関数の相対変化が 3 回続けてこの値を下回ると、`max_iter` より前に止まります。`0` で判定を無効にします |

設定の値は、ファイルを読む前に検査されます。知らない `regularization:` は `ArgumentError`、範囲の外の `lambda`・`elastic_net_l1_ratio:`・`eta:` は `RangeError` になります。v6 のデフォルトの設定で学習するには（最初のライン探索が変わったので、モデルは v6 と一致しません。[#1290](https://github.com/lindera/lindera/issues/1290)）、`lambda` に 0.01 を、`regularization:` に `'l1'` を渡し、`max_iter` だけで止めるには `eta: 0` も渡します：

```ruby
Lindera.train(*inputs, '/tmp/model.dat', 0.01, regularization: 'l1', eta: 0)
```

### 進捗の出力

`Lindera.train` は進捗を標準出力に、L-BFGS のイテレーションごとに 1 行（`iter: 1, cost: 0.5948643217470097, best_cost: 0.5948643217470097, gamma: 0.47689090558496994` など）を標準エラーに書きます。`Lindera.export` は作ったファイルを標準出力に書きます。ブロッキングのストリームと同じように書きます。ストリームが一杯のあいだは行を受け取るまで待ち、読み手が終わったパイプのように、もう受け取れないストリームへの行は捨てて学習を続けます（[#1312](https://github.com/lindera/lindera/issues/1312)）。子プロセスで学習するプログラムは、子の両方のストリームを読み続けてください。読まないと学習が待ち続けます。

## 学習済みモデルのエクスポート

学習後、`Lindera.export` を使用してモデルを辞書ソースファイルにエクスポートします：

```ruby
require 'lindera'

Lindera.export('/tmp/model.dat', '/tmp/dictionary_source', 'resources/training/metadata.json')
```

### エクスポートパラメータ

| 順番 | パラメータ | 型 | 説明 |
| --- | --- | --- | --- |
| 1 | model | `String` | 学習済みモデルファイルのパス（.dat） |
| 2 | output | `String` | 辞書ソースファイルの出力ディレクトリ |
| 3 | metadata | `String` または `nil` | ベースとなる metadata.json ファイルのパス |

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

モデルファイルは、このバージョンの学習で作ったものである必要があります。それより前のバージョンで書かれたモデルファイル（7.0.0 より前に書かれたものはすべて該当）は拒否され、`Lindera.export` は学習のやり直しを求めるエラーで失敗します。そうしたモデルは `Lindera.train` で学習し直してください。

## 完全なワークフロー

カスタム辞書の学習と使用の完全なワークフロー：

```ruby
require 'lindera'

# Step 1: Train the CRF model
Lindera.train(
  'resources/training/seed.csv',
  'resources/training/corpus.txt',
  'resources/training/char.def',
  'resources/training/unk.def',
  'resources/training/feature.def',
  'resources/training/rewrite.def',
  '/tmp/model.dat',
  1.0,   # lambda
  100,   # max_iter
  nil    # max_threads
)

# Step 2: Export to dictionary source files
Lindera.export('/tmp/model.dat', '/tmp/dictionary_source', 'resources/training/metadata.json')

# Step 3: Build the dictionary from exported source files
metadata = Lindera::Metadata.from_json_file('/tmp/dictionary_source/metadata.json')
Lindera.build_dictionary('/tmp/dictionary_source', '/tmp/dictionary', metadata)

# Step 4: Use the trained dictionary
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('/tmp/dictionary')
builder.set_mode(Lindera::Mode.normal)
tokenizer = builder.build

tokens = tokenizer.tokenize('形態素解析のテスト')
tokens.each do |token|
  puts "#{token.surface}\t#{token.details.join(',')}"
end
```

## 係り受けのモデルの学習

`Lindera.train_chunker` と `Lindera.train_parser` は、[係り受けのモデル](../lindera-dependency/model_file.md)の区切りと解析器を学習します。[`lindera dependency train-chunker` と `train-parser`](../lindera-dependency/chunking.md#モデルを学習する) と同じ手順を呼ぶので、同じ学習データと設定なら同じモデルファイルになります。学習データはラティス形式のファイルで、[`lindera dependency convert`](../lindera-dependency/training_data.md) がコーパスから作ります。設定は入力と出力の後のキーワードで渡します。

```ruby
require 'lindera'

# The chunker: a model file with the chunker alone.
Lindera.train_chunker('resources/dependency/training/train.lattice', '/tmp/chunker.bin')

# The parser, added to the model file of the chunker.
Lindera.train_parser('resources/dependency/training/train.lattice', '/tmp/model.bin', chunker: '/tmp/chunker.bin')

# The token filter japanese_dependency reads the model.
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('/path/to/lindera-ipadic')
builder.append_token_filter('japanese_dependency', { 'model' => '/tmp/model.bin' })
tokenizer = builder.build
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
| `lambda` | 0.5（UniDic は 0.25） | 正則化の係数。0 以上の有限の数 |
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

受け付けない名前は `ArgumentError`、範囲の外の数は `RangeError` で、ファイルを読む前に出します。別の辞書の・区切りの無い区切りのモデルファイルも `ArgumentError` です。読めない・書けないファイルと、学習できない学習データは `RuntimeError` です。

### 出力

コマンドが表示する要約を、標準エラーに書きます。区切りの学習では、最適化の反復ごとの行も標準エラーに書きます。

### コマンドラインツールに残るもの

コーパスから学習データを作る `convert`、モデルを測る `evaluate`、交差検証のために分ける `split`、解析器の学習事例を書き出す `instances`、CaboCha のモデルを変換する `convert-cabocha` は、[コマンドラインツール](../lindera-dependency/command_line.md)だけにあります。

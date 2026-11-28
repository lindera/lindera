# 学習

Lindera Node.js は、アノテーション付きコーパスからカスタム CRF ベースの形態素解析モデルを学習する機能をサポートしています。この機能には `train` feature が必要です。

## 前提条件

`train` feature を有効にして lindera-nodejs をビルドします（デフォルトで有効）：

```bash
npm run build -- --features train
```

## モデルの学習

> [!NOTE]
> 以下で示すファイルパス（`resources/training/*.csv`、`*.def`）はあくまで例示用のプレースホルダーであり、
> このリポジトリにこれらのファイルが実際に同梱されているわけではありません。種辞書・コーパス・各種定義ファイルを
> その場で生成し、実際に学習・エクスポート・辞書ビルドまで一気通貫で行う完全な実行可能サンプルは
> [`lindera-nodejs/examples/train_and_export.js`](https://github.com/lindera/lindera/blob/main/lindera-nodejs/examples/train_and_export.js)
> を参照してください。

`train()` を使用して、種辞書とアノテーション付きコーパスから CRF モデルを学習します：

```javascript
const { train } = require("lindera");

train({
  seed: "resources/training/seed.csv",
  corpus: "resources/training/corpus.txt",
  charDef: "resources/training/char.def",
  unkDef: "resources/training/unk.def",
  featureDef: "resources/training/feature.def",
  rewriteDef: "resources/training/rewrite.def",
  output: "/tmp/model.dat",
  lambda: 1.0,
  maxIter: 100,
  maxThreads: 4,
});
```

### 学習パラメータ

| パラメータ | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `seed` | `string` | 必須 | 種辞書ファイルのパス（CSV 形式） |
| `corpus` | `string` | 必須 | アノテーション付き学習コーパスのパス |
| `charDef` | `string` | 必須 | 文字定義ファイルのパス（char.def） |
| `unkDef` | `string` | 必須 | 未知語定義ファイルのパス（unk.def） |
| `featureDef` | `string` | 必須 | 素性定義ファイルのパス（feature.def） |
| `rewriteDef` | `string` | 必須 | 書き換えルール定義ファイルのパス（rewrite.def） |
| `output` | `string` | 必須 | 学習済みモデルファイルの出力パス |
| `lambda` | `number` | `1.0` | 正則化係数（有限の 0 以上の値）。`0` でどの種類でも正則化を無効にします。L2 では MeCab の `-c C` が `1 / C` にあたり、1.0 は MeCab の `-c 1.0` |
| `maxIter` | `number` | `100` | 最大学習イテレーション数（1 以上）。目的関数が収束すると、それより前に止まります（`eta` を参照） |
| `maxThreads` | `number \| undefined` | `undefined` | スレッド数（1 以上。undefined = CPU コア数を自動検出） |
| `regularization` | `string` | `"l2"` | 正則化の種類。`lindera dictionary train --regularization` と同じく `"l1"`・`"l2"`・`"elasticnet"` のいずれかで、大文字・小文字は区別しません（`"elastic_net"`・`"elastic-net"` も Elastic Net を選びます） |
| `elasticNetL1Ratio` | `number` | `0.5` | Elastic Net 正則化の L1 の比率（0 以上 1 以下）。`0` は L2 のみ、`1` は L1 のみを使用します。`"elasticnet"` のときだけ使います |
| `eta` | `number` | `5e-5` | 収束判定の許容値（有限の 0 以上の値）。目的関数の相対変化が 3 回続けてこの値を下回ると、`maxIter` より前に止まります。`0` で判定を無効にします |

設定の値は、ファイルを読む前に検査されます。知らない `regularization` や、範囲の外の `lambda`・`elasticNetL1Ratio`・`eta` は `InvalidArg` のエラーになります。v6 のデフォルトの設定で学習するには（最初のライン探索が変わったので、モデルは v6 と一致しません。[#1290](https://github.com/lindera/lindera/issues/1290)）、`regularization: "l1"` と `lambda: 0.01` を渡し、`maxIter` だけで止めるには `eta: 0` も渡します。

### 進捗の出力

`train()` は進捗を標準出力に、L-BFGS のイテレーションごとに 1 行（`iter: 1, cost: 0.5948643217470097, best_cost: 0.5948643217470097, gamma: 0.47689090558496994` など）を標準エラーに書きます。`exportModel()` は作ったファイルを標準出力に書きます。Node.js が `node --test` のようにストリームを非ブロッキングにしていても、ブロッキングのストリームと同じように書きます。ストリームが一杯のあいだは行を受け取るまで待ち、読み手が終わったパイプのように、もう受け取れないストリームへの行は捨てて学習を続けます（[#1312](https://github.com/lindera/lindera/issues/1312)）。子プロセスで学習するプログラムは、子の両方のストリームを読み続けてください。読まないと学習が待ち続けます。

## 学習済みモデルのエクスポート

学習後、`exportModel()` を使用してモデルを辞書ソースファイルにエクスポートします：

```javascript
const { exportModel } = require("lindera");

exportModel({
  model: "/tmp/model.dat",
  output: "/tmp/dictionary_source",
  metadata: "resources/training/metadata.json",
});
```

### エクスポートパラメータ

| パラメータ | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `model` | `string` | 必須 | 学習済みモデルファイルのパス（.dat） |
| `output` | `string` | 必須 | 辞書ソースファイルの出力ディレクトリ |
| `metadata` | `string \| undefined` | `undefined` | ベースとなる metadata.json ファイルのパス |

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

モデルファイルは、このバージョンの学習で作ったものである必要があります。それより前のバージョンで書かれたモデルファイル（7.0.0 より前に書かれたものはすべて該当）は拒否され、`exportModel()` は学習のやり直しを求めるエラーで失敗します。そうしたモデルは `train()` で学習し直してください。

## 完全なワークフロー

カスタム辞書の学習と使用の完全なワークフロー：

```javascript
const {
  train,
  exportModel,
  buildDictionary,
  Metadata,
  Mode,
  TokenizerBuilder,
} = require("lindera");

// Step 1: Train the CRF model
train({
  seed: "resources/training/seed.csv",
  corpus: "resources/training/corpus.txt",
  charDef: "resources/training/char.def",
  unkDef: "resources/training/unk.def",
  featureDef: "resources/training/feature.def",
  rewriteDef: "resources/training/rewrite.def",
  output: "/tmp/model.dat",
  lambda: 1.0,
  maxIter: 100,
});

// Step 2: Export to dictionary source files
exportModel({
  model: "/tmp/model.dat",
  output: "/tmp/dictionary_source",
  metadata: "resources/training/metadata.json",
});

// Step 3: Build the dictionary from exported source files
const metadata = Metadata.fromJsonFile("/tmp/dictionary_source/metadata.json");
buildDictionary("/tmp/dictionary_source", "/tmp/dictionary", metadata);

// Step 4: Use the trained dictionary
const builder = new TokenizerBuilder();
builder.setDictionary("/tmp/dictionary");
builder.setMode(Mode.normal());
const tokenizer = builder.build();

const tokens = tokenizer.tokenize("形態素解析のテスト");
for (const token of tokens) {
  console.log(`${token.surface}\t${token.details.join(",")}`);
}
```

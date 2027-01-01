# lindera-nodejs

[Lindera](https://github.com/lindera/lindera) の Node.js バインディング。日本語形態素解析エンジン。

## 概要

lindera-nodejs は、Lindera 形態素解析エンジンへの包括的な Node.js インターフェースを提供し、日本語・韓国語・中国語のテキスト解析に対応しています。主な機能は以下の通りです:

- **多言語対応**: 日本語（IPADIC、IPADIC-NEologd、UniDic、JUMAN、SudachiDict）、韓国語（ko-dic）、中国語（CC-CEDICT、Jieba）
- **文字フィルタ**: マッピング、正規表現、Unicode 正規化、日本語踊り字処理によるテキスト前処理
- **トークンフィルタ**: 小文字化、長さフィルタリング、ストップワード、日本語固有フィルタなどの後処理フィルタ
- **柔軟な設定**: トークナイズモードやペナルティ設定のカスタマイズ
- **メタデータ対応**: 辞書スキーマとメタデータの完全な管理
- **TypeScript 対応**: すぐに使える完全な型定義を同梱

## 機能

### コアコンポーネント

- **TokenizerBuilder**: カスタマイズされたトークナイザを構築するための Fluent API
- **Tokenizer**: フィルタリング機能を統合した高性能テキストトークナイズ
- **CharacterFilter**: テキスト正規化のための前処理フィルタ
- **TokenFilter**: トークン精緻化のための後処理フィルタ
- **Metadata & Schema**: 辞書構造と設定の管理
- **Training & Export**（オプション）: コーパスデータからカスタム形態素解析モデルを学習

### 対応辞書

- **日本語**: IPADIC、IPADIC-NEologd、UniDic、UniDic CWJ、UniDic CSJ、SudachiDict、JUMAN
- **韓国語**: ko-dic
- **中国語**: CC-CEDICT、Jieba
- **カスタム**: ユーザー辞書対応

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) から入手できます。
辞書アーカイブ（例: `lindera-ipadic-*.zip`）をダウンロードし、展開したパスを指定して読み込みます。

### フィルタの種類

**文字フィルタ:**

- マッピングフィルタ（文字置換）
- 正規表現フィルタ（パターンベースの置換）
- Unicode 正規化（NFKC など）
- 日本語踊り字の正規化

**トークンフィルタ:**

- テキストの大文字・小文字変換
- 長さフィルタリング（最小/最大文字数）
- ストップワードフィルタリング
- 日本語固有フィルタ（基本形、読みなど）
- 韓国語固有フィルタ

## プロジェクト依存関係のインストール

- Node.js `^22.13.0 || >= 23.5.0` : <https://nodejs.org/>
- Rust : <https://www.rust-lang.org/tools/install>

## リポジトリのセットアップ

```shell
# Clone lindera project repository
git clone git@github.com:lindera/lindera.git
cd lindera
```

## lindera-nodejs のインストール

これらのコマンドは、npm の依存パッケージをインストールし、ライブラリをリリースビルドします。依存パッケージには `package.json` が版を固定している NAPI-RS CLI（`@napi-rs/cli`）が含まれ、`npm run build` はこの CLI を実行します。

```shell
cd lindera-nodejs
npm install
npm run build
```

デバッグビルドには、`npm run build` の代わりに `npm run build:debug` を実行します。

## クイックスタート

以下の例では CommonJS を使用していますが、ESM からも同じ名前付きエクスポートを
インポートできます:

```javascript
import { loadDictionary, Mode, Tokenizer } from "lindera";
```

### 基本的なトークナイズ

```javascript
const { loadDictionary, Mode, Tokenizer } = require("lindera");

// Load dictionary
// Load dictionary from a local path (download from GitHub Releases)
const dictionary = loadDictionary("/path/to/lindera-ipadic");

// Create a tokenizer
const tokenizer = new Tokenizer(dictionary, Mode.normal());

// Tokenize Japanese text
const text = "すもももももももものうち";
const tokens = tokenizer.tokenize(text);

for (const token of tokens) {
  console.log(`Text: ${token.surface}, Position: ${token.byteStart}-${token.byteEnd}`);
}
```

### トークンはプレーンオブジェクト

`tokenize` と `tokenizeNbest` はクラスのインスタンスではなく、プレーンな
JavaScript オブジェクトを返します。これにより大量の同期バッチ処理でも
メモリ使用量が予測可能になります。napi のクラスインスタンスはネイティブ
メモリの解放をイベントループへ遅延されるファイナライザ経由で行うため、
yield しないループでは強制 GC を挟んでもネイティブメモリが蓄積します。
一方プレーンオブジェクトは通常の GC で回収されます
（[#930](https://github.com/lindera/lindera/issues/930)）。

変換なしでシリアライズできます:

```javascript
const tokens = tokenizer.tokenize(text);

JSON.stringify(tokens);   // そのまま動作する
structuredClone(tokens);  // worker へ安全に送れる
```

個々の詳細情報は配列をインデックスして読み出します（`token.details[0]`）。
これはトークンがクラスインスタンスだった頃の `token.getDetail(0)` メソッドを
置き換えるものです（範囲外の読み出しは `null` ではなく `undefined` になります）。

### 文字フィルタの使用

```javascript
const { Mode, TokenizerBuilder } = require("lindera");

// Create tokenizer builder
const builder = new TokenizerBuilder();
builder.setMode(Mode.normal());
builder.setDictionary("/path/to/lindera-ipadic");

// Add character filters
builder.appendCharacterFilter("mapping", { mapping: { "ー": "-" } });
builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });

// Build tokenizer with filters
const tokenizer = builder.build();
const text = "テストー１２３";
const tokens = tokenizer.tokenize(text); // Will apply filters automatically
```

### トークンフィルタの使用

```javascript
const { Mode, TokenizerBuilder } = require("lindera");

// Create tokenizer builder
const builder = new TokenizerBuilder();
builder.setMode(Mode.normal());
builder.setDictionary("/path/to/lindera-ipadic");

// Add token filters
builder.appendTokenFilter("lowercase");
builder.appendTokenFilter("length", { min: 2, max: 10 });
builder.appendTokenFilter("japanese_stop_tags", {
  tags: ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"],
});

// Build tokenizer with filters
const tokenizer = builder.build();
const tokens = tokenizer.tokenize("テキストの解析");
```

### 統合パイプライン

```javascript
const { Mode, TokenizerBuilder } = require("lindera");

// Build tokenizer with integrated filters
const builder = new TokenizerBuilder();
builder.setMode(Mode.normal());
builder.setDictionary("/path/to/lindera-ipadic");

// Add character filters
builder.appendCharacterFilter("mapping", { mapping: { "ー": "-" } });
builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });

// Add token filters
builder.appendTokenFilter("lowercase");
builder.appendTokenFilter("japanese_base_form");

// Build and use
const tokenizer = builder.build();
const tokens = tokenizer.tokenize("コーヒーショップ");
```

### フィルタを単独で使う

フィルタはオブジェクトとしても作れます。トークナイザを使わずに適用することも、ビルダーに追加することもできます:

```javascript
const {
  CharacterFilter,
  TokenFilter,
  Tokenizer,
  TokenizerBuilder,
  loadDictionary,
} = require("lindera");

const dictionary = loadDictionary("/path/to/lindera-ipadic");
const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
const stopTags = new TokenFilter("japanese_stop_tags", { tags: ["助詞,係助詞"] });

// 1 つずつ適用する
const { text, correctEndOffset } = normalize.apply("㍿は本を読んだ。");
const tokens = stopTags.apply(new Tokenizer(dictionary).tokenize(text), dictionary);
console.log(correctEndOffset(tokens[0].byteEnd)); // 3。適用する前のテキストでの ㍿ の終わり

// トークナイザーに組み込む
const tokenizer = new TokenizerBuilder()
  .setDictionary(dictionary)
  .appendCharacterFilter(normalize)
  .appendTokenFilter(stopTags)
  .build();
```

### メモリからの辞書の読み込み

辞書は、ファイルの中身からも読み込めます。実行ファイルに入れたアセットや、オブジェクトストレージの中のファイルを使えます（7.5.0 より後のリリースが必要です）。

```javascript
const { Tokenizer, loadDictionaryFromBytes } = require("lindera");

const names = [
  "metadata.json", "char_def.bin", "matrix.mtx", "dict.trie", "dict.valsidx",
  "dict.vals", "dict.wordsidx", "dict.words", "unk.bin",
];

async function createTokenizer(url) {
  const files = {};
  for (const name of names) {
    const response = await fetch(`${url}/${name}`);
    if (!response.ok) {
      throw new Error(`${name}: ${response.status}`);
    }
    files[name] = await response.arrayBuffer();
  }
  return new Tokenizer(loadDictionaryFromBytes(files));
}
```

ユーザー辞書には、`loadUserDictionaryFromBytesFor`、`loadUserDictionaryFromBytes`、`loadUserDictionaryBinFromBytes` があります。ディレクトリがある場合は、使うメモリが少ない `loadDictionary` を使ってください。[メモリ上の辞書](https://lindera.github.io/lindera/ja/lindera-nodejs/dictionary_management.html#メモリ上の辞書)を参照してください。

### メタデータの操作

```javascript
const { Metadata } = require("lindera");

// Create metadata with default values
const metadata = new Metadata();
console.log(`Name: ${metadata.name}`);
console.log(`Encoding: ${metadata.encoding}`);

// Create metadata from a JSON file
const loaded = Metadata.fromJsonFile("metadata.json");
console.log(loaded.toObject());
```

## 応用的な使い方

### フィルタ設定の例

文字フィルタとトークンフィルタは、オブジェクト型の引数で設定を受け取ります:

```javascript
const { TokenizerBuilder } = require("lindera");

const builder = new TokenizerBuilder();
builder.setDictionary("/path/to/lindera-ipadic");

// Character filters with object configuration
builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });
builder.appendCharacterFilter("japanese_iteration_mark", {
  normalize_kanji: true,
  normalize_kana: true,
});
builder.appendCharacterFilter("mapping", {
  mapping: { "リンデラ": "lindera", "トウキョウ": "東京" },
});

// Token filters with object configuration
builder.appendTokenFilter("japanese_katakana_stem", { min: 3 });
builder.appendTokenFilter("length", { min: 2, max: 10 });
builder.appendTokenFilter("japanese_stop_tags", {
  tags: ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"],
});

// Filters without configuration can omit the object
builder.appendTokenFilter("lowercase");
builder.appendTokenFilter("japanese_base_form");

const tokenizer = builder.build();
```

`examples/` ディレクトリに包括的な使用例があります:

- `tokenize.js`: 基本的なトークナイズ
- `tokenize_with_filters.js`: 文字フィルタとトークンフィルタの使用
- `tokenize_with_filter_objects.js`: フィルタを単独で使う例と、トークナイザに組み込む例
- `tokenize_with_userdict.js`: カスタムユーザー辞書
- `embed/`: 実行ファイルに入れた辞書を、ファイルの中身から読み込む
- `train_and_export.js`: カスタム辞書の学習とエクスポート（`train` feature が必要）
- `tokenize_with_decompose.js`: Decompose モードのトークナイズ

## 辞書サポート

### 日本語

- **IPADIC**: 標準的な日本語辞書。一般的なテキストに適しています
- **IPADIC-NEologd**: 新語に対応した IPADIC
- **UniDic**: 詳細な形態素情報を持つ学術辞書
- **UniDic CWJ**、**UniDic CSJ**: 現代書き言葉と現代話し言葉の、新しい UniDic（それぞれ 1.2 GB）
- **SudachiDict**: 活発にメンテナンスされている語彙（上流で年数回更新）
- **JUMAN**: JUMAN の品詞を持つ辞書

### 韓国語

- **ko-dic**: 形態素解析のための標準韓国語辞書

### 中国語

- **CC-CEDICT**: コミュニティが管理する中国語-英語辞書
- **Jieba**: Jieba ベースの中国語辞書

### カスタム辞書

- ドメイン固有の用語に対応するユーザー辞書サポート
- CSV 形式で簡単にカスタマイズ可能

## 辞書の学習（実験的）

lindera-nodejs は、`train` feature（デフォルトで有効）で、アノテーション済みコーパスデータからカスタム形態素解析モデルの学習をサポートします。

### 学習サポート付きでビルド

```shell
npm run build -- --features train
```

### モデルの学習

```javascript
const { train } = require("lindera");

// Train a model from corpus
train({
  seed: "path/to/seed.csv",
  corpus: "path/to/corpus.txt",
  charDef: "path/to/char.def",
  unkDef: "path/to/unk.def",
  featureDef: "path/to/feature.def",
  rewriteDef: "path/to/rewrite.def",
  output: "model.dat",
  lambda: 1.0,
  maxIter: 100,
});
```

### 辞書ファイルのエクスポート

```javascript
const { exportModel } = require("lindera");

// Export trained model to dictionary files
exportModel({
  model: "model.dat",
  output: "exported_dict/",
  metadata: "metadata.json",
});
```

以下のファイルが生成されます:

- `lex.csv`: 語彙ファイル
- `matrix.def`: 連接コスト行列
- `unk.def`: 未知語定義
- `char.def`: 文字定義
- `feature.def`: 素性テンプレート
- `rewrite.def`: 書き換えルール
- `left-id.def`: 左文脈 ID
- `right-id.def`: 右文脈 ID
- `metadata.json`: 辞書メタデータ（指定した場合）

完全な使用例は `examples/train_and_export.js` を参照してください。

## API リファレンス

### コアクラス

- `TokenizerBuilder`: トークナイザ設定のための Fluent ビルダー
- `Tokenizer`: メインのトークナイズエンジン
- `Mode`: トークナイズモード（normal、または `Penalty` を持つ decompose）
- `Dictionary`: ロード済みのシステム辞書
- `UserDictionary`: ロード済みのユーザー辞書
- `CharacterFilter`: テキスト前処理フィルタ
- `TokenFilter`: トークン後処理フィルタ
- `Metadata`: 辞書メタデータと設定
- `Schema`: 辞書スキーマ定義

### コア型

- `Token`: テキスト、位置、言語的特徴を持つプレーンオブジェクト
- `TokenInit`: プログラムが `TokenFilter` に渡すトークンのプレーンオブジェクト。`Token` はすべて `TokenInit` として渡せる
- `FilteredText`: 文字フィルタを適用したテキストと、位置を元のテキストでの位置に直す関数を持つプレーンオブジェクト
- `NbestResult`: N-best 候補 1 件を保持するプレーンオブジェクト（`tokens` と `cost`）

### 学習関数（`train` feature が必要）

- `train()`: コーパスから形態素解析モデルを学習
- `exportModel()`: 学習済みモデルを辞書ファイルにエクスポート
- `trainChunker()`: 係り受けのモデルのうち、文の形態素を文節に区切る部分を学習
- `trainParser()`: 係り受けのモデルのうち、各文節の係り先を求める部分を学習

# Lindera Node.js サンプル

## 事前準備

- Node.js `^22.13.0 || >= 23.5.0`
- Rust ツールチェイン

以下のコマンドは、特に記載がない限りリポジトリのルート（`lindera/`）で実行してください。

## ビルド

npm 依存パッケージをインストールし、ネイティブモジュールをビルドします。依存パッケージには、`npx napi` が実行する NAPI-RS CLI（`@napi-rs/cli`）が含まれます:

```bash
cd lindera-nodejs
npm install

# IPADIC 辞書を埋め込んでビルド（debug）
npx napi build --platform -p lindera-nodejs --features embed-ipadic

# 学習機能を含めてビルド（debug）
npx napi build --platform -p lindera-nodejs --features embed-ipadic,train

# リリースビルド
npx napi build --platform --release -p lindera-nodejs --features embed-ipadic
```

## サンプル

ビルド後、`lindera-nodejs/` ディレクトリから実行します:

```bash
cd lindera-nodejs
```

### 基本的なトークナイズ

```bash
node examples/tokenize.js
```

埋め込み IPADIC 辞書を使用し、normal モード（`Mode.normal()`）で日本語テキストをトークナイズします。

### Decompose モード

```bash
node examples/tokenize_with_decompose.js
```

decompose モード（`Mode.decompose()`）でトークナイズし、複合形態素を分解します。

### フィルター付きトークナイズ

```bash
node examples/tokenize_with_filters.js
```

`TokenizerBuilder` API を使用し、文字フィルター（`unicode_normalize`、`japanese_iteration_mark`、`mapping`）とトークンフィルター（`japanese_katakana_stem`、`japanese_stop_tags`、`lowercase`、`japanese_base_form`）を適用するデモです。

### オブジェクトとしてのフィルター

```bash
node examples/tokenize_with_filter_objects.js
```

`CharacterFilter` 1 つと `TokenFilter` 2 つを、フィルターの無いトークナイザーの前後で 1 つずつ適用します。その後で、同じオブジェクトを `TokenizerBuilder` に組み込みます。どちらも同じトークンを表示します。

### ユーザー辞書

```bash
node examples/tokenize_with_userdict.js
```

標準辞書に加えて、`resources/ipadic_simple_userdic.csv` からカスタムユーザー辞書を読み込みます。

### 実行ファイルに入れた辞書

```bash
mkdir -p /path/to/app
cp examples/embed/* /path/to/app/
cp -r /path/to/lindera-ipadic /path/to/app/
cd /path/to/app
npm init -y
npm install lindera postject
node --experimental-sea-config sea-config.json
cp "$(command -v node)" tokenize
npx postject tokenize NODE_SEA_BLOB sea-prep.blob \
  --sentinel-fuse NODE_SEA_FUSE_fce680ab2cc467b6e072b8b5df1996b2
./tokenize
```

Linux（x86_64）で、Lindera のアドオンと辞書のファイルをアセットに持つ、Node.js の実行ファイル（single executable application）を作ります。プログラムは `loadDictionaryFromBytes` で、アセットの中身から辞書を読み込みます。7.5.0 より後の Lindera と、Node.js `^22.20.0 || >= 24.8.0` が必要です。ほかのプラットフォームについては、[メモリ上の辞書](../../docs/ja/src/lindera-nodejs/dictionary_management.md#メモリ上の辞書)を参照してください。

### ソースからの辞書ビルド

```bash
node examples/build_ipadic.js
```

mecab-ipadic のソース tarball をダウンロードし、Lindera 辞書をビルドします。`tar` コマンドが必要です。

### 学習とエクスポート（`train` feature が必要）

```bash
# 先に train feature を有効にしてビルド
npx napi build --platform -p lindera-nodejs --features embed-ipadic,train

node examples/train_and_export.js
```

サンプルコーパスから CRF モデルを学習し、辞書ファイルをエクスポートします。

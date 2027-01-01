# インストール

## npm からのインストール

ビルド済みパッケージが npm で公開されています：

```bash
npm install lindera
```

> [!NOTE]
> npm パッケージには辞書が含まれていません。下記の[辞書の入手](#辞書の入手)を参照してください。
> ブラウザ/WASM での利用には [lindera-wasm](../lindera-wasm/installation.md) を参照してください。

## ソースからのビルド

### 前提条件

- **Node.js** `^22.13.0 || >= 23.5.0` -- `lindera-nodejs/package.json` の `engines` の範囲（LTS バージョン推奨）
- **Rust ツールチェーン** -- [rustup](https://rustup.rs/) 経由でインストール

ネイティブアドオンをビルドする NAPI-RS CLI（`@napi-rs/cli`）は、グローバルにインストールする必要はありません。`lindera-nodejs` の devDependency なので、`npm install` がインストールします（[開発ビルド](#開発ビルド)を参照）。

## 辞書の入手

Lindera はパッケージに辞書を同梱していません。ビルド済み辞書を別途入手する必要があります。

### GitHub Releases からのダウンロード

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) ページから入手できます。辞書アーカイブをダウンロードして展開してください。アーカイブにはディレクトリが 1 つ入っています（IPADIC なら `lindera-ipadic`）：

```bash
# 例: IPADIC 辞書のダウンロードと展開
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d /path/to
```

辞書は `/path/to/lindera-ipadic` になります。プログラムは、このパスを `setDictionary` か `loadDictionary` に渡します。

ディレクトリのファイルをプログラムの実行ファイルに入れておき、その中身から辞書を読み込むこともできます。[メモリ上の辞書](./dictionary_management.md#メモリ上の辞書)を参照してください。

## 開発ビルド

lindera-nodejs をリリースモードでビルドします。`npm install` は、`package.json` が版を固定している NAPI-RS CLI（`@napi-rs/cli`）もインストールし、`npm run build` はこの CLI を実行します：

```bash
cd lindera-nodejs
npm install
npm run build
```

デバッグビルドには、`npm run build` の代わりに `npm run build:debug` を実行します。

または、プロジェクトの Makefile でも同じリリースビルドができます：

```bash
make build-lindera-nodejs
```

### 学習機能付きビルド

`train` feature を有効にすると、CRF ベースの辞書学習機能が利用可能になります。デフォルトで有効になっています：

```bash
npm run build -- --features train
```

## Feature フラグ

| Feature | 説明 | デフォルト |
| --- | --- | --- |
| `train` | CRF 学習機能 | 有効 |
| `dependency` | トークンフィルター `japanese_dependency`（文節の係り受け解析）。モデルは入っていない | 有効 |
| `embed-ipadic` | 日本語辞書（IPADIC）をバイナリに埋め込み | 無効 |
| `embed-unidic` | 日本語辞書（UniDic）をバイナリに埋め込み | 無効 |
| `embed-unidic-cwj` | 日本語辞書（UniDic CWJ、1.2 GB）をバイナリに埋め込み | 無効 |
| `embed-unidic-csj` | 日本語辞書（UniDic CSJ、1.2 GB）をバイナリに埋め込み | 無効 |
| `embed-sudachidict` | 日本語辞書（SudachiDict）をバイナリに埋め込み | 無効 |
| `embed-jumandic` | 日本語辞書（JUMAN）をバイナリに埋め込み | 無効 |
| `embed-ipadic-neologd` | 日本語辞書（IPADIC NEologd）をバイナリに埋め込み | 無効 |
| `embed-ko-dic` | 韓国語辞書（ko-dic）をバイナリに埋め込み | 無効 |
| `embed-cc-cedict` | 中国語辞書（CC-CEDICT）をバイナリに埋め込み | 無効 |
| `embed-jieba` | 中国語辞書（Jieba）をバイナリに埋め込み | 無効 |
| `embed-cjk` | 全 CJK 辞書をバイナリに埋め込み（IPADIC、ko-dic、Jieba） | 無効 |
| `embed-dependency-ipadic` | `japanese_dependency` の IPADIC 用のモデルをバイナリに埋め込み | 無効 |
| `embed-dependency-unidic`、`embed-dependency-unidic-cwj`、`embed-dependency-unidic-csj` | `japanese_dependency` の、それぞれの UniDic 用のモデルをバイナリに埋め込み | 無効 |

複数の feature を組み合わせることができます：

```bash
npm run build -- --features "train,embed-ipadic,embed-ko-dic"
```

> [!TIP]
> 辞書をバイナリに直接埋め込みたい場合（上級者向け）は、対応する `embed-*` feature フラグを有効にしてビルドし、`embedded://` スキームでロードしてください：
>
> ```javascript
> const dictionary = loadDictionary("embedded://ipadic");
> ```
>
> 詳細は [Feature フラグ](../development/feature_flags.md) を参照してください。

## インストールの確認

インストール後、Node.js で lindera が利用可能であることを確認します：

```javascript
const lindera = require("lindera");

console.log(lindera.version());
```

> [!NOTE]
> npm パッケージ `lindera` の `exports` マップは `types` / `import` / `require` の各条件を宣言しているため、
> CommonJS（`require("lindera")`）からも ES モジュール（`import { TokenizerBuilder } from "lindera"`）からも
> そのまま読み込めます。

最小の ESM の例：

```javascript
import { TokenizerBuilder } from "lindera";

console.log(typeof TokenizerBuilder); // "function"
```

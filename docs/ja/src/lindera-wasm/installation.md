# インストール

## 前提条件

- [Rust](https://www.rust-lang.org/tools/install)（stable ツールチェーン）
- [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/)（v0.10 以降）

## 辞書の入手

Lindera WASM はデフォルトで辞書を同梱しません。ブラウザ環境では、ページを配信するサイトから辞書を実行時にダウンロードし、ブラウザの OPFS（Origin Private File System）に保存する方法を推奨します。

### 辞書を自分のサイトに置く

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) ページにあります。使っている `lindera-wasm` と同じバージョンの辞書のアーカイブ（IPADIC なら `lindera-ipadic-<version>.zip`）をダウンロードし、ページを配信するサイトに置いてください。

ページが GitHub から直接ダウンロードすることはできません。GitHub の応答には、別のサイトのページに読み取りを許可するヘッダー（`Access-Control-Allow-Origin`。[CORS](https://developer.mozilla.org/ja/docs/Web/HTTP/Guides/CORS) を参照）が無いので、ブラウザが応答を拒み、`downloadDictionary()` は失敗します。

ページは、OPFS ヘルパーで自分のサイトからアーカイブをダウンロードし、ファイルをブラウザに保存します：

```javascript
import { downloadDictionary, hasDictionary } from 'lindera-wasm/opfs';

if (!await hasDictionary("ipadic")) {
    await downloadDictionary("/dictionaries/lindera-ipadic-<version>.zip", "ipadic");
}
```

開発中は、コピーの代わりに、開発用サーバーのプロキシも使えます。[サンプル](https://github.com/lindera/lindera/tree/main/lindera-wasm/example)に、webpack-dev-server の設定例があります。

詳細は [OPFS 辞書ストレージ](./opfs.md) を参照してください。

## wasm-pack によるビルド

公開されている npm パッケージと同じ構成でビルドするには、`web` ターゲットを使用します：

```bash
wasm-pack build --target web
```

出力は `lindera-wasm` クレート内の `pkg/` ディレクトリに書き込まれます。出力に OPFS ヘルパーは入りません。`pkg/opfs.js` からインポートするには、`pkg/` にコピーしてください：

```bash
cp js/opfs.js js/opfs.d.ts pkg/
```

独自のビルドが必要なら、wasm-pack のほかのターゲット（`--target nodejs` など）も使えますが、この文書は `web` ターゲットのビルドを前提にしています。

## なぜ web ターゲットのみなのか（bundler ではなく）

wasm-pack のデフォルトの `--target` は `bundler` ですが、公開されている `lindera-wasm` パッケージは意図的に `--target web` でビルドしています。ターゲット名はやや誤解を招きやすいため、それぞれの実態を説明します：

- `--target bundler`（wasm-pack のデフォルト）は、`.wasm` ファイルを ES モジュールとして直接 `import` する JavaScript を生成します。これはまだ標準化が完了していない WebAssembly ESM integration 提案に依存しており、実際にこの出力を解釈できるのは事実上 `asyncWebAssembly` experiment を有効にした Webpack だけです。このデフォルトは Webpack が支配的だった時代の名残であり、「bundler 汎用」という名前に反して実態は Webpack 専用に近い出力です。たとえば Vite で利用するには追加プラグイン（`vite-plugin-wasm` と top-level-await 対応）が必要です。
- `--target web` は標準技術のみで構成されたコードを生成します。`.wasm` ファイルは `new URL('lindera_wasm_bg.wasm', import.meta.url)` で解決され、明示的な非同期 init 関数の中で `fetch` + `WebAssembly.instantiateStreaming` により読み込まれます。ビルドステップなしでブラウザのネイティブ ES モジュールとして動作するほか、モダンなバンドラー（Vite、Webpack 5）は `new URL(..., import.meta.url)` パターンを認識して `.wasm` ファイルをアセットとして配置します。Rollup では、ファイルをバンドルの隣に自分でコピーします。唯一のコストは、API を使う前に一度 `await __wbg_init()` を呼ぶ必要があることです。

まとめると、bundler ターゲットは Webpack に限ればゼロコンフィグですが、web ターゲットは明示的な init 呼び出し 1 回のコストでどこでも動きます。v5 までは両方のビルド（`lindera-wasm-web` と `lindera-wasm-bundler`）を公開していましたが、v6 からは可搬性の高い単一ビルドに統合しました。`lindera-wasm-bundler` からの移行は [v5 から v6 への移行ガイド](../migration_v5_to_v6.md)を参照してください。

## 利用可能な Feature フラグ（上級者向け）

辞書を WASM バイナリに直接埋め込みたい上級者向けに、以下の feature フラグが利用できます。バイナリサイズが大幅に増加しますが、実行時の辞書ダウンロードが不要になります。

| Feature | 辞書 | 言語 |
| --- | --- | --- |
| `embed-ipadic` | IPADIC | 日本語 |
| `embed-unidic` | UniDic | 日本語 |
| `embed-sudachidict` | SudachiDict | 日本語（注意: 約570MB、WASMでは通常非現実的） |
| `embed-jumandic` | JUMAN 辞書 | 日本語（注意: 125 MB） |
| `embed-ko-dic` | ko-dic | 韓国語 |
| `embed-cc-cedict` | CC-CEDICT | 中国語 |
| `embed-jieba` | Jieba | 中国語 |
| `embed-cjk` | IPADIC + ko-dic + Jieba | CJK（全言語） |

UniDic CWJ と UniDic CSJ の `embed-unidic-cwj`・`embed-unidic-csj` はありません。どちらも辞書が 1.2 GB あり、WASM には現実的でないためです（[#216](https://github.com/lindera/lindera/issues/216)、[#1358](https://github.com/lindera/lindera/issues/1358)）。

トークンフィルター `japanese_dependency` は、どのビルドにも入っています（`dependency` feature。デフォルトで有効）。モデルは入っていません。`embed-dependency-ipadic`・`embed-dependency-unidic`・`embed-dependency-unidic-cwj`・`embed-dependency-unidic-csj` で、それぞれの辞書用のモデルを埋め込めます。

複数の feature フラグを有効にして複数の辞書を組み合わせることができます：

```bash
wasm-pack build --target web --features embed-ipadic,embed-ko-dic
```

## npm パッケージの命名規則

スコープなしの `lindera-wasm-*` プレフィックスは Lindera プロジェクトの名前空間です。辞書を埋め込んだ独自ビルドを npm に公開する場合は、公式パッケージとの誤認を避けるため、必ず自分のスコープ配下の名前で公開してください：

```text
@your-scope/lindera-wasm-{dict}
```

例：

- `@your-scope/lindera-wasm-ipadic`
- `@your-scope/lindera-wasm-unidic`
- `@your-scope/lindera-wasm-cjk`

公開前にパッケージ名を設定するには、生成された `pkg/package.json` の `name` フィールドを編集します。あわせて、その `files` に `snippets` を加えてください。パッケージには、wasm-bindgen が `pkg/snippets/` に置く JavaScript（トークンのオブジェクトを作る関数）が必要ですが、wasm-pack が書く `files` にはこのディレクトリが入っていません。tarball に入ったことは `npm pack --dry-run` で確かめられます。なお、辞書を埋め込んだパッケージは辞書の再配布にあたるため、各辞書のライセンス条件（帰属表示など）にも従ってください。

> [!NOTE]
> 本プロジェクトのリリースワークフロー（`.github/workflows/release.yml`）が実際にビルドして npm に公開しているのは、`embed-*` feature を一切使わずに `web` ターゲットでビルドした `lindera-wasm` という汎用パッケージのみです。`lindera-wasm-ipadic` のようなスコープなしの辞書名付きパッケージ名は、v3 以前のリリースの名残としてプロジェクトが確保しているもので、現在は更新されていません。第三者がこれらの名前で公開することはできません（しないでください）。本ドキュメント内でのこれらの名前は、対応する `embed-*` feature（上記の[利用可能な Feature フラグ](#利用可能な-feature-フラグ上級者向け)を参照）でローカルビルドした場合の説明用の例に過ぎません。

## npm からのインストール

ビルド済みパッケージが npm で公開されています：

```bash
npm install lindera-wasm
```

または yarn で：

```bash
yarn add lindera-wasm
```

`web` ターゲットのビルドなので、API を使う前に、デフォルトエクスポートの非同期の init 関数を一度呼び出します：

```javascript
import __wbg_init, { TokenizerBuilder } from 'lindera-wasm';

await __wbg_init();
```

ブラウザから直接使うとき（ネイティブ ES モジュール）も、バンドラーを通すときも同じです。Webpack・Vite・Rollup での使い方は[ブラウザでの使用](./browser_usage.md)を参照してください。

> [!NOTE]
> npm パッケージには辞書が含まれていません。OPFS ヘルパーを使用して辞書を実行時にダウンロードしてください。詳細は [OPFS 辞書ストレージ](./opfs.md) を参照してください。

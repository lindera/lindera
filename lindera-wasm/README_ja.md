# lindera-wasm

Lindera の WebAssembly 版

![Screenshot from 2025-09-13 23-05-49](https://github.com/user-attachments/assets/a6ca165a-825c-4260-ba52-d76cd262a21f)

## デモアプリケーション

- <https://lindera.github.io/lindera/demo/>

## npm

- <https://www.npmjs.com/package/lindera-wasm> — Lindera WASM（`web` ターゲットでビルド）

## 辞書

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) から入手できます。
辞書アーカイブ（例: `lindera-ipadic-*.zip`）をダウンロードして、ページを配信するサイトに置き、OPFS ヘルパーを使用してランタイムで読み込みます。GitHub は CORS のヘッダーを返さないので、ページが GitHub から直接ダウンロードすることはできません。
辞書のダウンロードと読み込みの動作デモは[サンプルアプリケーション](example/)を参照してください。

## 使い方

### Web での使用

ブラウザ環境では `lindera-wasm` パッケージを使用します。
辞書は、ランタイムでファイルの中身から読み込みます。OPFS ヘルパーが、自分のサイトからアーカイブをダウンロードしてブラウザに保存し、`loadDictionaryFromBytes()` がそのファイルを受け取ります。

パッケージは `web` ターゲットでビルドされているため、使用前にデフォルトエクスポートの非同期初期化関数（下記の `__wbg_init`）を必ず呼び出してください。

```js
import __wbg_init, { Mode, TokenizerBuilder, loadDictionaryFromBytes, version } from 'lindera-wasm';
import { downloadDictionary, hasDictionary, loadDictionaryFiles } from 'lindera-wasm/opfs';

async function main() {
    await __wbg_init();

    // Download the dictionary of the release of this package from your site,
    // the first time only. A dictionary has the format of its release, so the
    // name it is kept under has the version.
    const v = version();
    const name = `ipadic-${v}`;
    if (!await hasDictionary(name)) {
        await downloadDictionary(`/dictionaries/lindera-ipadic-${v}.zip`, name);
    }

    // Load dictionary from OPFS
    const files = await loadDictionaryFiles(name);
    const dict = loadDictionaryFromBytes(files);

    const builder = new TokenizerBuilder();
    builder.setDictionaryInstance(dict);
    builder.setMode(Mode.normal());
    const tokenizer = builder.build();

    const tokens = tokenizer.tokenize("すもももももももものうち");
    tokens.forEach(token => {
        console.log(`${token.surface}: ${token.details.join(", ")}`);
    });
}

main();
```

ダウンロードがファイルの保存の途中で終わると、ファイルがそろっていなくても `hasDictionary()` は `true` を返し、辞書の読み込みは失敗します。`lindera-wasm/opfs` の `removeDictionary(name)` を呼んでから、もう一度ダウンロードしてください。

`loadDictionaryFromBytes(files)` の形を使うには、7.5.0 より後のリリースが必要です。7.5.0 では、[ファイルを 1 つずつ引数で渡して](https://lindera.github.io/lindera/ja/lindera-wasm/dictionary_management.html#ファイルを-1-つずつ引数で渡す)ください。

### バンドラでの使用（Vite、Webpack など）

バンドラ環境でも同じ `lindera-wasm` パッケージを使用します。
Vite と Webpack 5 は、`.wasm` ファイルの設定なしで `web` ターゲットのビルドを扱えます。Rollup では、`lindera_wasm_bg.wasm` をバンドルの隣に自分でコピーしてください。
上記と同様に、使用前にデフォルトエクスポートの初期化関数を呼び出してください。
辞書の読み込み方法は上記の Web での使用と同じです。

### トークンのプロパティ

各トークンオブジェクトには以下のプロパティがあります:

| プロパティ | 型 | 説明 |
| -------- | ---- | ----------- |
| `surface` | `string` | トークンの表層形 |
| `byteStart` | `number` | 元テキスト内の開始バイト位置 |
| `byteEnd` | `number` | 元テキスト内の終了バイト位置 |
| `position` | `number` | トークンの位置インデックス |
| `positionLength` | `number` | トークンが占める位置の数。ふつうは 1 で、フィルターが複数のトークンから作ったトークンと、部分と一緒に残したトークンでは 2 以上になる |
| `wordId` | `number` | 辞書内の単語 ID |
| `isUnknown` | `boolean` | 未知語かどうか |
| `details` | `string[]` | 形態素詳細の配列 |
| `dependency` | `object`（省略可） | トークンの文節とその係り先。トークンフィルター `japanese_dependency` を使ったときだけ入る |

トークンはクラスのインスタンスではなくプレーンな JavaScript オブジェクトです。
`details` は直接インデックスし（`token.details[0]`）、`JSON.stringify` にはそのまま渡せます。

### フィルターを単独で使う

フィルターはオブジェクトとしても作れます。トークナイザーを使わずに適用することも、ビルダーに追加することもできます。上の例の `dict` を使います:

```js
import { CharacterFilter, TokenFilter, Tokenizer, TokenizerBuilder } from 'lindera-wasm';

const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
const stopTags = new TokenFilter("japanese_stop_tags", { tags: ["助詞,係助詞"] });

// 1 つずつ使う
const { text, correctEndOffset } = normalize.apply("㍿は本を読んだ。");
const tokens = stopTags.apply(new Tokenizer(dict).tokenize(text), dict);
console.log(correctEndOffset(tokens[0].byteEnd)); // 3: フィルターを適用する前のテキストでの ㍿ の終わり

// トークナイザーに組み込む
const tokenizer = new TokenizerBuilder()
    .setDictionary(dict)
    .appendCharacterFilter(normalize)
    .appendTokenFilter(stopTags)
    .build();
```

### Vite プロジェクトの場合

`optimizeDeps` でこのパッケージを除外する必要があります:

```js
// vite.config.js
import { defineConfig } from 'vite'

export default defineConfig({
  optimizeDeps: {
    exclude: [
      "lindera-wasm"
    ]
  },
})
```

### ブラウザ拡張機能の開発

vite.config.js で `cors` 設定を行います:

```js
// vite.config.js
import { defineConfig } from 'vite'

export default defineConfig({
  server: {
    cors: {
      origin: [
        /chrome-extension:\/\//,
      ],
    },
  },
})
```

また、manifest.json の `content_security_policy` に `wasm-unsafe-eval` を含める必要があります:

```json
"content_security_policy": {
  "extension_pages": "script-src 'self' 'wasm-unsafe-eval';"
}
```

## 開発

### プロジェクト依存関係のインストール

- wasm-pack : <https://wasm-bindgen.github.io/wasm-pack/installer/>

### リポジトリのセットアップ

```shell
# Clone the Lindera project repository
% git clone git@github.com:lindera/lindera.git
% cd lindera
```

### プロジェクトのビルド

```shell
% make build-lindera-wasm
```

### テストの実行

```shell
% make test-lindera-wasm
```

### サンプル Web アプリケーションのビルド

```shell
% make build-lindera-wasm-example
```

### サンプル Web アプリケーションの実行

```shell
% make run-lindera-wasm-example
```

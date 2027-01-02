# OPFS 辞書ストレージ

Lindera WASM は、Web ブラウザでの辞書の永続キャッシュのために OPFS（Origin Private File System）ヘルパーユーティリティを提供します。辞書を一度ダウンロードすれば、WASM バイナリに埋め込むことなく、セッションをまたいで再利用できます。

## 概要

OPFS ヘルパーは、WASM パッケージとともに別の JavaScript モジュール（`opfs.js`）として配布されます。ブラウザの Origin Private File System を使用して、辞書のダウンロード、保存、読み込み、管理を行う関数を提供します。

辞書は OPFS パス `lindera/dictionaries/<name>/` に保存されます。

## インポート

```javascript
import { downloadDictionary, loadDictionaryFiles, removeDictionary,
         listDictionaries, hasDictionary } from 'lindera-wasm/opfs';
```

## 関数

### `downloadDictionary(url, name, options?)`

辞書の zip アーカイブをダウンロードし、展開して、ファイルを OPFS に保存します。

アーカイブは、必要な 9 つの辞書ファイルを含む zip ファイルである必要があります。サブディレクトリにネストされていても構いません。

同じ名前の辞書がすでに保存されていれば、ファイルを保存する直前に削除します。そのため、保存に失敗したり、途中で終わったりすると、その名前の辞書は、古いものも新しいものも無い状態になります。

- **引数**:
  - `url` (string) -- 辞書 zip アーカイブの URL。ページと同じサイトか、ページに読み取りを許可するサイトの URL。GitHub Releases は許可していない（[辞書を自分のサイトに置く](./installation.md#辞書を自分のサイトに置く)を参照）
  - `name` (string) -- 辞書の保存名（例: `"ipadic"`）
  - `options` (object, 省略可):
    - `onProgress` (function) -- 進捗コールバック
    - `fetchInit` (`RequestInit`, 省略可) -- `fetch()` にそのまま渡す追加オプション（カスタムヘッダー、認証情報、`AbortSignal` など）
- **戻り値**: `Promise<void>`

```javascript
await downloadDictionary(
    "https://example.com/ipadic.zip",
    "ipadic",
    {
        onProgress: (progress) => {
            switch (progress.phase) {
                case "downloading":
                    console.log(`Downloading: ${progress.loaded}/${progress.total} bytes`);
                    break;
                case "extracting":
                    console.log("Extracting archive...");
                    break;
                case "storing":
                    console.log("Storing in OPFS...");
                    break;
                case "complete":
                    console.log("Done!");
                    break;
            }
        },
    },
);
```

#### 進捗コールバック

`onProgress` コールバックは以下の形式のオブジェクトを受け取ります:

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `phase` | `string` | `"downloading"`、`"extracting"`、`"storing"`、または `"complete"` |
| `loaded` | `number \| undefined` | ダウンロード済みバイト数（`"downloading"` フェーズのみ） |
| `total` | `number \| undefined` | 合計バイト数（判明している場合、`"downloading"` フェーズのみ） |

### `loadDictionaryFiles(name)`

OPFS から辞書ファイルを `Uint8Array` 値のオブジェクトとして読み込みます。

返されたオブジェクトは、7.5.0 より後のリリースでは `loadDictionaryFromBytes()` にそのまま渡すことができます。7.5.0 では、[ファイルを 1 つずつ引数で渡して](./dictionary_management.md#ファイルを-1-つずつ引数で渡す)ください。

- **引数**: `name` (string) -- 辞書名（例: `"ipadic"`）
- **戻り値**: `Promise<DictionaryFiles>`

```javascript
const files = await loadDictionaryFiles("ipadic");
```

#### DictionaryFiles

ファイルの名前と、その中身（`Uint8Array`）を持つオブジェクトです。

| プロパティ | 7.5.0 までのプロパティ | 中身 |
| --- | --- | --- |
| `"metadata.json"` | `metadata` | 辞書のメタデータ |
| `"dict.trie"` | `dictTrie` | 文字単位のダブル配列トライ |
| `"dict.valsidx"` | `dictValsIdx` | 単語値インデックス |
| `"dict.vals"` | `dictVals` | 単語値データ |
| `"dict.wordsidx"` | `dictWordsIdx` | 単語詳細インデックス |
| `"dict.words"` | `dictWords` | 単語詳細 |
| `"matrix.mtx"` | `matrixMtx` | 連接コスト行列 |
| `"char_def.bin"` | `charDef` | 文字定義 |
| `"unk.bin"` | `unk` | 未知語辞書 |

ファイルの名前のプロパティがあるのは、7.5.0 より後のリリースです。そのリリースには、7.5.0 までのプロパティもあり、同じ配列を指します。7.5.0 までのプロパティは非推奨で、v8.0.0 で削除します。

同じ配列が 2 つずつあるので、ファイルを Worker に移す（transfer する）プログラムでは、バッファーを 1 回ずつ並べてください。

```javascript
const buffers = new Set(Object.values(files).map((content) => content.buffer));
worker.postMessage(files, [...buffers]);
```

### `removeDictionary(name)`

OPFS から辞書を削除します。ダウンロードが途中で終わった辞書の残りも削除します。

- **引数**: `name` (string) -- 削除する辞書名
- **戻り値**: `Promise<void>`

```javascript
await removeDictionary("ipadic");
```

### `listDictionaries()`

OPFS に保存されているすべての辞書（`hasDictionary()` が `true` になるもの）を一覧表示します。

- **戻り値**: `Promise<string[]>` -- 辞書名の配列

```javascript
const names = await listDictionaries();
console.log(names); // 例: ["ipadic", "unidic"]
```

### `hasDictionary(name)`

OPFS に、すべてのファイルがそろった辞書が存在するかどうかを確認します。

- **引数**: `name` (string) -- 確認する辞書名
- **戻り値**: `Promise<boolean>`

```javascript
if (await hasDictionary("ipadic")) {
    console.log("Dictionary is cached");
}
```

タブを閉じた、保存領域が足りなかったなどの理由で、`downloadDictionary()` がファイルの保存の途中で終わったときは、`false` を返します。そのため、下の[ワークフロー](#完全なワークフロー)のように、`hasDictionary()` が `false` のときに辞書をダウンロードするプログラムは、次にページを開いたときにダウンロードをやり直します。ほかのタブがその辞書を保存している間は、終わるまで待ってから結果を返します。

この動作には、7.5.0 より後のリリースが必要です。7.5.0 までの `hasDictionary()` は、保存を始めた時点から `true` を返し、保存が途中で終わった辞書の読み込みは失敗します。

## 完全なワークフロー

OPFS ベースの辞書を使用する一般的なワークフロー:

```javascript
import __wbg_init, { Mode, TokenizerBuilder, loadDictionaryFromBytes } from 'lindera-wasm';
import { downloadDictionary, loadDictionaryFiles, hasDictionary } from 'lindera-wasm/opfs';

async function main() {
    await __wbg_init();

    const DICT_NAME = "ipadic";
    const DICT_URL = "/dictionaries/lindera-ipadic-<version>.zip";

    // キャッシュされていない場合は辞書をダウンロード
    if (!await hasDictionary(DICT_NAME)) {
        await downloadDictionary(DICT_URL, DICT_NAME, {
            onProgress: ({ phase, loaded, total }) => {
                if (phase === "downloading" && total) {
                    console.log(`${(loaded / total * 100).toFixed(1)}%`);
                }
            },
        });
    }

    // OPFS から辞書を読み込み
    const files = await loadDictionaryFiles(DICT_NAME);
    const dictionary = loadDictionaryFromBytes(files);

    // トークナイザーを構築
    const builder = new TokenizerBuilder();
    builder.setDictionaryInstance(dictionary);
    builder.setMode(Mode.normal());
    const tokenizer = builder.build();

    // トークナイズ
    const tokens = tokenizer.tokenize("形態素解析を行います");
    tokens.forEach(token => {
        console.log(`${token.surface}\t${token.details.join(',')}`);
    });
}

main();
```

## 必要な辞書ファイル

有効な辞書アーカイブには以下の 9 ファイルが含まれている必要があります:

| ファイル | 説明 |
| --- | --- |
| `metadata.json` | 辞書メタデータ（名前、エンコーディング、スキーマなど） |
| `dict.trie` | 文字単位のダブル配列トライ構造 |
| `dict.valsidx` | 単語値インデックス |
| `dict.vals` | 単語値データ |
| `dict.wordsidx` | 単語詳細インデックス |
| `dict.words` | 単語詳細（形態素素性） |
| `matrix.mtx` | 連接コスト行列 |
| `char_def.bin` | 文字カテゴリ定義 |
| `unk.bin` | 未知語辞書 |

## ブラウザ互換性

OPFS は[安全なコンテキスト](https://developer.mozilla.org/ja/docs/Web/Security/Secure_Contexts)（HTTPS または localhost）が必要です。`downloadDictionary()` は、ほかの関数より新しいブラウザが必要です。ファイルを [`createWritable()`](https://developer.mozilla.org/en-US/docs/Web/API/FileSystemFileHandle/createWritable) で書き、アーカイブを [`DecompressionStream`](https://developer.mozilla.org/ja/docs/Web/API/DecompressionStream) の `"deflate-raw"` 形式で展開するためです。それぞれに対応した最初のバージョンは、次のとおりです（MDN の互換性データ）:

| ブラウザ | OPFS | `createWritable()` | `"deflate-raw"` | `downloadDictionary()` に必要なバージョン |
| --- | --- | --- | --- | --- |
| Chrome、Edge | 86 | 86 | 103 | 103 |
| Firefox | 111 | 111 | 113 | 113 |
| Safari | 15.2 | 26 | 16.4 | 26 |

# 辞書管理

## OPFS からの辞書読み込み

WASM で辞書を使用する推奨方法は、[GitHub Releases](https://github.com/lindera/lindera/releases) からダウンロードし、OPFS 経由で読み込むことです。これにより、WASM バイナリに大きな辞書を埋め込む必要がなくなります。

### バイトデータからの読み込み

`loadDictionaryFromBytes(files)` は、辞書をファイルの中身から読み込みます。中身は、OPFS などのブラウザストレージから読むか、`fetch` でダウンロードします。

この形を使うには、7.5.0 より後のリリースが必要です。7.5.0 では、[ファイルを 1 つずつ引数で渡して](#ファイルを-1-つずつ引数で渡す)ください。

#### `loadDictionaryFromBytes(files)`

- **パラメータ**: `files` (`Record<string, Uint8Array | ArrayBuffer>`) -- ビルド済みの辞書のディレクトリにあるファイルの名前と、その中身を持つオブジェクト。[9 個のファイル](./opfs.md#必要な辞書ファイル)がすべて必要です。`NOTICE.txt` など、ほかのファイルは無視します。`Map` は受け取りません。`Object.fromEntries(map)` でオブジェクトにしてください。
- **戻り値**: `Dictionary`

```javascript
import { loadDictionaryFromBytes, Mode, TokenizerBuilder } from 'lindera-wasm';
import { loadDictionaryFiles } from 'lindera-wasm/opfs';

// OPFS から辞書ファイルを読み込む
const files = await loadDictionaryFiles("ipadic");

// バイトデータから Dictionary を作成
const dictionary = loadDictionaryFromBytes(files);

// TokenizerBuilder で使用
const builder = new TokenizerBuilder();
builder.setDictionaryInstance(dictionary);
builder.setMode(Mode.normal());
const tokenizer = builder.build();
```

OPFS を使わずに、サーバーからファイルを取得することもできます。

```javascript
const names = [
    "metadata.json", "dict.trie", "dict.valsidx", "dict.vals", "dict.wordsidx",
    "dict.words", "matrix.mtx", "char_def.bin", "unk.bin",
];
const files = {};
for (const name of names) {
    const response = await fetch(`/dictionaries/ipadic/${name}`);
    if (!response.ok) {
        throw new Error(`${name}: HTTP ${response.status}`);
    }
    files[name] = await response.arrayBuffer();
}
const dictionary = loadDictionaryFromBytes(files);
```

中身は WebAssembly のメモリにコピーするので、関数から戻った後は、プログラムの側で手放してかまいません。

#### ファイルを 1 つずつ引数で渡す

7.5.0 までの `loadDictionaryFromBytes` は、9 個のファイルの中身を 9 個の引数で受け取ります。どれも `Uint8Array` です。

```javascript
const dictionary = loadDictionaryFromBytes(
    files.metadata,     // metadata.json
    files.dictTrie,     // dict.trie
    files.dictValsIdx,  // dict.valsidx
    files.dictVals,     // dict.vals
    files.dictWordsIdx, // dict.wordsidx
    files.dictWords,    // dict.words
    files.matrixMtx,    // matrix.mtx
    files.charDef,      // char_def.bin
    files.unk,          // unk.bin
);
```

7.5.0 より後のリリースでも、この形で呼べます。ただし、コンソールに警告が出ます。v8.0.0 で削除します。

ダウンロードとキャッシュを含む完全なワークフローは [OPFS 辞書ストレージ](./opfs.md) を参照してください。

## 埋め込み辞書（上級者向け）

`embed-*` feature フラグ付きでビルドした場合、`embedded://` URI スキームで埋め込み辞書を読み込めます。WASM バイナリのサイズが大幅に増加します。

> [!NOTE]
> 以下の例の `@your-scope/lindera-wasm-ipadic` は、`embed-ipadic` feature でローカルビルドし、[npm パッケージの命名規則](./installation.md#npm-パッケージの命名規則) に従って名前を付けた自分のパッケージです。このプロジェクトが公開しているのは、辞書を含まない `lindera-wasm` だけです。npm にある scope の無い `lindera-wasm-ipadic` などは古い 2.x のビルドで、このパッケージではありません。

### 埋め込み辞書の読み込み

```javascript
import { loadDictionary } from '@your-scope/lindera-wasm-ipadic';

const dictionary = loadDictionary("embedded://ipadic");
```

利用可能な埋め込み辞書の URI（ビルド時に有効にした feature に依存）：

| URI | Feature フラグ |
| --- | --- |
| `embedded://ipadic` | `embed-ipadic` |
| `embedded://unidic` | `embed-unidic` |
| `embedded://sudachidict` | `embed-sudachidict` |
| `embedded://jumandic` | `embed-jumandic` |
| `embedded://ko-dic` | `embed-ko-dic` |
| `embedded://cc-cedict` | `embed-cc-cedict` |
| `embedded://jieba` | `embed-jieba` |

### TokenizerBuilder での使用

```javascript
const builder = new TokenizerBuilder();
builder.setDictionary("embedded://ipadic");
builder.setMode(Mode.normal());
const tokenizer = builder.build();
```

### Tokenizer コンストラクタでの使用

```javascript
import { loadDictionary, Mode, Tokenizer } from '@your-scope/lindera-wasm-ipadic';

const dictionary = loadDictionary("embedded://ipadic");
const tokenizer = new Tokenizer(dictionary, Mode.normal());
```

## Dictionary クラス

`Dictionary` クラスは、読み込み済みの形態素解析辞書を表します。

### プロパティ

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `name` | `string` | 辞書名（例: `"ipadic"`） |
| `encoding` | `string` | 辞書の文字エンコーディング |
| `metadata` | `Metadata` | 完全なメタデータオブジェクト |

```javascript
console.log(dictionary.name);     // "ipadic"
console.log(dictionary.encoding); // "UTF-8"
```

## ユーザー辞書

ユーザー辞書を使用すると、システム辞書にないカスタム語彙を追加できます。

WebAssembly にはファイルシステムが無いため、ユーザー辞書は JavaScript 側で
取得した**バイト列**（`fetch`・`<input type="file">`・OPFS）から読み込みます。

### CSV バイト列からのユーザー辞書の読み込み

ユーザー辞書を組み合わせるシステム辞書を渡してください。CSV はそのスキーマで
解釈し、その接続コスト行列と照らして確認します。CSV の内容は UTF-8 である必要が
あります。

```javascript
import { loadUserDictionaryFromBytesFor } from 'lindera-wasm';

const response = await fetch('/dictionaries/user_dict.csv');
const csvBytes = new Uint8Array(await response.arrayBuffer());
const userDict = loadUserDictionaryFromBytesFor(csvBytes, dictionary);
```

7.5.0 より後のリリースでは、ユーザー辞書を読み込む関数は `ArrayBuffer` も受け
取るので、`response.arrayBuffer()` の結果をそのまま渡せます。7.5.0 は、
`ArrayBuffer` を空のファイルとして読みます。

文脈 ID が行列の範囲外にある行は、その CSV の行番号と表層形を示すエラーになります
（[文脈 ID](../concepts/user_dictionary.md#文脈-id) を参照）。辞書は借用する
だけなので、その後も `Tokenizer` に渡せます。

`loadUserDictionaryFromBytes(csv, metadata)` は、メタデータ（例:
`dictionary.metadata`）だけで CSV をビルドします。文脈 ID はシステム辞書と
組み合わせるときに確認し、エラーは見出し語をその単語 ID で示します。

OPFS 上のファイルも同じ形で使えます：

```javascript
const root = await navigator.storage.getDirectory();
const handle = await root.getFileHandle('user_dict.csv');
const csvBytes = new Uint8Array(await (await handle.getFile()).arrayBuffer());
const userDict = loadUserDictionaryFromBytesFor(csvBytes, dictionary);
```

### ビルド済みユーザー辞書（`.bin`）の読み込み

`lindera dictionary build --user` でコンパイルしたユーザー辞書はそのまま読み込めます：

```javascript
import { loadUserDictionaryBinFromBytes } from 'lindera-wasm';

const response = await fetch('/dictionaries/user_dict.bin');
const binBytes = new Uint8Array(await response.arrayBuffer());
const userDict = loadUserDictionaryBinFromBytes(binBytes);
```

### Tokenizer でのユーザー辞書の使用

```javascript
import { loadDictionaryFromBytes, loadUserDictionaryFromBytesFor, Mode, Tokenizer } from 'lindera-wasm';
import { loadDictionaryFiles } from 'lindera-wasm/opfs';

const files = await loadDictionaryFiles("ipadic");
const dictionary = loadDictionaryFromBytes(files);
const response = await fetch('/dictionaries/user_dict.csv');
const csvBytes = new Uint8Array(await response.arrayBuffer());
const userDict = loadUserDictionaryFromBytesFor(csvBytes, dictionary);
const tokenizer = new Tokenizer(dictionary, Mode.normal(), userDict);
```

辞書とユーザー辞書は、`Tokenizer` のコンストラクタ、`setDictionaryInstance()`、
`setUserDictionaryInstance()` に渡したあともそのまま使えます。一度読み込んだ辞書を、
複数のトークナイザーやビルダーで使えます。

### ユーザー辞書の CSV フォーマット

ユーザー辞書の CSV は Lindera ユーザー辞書と同じフォーマットに準拠します。
IPADIC のシンプル形式は以下のとおりです：

```csv
東京スカイツリー,カスタム名詞,トウキョウスカイツリー
東武スカイツリーライン,カスタム名詞,トウブスカイツリーライン
```

各行の構成: `surface,part_of_speech,reading`。辞書のフル形式
（IPADIC では 13 フィールド以上）の行も併用できます。内容は UTF-8 で
ある必要があります。

## 辞書のビルド

WebAssembly では辞書のビルドはできません。ビルドはソースディレクトリを
読み出力ディレクトリへ書き込みますが、`wasm32-unknown-unknown` には
ファイルシステムが無いためです。辞書は `lindera` CLI（またはネイティブ
バインディング）でビルドし、結果をバイト列としてここに読み込んでください。
ビルド済み辞書のダウンロードは [OPFS 辞書管理](opfs.md) を参照してください。

`space_penalty` ルールを同梱する `metadata.json` からビルドした辞書はその
ルールを保持し、`loadDictionaryFromBytes()` はほかのメタデータと一緒に
ルールも読み込みます。ko-dic の `metadata.json` は mecab-ko-dic のルールを
同梱しているため、ko-dic を使うトークナイザーでは左側空白ペナルティが
デフォルトで適用されます。オフにする方法は
[`setSpacePenalty()`](./tokenizer_api.md#setspacepenaltyvalue) を参照してください。

## Metadata

`Metadata` クラスは辞書のパラメータを設定します。

### コンストラクタ

```javascript
const metadata = new Metadata(name?, encoding?);
```

- **パラメータ**:
  - `name` (string, 省略可) -- 辞書名（デフォルト: `"default"`）
  - `encoding` (string, 省略可) -- 文字エンコーディング（デフォルト: `"UTF-8"`）

### 静的メソッド

#### `Metadata.createDefault()`

デフォルト値で `Metadata` インスタンスを作成します。

```javascript
const metadata = Metadata.createDefault();
```

### Metadata プロパティ

| プロパティ | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `name` | `string` | `"default"` | 辞書名 |
| `encoding` | `string` | `"UTF-8"` | 文字エンコーディング |
| `dictionary_schema` | `Schema` | `Schema.create_default()` | メイン辞書のスキーマ |
| `user_dictionary_schema` | `Schema` | 最小スキーマ | ユーザー辞書のスキーマ |

すべてのプロパティは取得と設定の両方に対応しています：

```javascript
const metadata = Metadata.createDefault();
metadata.name = "custom_dict";
metadata.encoding = "EUC-JP";
console.log(metadata.name); // "custom_dict"
```

`dictionary_schema` や `user_dictionary_schema` に設定すると、`Schema` のコピーが
保存されます。設定した `Schema` はそのまま使えるので、同じスキーマを複数の
`Metadata` に設定できます。

> [!NOTE]
> Python・Node.js・Ruby・PHP の各バインディングと異なり、WASM の `Metadata` クラスは `default_word_cost`、`default_left_context_id`、`default_right_context_id`、`default_field_value`、`flexible_csv`、`skip_invalid_cost_or_id` を取得・設定可能なプロパティとして公開していません（`lindera-wasm/src/metadata.rs` 参照）。`new Metadata()` と `Metadata.createDefault()` では、バインディング共通のデフォルト値（コスト `-10000`、文脈 ID `1288`、フィールド値 `"*"`、フラグはすべて `false`）になり、`dictionary.metadata` では、その辞書の値のままです。JavaScript から変更することはできません。`space_penalty` ルールも公開していません。ルールが効くのは、そのルールと一緒に読み込んだ辞書だけです（[`setSpacePenalty()`](./tokenizer_api.md#setspacepenaltyvalue) を参照）。`dictionary.metadata` を `loadUserDictionaryFromBytes()` などに渡しても、ほかの場所でルールが適用されることはありません。

読み込み済み辞書のメタデータには `dictionary.metadata` からアクセスできます。

### Schema

`Schema` クラスは辞書エントリのフィールド構造を定義します。

#### Schema コンストラクタ

```javascript
const schema = new Schema(["surface", "left_id", "right_id", "cost", "pos", "reading"]);
```

#### Schema 静的メソッド

- `Schema.create_default()` -- IPADIC のレイアウトを緩やかに踏襲した組み込みの 13 フィールドスキーマを作成する。内訳は 4 つのシステムフィールド（`surface`、`left_context_id`、`right_context_id`、`cost`）に続く 9 つの汎用素性フィールド（`major_pos`、`pos_detail_1`〜`pos_detail_3`、`conjugation_type`、`conjugation_form`、`base_form`、`reading`、`pronunciation`）。このうち品詞の 4 フィールド名は、実際の `lindera-ipadic` 辞書スキーマ（`part_of_speech`、`part_of_speech_subcategory_1`〜`_3`）とは異なる。残りのフィールドは名前も順序も一致する。実際の IPADIC 辞書のスキーマに合わせたい場合は、読み込み済み辞書の `dictionary.metadata.dictionary_schema` を使用すること

#### Schema メソッド

| メソッド | 戻り値 | 説明 |
| --- | --- | --- |
| `get_field_index(name)` | `number \| undefined` | フィールド名からインデックスを取得 |
| `field_count()` | `number` | フィールドの総数 |
| `get_field_name(index)` | `string \| undefined` | インデックスからフィールド名を取得（末尾より先は `undefined`、負や整数でないインデックスは例外） |
| `get_custom_fields()` | `string[]` | インデックス 4 以降のフィールド（形態素素性） |
| `get_all_fields()` | `string[]` | すべてのフィールド名 |
| `get_field_by_name(name)` | `FieldDefinition \| undefined` | フィールド定義の完全な情報を取得 |

#### FieldDefinition

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `index` | `number` | フィールドの位置インデックス |
| `name` | `string` | フィールド名 |
| `field_type` | `FieldType` | フィールド型の列挙値 |
| `description` | `string \| undefined` | 説明（省略可） |

#### FieldType

| 値 | 説明 |
| --- | --- |
| `FieldType.Surface` | 単語の表層形テキスト |
| `FieldType.LeftContextId` | 左文脈 ID |
| `FieldType.RightContextId` | 右文脈 ID |
| `FieldType.Cost` | 単語コスト |
| `FieldType.Custom` | 形態素素性フィールド |

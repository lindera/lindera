# Tokenizer API

## TokenizerBuilder

`TokenizerBuilder` はビルダーパターンを使用して `Tokenizer` インスタンスを設定・構築します。

### コンストラクタ

#### `new TokenizerBuilder()`

デフォルト設定か、環境変数 [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) が指すファイルの設定で、新しいビルダーを作成します。ライブラリの中では、環境変数を読まない [`TokenizerBuilder.fromConfig({})`](#tokenizerbuilderfromconfigconfig) を使ってください。

```javascript
const { TokenizerBuilder } = require("lindera");

const builder = new TokenizerBuilder();
```

#### `TokenizerBuilder.fromFile(filePath)`

YAML ファイルから設定を読み込み、新しいビルダーを返します。

```javascript
const builder = TokenizerBuilder.fromFile("lindera.yml");
```

辞書、文字フィルタ、トークンフィルタの設定を含む完全な設定ファイルの例は
[`lindera-nodejs/resources/lindera.yml`](https://github.com/lindera/lindera/blob/main/lindera-nodejs/resources/lindera.yml)
を参照してください。

#### `TokenizerBuilder.fromConfig(config)`

[設定ファイル](../lindera-analysis/configuration.md)と同じ内容のオブジェクトから、新しいビルダーを作成します。環境変数は読みません。どのキーも省略でき、`{}` を渡すと、何も設定していないビルダーになります。`config` か `segmenter` がオブジェクトでないと、エラーを投げます。辞書・モード・フィルタの間違いは、`build()` が報告します。綴りの違うキーなど、そのほかの間違いは、標準エラー出力に警告が出ます。詳しくは[コードで渡す設定](../lindera-analysis/configuration.md#コードで渡す設定)と[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

```javascript
const builder = TokenizerBuilder.fromConfig({
  segmenter: { mode: "normal", dictionary: "embedded://ipadic" },
  token_filters: [{ kind: "lowercase" }],
});
```

キーは設定ファイルと同じ snake_case です（`character_filters`、`token_filters`、`user_dictionary`）。

### 設定メソッド

すべてのセッターメソッドはビルダー自身（`this`）を返すため、メソッドチェーンでも 1 文ずつの呼び出しでも設定できます。

#### `setMode(mode)`

トークナイズモードを [`Mode`](#mode) で設定します。

- `Mode.normal()` -- 標準的なトークナイズ（デフォルト）
- `Mode.decompose(penalty?)` -- 複合語をより小さな単位に分解。モードが持つ [`Penalty`](#penalty) を使う

モード名 `"normal"` など、`Mode` でない値を渡すと `InvalidArg` のエラーを投げます。設定から読み込んだ値のように実行時に得たモード名は、[`Mode.fromStr()`](#modefromstrname) で `Mode` に変換します。

```javascript
const { Mode } = require("lindera");

builder.setMode(Mode.normal());
builder.setMode(Mode.decompose({ kanjiPenaltyLengthPenalty: 0 }));
builder.setMode(Mode.fromStr("decompose"));
```

#### `setDictionary(path)`

システム辞書を設定します。辞書のパスか URI、または読み込んだ `Dictionary` を渡します。前に設定した辞書は置き換わります。

```javascript
const { loadDictionary } = require("lindera");

// 埋め込み辞書を使用
builder.setDictionary("embedded://ipadic");

// 外部辞書を使用
builder.setDictionary("/path/to/dictionary");

// 読み込んだ辞書を使用
builder.setDictionary(loadDictionary("/path/to/dictionary"));
```

#### `setUserDictionary(uri)`

ユーザー辞書を設定します。ユーザー辞書の URI か、読み込んだ `UserDictionary` を渡します。前に設定したユーザー辞書は置き換わります。

```javascript
builder.setUserDictionary("/path/to/user_dictionary.csv");
```

#### `setKeepWhitespace(keep)`

出力に空白トークンを含めるかどうかを制御します。残した空白はラティスにも残るため、他のトークンも、MeCab と同様に空白をラティス上で読み飛ばすデフォルトの出力と変わることがあります。空白を出力せずにラティスにだけ残すには、代わりに [`setSkipWhitespace(false)`](#setskipwhitespaceskip) を使います。

```javascript
builder.setKeepWhitespace(true);
```

#### `setSkipWhitespace(skip)`

空白をラティス上で読み飛ばすかどうかを設定します。値の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.skip_whitespace` と同じです。

| 値 | 効果 |
| --- | --- |
| `true` | 空白を読み飛ばし、MeCab と同様に空白の前後の語を直接接続する |
| `false` | 空白を独立したノード（空白の見出し語か `SPACE` の未知語）としてラティスに残す（v7 より前の動作）。空白は引き続き出力から除外する |
| `null` または `undefined` | デフォルト。辞書の `metadata.json` の設定に従う（SudachiDict 以外では読み飛ばす） |

ここで設定した値は、辞書のデフォルトと、`fromFile` で読み込んだ `skip_whitespace` より優先されます。空白トークンを残すとき（`setKeepWhitespace(true)`）は効果がありません。残した空白は常にラティスに残るためです。引数は省略できず、それ以外の値を渡すと `Error` を投げます。

たとえば IPADIC では、`Google が 新しい` の `が` は、デフォルトでは助詞（`助詞`）、`setSkipWhitespace(false)` では接続詞（`接続詞`）と解析されます。詳しくは [Segmenter](../lindera/segmenter.md#空白文字の扱い) を参照してください。

```javascript
// v7 より前と同じく、空白をラティスに残す
builder.setSkipWhitespace(false);

// 辞書のデフォルトに戻す
builder.setSkipWhitespace(null);
```

#### `setBreakCharacters(chars)`

区切り文字を設定します。`chars` の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.break_characters` と同じです：

- 文字列 -- 各文字が区切り文字になります。未知語は区切り文字と他の文字の境目をまたがず、decompose モードではシステム辞書の語もまたぎません。ユーザー辞書の語と、区切り文字だけからなる語は残ります。
- `""` -- 区切り文字を使いません。MeCab と同じ分割になります。
- `null` または `undefined` -- デフォルトの `・` です。以前の呼び出しを取り消すときに使います。

引数は省略できません。ここで設定した値は、`fromFile` で読み込んだ `break_characters` より優先されます。それ以外の値では例外が送出されます。

たとえば IPADIC では、辞書に無い `レノン・ジョン` は、デフォルトでは `レノン`、`・`、`ジョン` に、`setBreakCharacters("")` では 1 つの未知語になります。詳しくは [Segmenter](../lindera/segmenter.md#区切り文字) を参照してください。

```javascript
// MeCab と同じく分割する
builder.setBreakCharacters("");
```

#### `setSpacePenalty(value)`

韓国語向けの左側空白ペナルティ（mecab-ko の `left-space-penalty-factor`）を設定します。直前に空白があり、先頭品詞タグがルールの一覧にある候補に、そのルールのコストを加算します。値の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.space_penalty` と同じです。

| 値 | 効果 |
| --- | --- |
| `null` または `undefined` | デフォルト。辞書が `metadata.json` に同梱するルールがあればそれを使用 |
| `false` | ペナルティをオフにする |
| `true` | 辞書のルールを要求する。辞書がルールを同梱していない場合は `build()` が例外を投げる |
| `{ rules: [{ pos: [...], cost: n }, ...] }` | 辞書のルールの代わりにこのルールを適用する |

それ以外の値を渡すと `Error` を投げます。

```javascript
// ペナルティをオフにする
builder.setSpacePenalty(false);

// 明示的なルール（ko-dic が同梱するルールと同じ）
builder.setSpacePenalty({
  rules: [
    { pos: ["EC", "EF", "EP", "ETM", "ETN", "VCP", "XSA", "XSN", "XSV"], cost: 3000 },
    { pos: ["JC", "JKB", "JKC", "JKG", "JKO", "JKQ", "JKS", "JKV", "JX"], cost: 6000 },
  ],
});

// 辞書のデフォルトに戻す
builder.setSpacePenalty(null);
```

> [!NOTE]
> v6.1.0 以降、ko-dic では左側空白ペナルティがデフォルトで適用されます。ko-dic の `metadata.json` が mecab-ko-dic のルールを同梱しているためです。これにより韓国語の出力が変わります（例: `검색 이 잘 된다` の `이` は、ペナルティがあると感動詞 `IC`、なければ主格助詞 `JKS` になる）。オフにするには `setSpacePenalty(false)` を呼び出してください。直接作成する `Tokenizer` では、4 番目の引数に `false` を渡します（`new Tokenizer(dictionary, Mode.normal(), null, false)`）。v6.0.0 リリースからダウンロードした ko-dic はルールを同梱していないため、その辞書ではペナルティはオフのままで、`setSpacePenalty(true)` を指定すると `build()` が例外を投げます。詳細は [Segmenter](../lindera/segmenter.md#左側空白ペナルティ韓国語) を参照してください。

#### `appendCharacterFilter(kind, args?)`

前処理パイプラインに文字フィルターを追加します。フィルターの名前と引数か、[`CharacterFilter`](#characterfilter) を渡します。

```javascript
const { CharacterFilter } = require("lindera");

builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });

// 同じフィルターをオブジェクトで渡す
builder.appendCharacterFilter(new CharacterFilter("unicode_normalize", { kind: "nfkc" }));
```

#### `appendTokenFilter(kind, args?)`

後処理パイプラインにトークンフィルターを追加します。フィルターの名前と引数か、[`TokenFilter`](#tokenfilter) を渡します。

```javascript
const { TokenFilter } = require("lindera");

builder.appendTokenFilter("lowercase", {});

// 同じフィルターをオブジェクトで渡す
builder.appendTokenFilter(new TokenFilter("lowercase"));
```

フィルターは、どちらの形で渡しても、追加した順に実行されます。名前で渡したフィルターは `build()` が作るので、フィルターに無い名前と、フィルターが処理できない引数は、`build()` のエラーになります。オブジェクトでは、オブジェクトを作るときのエラーになります。フィルターが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。オブジェクトと一緒に `args` を渡すと、`InvalidArg` のエラーを投げます。

`setSpacePenalty`、`appendCharacterFilter`、`appendTokenFilter` の引数は、配列とオブジェクトの入れ子が 128 段までです。それより深い値や、自分自身を含む値を渡すと `Error` を投げます。

### ビルド

#### `build()`

設定された内容で `Tokenizer` をビルドして返します。

```javascript
const tokenizer = builder.build();
```

## Tokenizer

`Tokenizer` はテキストに対して形態素解析を行います。

### Tokenizer の作成

#### `new Tokenizer(dictionary, mode?, userDictionary?, spacePenalty?)`

読み込み済みの辞書から直接トークナイザーを作成します。

`mode` には、[`setMode`](#setmodemode) と同じく [`Mode`](#mode) を渡します。エラーも `setMode` と同じです。`null` または `undefined`（デフォルト）は normal モードです。ペナルティを指定した decompose モードには `Mode.decompose(penalty)` を渡します。

`spacePenalty` には [`setSpacePenalty`](#setspacepenaltyvalue) と同じ値を渡せます。`null` または `undefined`（デフォルト）では、辞書が同梱する左側空白ペナルティのルールを使います。不正な設定では、`setSpacePenalty` や `build()` と同じくエラーを投げます。

```javascript
const { Mode, Tokenizer, loadDictionary } = require("lindera");

const dictionary = loadDictionary("embedded://ipadic");
const tokenizer = new Tokenizer(dictionary, Mode.normal());

// 左側空白ペナルティなしの ko-dic
const koTokenizer = new Tokenizer(loadDictionary("embedded://ko-dic"), Mode.normal(), null, false);
```

### Tokenizer メソッド

#### `tokenize(text)`

入力テキストをトークナイズし、プレーンなトークンオブジェクトの配列を返します。

```javascript
const tokens = tokenizer.tokenize("形態素解析");
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `text` | `string` | トークナイズするテキスト |

**戻り値:** `Token[]`

トークンはクラスのインスタンスではなくプレーンな JavaScript オブジェクトです。そのため通常の GC で回収され、`JSON.stringify`、`structuredClone`、worker への転送を変換なしで通過します。詳細は [Token](#token) を参照してください。

#### `tokenizeSurfaces(text)`

入力テキストをトークナイズし、トークンの surface のみを文字列の配列として返します。分かち書き用途の高速パスです。トークンオブジェクトを構築せず、形態素の詳細情報もロードしないため、surface 文字列だけが必要な場合は `tokenize` より大幅に高速です。結果は `tokenizer.tokenize(text).map((t) => t.surface)` と一致します。

```javascript
const surfaces = tokenizer.tokenizeSurfaces("形態素解析");
// ["形態素", "解析"]
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `text` | `string` | トークナイズするテキスト |

**戻り値:** `string[]`

#### `tokenizeNbest(text, n, unique?, costThreshold?)`

N-best トークナイズ結果を返します。各結果はトークン配列とトータルパスコストを含みます。

```javascript
const results = tokenizer.tokenizeNbest("すもももももももものうち", 3);
for (const { tokens, cost } of results) {
  console.log(cost, tokens.map((t) => t.surface));
}
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `text` | `string` | トークナイズするテキスト |
| `n` | `number` | 返す結果の数。0 以上の整数 |
| `unique` | `boolean` | 結果の重複を排除（デフォルト: `false`） |
| `costThreshold` | `number \| undefined` | 最良パスからの最大コスト差（デフォルト: `undefined`） |

**戻り値:** `NbestResult[]`。各 `NbestResult` は `{ tokens: Token[], cost: number }` です。

#### `tokenizeBatch(texts, maxThreads?)`

配列の各テキストを `tokenize` と同じくトークナイズし、最大 `maxThreads` 個のスレッドで処理して、テキストの順にトークンを返します。結果はスレッドの数によらず同じです。呼び出しは同期で、トークナイズは複数のスレッドで動きますが、JavaScript のスレッドは全部のテキストが終わるまで待ちます。

```javascript
const batch = tokenizer.tokenizeBatch(["形態素解析", "すもももももももものうち"]);
for (const tokens of batch) {
  console.log(tokens.map((t) => t.surface));
}
```

各テキストは 1 回の呼び出しとしてトークナイズされます。文書の行の配列を渡すと各行のトークンになり、文書全体を 1 つのテキストとしてトークナイズした結果とは違います。短い配列は 1 つのスレッドで処理し（1 スレッドあたり 16 KiB 以上の入力が要ります）、ユーザー辞書があれば各スレッドがそれぞれ複製を持ちます。結果が大きい一括（数 MB のテキストのトークンなど）は、既定より少ないスレッドのほうが速いことがあります。多くのスレッドが同時にトークンのメモリを作ると、時間の多くがカーネルの中で使われるためです。

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `texts` | `string[]` | トークナイズするテキスト |
| `maxThreads` | `number \| undefined` | 最大のスレッドの数。1 以上の整数（デフォルト: CPU の数）。ほかの数は `InvalidArg` のエラー |

**戻り値:** `Token[][]`

#### `tokenizeSurfacesBatch(texts, maxThreads?)`

配列の各テキストを `tokenizeSurfaces` と同じくトークナイズし、`tokenizeBatch` と同じく最大 `maxThreads` 個のスレッドで処理します。

**パラメータ:** `tokenizeBatch` と同じです。

**戻り値:** `string[][]`

#### `tokenizeNbestBatch(texts, n, unique?, costThreshold?, maxThreads?)`

配列の各テキストを `tokenizeNbest` と同じくトークナイズし、`tokenizeBatch` と同じく最大 `maxThreads` 個のスレッドで処理します。`n`、`unique`、`costThreshold` は各テキストに当てはまります。

**パラメータ:** `texts` と `maxThreads` は `tokenizeBatch`、`n`、`unique`、`costThreshold` は `tokenizeNbest` と同じです。

**戻り値:** `NbestResult[][]`

#### `tokenizeBatchAsync(texts, maxThreads?)`

配列の各テキストを `tokenizeBatch` と同じくトークナイズし、同じ結果の `Promise` を返します。テキストは libuv のスレッドの上で、最大 `maxThreads` 個のスレッドでトークナイズされ、その間もイベントループは動きます。トークンのオブジェクトは、その後に JavaScript のスレッドで作ります。

```javascript
const batch = await tokenizer.tokenizeBatchAsync(["形態素解析", "すもももももももものうち"]);
for (const tokens of batch) {
  console.log(tokens.map((t) => t.surface));
}
```

- `maxThreads` が 1 以上の整数でなければ、`tokenizeBatch` が投げるのと同じ `InvalidArg` のエラーで `Promise` を拒否します。配列の代わりに文字列を渡すなど、引数の型が違うときは、ほかのメソッドと同じく、呼び出した時点で例外を投げます。
- トークンのオブジェクトは、JavaScript のスレッドで作ります。結果の少ない一括は、`tokenizeBatch` と同じくその場で作ります。それより大きい一括は部分に分けて作り、2 つの部分の間でイベントループを 1 回まわします（`setImmediate` を使います）。そのため、オブジェクトを作る間もタイマーや I/O が動き、部分を作るのに libuv のスレッドプールは使いません。Linux x86_64 の端末で IPADIC を使い、`bocchan.txt` を 20 回つないだ入力（10,760 行、139 万トークン）を 8 スレッドで処理すると、イベントループの最大の遅れは、`tokenizeBatchAsync` で約 15 ms、`tokenizeSurfacesBatchAsync` で約 8 ms でした。遅れの多くは、若い世代のガベージコレクションによるものです。`tokenizeBatchAsync` の呼び出しは約 1.6 秒でした。同期版の `tokenizeBatch` は約 1.5 秒で、その間ずっとイベントループを止めます。
- `setImmediate` を置き換える偽のタイマー（Jest や Sinon のものなど）を使うと、部分に分けて作る一括の `Promise` は、そのタイマーが immediate を動かすまで決着しません。`setImmediate` が関数でなければ、残りの部分をその場で作ります。
- 一括の処理は、動いている間 libuv のスレッドを 1 つ使います（既定では 4 つ、`UV_THREADPOOL_SIZE`）。このスレッドは、ファイルの読み書きや DNS の処理と共有です。同じトークナイザーの一括は順番に流れ、同じトークナイザーの単発の呼び出しはそれを待ちません。

**パラメータ:** `tokenizeBatch` と同じです。

**戻り値:** `Promise<Token[][]>`

#### `tokenizeSurfacesBatchAsync(texts, maxThreads?)`

配列の各テキストを `tokenizeSurfacesBatch` と同じくトークナイズし、`tokenizeBatchAsync` と同じく、同じ結果の `Promise` を返します。

**パラメータ:** `tokenizeBatch` と同じです。

**戻り値:** `Promise<string[][]>`

#### `tokenizeNbestBatchAsync(texts, n, unique?, costThreshold?, maxThreads?)`

配列の各テキストを `tokenizeNbestBatch` と同じくトークナイズし、`tokenizeBatchAsync` と同じく、同じ結果の `Promise` を返します。`n`、`costThreshold`、`maxThreads` が範囲の外なら `Promise` を拒否します。

**パラメータ:** `tokenizeNbestBatch` と同じです。

**戻り値:** `Promise<NbestResult[][]>`

## Token

`Token` は単一の形態素トークンを表すプレーンオブジェクトです。クラスではなく
TypeScript の `interface` であり、メソッドもプロトタイプも持ちません。
各フィールドは直接読み出します。

### プロパティ

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `surface` | `string` | トークンの表層形 |
| `byteStart` | `number` | 元テキストでの開始バイト位置 |
| `byteEnd` | `number` | 元テキストでの終了バイト位置 |
| `position` | `number` | トークンの位置インデックス |
| `positionLength` | `number` | トークンが占める位置の数。ふつうは 1 で、トークンフィルターが複数のトークンから作ったトークンと、部分と一緒に残したトークンでは 2 以上になる |
| `wordId` | `number` | 辞書の単語 ID |
| `isUnknown` | `boolean` | 辞書に登録されていない単語の場合 `true` |
| `details` | `string[]` | 形態素の詳細情報（品詞、読みなど） |
| `dependency` | `TokenDependency`（省略可） | トークンの文節とその係り先。トークンフィルター `japanese_dependency` を使ったときだけ、このプロパティがあります |

### 詳細情報の読み出し

`details` を直接インデックスします。範囲外のインデックスは `undefined` になります。

```javascript
const token = tokenizer.tokenize("東京")[0];
const pos = token.details[0];      // 例: "名詞"
const subpos = token.details[1];   // 例: "固有名詞"
const reading = token.details[7];  // 例: "トウキョウ"
```

`details` の構造は辞書によって異なります：

- **IPADIC**: `[品詞, 品詞細分類1, 品詞細分類2, 品詞細分類3, 活用型, 活用形, 原形, 読み, 発音]`
- **UniDic**: UniDic 仕様に準拠した詳細な形態素情報
- **ko-dic / CC-CEDICT / Jieba**: 各辞書固有の詳細フォーマット

## TokenDependency

トークンの文節と、その文節の係り先です。トークンフィルター `japanese_dependency` を使うと、各トークンの `dependency` に入ります。フィルター、モデル、テキストの文への分け方は、[トークンフィルター](../lindera-dependency/token_filter.md)を見てください。

7.1.0 から、配布しているパッケージにフィルターが入っています。`dependency` feature が既定のビルドに入ったためです。モデルは入っていません。フィルターにはモデルファイルのパスを渡します。Lindera が公開している IPADIC のモデルは、各[リリース](https://github.com/lindera/lindera/releases)のページの `lindera-dependency-ipadic-<version>.zip` にある `dependency.model` で、`lindera dependency download ipadic` でもインストールできます（[インストール](../lindera-dependency/installation.md#モデル)）。`unidic`・`unidic-cwj`・`unidic-csj` のモデルもあり、`ipadic` のところが辞書の名前になります。

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `sentence` | `number` | テキストの中での文の番号。0 から |
| `bunsetsu` | `number` | 文の中での、トークンの文節の番号。0 から |
| `head` | `number \| null` | その文節の係り先の文節の番号。文の最後の文節では `null` |
| `role` | `string` | 文節の中での役割。`head`（主辞）、`function`（機能語）、`head_function`（両方）、`other` のどれか |
| `score` | `number` | その文節を係り先に付けた判定のスコア。判定の無いところは 0 |

```javascript
const { TokenizerBuilder } = require("lindera");

const tokenizer = new TokenizerBuilder()
  .setDictionary("embedded://ipadic")
  .appendTokenFilter("japanese_dependency", { model: "ipadic.model" })
  .build();
for (const token of tokenizer.tokenize("彼は赤い花を見た。")) {
  const { bunsetsu, head, role } = token.dependency;
  console.log(token.surface, bunsetsu, head, role);
}
```

```text
彼 0 3 head
は 0 3 function
赤い 1 2 head_function
花 2 3 head
を 2 3 function
見 3 null head
た 3 null function
。 3 null other
```

`TokenDependency` は、`Token` と同じくプレーンなオブジェクト（TypeScript の `interface`）で、トークンを `JSON.stringify` してもそのまま残ります。フィルターを使わないトークンに `dependency` プロパティは無く、これまでと同じオブジェクトです。

## CharacterFilter

単独で使える文字フィルターです。ほかの部品との組み合わせ方は、[フィルタを単独で使う](./text_processing_pipeline.md#フィルタを単独で使う)を見てください。

フィルターは、作った後に変わりません。1 つのフィルターを、いくつのテキストにも、複数のビルダーでも使えます。worker には送れないので、worker ごとに作ってください。

### `new CharacterFilter(kind, args?)`

フィルターを名前と引数から作ります。どちらも [`appendCharacterFilter`](#appendcharacterfilterkind-args) に渡すものと同じです。文字フィルターに無い名前や、そのフィルターが処理できない引数では、`Error` を投げます。

### `characterFilter.apply(text)`

フィルターをテキストに適用し、[`FilteredText`](#filteredtext) を返します。

```javascript
const { CharacterFilter } = require("lindera");

const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
const { text, correctEndOffset } = normalize.apply("㍿の本");
console.log(text);
// 株式会社の本
console.log(correctEndOffset(12));
// 3
```

## FilteredText

文字フィルターをテキストに適用した結果です。[`Token`](#token) と同じくプレーンなオブジェクト（TypeScript の `interface`）なので、多くのテキストを処理するループでもネイティブメモリはたまりません。

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `text` | `string` | フィルターを適用したテキスト |
| `correctStartOffset` | `(offset: number) => number` | 適用した後のテキストでのトークンの始まりが、適用する前のテキストのどこに当たるかを返す |
| `correctEndOffset` | `(offset: number) => number` | 適用した後のテキストでのトークンの終わりが、適用する前のテキストのどこに当たるかを返す |

位置は、`Token` の `byteStart`・`byteEnd` と同じく、UTF-8 のバイト単位です。末尾より後ろの位置は、末尾として扱います。0 以上の整数でない値では、`InvalidArg` のエラーを投げます。この 2 つは `this` を使わない関数なので、上の例のようにオブジェクトから取り出しても呼べます。

上の例では、`株式会社` が適用後のテキストの 0〜12 バイト、`㍿` が適用前のテキストの 0〜3 バイトなので、終わりの位置 12 は 3 に直ります。

2 つの関数の結果が違うのは、フィルターが文字を消したところです。トークンは、消した文字の後ろから始まり、前で終わります。[トークンの始まりと終わり](../concepts/filters_in_each_language.md#トークンの始まりと終わり)を参照してください。

`text` のほかの 2 つは関数なので、`JSON.stringify` では `text` だけが残り、`structuredClone` は例外を投げます。トークンを別のスレッドに送るときは、送る前に位置を直してください。

## TokenFilter

単独で使えるトークンフィルターです。`CharacterFilter` と同じく、作った後に変わりません。

### `new TokenFilter(kind, args?)`

フィルターを名前と引数から作ります。どちらも [`appendTokenFilter`](#appendtokenfilterkind-args) に渡すものと同じです。投げるエラーは `CharacterFilter` と同じです。加えて、`japanese_dependency` の `model` のようなファイルを読み込めないときもエラーになります。

### `tokenFilter.apply(tokens, dictionary)`

フィルターをテキストのトークンに適用し、適用した後のトークンを返します。渡したトークンは変わりません。

```javascript
const { TokenFilter, Tokenizer, loadDictionary } = require("lindera");

const dictionary = loadDictionary("embedded://ipadic");
const stopTags = new TokenFilter("japanese_stop_tags", { tags: ["助詞,係助詞"] });

const tokens = new Tokenizer(dictionary).tokenize("彼は本を読んだ。");
console.log(stopTags.apply(tokens, dictionary).map((token) => token.surface));
// [ '彼', '本', 'を', '読ん', 'だ', '。' ]
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `tokens` | `TokenInit[]` | テキストの順に並べたトークン。トークナイザーが作ったものでも、プログラムが作ったものでもよい |
| `dictionary` | `Dictionary` | トークンの辞書。フィルターは、詳細情報の欄の名前を決めるスキーマと、辞書の名前を読む。単語は引かない |

**戻り値:** `Token[]`

終了が開始より前のトークンと、`positionLength` が 0 のトークンでは、`Error` を投げます。プロパティの値が誤っているときのエラーは、`tokens[1].byteStart must be an integer between 0 and 4294967295, got -1` のように、誤りのある場所を示します。`code` は、ほかの引数と同じです（[エラー](../lindera-nodejs.md#エラー)）。

### `TokenInit`

プログラムが `apply` に渡すトークンです。[`Token`](#token) と同じプロパティを持つプレーンなオブジェクトで、省けないのは `surface`、`byteStart`、`byteEnd`、`position` だけです。`Token` はすべて `TokenInit` として渡せます。

| プロパティ | 省いたとき、または `undefined` のとき |
| --- | --- |
| `positionLength` | `1` |
| `wordId` | `0` |
| `isUnknown` | `false` |
| `details` | `[]` |
| `dependency` | 係り受けの無いトークンになる |

```javascript
const { TokenFilter, loadDictionary } = require("lindera");

const tokens = [
  { surface: "TOKYO", byteStart: 0, byteEnd: 5, position: 0 },
  { surface: "東京", byteStart: 5, byteEnd: 11, position: 1, details: ["名詞", "固有名詞"] },
];
const lowercase = new TokenFilter("lowercase");
const filtered = lowercase.apply(tokens, loadDictionary("embedded://ipadic"));
console.log(filtered.map((token) => token.surface));
// [ 'tokyo', '東京' ]
```

## Mode と Penalty

`TokenizerBuilder.setMode()` と `Tokenizer` のコンストラクタは、モードを [`Mode`](#mode) で受け取ります。decompose モードのペナルティは、`Mode` が [`Penalty`](#penalty) として保持します。

### `Mode`

トークナイズモードを表すクラスです。normal モードか、[`Penalty`](#penalty) を持つ decompose モードのどちらかです。Rust の `lindera::mode::Mode` に対応し（[Segmenter](../lindera/segmenter.md#トークナイズモード) を参照）、[`setMode()`](#setmodemode) と [`Tokenizer` のコンストラクタ](#new-tokenizerdictionary-mode-userdictionary-spacepenalty) が受け取ります：

- normal モード -- 辞書コストに基づく標準的なトークナイズ
- decompose モード -- ペナルティベースの複合語分解

`Mode` にはコンストラクタがなく、`new Mode()` はエラーを投げます。以下の静的ファクトリメソッドで作成します。作成したモードは変更できません。

#### `Mode.normal()`

normal モードを作成します。

```javascript
const { Mode } = require("lindera");

const mode = Mode.normal();
```

#### `Mode.decompose(penalty?)`

`penalty` を持つ decompose モードを作成します。`penalty` は [`Penalty`](#penalty) オブジェクトです。`null` または `undefined`（デフォルト）では既定のペナルティを使い、省略したフィールドはデフォルト値になります。オブジェクトでない値や、範囲内の整数でないフィールドを渡すと、`InvalidArg` のエラーを投げます。

```javascript
const decompose = Mode.decompose(); // 既定のペナルティ
const custom = Mode.decompose({ kanjiPenaltyLengthPenalty: 0 });
```

#### `Mode.fromStr(name)`

Rust の `Mode` と同じ規則で、名前からモードを作成します。`"normal"` は normal モード、`"decompose"` は既定のペナルティを持つ decompose モードです。名前の大文字と小文字は区別し、`"Normal"` や `"Decompose"` を含むそれ以外の名前では、メッセージに `Invalid mode` を含む `Error` を投げます。設定から読み込んだ値のように、実行時に得たモード名を変換するときに使います：

```javascript
const mode = Mode.fromStr("decompose");
console.log(mode.equals(Mode.decompose()));
// true
```

#### プロパティとメソッド

| メンバー | 型 | 説明 |
| --- | --- | --- |
| `name` | `string` | モードの名前。`"normal"` または `"decompose"`（読み取り専用のプロパティ） |
| `penalty` | `Penalty \| null` | decompose モードのペナルティ。すべてのフィールドを設定したコピーで、normal モードでは `null`（読み取り専用のプロパティ）。コピーを変更してもモードは変わらない |
| `isNormal()` | `boolean` | normal モードかどうか |
| `isDecompose()` | `boolean` | decompose モードかどうか |
| `equals(other)` | `boolean` | `other` と名前とペナルティが等しいかどうか。`Mode` でない値を渡すと `InvalidArg` のエラーを投げる |
| `toString()` | `string` | モードの名前（`name` と同じ） |

`===` はモードではなくオブジェクトを比べます。`Mode.normal()` は呼び出すたびに新しいオブジェクトを返すため、モードは `equals` で比べてください。

```javascript
const { Mode } = require("lindera");

const mode = Mode.decompose({ kanjiPenaltyLengthPenalty: 0 });
console.log(mode.name, mode.isNormal(), mode.isDecompose());
// decompose false true

// すべてのフィールドを設定したコピー。省略したフィールドはデフォルト値になる
const penalty = mode.penalty;
console.log(penalty.kanjiPenaltyLengthPenalty, penalty.otherPenaltyLengthPenalty);
// 0 1700

// コピーを変更してもモードは変わらない
penalty.otherPenaltyLengthPenalty = 0;
console.log(mode.penalty.otherPenaltyLengthPenalty);
// 1700

console.log(Mode.normal().penalty);
// null

console.log(Mode.decompose().equals(Mode.fromStr("decompose")));
// true
console.log(mode.equals(Mode.decompose()));
// false
console.log(`${Mode.normal()}`);
// normal
```

### `Penalty`

decompose モードのペナルティパラメータを持つプレーンなオブジェクト（TypeScript の型は `Penalty`）です。フィールドはすべて省略でき、省略したフィールドはデフォルト値になります：

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `kanjiPenaltyLengthThreshold` | `number` | ペナルティを適用する前の漢字列の長さの閾値。0 以上の整数（デフォルト: `2`） |
| `kanjiPenaltyLengthPenalty` | `number` | 長い漢字列に対するペナルティ値。32 ビット符号付き整数（デフォルト: `3000`） |
| `otherPenaltyLengthThreshold` | `number` | ペナルティを適用する前のその他の文字列の長さの閾値。0 以上の整数（デフォルト: `7`） |
| `otherPenaltyLengthPenalty` | `number` | 長いその他の文字列に対するペナルティ値。32 ビット符号付き整数（デフォルト: `1700`） |

`Penalty` は [`Mode.decompose()`](#modedecomposepenalty) に渡し、作成したモードを [`setMode()`](#setmodemode) か [`Tokenizer` のコンストラクタ](#new-tokenizerdictionary-mode-userdictionary-spacepenalty) に渡します。長さのペナルティをなくすと、decompose モードでも normal モードと同じく長い語が分割されずに残ります：

```javascript
const { Mode, Tokenizer, TokenizerBuilder, loadDictionary } = require("lindera");

const text = "関西国際空港限定トートバッグ";
const penalty = { kanjiPenaltyLengthPenalty: 0, otherPenaltyLengthPenalty: 0 };
const surfaces = (tokenizer) => tokenizer.tokenize(text).map((token) => token.surface);

const builder = new TokenizerBuilder().setDictionary("embedded://ipadic");
console.log(surfaces(builder.setMode(Mode.normal()).build()));
// [ '関西国際空港', '限定', 'トートバッグ' ]

console.log(surfaces(builder.setMode(Mode.decompose()).build()));
// [ '関西', '国際', '空港', '限定', 'トートバッグ' ]

console.log(surfaces(builder.setMode(Mode.decompose(penalty)).build()));
// [ '関西国際空港', '限定', 'トートバッグ' ]

const tokenizer = new Tokenizer(loadDictionary("embedded://ipadic"), Mode.decompose(penalty));
console.log(surfaces(tokenizer));
// [ '関西国際空港', '限定', 'トートバッグ' ]
```

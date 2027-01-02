# Tokenizer API

このページでは、lindera-wasm が公開する JavaScript/TypeScript API について説明します。

## TokenizerBuilder

設定済みの `Tokenizer` インスタンスを作成するためのビルダークラスです。

### コンストラクタ

```javascript
const builder = new TokenizerBuilder();
```

デフォルト設定で新しいビルダーを作成します。

#### `TokenizerBuilder.fromConfig(config)`

[設定ファイル](../lindera-analysis/configuration.md)と同じ内容のオブジェクトから、新しいビルダーを作成します。

- **パラメータ**: `config` (object) -- 設定。キーは `segmenter`、`character_filters`、`token_filters`。どれも省略でき、`{}` を渡すと、何も設定していないビルダーになる
- **戻り値**: `TokenizerBuilder`

```javascript
const builder = TokenizerBuilder.fromConfig({
  segmenter: { mode: "normal", dictionary: "embedded://ipadic" },
  token_filters: [{ kind: "lowercase" }],
});
```

`config` か `segmenter` がオブジェクトでないと、エラーを投げます。辞書・モード・フィルタの間違いは、`build()` が報告します。綴りの違うキーなど、そのほかの間違いは、コンソールに警告（`console.warn`）が出ます。詳しくは[コードで渡す設定](../lindera-analysis/configuration.md#コードで渡す設定)と[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

WebAssembly でバイト列やオブジェクトとして渡すものは、作ったビルダーに設定します。読み込んだ辞書は `setDictionary()`、ユーザー辞書は `setUserDictionary()`、モデルをバイト列で渡すフィルタ `japanese_dependency` は `appendTokenFilter()` を使います。追加したフィルタは、設定にあるフィルタの後に実行されます。

### メソッド

すべてのセッターは同じ設定を共有するビルダーハンドルを返すため、
`builder.setMode(Mode.normal()).setDictionary(...)` のようにチェーンでも、1 文ずつでも記述できます。
返されるハンドルは新しいオブジェクトですが、設定先は同一のビルダーです。

#### `setMode(mode)`

トークナイズモードを設定します。モードを設定しないビルダーは normal モードを使います。

- **パラメータ**: `mode` (Mode) -- [`Mode`](#mode)。`Mode.normal()` か、decompose モードの [`Penalty`](#penalty) を指定した `Mode.decompose()` です。渡した `Mode` はそのまま使えるので、同じものを何度でも渡せます。
- **戻り値**: `TokenizerBuilder`

モード名など `Mode` でない値を渡すと、`Error("expected instance of Mode")` が投げられます。名前でモードを選ぶには、[`Mode.fromStr()`](#mode) でモードを作成してください。

```javascript
builder.setMode(Mode.normal());
builder.setMode(Mode.decompose(new Penalty(undefined, 0)));
builder.setMode(Mode.fromStr("decompose"));
```

#### `setDictionary(uri)`

トークナイズに使用する辞書を設定します。辞書の URI か、読み込んだ `Dictionary` を渡します。前に設定した辞書は置き換わります。

- **パラメータ**: `uri` (string | Dictionary) -- 辞書の URI（例: `"embedded://ipadic"`）か、[`setDictionaryInstance()`](#setdictionaryinstancedictionary) に渡すものと同じ辞書オブジェクト
- **戻り値**: `TokenizerBuilder`

```javascript
builder.setDictionary("embedded://ipadic");

// 読み込んだ辞書
builder.setDictionary(loadDictionary("embedded://ipadic"));
```

#### `setDictionaryInstance(dictionary)`

読み込み済みの辞書インスタンスをトークナイズに設定します。
URI の代わりにバイトデータから読み込んだ辞書（例: [`loadDictionaryFromBytes()`](#loaddictionaryfrombytesfiles) 経由）を使用する場合に使います。
`setDictionary()` で設定した辞書は、この辞書に置き換わります（2 つのうち最後に呼んだ方の辞書が使われます）。ビルダーのほかの設定（モード、`setUserDictionaryInstance()`、`setKeepWhitespace()`、`setSkipWhitespace()`、`setSpacePenalty()`、追加したフィルタ）は、URI で設定した辞書と同じようにこの辞書にも適用されます。

- **パラメータ**: `dictionary` (Dictionary) -- 読み込み済みの辞書オブジェクト。渡した辞書はそのまま使えるので、同じものを複数のトークナイザーやビルダーに渡せます。
- **戻り値**: `TokenizerBuilder`

```javascript
import { loadDictionaryFromBytes } from 'lindera-wasm';
import { loadDictionaryFiles } from 'lindera-wasm/opfs';

const files = await loadDictionaryFiles("ipadic");
const dictionary = loadDictionaryFromBytes(files);

builder.setDictionaryInstance(dictionary);
```

#### `setUserDictionaryInstance(userDictionary)`

読み込み済みのユーザー辞書インスタンスを設定します。`loadUserDictionaryFromBytesFor()` か `loadUserDictionaryFromBytes()`（CSV）、または `loadUserDictionaryBinFromBytes()`（ビルド済み `.bin`）でバイト列から読み込んでください。WebAssembly では URI ベースのユーザー辞書は使用できません。ユーザー辞書は、`setDictionary()` と `setDictionaryInstance()` のどちらで設定した辞書にも適用されます。

- **パラメータ**: `userDictionary` (UserDictionary) -- 読み込み済みのユーザー辞書オブジェクト。渡したユーザー辞書はそのまま使えるので、同じものを複数のトークナイザーやビルダーに渡せます。
- **戻り値**: `TokenizerBuilder`

#### `setUserDictionary(userDictionary)`

`setUserDictionaryInstance()` と同じです。ほかのバインディングでのメソッドの名前に合わせてあります。ほかのバインディングは URI も受け取りますが、ここで文字列を渡すと、ユーザー辞書を読み込む関数の名前を示すエラーを投げます。

- **パラメータ**: `userDictionary` (UserDictionary) -- `setUserDictionaryInstance()` と同じ
- **戻り値**: `TokenizerBuilder`

#### `setKeepWhitespace(keep)`

出力に空白トークンを保持するかどうかを設定します。保持した空白はラティスにも残るため、他のトークンも、MeCab と同様に空白をラティス上で読み飛ばすデフォルトの出力と変わることがあります。空白を出力せずにラティスにだけ残すには、代わりに [`setSkipWhitespace(false)`](#setskipwhitespaceskip) を使います。

- **パラメータ**: `keep` (boolean) -- `true` で空白トークンを保持
- **戻り値**: `TokenizerBuilder`

```javascript
builder.setKeepWhitespace(true);
```

#### `setSkipWhitespace(skip)`

空白をラティス上で読み飛ばすかどうかを設定します。意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.skip_whitespace` と同じです。`true` では空白を読み飛ばし、MeCab と同様に空白の前後の語を直接接続します。`false` では空白を独立したノード（空白の見出し語か `SPACE` の未知語）としてラティスに残します（v7 より前の動作。空白は引き続き出力から除外されます）。`null` または `undefined` では、辞書の `metadata.json` のデフォルトに戻ります（SudachiDict 以外では読み飛ばします）。

ここで設定した値は、`setDictionary()` と `setDictionaryInstance()` のどちらで設定した辞書でも、辞書のデフォルトより優先されます。空白トークンを保持するとき（`setKeepWhitespace(true)`）は効果がありません。保持した空白は常にラティスに残るためです。たとえば IPADIC では、`Google が 新しい` の `が` は、デフォルトでは助詞（`助詞`）、`setSkipWhitespace(false)` では接続詞（`接続詞`）と解析されます。詳しくは [Segmenter](../lindera/segmenter.md#空白文字の扱い) を参照してください。

- **パラメータ**: `skip` (boolean | null | undefined) -- 設定値。`null` または `undefined` で辞書のデフォルト。TypeScript の宣言では引数を省略できません。それ以外の値は JavaScript の真偽値の規則で扱われます
- **戻り値**: `TokenizerBuilder`

```javascript
// v7 より前と同じく、空白をラティスに残す
builder.setSkipWhitespace(false);
```

#### `setBreakCharacters(chars)`

区切り文字を設定します。`chars` の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.break_characters` と同じです：

- 文字列 -- 各文字が区切り文字になります。未知語は区切り文字と他の文字の境目をまたがず、decompose モードではシステム辞書の語もまたぎません。ユーザー辞書の語と、区切り文字だけからなる語は残ります。
- `""` -- 区切り文字を使いません。MeCab と同じ分割になります。
- `null` または `undefined` -- デフォルトの `・` です。以前の呼び出しを取り消すときに使います。

引数は省略できません。`setDictionary()` で設定した辞書にも、`setDictionaryInstance()` で設定した辞書にも効きます。それ以外の値では例外が送出されます。

たとえば IPADIC では、辞書に無い `レノン・ジョン` は、デフォルトでは `レノン`、`・`、`ジョン` に、`setBreakCharacters("")` では 1 つの未知語になります。詳しくは [Segmenter](../lindera/segmenter.md#区切り文字) を参照してください。

```javascript
// MeCab と同じく分割する
builder.setBreakCharacters("");
```

#### `setSpacePenalty(value)`

韓国語向けの左側空白ペナルティ（left-space penalty）を設定します。直前に空白がある候補のうち、本来は前の語に空白なしで付く品詞（助詞、語尾など）の候補にコストを加算します。

- **パラメータ**: `value` (boolean | object | null | undefined) -- 設定値。意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.space_penalty` と同じです
- **戻り値**: `TokenizerBuilder`

`value` は次のいずれかの形式をとります。それ以外の値ではエラー文字列が投げられます：

- `null` または `undefined` -- デフォルト。辞書が `metadata.json` に同梱するルールがあればそれを使います（ko-dic は mecab-ko-dic のルールを同梱し、他の同梱辞書はルールを持ちません）。以前の呼び出しを取り消すときにも使います。
- `false` -- ペナルティをオフにします。
- `true` -- 辞書のルールを要求します。ルールを同梱しない辞書では `build()` がエラーを投げます。
- `{ rules: [{ pos: [...], cost: n }, ...] }` 形式のオブジェクト -- 辞書のルールの代わりにこのルールを適用します。先頭品詞タグが `pos` に含まれる候補に `cost` を加算し、最初に一致したルールが使われます。

この設定は、`setDictionary()` で設定した辞書にも、`setDictionaryInstance()` で設定した辞書（たとえば `loadDictionaryFromBytes()` で OPFS から読み込んだ ko-dic）にも適用されます。辞書オブジェクト自体は変更されません。`Tokenizer` コンストラクタは、同じ設定を引数 `spacePenalty` で受け取ります。

```javascript
// ペナルティをオフにする
builder.setSpacePenalty(false);

// 明示的なルール
builder.setSpacePenalty({
    rules: [
        { pos: ["EC", "EF", "EP", "ETM", "ETN", "VCP", "XSA", "XSN", "XSV"], cost: 3000 },
        { pos: ["JC", "JKB", "JKC", "JKG", "JKO", "JKQ", "JKS", "JKV", "JX"], cost: 6000 },
    ],
});
```

> [!NOTE]
> v6.1.0 から、ko-dic では mecab-ko と同じく左側空白ペナルティがデフォルトで適用されます。たとえば `검색 이 잘 된다` の `이` は感動詞 `IC` と解析されます（ペナルティがなければ主格助詞 `JKS`）。オフにするには `builder.setSpacePenalty(false)` を呼び出してください。ルールを同梱しているのは Lindera 6.1.0 以降でビルドした ko-dic だけです。v6.0.0 リリースの ko-dic ではペナルティはオフのままで、辞書を再ビルドするまで `true` はエラーになります。詳しくは [Segmenter](../lindera/segmenter.md#左側空白ペナルティ韓国語) を参照してください。

#### `appendCharacterFilter(kind, args?)`

前処理パイプラインに文字フィルターを追加します。フィルターの名前と引数か、[`CharacterFilter`](#characterfilter) を渡します。

- **パラメータ**:
  - `kind` (string | CharacterFilter) -- フィルターの名前（例: `"unicode_normalize"`、`"japanese_iteration_mark"`）か、フィルターのオブジェクト。渡したオブジェクトはそのまま使えます
  - `args` (object, 省略可) -- フィルターの設定。名前で渡すときだけ指定できます
- **戻り値**: `TokenizerBuilder`

```javascript
builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });

// 同じフィルターをオブジェクトで渡す
builder.appendCharacterFilter(new CharacterFilter("unicode_normalize", { kind: "nfkc" }));
```

#### `appendTokenFilter(kind, args?)`

後処理パイプラインにトークンフィルターを追加します。フィルターの名前と引数か、[`TokenFilter`](#tokenfilter) を渡します。

- **パラメータ**:
  - `kind` (string | TokenFilter) -- フィルターの名前（例: `"japanese_stop_tags"`、`"lowercase"`）か、フィルターのオブジェクト。渡したオブジェクトはそのまま使えます
  - `args` (object, 省略可) -- フィルターの設定。名前で渡すときだけ指定できます
- **戻り値**: `TokenizerBuilder`

```javascript
builder.appendTokenFilter("japanese_stop_tags", {
    tags: ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"]
});

// フィルターをオブジェクトで渡す
builder.appendTokenFilter(new TokenFilter("lowercase"));
```

フィルターは、どちらの形で渡しても、追加した順に実行されます。名前で渡したフィルターは `build()` が作るので、フィルターに無い名前と、フィルターが処理できない引数は、`build()` のエラーになります。オブジェクトでは、オブジェクトを作るときのエラーになります。フィルターが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。オブジェクトと一緒に `args` を渡すと、エラー文字列が投げられます。

`setSpacePenalty`、`appendCharacterFilter`、`appendTokenFilter` の引数は、配列、オブジェクト、`Map` の入れ子が 128 段までです。それより深い値や、自分自身を含む値を渡すと、エラー文字列が投げられます。

#### `build()`

設定済みの `Tokenizer` インスタンスをビルドして返します。辞書を `setDictionary()` と `setDictionaryInstance()` のどちらで設定しても、すべての設定が適用されます。ビルド後もビルダーはそのまま使えるため、同じ設定から複数のトークナイザーをビルドできます。

- **戻り値**: `Tokenizer`

```javascript
const tokenizer = builder.build();
```

## Tokenizer

メインのトークナイザークラスです。`TokenizerBuilder.build()` またはコンストラクタ経由で作成できます。

### Tokenizer コンストラクタ

```javascript
const tokenizer = new Tokenizer(dictionary, mode, userDictionary, spacePenalty);
```

- **パラメータ**:
  - `dictionary` (Dictionary) -- 読み込み済みの辞書オブジェクト。渡した辞書はそのまま使えるので、同じものを複数のトークナイザーやビルダーに渡せます。
  - `mode` (Mode, 省略可) -- [`setMode()`](#setmodemode) と同じ [`Mode`](#mode)。`null` または `undefined`（デフォルト）では normal モードになります。渡した `Mode` はそのまま使えるので、同じものを複数のトークナイザーやビルダーに渡せます。`Mode` でない値を渡すと、`Error("expected instance of Mode")` が投げられます。
  - `userDictionary` (UserDictionary, 省略可) -- 読み込み済みのユーザー辞書。`null` または `undefined`（デフォルト）では、ユーザー辞書を使いません。`dictionary` と同じく、渡したユーザー辞書はそのまま使えます。`UserDictionary` でない値を渡すと、`Error("expected instance of UserDictionary")` が投げられます。
  - `spacePenalty` (boolean | object, 省略可) -- 左側空白ペナルティ。[`setSpacePenalty()`](#setspacepenaltyvalue) と同じ値を渡せます。`null` または `undefined`（デフォルト）では、辞書が同梱するルールを使います。不正な設定では、`setSpacePenalty()` や `build()` と同じくエラー文字列が投げられます。

### Tokenizer メソッド

#### `tokenize(text)`

入力テキストをトークナイズします。

- **パラメータ**: `text` (string) -- トークナイズするテキスト
- **戻り値**: `Token[]` -- トークンオブジェクトの配列

```javascript
const tokens = tokenizer.tokenize("関西国際空港");
```

#### `tokenizeSurfaces(text)`

入力テキストをトークナイズし、トークンの surface のみを返します。分かち書き用途の高速パスです。トークンオブジェクトを生成せず、形態素の詳細情報もロードしないため、surface 文字列だけが必要な場合は `tokenize` より大幅に高速です。結果は `tokenizer.tokenize(text).map((t) => t.surface)` と一致します。（Web Worker とは無関係です。）

- **パラメータ**: `text` (string) -- トークナイズするテキスト
- **戻り値**: `string[]` -- surface 文字列の配列

```javascript
const surfaces = tokenizer.tokenizeSurfaces("関西国際空港");
// ["関西国際空港"]
```

#### `tokenizeNbest(text, n, unique?, costThreshold?)`

トータルパスコスト順に N-best トークナイズ結果を返します。

- **パラメータ**:
  - `text` (string) -- トークナイズするテキスト
  - `n` (number) -- 返す結果の数。0 以上の整数
  - `unique` (boolean, 省略可) -- 同一のセグメンテーション結果を重複排除（デフォルト: `false`）
  - `costThreshold` (bigint, 省略可) -- `bestCost + threshold` 以内のパスのみ返す。64 ビットに収まる値
- **戻り値**: `{ tokens: Token[], cost: number }` の配列

```javascript
const results = tokenizer.tokenizeNbest("すもももももももものうち", 3);

// コスト閾値を指定する場合 -- bigint リテラルとして渡す必要がある点に注意
const resultsWithThreshold = tokenizer.tokenizeNbest("すもももももももものうち", 3, false, 100n);
```

#### `tokenizeBatch(texts, maxThreads?)`

配列の各テキストを `tokenize` と同じくトークナイズし、テキストの順にトークンを返します。WASM にはスレッドがないので、テキストは呼び出したスレッドで順に処理します。`maxThreads` は検査するだけで使いません。一括の処理を複数のスレッドで行うほかのバインディング向けに書いたコードが、そのまま動くようにするためです。テキストごとに WASM との境界を越えずに済みます。同じ理由で、Node.js のバインディングの `tokenizeBatchAsync` のような `Promise` 版はありません。WASM では、一括の処理は JavaScript のスレッドで動くままになるためです。

- **パラメータ**:
  - `texts` (string[]) -- トークナイズするテキスト
  - `maxThreads` (number, 省略可) -- 1 以上の整数。ほかの数を渡すと例外
- **戻り値**: テキストごとの `Token[]` の配列

```javascript
const batch = tokenizer.tokenizeBatch(["形態素解析", "すもももももももものうち"]);
```

#### `tokenizeSurfacesBatch(texts, maxThreads?)`

配列の各テキストを `tokenizeSurfaces` と同じくトークナイズします。そのほかは `tokenizeBatch` と同じです。

- **パラメータ**: `tokenizeBatch` と同じ
- **戻り値**: テキストごとの `string[]` の配列

#### `tokenizeNbestBatch(texts, n, unique?, costThreshold?, maxThreads?)`

配列の各テキストを `tokenizeNbest` と同じくトークナイズします。そのほかは `tokenizeBatch` と同じです。`n`、`unique`、`costThreshold` は各テキストに当てはまります。

- **パラメータ**: `texts` と `maxThreads` は `tokenizeBatch`、`n`、`unique`、`costThreshold` は `tokenizeNbest` と同じ
- **戻り値**: テキストごとの N-best の結果（`{ tokens: Token[], cost: number }` の配列）の配列

## Token

トークナイザーが生成する単一のトークンで、プレーンな JavaScript オブジェクトです。

### プロパティ

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `surface` | `string` | トークンの表層形 |
| `byteStart` | `number` | 元テキストでの開始バイトオフセット |
| `byteEnd` | `number` | 元テキストでの終了バイトオフセット |
| `position` | `number` | トークンの位置インデックス |
| `positionLength` | `number` | トークンが占める位置の数。ふつうは 1 で、トークンフィルターが複数のトークンから作ったトークンと、部分と一緒に残したトークンでは 2 以上になる |
| `wordId` | `number` | 辞書内の単語 ID |
| `isUnknown` | `boolean` | 未知語かどうか |
| `details` | `string[]` | 形態素の詳細フィールド |
| `dependency` | `object`（省略可） | トークンの文節とその係り先。トークンフィルター `japanese_dependency` を使ったときだけ、このプロパティがあります |

> [!NOTE]
> トークンは `wasm_bindgen` のクラスインスタンスではなくプレーンオブジェクトです。クラスインスタンスは JavaScript 側が解放するまでデータを Rust ヒープ上に保持するため、yield しない同期ループでトークナイズするとメモリが蓄積します。プレーンオブジェクトなら Rust 側に確保されるものが無く、結果は `JSON.stringify`、`structuredClone`、worker への転送を変換なしで通過します。フィールド名は `lindera-nodejs` バインディングと同じ camelCase です。

### 詳細情報の読み出し

`details` を直接インデックスします。範囲外のインデックスは `undefined` になります。

```javascript
const pos = token.details[0];     // 例: "名詞"
const reading = token.details[7]; // 例: "トウキョウ"
```

### トークンのシリアライズ

トークンは既にプレーンオブジェクトなので、そのままシリアライズできます。

```javascript
console.log(JSON.stringify(token, null, 2));
```

## TokenDependency

トークンの文節と、その文節の係り先です。トークンフィルター `japanese_dependency` を使うと、各トークンの `dependency` に入ります。フィルター、モデル、テキストの文への分け方は、[トークンフィルター](../lindera-dependency/token_filter.md)を見てください。

7.1.0 から、配布しているパッケージにフィルターが入っています。`dependency` feature が既定のビルドに入ったためです。モデルは入っていません。フィルターにはモデルファイルのバイト列を渡します。Lindera が公開している IPADIC のモデルは、各[リリース](https://github.com/lindera/lindera/releases)のページの `lindera-dependency-ipadic-<version>.zip` にある `dependency.model` で、`lindera dependency download ipadic` でもインストールできます（[インストール](../lindera-dependency/installation.md#モデル)）。`unidic`・`unidic-cwj`・`unidic-csj` のモデルもあり、`ipadic` のところが辞書の名前になります。

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `sentence` | `number` | テキストの中での文の番号。0 から |
| `bunsetsu` | `number` | 文の中での、トークンの文節の番号。0 から |
| `head` | `number \| null` | その文節の係り先の文節の番号。文の最後の文節では `null` |
| `role` | `string` | 文節の中での役割。`head`（主辞）、`function`（機能語）、`head_function`（両方）、`other` のどれか |
| `score` | `number` | その文節を係り先に付けた判定のスコア。判定の無いところは 0 |

```javascript
const model = new Uint8Array(await (await fetch("ipadic.model")).arrayBuffer());
const tokenizer = new TokenizerBuilder()
  .setDictionary("embedded://ipadic")
  .appendDependencyFilter(model)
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

WebAssembly にはファイルシステムが無いので、モデルはパスではなくバイト列（`Uint8Array`）で渡します。`appendTokenFilter("japanese_dependency", { model })` は `appendDependencyFilter(model)`（snake\_case の別名は `append_dependency_filter`）と同じ働きをし、`new TokenFilter("japanese_dependency", { model })` はフィルターを[オブジェクト](#tokenfilter)として作ります。3 つともその場でモデルを読み込み、モデルでないバイト列にはエラー文字列を投げます。パスを渡すと、バイト列を渡すように伝えるエラーになります。このフィルターと `appendDependencyFilter` は、`dependency` feature を付けたビルドにだけあります。フィルターを使わないトークンに `dependency` プロパティはありません。

## フィルターを単独で使う

フィルターは、[`CharacterFilter`](#characterfilter) と [`TokenFilter`](#tokenfilter) のオブジェクトとしても作れます。名前と引数はビルダーのメソッドと同じで、ビルダーを使わずに適用できます。

```javascript
import { CharacterFilter, TokenFilter, Tokenizer, loadDictionary } from '@your-scope/lindera-wasm-ipadic';

const dictionary = loadDictionary("embedded://ipadic");
const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
const baseForm = new TokenFilter("japanese_base_form");
const stopTags = new TokenFilter("japanese_stop_tags", {
    tags: ["助詞,連体化", "助詞,格助詞,一般", "助動詞", "記号,句点"]
});

const text = "㍿リンデラの本を読んだ。";
const filtered = normalize.apply(text);
let tokens = new Tokenizer(dictionary).tokenize(filtered.text);
tokens = baseForm.apply(tokens, dictionary);
tokens = stopTags.apply(tokens, dictionary);

const original = new TextEncoder().encode(text);
for (const token of tokens) {
    const start = filtered.correctStartOffset(token.byteStart);
    const end = filtered.correctEndOffset(token.byteEnd);
    const range = new TextDecoder().decode(original.subarray(start, end));
    console.log(`${token.surface}\t${start}-${end}\t${range}`);
}
```

```text
株式会社	0-3	㍿
リンデラ	3-15	リンデラ
本	18-21	本
読む	24-30	読ん
```

トークンの位置は `filtered.text` での位置です。`㍿` が `株式会社` に変わっているので、`correctStartOffset` と `correctEndOffset` で、フィルターを適用する前のテキストでの位置に直します。位置は、トークンフィルターを適用した後に直してください。文字フィルターが複数あるときは、最後に適用したものから順に直します。

同じオブジェクトを `TokenizerBuilder` に渡すと（[フィルタをオブジェクトで渡す](./quickstart.md#フィルタをオブジェクトで渡す)）、上と同じトークンが得られます。位置はトークナイザーが直すので、元のテキストでの位置になります。

1 つのフィルターは、何度でも、複数のビルダーでも使えます。フィルターは別のスレッドに送れないので、Web Worker ごとに、トークナイザーと同じようにフィルターも作ってください。トークンは送れます。

## CharacterFilter

単独で使える文字フィルターです。作った後に変わらず、1 つのフィルターを、いくつのテキストにも、複数のビルダーでも使えます。

### `new CharacterFilter(kind, args?)`

フィルターを名前と引数から作ります。どちらも [`appendCharacterFilter()`](#appendcharacterfilterkind-args) に渡すものと同じです。文字フィルターに無い名前や、そのフィルターが処理できない引数では、エラー文字列が投げられます。

### `characterFilter.apply(text)`

フィルターをテキストに適用し、[`FilteredText`](#filteredtext) を返します。

- **パラメータ**: `text` (string) -- テキスト
- **戻り値**: `FilteredText`

```javascript
import { CharacterFilter } from 'lindera-wasm';

const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
const { text, correctEndOffset } = normalize.apply("㍿の本");
console.log(text);
// 株式会社の本
console.log(correctEndOffset(12));
// 3
```

## FilteredText

文字フィルターをテキストに適用した結果です。[`Token`](#token) と同じくプレーンなオブジェクトなので、Rust のヒープには何も残りません。

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `text` | `string` | フィルターを適用したテキスト |
| `correctStartOffset` | `(offset: number) => number` | 適用した後のテキストでのトークンの始まりが、適用する前のテキストのどこに当たるかを返す |
| `correctEndOffset` | `(offset: number) => number` | 適用した後のテキストでのトークンの終わりが、適用する前のテキストのどこに当たるかを返す |

位置は、`Token` の `byteStart`・`byteEnd` と同じく、UTF-8 のバイト単位です。末尾より後ろの位置は、末尾として扱います。0 以上の整数でない値では、エラー文字列が投げられます。この 2 つは `this` を使わない関数なので、上の例のようにオブジェクトから取り出しても呼べます。

上の例では、`株式会社` が適用後のテキストの 0〜12 バイト、`㍿` が適用前のテキストの 0〜3 バイトなので、終わりの位置 12 は 3 に直ります。

2 つの関数の結果が違うのは、フィルターが文字を消したところです。トークンは、消した文字の後ろから始まり、前で終わります。[トークンの始まりと終わり](../concepts/filters_in_each_language.md#トークンの始まりと終わり)を参照してください。

`text` のほかの 2 つは関数なので、`JSON.stringify` では `text` だけが残り、`structuredClone` は例外を投げます。トークンを別のスレッドに送るときは、送る前に位置を直してください。

## TokenFilter

単独で使えるトークンフィルターです。`CharacterFilter` と同じく、作った後に変わりません。

### `new TokenFilter(kind, args?)`

フィルターを名前と引数から作ります。どちらも [`appendTokenFilter()`](#appendtokenfilterkind-args) に渡すものと同じです。投げるエラーは `CharacterFilter` と同じです。`japanese_dependency` の `model` は `Uint8Array` で渡します（[TokenDependency](#tokendependency) を参照）。

### `tokenFilter.apply(tokens, dictionary)`

フィルターをテキストのトークンに適用し、適用した後のトークンを返します。渡したトークンは変わりません。

- **パラメータ**:
  - `tokens` (TokenInit[]) -- テキストの順に並べたトークン。トークナイザーが作ったものでも、プログラムが作ったものでもかまいません
  - `dictionary` (Dictionary) -- トークンの辞書。フィルターは、詳細情報の欄の名前を決めるスキーマと、辞書の名前を読みます。単語は引きません
- **戻り値**: `Token[]`

```javascript
import { TokenFilter, Tokenizer, loadDictionary } from '@your-scope/lindera-wasm-ipadic';

const dictionary = loadDictionary("embedded://ipadic");
const stopTags = new TokenFilter("japanese_stop_tags", { tags: ["助詞,係助詞"] });

const tokens = new Tokenizer(dictionary).tokenize("彼は本を読んだ。");
console.log(stopTags.apply(tokens, dictionary).map((token) => token.surface));
// [ '彼', '本', 'を', '読ん', 'だ', '。' ]
```

終了が開始より前のトークンと、`positionLength` が 0 のトークンでは、エラー文字列が投げられます。プロパティの値が誤っているときのエラーは、`tokens[1].byteStart must be an integer between 0 and 4294967295, got -1` のように、誤りのある場所を示します。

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
import { TokenFilter, loadDictionary } from '@your-scope/lindera-wasm-ipadic';

const tokens = [
    { surface: "TOKYO", byteStart: 0, byteEnd: 5, position: 0 },
    { surface: "東京", byteStart: 5, byteEnd: 11, position: 1, details: ["名詞", "固有名詞"] },
];
const lowercase = new TokenFilter("lowercase");
const filtered = lowercase.apply(tokens, loadDictionary("embedded://ipadic"));
console.log(filtered.map((token) => token.surface));
// [ 'tokyo', '東京' ]
```

TypeScript の宣言では、`Token`、`TokenDependency`、`TokenInit`、`FilteredText` が interface です。

## ヘルパー関数

> [!NOTE]
> 以下の例のうち `embedded://ipadic` を読み込む例は、`@your-scope/lindera-wasm-ipadic` からインポートしています。これは、`embed-ipadic` feature でローカルビルドし、[npm パッケージの命名規則](./installation.md#npm-パッケージの命名規則) に従って名前を付けた自分のパッケージです。ほかの例は `lindera-wasm` からインポートしています。このプロジェクトが公開しているのは、辞書を含まない `lindera-wasm` だけです。npm にある scope の無い `lindera-wasm-ipadic` などは古い 2.x のビルドで、このパッケージではありません。

### `loadDictionary(uri)`

指定された URI から辞書を読み込みます。

- **パラメータ**: `uri` (string) -- 辞書の URI（例: `"embedded://ipadic"`）
- **戻り値**: `Dictionary`

```javascript
import { loadDictionary } from '@your-scope/lindera-wasm-ipadic';

const dict = loadDictionary("embedded://ipadic");
```

### `loadDictionaryFromBytes(files)`

辞書をファイルの中身から読み込みます。`loadDictionaryFiles()` が OPFS から読んだ結果などを渡します。7.5.0 での形を含めて、[バイトデータからの読み込み](./dictionary_management.md#バイトデータからの読み込み)を参照してください。

- **パラメータ**: `files` (`Record<string, Uint8Array | ArrayBuffer>`) -- ファイルの名前と、その中身
- **戻り値**: `Dictionary`

### `loadUserDictionaryFromBytes(csv, metadata)`

CSV バイト列（UTF-8）からユーザー辞書をビルドします。バイト列は `fetch`・ファイル入力・OPFS から取得します。

- **パラメータ**:
  - `csv` (Uint8Array | ArrayBuffer | number[]) -- ユーザー辞書 CSV の内容
  - `metadata` (Metadata) -- 組み合わせるシステム辞書のメタデータ（例: `dictionary.metadata`）。渡したメタデータはそのまま使えるので、同じものを何度でも渡せます。
- **戻り値**: `UserDictionary`

### `loadUserDictionaryFromBytesFor(csv, dictionary)`

読み込み済みのシステム辞書に合わせて、CSV バイト列（UTF-8）からユーザー辞書をビルドします。CSV はその辞書のメタデータでビルドし、接続コスト行列と照らして確認するので、文脈 ID が行列の範囲外にある行は、その CSV の行番号と表層形を示すエラーになります。辞書は借用するだけで、その後も使えます。

- **パラメータ**:
  - `csv` (Uint8Array | ArrayBuffer | number[]) -- ユーザー辞書 CSV の内容
  - `dictionary` (Dictionary) -- 組み合わせるシステム辞書
- **戻り値**: `UserDictionary`

### `loadUserDictionaryBinFromBytes(bytes)`

ビルド済みユーザー辞書（`lindera dictionary build --user` の出力）をバイト列から読み込みます。

- **パラメータ**: `bytes` (Uint8Array | ArrayBuffer | number[]) -- `.bin` の内容
- **戻り値**: `UserDictionary`

### `version()` / `getVersion()`

lindera-wasm パッケージのバージョン文字列を返します。

- **戻り値**: `string`

```javascript
import { version } from 'lindera-wasm';

console.log(version()); // 例: "7.6.0"
```

## ユーティリティクラス

### Mode

トークナイズモードです。normal モードか、[`Penalty`](#penalty) を持つ decompose モードを表します。Rust の `Mode`（[トークナイズモード](../lindera/segmenter.md#トークナイズモード)を参照）に対応するクラスで、[`setMode()`](#setmodemode) と [`Tokenizer` のコンストラクタ](#tokenizer-コンストラクタ) が受け取ります。

`Mode` には公開のコンストラクタがありません。`new Mode()` は TypeScript ではエラーになり、JavaScript ではメソッドを呼ぶとエラーを投げるオブジェクトができます。モードは次の静的メソッドで作成します。

| 静的メソッド | 説明 |
| --- | --- |
| `Mode.normal()` | normal モード。辞書コストに基づく標準的なトークナイズ |
| `Mode.decompose(penalty?)` | decompose モード。ペナルティベースのセグメンテーションで複合語を分解します。`penalty` は [`Penalty`](#penalty) で、`null` または `undefined`（デフォルト）では既定のペナルティを使います。`Penalty` でない値を渡すと、エラー文字列（`penalty must be a Penalty`）が投げられます |
| `Mode.fromStr(name)` | `"normal"` または `"decompose"`（既定のペナルティ）という名前のモード。名前の大文字と小文字は区別され、それ以外の名前では `Invalid mode` を含むエラー文字列が投げられます |

| プロパティ / メソッド | 型 | 説明 |
| --- | --- | --- |
| `name` | `string` | `"normal"` または `"decompose"`（読み取り専用） |
| `penalty` | `Penalty` または `undefined` | decompose モードのペナルティのコピー。normal モードでは `undefined`（読み取り専用） |
| `isNormal()` | `boolean` | normal モードかどうか |
| `isDecompose()` | `boolean` | decompose モードかどうか |
| `equals(other)` | `boolean` | `other` と名前とペナルティが等しいかどうか。`Mode` でない値を渡すと `Error("expected instance of Mode")` が投げられます |
| `toString()` | `string` | `name` と同じ名前を返す |

`Mode` は変更できません。`Mode.decompose()` は `Penalty` のコピーを持ち、`penalty` はさらに別のコピーを返すので、あとからどちらの `Penalty` を変更してもモードは変わりません。`Mode.decompose()` に渡した `Penalty` も、`setMode()` や `Tokenizer` のコンストラクタに渡した `Mode` も、そのまま使えます。

```javascript
import { Mode, Penalty } from 'lindera-wasm';

const mode = Mode.decompose(new Penalty(undefined, 0));
console.log(mode.name, mode.isNormal(), mode.isDecompose());
// decompose false true
console.log(`${mode}`, mode.penalty.kanji_penalty_length_penalty);
// decompose 0
console.log(mode.equals(Mode.decompose()), Mode.fromStr("decompose").equals(Mode.decompose()));
// false true
console.log(Mode.normal().penalty);
// undefined
```

### Penalty

decompose モードの設定です。複合語をどの程度積極的に分解するかを制御します。

```javascript
const penalty = new Penalty(
    kanjiThreshold?,     // 漢字の長さ閾値（デフォルト: 2）
    kanjiPenalty?,       // 漢字の長さペナルティ（デフォルト: 3000）
    otherThreshold?,     // その他の文字の長さ閾値（デフォルト: 7）
    otherPenalty?,       // その他の文字の長さペナルティ（デフォルト: 1700）
);
```

| プロパティ | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `kanji_penalty_length_threshold` | `number` | `2` | 漢字複合語分割の長さ閾値 |
| `kanji_penalty_length_penalty` | `number` | `3000` | 閾値を超える漢字複合語のペナルティコスト |
| `other_penalty_length_threshold` | `number` | `7` | 非漢字複合語分割の長さ閾値 |
| `other_penalty_length_penalty` | `number` | `1700` | 閾値を超える非漢字複合語のペナルティコスト |

[`Mode.decompose()`](#mode) に渡し、そのモードを [`setMode()`](#setmodemode) か [`Tokenizer` のコンストラクタ](#tokenizer-コンストラクタ) に渡します。`Penalty` は読み取られるだけで消費されないので、同じものを何度でも渡せます。長さのペナルティをなくすと、decompose モードでも normal モードと同じく長い語が分割されずに残ります。

```javascript
import { Mode, Penalty, Tokenizer, TokenizerBuilder, loadDictionary } from '@your-scope/lindera-wasm-ipadic';

const text = "関西国際空港限定トートバッグ";
const surfaces = (tokenizer) => tokenizer.tokenize(text).map((token) => token.surface);

const builder = new TokenizerBuilder();
builder.setDictionary("embedded://ipadic");
console.log(surfaces(builder.setMode(Mode.normal()).build()));
// [ '関西国際空港', '限定', 'トートバッグ' ]

console.log(surfaces(builder.setMode(Mode.decompose()).build()));
// [ '関西', '国際', '空港', '限定', 'トートバッグ' ]

const mode = Mode.decompose(new Penalty(undefined, 0, undefined, 0));
console.log(surfaces(builder.setMode(mode).build()));
// [ '関西国際空港', '限定', 'トートバッグ' ]

const tokenizer = new Tokenizer(loadDictionary("embedded://ipadic"), mode);
console.log(surfaces(tokenizer));
// [ '関西国際空港', '限定', 'トートバッグ' ]
```

### LinderaError

Lindera 操作のエラー型です。

```javascript
const error = new LinderaError("message");
console.log(error.message);    // "message"
console.log(error.toString()); // "message"
```

| プロパティ / メソッド | 型 | 説明 |
| --- | --- | --- |
| `message` | `string` | エラーメッセージ |
| `toString()` | `string` | エラーメッセージを返す |

> [!NOTE]
> `LinderaError` はユーティリティクラスとしてエクスポートされていますが、`TokenizerBuilder`・`Tokenizer`・`Mode`・辞書読み込み関数（`lindera-wasm/src/tokenizer.rs`、`lindera-wasm/src/mode.rs`、`lindera-wasm/src/dictionary.rs`）の実際のエラーパスはすべて `JsValue::from_str(...)` で reject しており、`JsLinderaError`/`LinderaError` のインスタンスではありません。そのため、これらの API が投げるエラーは JavaScript 側では単なる文字列として現れます。例外は、メソッドが受け取るクラスのインスタンスでない引数（`setMode()` に渡したモード名など）です。JS グルーが Rust を呼ぶ前にこれを確かめ、`expected instance of <クラス名>`（この例では `expected instance of Mode`）というメッセージの `Error` を投げます。`catch (e) { ... }` で捕捉する際は、`e` を `LinderaError` インスタンスではなく `string` か `Error` として扱ってください。

## snake\_case エイリアス

Python API との一貫性のため、次のメソッドは snake\_case 形式でも利用可能です：

| camelCase | snake\_case |
| --- | --- |
| `setMode()` | `set_mode()` |
| `setDictionary()` | `set_dictionary()` |
| `setDictionaryInstance()` | `set_dictionary_instance()` |
| `setUserDictionaryInstance()` | `set_user_dictionary_instance()` |
| `setUserDictionary()` | `set_user_dictionary()` |
| `setKeepWhitespace()` | `set_keep_whitespace()` |
| `setSkipWhitespace()` | `set_skip_whitespace()` |
| `setBreakCharacters()` | `set_break_characters()` |
| `setSpacePenalty()` | `set_space_penalty()` |
| `appendCharacterFilter()` | `append_character_filter()` |
| `appendTokenFilter()` | `append_token_filter()` |
| `appendDependencyFilter()` | `append_dependency_filter()` |
| `tokenizeSurfaces()` | `tokenize_surfaces()` |
| `tokenizeNbest()` | `tokenize_nbest()` |
| `tokenizeBatch()` | `tokenize_batch()` |
| `tokenizeSurfacesBatch()` | `tokenize_surfaces_batch()` |
| `tokenizeNbestBatch()` | `tokenize_nbest_batch()` |
| `loadDictionary()` | `load_dictionary()` |
| `loadDictionaryFromBytes()` | `load_dictionary_from_bytes()` |
| `loadUserDictionaryFromBytes()` | `load_user_dictionary_from_bytes()` |
| `loadUserDictionaryFromBytesFor()` | `load_user_dictionary_from_bytes_for()` |
| `loadUserDictionaryBinFromBytes()` | `load_user_dictionary_bin_from_bytes()` |

`Mode` のメソッド（`fromStr()`、`isNormal()`、`isDecompose()`）には snake\_case のエイリアスはありません。フィルターのオブジェクト、`FilteredText`、トークンの名前にもありません。

# トークナイザー API

## TokenizerBuilder

`TokenizerBuilder` はビルダーパターンを使用して `Tokenizer` インスタンスを設定・構築します。

### コンストラクタ

#### `new Lindera\TokenizerBuilder()`

デフォルト設定か、環境変数 [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) が指すファイルの設定で、新しいビルダーを作成します。ライブラリの中では、環境変数を読まない [`fromConfig([])`](#linderatokenizerbuilderfromconfigconfig) を使ってください。

```php
<?php

$builder = new Lindera\TokenizerBuilder();
```

#### `Lindera\TokenizerBuilder::fromFile($file_path)`

YAML か JSON の[設定ファイル](../lindera-analysis/configuration.md)から、新しいビルダーを作成します。static メソッドです。ビルダーに対して呼んでも新しいビルダーを返し、そのビルダーは変わりません。継承したクラスから呼んでも、返すのは `Lindera\TokenizerBuilder` です。

```php
<?php

$builder = Lindera\TokenizerBuilder::fromFile('config.json');
```

#### `Lindera\TokenizerBuilder::fromConfig($config)`

[設定ファイル](../lindera-analysis/configuration.md)と同じ内容の連想配列から、新しいビルダーを作成します。環境変数は読みません。どのキーも省略でき、`[]` を渡すと、何も設定していないビルダーになります。配列でない値を渡すと `TypeError` を、リストを渡したときや `segmenter` が連想配列でないときは `ValueError` を投げます。配列 `character_filters` と `token_filters` の添字は、`array_filter` の後のように飛んでいてもかまいません。辞書・モード・フィルタの間違いは、`build()` が報告します。綴りの違うキーなど、そのほかの間違いは、標準エラー出力に警告が出ます。詳しくは[コードで渡す設定](../lindera-analysis/configuration.md#コードで渡す設定)と[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

```php
<?php

$builder = Lindera\TokenizerBuilder::fromConfig([
    'segmenter' => ['mode' => 'normal', 'dictionary' => 'embedded://ipadic'],
    'token_filters' => [['kind' => 'lowercase']],
]);
```

### 設定メソッド

これらのメソッドはどれもビルダーを返すので、呼び出しをつなげて書けます：

```php
$tokenizer = (new Lindera\TokenizerBuilder())
    ->setMode(Lindera\Mode::normal())
    ->setDictionary('embedded://ipadic')
    ->appendTokenFilter('lowercase')
    ->build();
```

#### `setMode($mode)`

トークナイズモードを [`Lindera\Mode`](#mode) で設定します。

- `Lindera\Mode::normal()` -- 標準的なトークナイズ（デフォルト）
- `Lindera\Mode::decompose($penalty)` -- 複合語をより小さな単位に分解。[`Lindera\Penalty`](#penalty) を省略すると既定のペナルティを使います

`$mode` には `Lindera\Mode` だけを渡せます。`'normal'` のような文字列、`null`、ほかのクラスのオブジェクトを渡すと `TypeError` をスローします。モードを名前で選ぶには [`Lindera\Mode::fromStr($name)`](#mode-の作成) を渡します。

```php
$builder->setMode(Lindera\Mode::normal());
$builder->setMode(Lindera\Mode::decompose(new Lindera\Penalty(kanji_penalty_length_penalty: 0)));
```

#### `setDictionary($path)`

システム辞書を設定します。辞書のパスか URI、または読み込んだ `Lindera\Dictionary` を渡します。前に設定した辞書は置き換わります。

```php
// 埋め込み辞書を使用
$builder->setDictionary('embedded://ipadic');

// 外部辞書を使用
$builder->setDictionary('/path/to/dictionary');

// 読み込んだ辞書を使用
$builder->setDictionary(Lindera\Dictionary::load('/path/to/dictionary'));
```

#### `setUserDictionary($uri)`

ユーザー辞書を設定します。ユーザー辞書の URI か、読み込んだ `Lindera\UserDictionary` を渡します。前に設定したユーザー辞書は置き換わります。

```php
$builder->setUserDictionary('/path/to/user_dictionary.csv');
```

#### `setKeepWhitespace($keep)`

出力に空白トークンを含めるかどうかを制御します。残した空白はラティスにも残るため、他のトークンも、MeCab と同様に空白をラティス上で読み飛ばすデフォルトの出力と変わることがあります。空白を出力せずにラティスにだけ残すには、代わりに [`setSkipWhitespace(false)`](#setskipwhitespaceskip) を使います。

```php
$builder->setKeepWhitespace(true);
```

#### `setSkipWhitespace($skip)`

空白をラティス上で読み飛ばすかどうかを設定します。`$skip` の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.skip_whitespace` と同じです：

- `true` -- 空白を読み飛ばし、MeCab と同様に空白の前後の語を直接接続します。
- `false` -- 空白を独立したノード（空白の見出し語か `SPACE` の未知語）としてラティスに残します（v7 より前の動作）。空白は引き続き出力から除外されます。
- `null` -- 辞書の `metadata.json` のデフォルトです。SudachiDict 以外では読み飛ばします。以前の呼び出しを取り消すときに使います。

ここで設定した値は、辞書のデフォルトと、`fromFile` で読み込んだ `skip_whitespace` より優先されます。空白トークンを残すとき（`setKeepWhitespace(true)`）は効果がありません。残した空白は常にラティスに残るためです。引数は省略できず、それ以外の型の値では `TypeError` をスローします。

たとえば IPADIC では、`Google が 新しい` の `が` は、デフォルトでは助詞（`助詞`）、`setSkipWhitespace(false)` では接続詞（`接続詞`）と解析されます。詳しくは [Segmenter](../lindera/segmenter.md#空白文字の扱い) を参照してください。

```php
// v7 より前と同じく、空白をラティスに残す
$builder->setSkipWhitespace(false);
```

#### `setBreakCharacters($chars)`

区切り文字を設定します。`$chars` の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.break_characters` と同じです：

- 文字列 -- 各文字が区切り文字になります。未知語は区切り文字と他の文字の境目をまたがず、decompose モードではシステム辞書の語もまたぎません。ユーザー辞書の語と、区切り文字だけからなる語は残ります。
- `''` -- 区切り文字を使いません。MeCab と同じ分割になります。
- `null` -- デフォルトの `・` です。以前の呼び出しを取り消すときに使います。

引数は省略できません。ここで設定した値は、`fromFile` で読み込んだ `break_characters` より優先されます。ほかの型の値では `TypeError` が送出されます。

たとえば IPADIC では、辞書に無い `レノン・ジョン` は、デフォルトでは `レノン`、`・`、`ジョン` に、`setBreakCharacters('')` では 1 つの未知語になります。詳しくは [Segmenter](../lindera/segmenter.md#区切り文字) を参照してください。

```php
// MeCab と同じく分割する
$builder->setBreakCharacters('');
```

#### `setSpacePenalty($value)`

韓国語向けの左側空白ペナルティ（left-space penalty）を設定します。直前に空白がある候補のうち、本来は前の語に空白なしで付く品詞（助詞、語尾など）の候補にコストを加算します。`$value` の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.space_penalty` と同じです：

- `null` -- デフォルト。辞書が `metadata.json` に同梱するルールがあればそれを使います（ko-dic は mecab-ko-dic のルールを同梱し、他の同梱辞書はルールを持ちません）。以前の呼び出しを取り消すときにも使います。
- `false` -- ペナルティをオフにします。
- `true` -- 辞書のルールを要求します。ルールを同梱しない辞書では `build()` が `ValueError` をスローします。
- 連想配列 `['rules' => [['pos' => [...], 'cost' => n], ...]]` -- 辞書のルールの代わりにこのルールを適用します。先頭品詞タグが `pos` に含まれる候補に `cost` を加算し、最初に一致したルールが使われます。

`rules` と各 `pos` はキーが `0, 1, 2, ...` のリストでなければなりません（`array_filter()` や `array_unique()` の後は `array_values()` を適用してください）。`cost` は 32 ビットの範囲の `int` でなければならず、`6000.0` のような float は拒否されます。それ以外の値では、オブジェクト（`stdClass` や `true` を渡さない `json_decode()` の結果）や `NAN`、`INF` も含めて `ValueError` がスローされます。

```php
$builder->setDictionary('embedded://ko-dic');

// ペナルティをオフにする
$builder->setSpacePenalty(false);

// 明示的なルール
$builder->setSpacePenalty([
    'rules' => [
        ['pos' => ['EC', 'EF', 'EP', 'ETM', 'ETN', 'VCP', 'XSA', 'XSN', 'XSV'], 'cost' => 3000],
        ['pos' => ['JC', 'JKB', 'JKC', 'JKG', 'JKO', 'JKQ', 'JKS', 'JKV', 'JX'], 'cost' => 6000],
    ],
]);

// 辞書のデフォルトに戻す
$builder->setSpacePenalty(null);
```

> [!NOTE]
> v6.1.0 から、ko-dic では mecab-ko と同じく左側空白ペナルティがデフォルトで適用されます。たとえば `검색 이 잘 된다` の `이` は感動詞 `IC` と解析されます（ペナルティがなければ主格助詞 `JKS`）。オフにするには `$builder->setSpacePenalty(false)` を呼び出してください。[`new Lindera\Tokenizer(...)`](#new-linderatokenizerdictionary-mode-user_dictionary-space_penalty) で作成するトークナイザーでは `space_penalty: false` を渡します。ルールを同梱しているのは Lindera 6.1.0 以降でビルドした ko-dic だけです。v6.0.0 リリースの ko-dic ではペナルティはオフのままで、辞書を再ビルドするまで `true` はエラーになります。詳しくは [Segmenter](../lindera/segmenter.md#左側空白ペナルティ韓国語) を参照してください。

#### `appendCharacterFilter($kind, $args = null)`

前処理パイプラインに文字フィルターを追加します。フィルターの名前と引数か、[`Lindera\CharacterFilter`](#characterfilter) を渡します。

```php
$builder->appendCharacterFilter('unicode_normalize', ['kind' => 'nfkc']);

// 同じフィルターをオブジェクトで渡す
$builder->appendCharacterFilter(new Lindera\CharacterFilter('unicode_normalize', ['kind' => 'nfkc']));
```

#### `appendTokenFilter($kind, $args = null)`

後処理パイプラインにトークンフィルターを追加します。フィルターの名前と引数か、[`Lindera\TokenFilter`](#tokenfilter) を渡します。フィルターに引数が要らなければ、`$args` は省略できます。

```php
$builder->appendTokenFilter('lowercase');

// 同じフィルターをオブジェクトで渡す
$builder->appendTokenFilter(new Lindera\TokenFilter('lowercase'));
```

フィルターは、どちらの形で渡しても、追加した順に実行されます。名前で渡したフィルターは `build()` が作るので、フィルターに無い名前と、フィルターが処理できない引数は、`build()` のエラーになります。オブジェクトでは、オブジェクトを作るときのエラーになります。フィルターが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。オブジェクトと一緒に `$args` を渡すと `ValueError` をスローします。

`setSpacePenalty`、`appendCharacterFilter`、`appendTokenFilter` の引数は、配列の入れ子が 128 段までです。それより深い配列を渡すと `ValueError` をスローします。

### ビルド

#### `build()`

設定された内容で `Tokenizer` をビルドして返します。

```php
$tokenizer = $builder->build();
```

## Tokenizer

`Tokenizer` はテキストに対して形態素解析を行います。

### Tokenizer の作成

#### `new Lindera\Tokenizer($dictionary, $mode, $user_dictionary, $space_penalty)`

読み込み済みの辞書から直接トークナイザーを作成します。`$mode`、`$user_dictionary`、`$space_penalty` は省略でき、デフォルトは `null` です。

`$mode` には、[`setMode()`](#setmodemode) と同じく [`Lindera\Mode`](#mode) を渡します。`null` は normal モードを意味します。文字列 `'normal'` など、型の違う値を渡すと `TypeError` をスローします。

`$space_penalty` には [`setSpacePenalty()`](#setspacepenaltyvalue) と同じ値を渡せます。`null` では辞書が同梱する左側空白ペナルティのルール（ko-dic は同梱しています）を使います。オフにするには `false` を渡します。名前付き引数で渡せば、ほかの省略可能な引数を飛ばせます。不正な設定では、`setSpacePenalty()` や `build()` と同じく `ValueError` をスローします。

```php
<?php

$dictionary = Lindera\Dictionary::load('embedded://ipadic');
$tokenizer = new Lindera\Tokenizer($dictionary, Lindera\Mode::normal());

// 左側空白ペナルティなしの ko-dic
$koTokenizer = new Lindera\Tokenizer(Lindera\Dictionary::load('embedded://ko-dic'), space_penalty: false);
```

ユーザー辞書を指定する場合：

```php
<?php

$dictionary = Lindera\Dictionary::load('embedded://ipadic');
$userDictionary = Lindera\Dictionary::loadUserFor('/path/to/user_dictionary.csv', $dictionary);

$tokenizer = new Lindera\Tokenizer($dictionary, Lindera\Mode::normal(), $userDictionary);
```

### Tokenizer メソッド

#### `tokenize($text)`

入力テキストをトークナイズし、`Token` オブジェクトの配列を返します。

```php
$tokens = $tokenizer->tokenize('形態素解析');
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `$text` | `string` | トークナイズするテキスト |

**戻り値:** `array<Token>`

#### `tokenizeSurfaces($text)`

入力テキストをトークナイズし、トークンの surface のみを文字列の配列として返します。分かち書き用途の高速パスです。`Token` オブジェクトを生成せず、形態素の詳細情報もロードしないため、surface 文字列だけが必要な場合は `tokenize` より大幅に高速です。結果は `array_map(fn ($t) => $t->surface, $tokenizer->tokenize($text))` と一致します。

```php
<?php

$surfaces = $tokenizer->tokenizeSurfaces('形態素解析');
// ["形態素", "解析"]
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `$text` | `string` | トークナイズするテキスト |

**戻り値:** `array<string>`

#### `tokenizeNbest($text, $n, $unique, $cost_threshold)`

N-best トークナイズ結果を返します。各結果は `NbestResult` オブジェクトで、トークン配列とトータルパスコストを含みます。

```php
$results = $tokenizer->tokenizeNbest('すもももももももものうち', 3);
foreach ($results as $result) {
    echo "Cost: {$result->cost}\n";
    foreach ($result->tokens as $token) {
        echo "  {$token->surface}\n";
    }
}
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `$text` | `string` | トークナイズするテキスト |
| `$n` | `int` | 返す結果の数。0 以上 |
| `$unique` | `bool\|null` | 重複する結果を除く（デフォルト: `false`） |
| `$cost_threshold` | `int\|null` | 最良パスとのコストの差の上限（デフォルト: `null`） |

**戻り値:** `array<NbestResult>`

#### `tokenizeBatch($texts, $max_threads)`

配列の各テキストを `tokenize` と同じくトークナイズし、最大 `$max_threads` 個のスレッドで処理して、テキストの順にトークンを返します。結果はスレッドの数によらず同じです。トークナイズは複数のスレッドで動きますが、呼び出しは全部のテキストが終わるまで戻りません。

```php
<?php

$batch = $tokenizer->tokenizeBatch(['形態素解析', 'すもももももももものうち']);
foreach ($batch as $tokens) {
    echo implode(' ', array_map(fn($token) => $token->surface, $tokens)), "\n";
}
```

各テキストは 1 回の呼び出しとしてトークナイズされます。文書の行の配列を渡すと各行のトークンになり、文書全体を 1 つのテキストとしてトークナイズした結果とは違います。短い配列は 1 つのスレッドで処理し（1 スレッドあたり 16 KiB 以上の入力が要ります）、ユーザー辞書があれば各スレッドがそれぞれ複製を持ちます。結果が大きい一括（数 MB のテキストのトークンなど）は、既定より少ないスレッドのほうが速いことがあります。多くのスレッドが同時にトークンのメモリを作ると、時間の多くがカーネルの中で使われるためです。

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `$texts` | `array<string>` | トークナイズするテキスト |
| `$max_threads` | `int\|null` | 最大のスレッドの数。1 以上（デフォルト: `null`、CPU の数）。1 未満は `ValueError` |

**戻り値:** `array<array<Token>>`

#### `tokenizeSurfacesBatch($texts, $max_threads)`

配列の各テキストを `tokenizeSurfaces` と同じくトークナイズし、`tokenizeBatch` と同じく最大 `$max_threads` 個のスレッドで処理します。

**パラメータ:** `tokenizeBatch` と同じです。

**戻り値:** `array<array<string>>`

#### `tokenizeNbestBatch($texts, $n, $unique, $cost_threshold, $max_threads)`

配列の各テキストを `tokenizeNbest` と同じくトークナイズし、`tokenizeBatch` と同じく最大 `$max_threads` 個のスレッドで処理します。`$n`、`$unique`、`$cost_threshold` は各テキストに当てはまります。

**パラメータ:** `$texts` と `$max_threads` は `tokenizeBatch`、`$n`、`$unique`、`$cost_threshold` は `tokenizeNbest` と同じです。

**戻り値:** `array<array<NbestResult>>`

## NbestResult

`NbestResult` は N-best トークナイズの個別の結果を表します。

### NbestResult プロパティ

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `tokens` | `array<Token>` | トークンの配列 |
| `cost` | `int` | トータルパスコスト |

## Token

`Token` は単一の形態素トークンを表します。

### Token の作成

#### `new Lindera\Token($surface, $byte_start, $byte_end, $position, $position_length = null, $word_id = null, $is_unknown = null, $details = null, $dependency = null)`

トークンは、ふだんはトークナイザーが作ります。[`TokenFilter`](#tokenfilter) を適用するために、プログラムが自分で作ることもできます。引数は下のプロパティと同じです。省略するか `null` を渡すと、`$position_length` は 1、`$word_id` は 0、`$is_unknown` は `false`、`$details` は空の配列になります。

```php
$token = new Lindera\Token('東京', 0, 6, 0, details: ['名詞', '固有名詞', '地域', '一般']);
```

### Token プロパティ

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `surface` | `string` | トークンの表層形 |
| `byte_start` | `int` | 元テキストでの開始バイト位置 |
| `byte_end` | `int` | 元テキストでの終了バイト位置 |
| `position` | `int` | トークンの位置インデックス |
| `position_length` | `int` | トークンが占める位置の数。ふつうは 1 で、トークンフィルターが複数のトークンから作ったトークンでは 2 以上になる |
| `word_id` | `int` | 辞書の単語 ID |
| `is_unknown` | `bool` | 辞書に登録されていない単語の場合 `true` |
| `details` | `array<string>` | 形態素の詳細情報（品詞、読みなど） |
| `dependency` | `Lindera\TokenDependency` または `null` | トークンの文節とその係り先。トークンフィルター `japanese_dependency` を使ったときだけ入り、それ以外は `null` |

### Token メソッド

#### `getDetail($index)`

指定されたインデックスの詳細文字列を返します。その位置に詳細がない場合は `null` を返します。負のインデックスは `ValueError` を投げます。

```php
$token = $tokenizer->tokenize('東京')[0];
$pos = $token->getDetail(0);        // 例: "名詞"
$subpos = $token->getDetail(1);     // 例: "固有名詞"
$reading = $token->getDetail(7);    // 例: "トウキョウ"
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `$index` | `int` | details 配列へのゼロベースインデックス |

**戻り値:** `string` または `null`

#### `toArray()`

トークンを連想配列として返します。各フィールドは PHP の自然な型を保つため、
独自のエンコーダなしでシリアライズできます。

```php
$data = $tokenizer->tokenize('東京')[0]->toArray();
// ['surface' => '東京', 'byte_start' => 0, 'byte_end' => 6, 'position' => 0,
//  'position_length' => 1, 'word_id' => 12345, 'is_unknown' => false,
//  'details' => [...], 'dependency' => null]

echo json_encode(array_map(fn($t) => $t->toArray(), $tokens));
```

**戻り値:** `surface`、`byte_start`、`byte_end`、`position`、
`position_length`、`word_id`、`is_unknown`、`details`、`dependency` をキーに
持つ `array`。

> [!NOTE]
> `Lindera\Token` は `JsonSerializable` を実装していないため、トークンオブジェクトを
> そのまま `json_encode` に渡してもこれらのフィールドは出力されません。先に
> `toArray()` を呼んでください。この拡張は ext-php-rs でビルドされており、その
> `#[php_class]` はまだ実装インターフェースを宣言できません（上流の
> [ext-php-rs#326](https://github.com/davidcole1340/ext-php-rs/issues/326)）。

`details` の構造は辞書によって異なります：

- **IPADIC**: `[品詞, 品詞細分類1, 品詞細分類2, 品詞細分類3, 活用型, 活用形, 原形, 読み, 発音]`
- **UniDic**: UniDic 仕様に準拠した詳細な形態素情報
- **ko-dic / CC-CEDICT / Jieba**: 各辞書固有の詳細フォーマット

## TokenDependency

トークンの文節と、その文節の係り先です。トークンフィルター `japanese_dependency` を使うと、各トークンの `dependency` に入ります。フィルター、モデル、テキストの文への分け方は、[トークンフィルター](../lindera-dependency/token_filter.md)を見てください。

7.1.0 から、配布しているパッケージにフィルターが入っています。`dependency` feature が既定のビルドに入ったためです。モデルは入っていません。フィルターにはモデルファイルのパスを渡します。Lindera が公開している IPADIC のモデルは、各[リリース](https://github.com/lindera/lindera/releases)のページの `lindera-dependency-ipadic-<version>.zip` にある `dependency.model` で、`lindera dependency download ipadic` でもインストールできます（[インストール](../lindera-dependency/installation.md#モデル)）。`unidic`・`unidic-cwj`・`unidic-csj` のモデルもあり、`ipadic` のところが辞書の名前になります。

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `sentence` | `int` | テキストの中での文の番号。0 から |
| `bunsetsu` | `int` | 文の中での、トークンの文節の番号。0 から |
| `head` | `int` または `null` | その文節の係り先の文節の番号。文の最後の文節では `null` |
| `role` | `string` | 文節の中での役割。`head`（主辞）、`function`（機能語）、`head_function`（両方）、`other` のどれか |
| `score` | `float` | その文節を係り先に付けた判定のスコア。判定の無いところは 0 |

```php
$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('embedded://ipadic');
$builder->appendTokenFilter('japanese_dependency', ['model' => 'ipadic.model']);
$tokenizer = $builder->build();
foreach ($tokenizer->tokenize('彼は赤い花を見た。') as $token) {
    $dependency = $token->dependency;
    echo $token->surface, ' ', $dependency->bunsetsu, ' ',
        var_export($dependency->head, true), ' ', $dependency->role, "\n";
}
```

```text
彼 0 3 head
は 0 3 function
赤い 1 2 head_function
花 2 3 head
を 2 3 function
見 3 NULL head
た 3 NULL function
。 3 NULL other
```

`TokenDependency::toArray()` は 5 つのフィールドを配列で返し、`Token::toArray()` はそれを `dependency` というキーに入れます（フィルターなしでは `null`）。

プログラムが作る `Token` には、`new Lindera\TokenDependency($sentence, $bunsetsu, $head, $role, $score = null)` で係り受けを付けられます。`$score` を省略すると 0 になります。`$role` が 4 つのどれでもなければ `ValueError` をスローします。

## CharacterFilter

単独で使える文字フィルターです。ほかの部品との組み合わせ方は、[フィルタを単独で使う](./text_processing_pipeline.md#フィルタを単独で使う)を見てください。

フィルターは、作った後に変わりません。1 つのフィルターを、いくつのテキストにも、複数のビルダーでも使えます。

### `new Lindera\CharacterFilter($kind, $args = null)`

フィルターを名前と引数から作ります。どちらも [`appendCharacterFilter`](#appendcharacterfilterkind-args--null) に渡すものと同じです。文字フィルターに無い名前、そのフィルターが処理できない引数、128 段より深い配列の入れ子では、`ValueError` をスローします。`$args` に入れられる値は、`null`、`bool`、`int`、有限の `float`、`string` と、それらの配列です。ほかの値があれば `TypeError` をスローします。

### `CharacterFilter::apply($text)`

フィルターをテキストに適用し、`FilteredText` を返します。

```php
$normalize = new Lindera\CharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
$filtered = $normalize->apply('㍿の本');
echo $filtered->text, "\n";
// 株式会社の本
echo $filtered->correctEndOffset(12), "\n";
// 3
```

## FilteredText

文字フィルターをテキストに適用した結果です。

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `text` | `string` | フィルターを適用したテキスト |

### `correctStartOffset($offset)` / `correctEndOffset($offset)`

適用した後のテキストでのトークンの始まりと終わりが、適用する前のテキストのどこに当たるかを返します。位置は `Token` の `byte_start`・`byte_end` と同じく、UTF-8 のバイト単位です。末尾より後ろの位置は、末尾として扱います。負の位置では `ValueError` をスローします。

上の例では、`株式会社` が適用後のテキストの 0〜12 バイト、`㍿` が適用前のテキストの 0〜3 バイトなので、終わりの位置 12 は 3 に直ります。

2 つのメソッドの結果が違うのは、フィルターが文字を消したところです。トークンは、消した文字の後ろから始まり、前で終わります。[トークンの始まりと終わり](../concepts/filters_in_each_language.md#トークンの始まりと終わり)を参照してください。

## TokenFilter

単独で使えるトークンフィルターです。`CharacterFilter` と同じく、作った後に変わりません。

### `new Lindera\TokenFilter($kind, $args = null)`

フィルターを名前と引数から作ります。どちらも [`appendTokenFilter`](#appendtokenfilterkind-args--null) に渡すものと同じです。スローする例外は `CharacterFilter` と同じです。加えて、`japanese_dependency` の `model` のようなファイルを読み込めないときは `ValueError` になります。

### `TokenFilter::apply($tokens, $dictionary)`

フィルターをテキストのトークンに適用し、適用した後のトークンを返します。渡したトークンは変わりません。

```php
$dictionary = Lindera\Dictionary::load('embedded://ipadic');
$stopTags = new Lindera\TokenFilter('japanese_stop_tags', ['tags' => ['助詞,係助詞']]);

$tokens = (new Lindera\Tokenizer($dictionary))->tokenize('彼は本を読んだ。');
$tokens = $stopTags->apply($tokens, $dictionary);
echo implode(' ', array_map(fn($token) => $token->surface, $tokens)), "\n";
// 彼 本 を 読ん だ 。
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `$tokens` | `array<Lindera\Token>` | テキストの順に並べたトークン。トークナイザーが作ったものでも、プログラムが作ったものでもよい。配列のキーは読まない |
| `$dictionary` | `Lindera\Dictionary` | トークンの辞書。フィルターは、詳細情報の欄の名前を決めるスキーマと、辞書の名前を読む。単語は引かない |

**戻り値:** `array<Lindera\Token>`

終了が開始より前のトークンと、`position_length` が 0 のトークンでは、`ValueError` をスローします。`Lindera\Token` でない要素があれば `TypeError` をスローします。

## Mode

`Lindera\Mode` はトークナイズモードを表します。normal モードか、[`Lindera\Penalty`](#penalty) を持つ decompose モードのどちらかです。Rust の [`lindera::mode::Mode`](../lindera/segmenter.md#トークナイズモード) に対応するクラスで、[`setMode()`](#setmodemode) と [`Tokenizer` のコンストラクタ](#new-linderatokenizerdictionary-mode-user_dictionary-space_penalty) が受け取ります。

### Mode の作成

`Lindera\Mode` には公開のコンストラクタがありません。`new Lindera\Mode()` は `Exception`（`You cannot instantiate this class from PHP.`）をスローします。モードは静的ファクトリメソッドで作成します：

- `Lindera\Mode::normal()` -- normal モード。
- `Lindera\Mode::decompose($penalty)` -- `$penalty`（[`Lindera\Penalty`](#penalty)）を使う decompose モード。`null`（デフォルト）では既定のペナルティを使います。型の違う値を渡すと `TypeError` をスローします。
- `Lindera\Mode::fromStr($name)` -- 名前が `$name` のモード。`'normal'` か、既定のペナルティを使う `'decompose'` です。Rust の `Mode` と同じく大文字と小文字を区別し、`'Normal'` などほかの名前では `ValueError` をスローします。

```php
<?php

$normal = Lindera\Mode::normal();
$decompose = Lindera\Mode::decompose();  // 既定のペナルティ
$custom = Lindera\Mode::decompose(new Lindera\Penalty(kanji_penalty_length_penalty: 0));
$parsed = Lindera\Mode::fromStr('decompose');  // 既定のペナルティ

try {
    Lindera\Mode::fromStr('Normal');
} catch (ValueError $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
    // ValueError: LinderaError(kind=Mode, source=Invalid mode: Normal)
}
```

### Mode プロパティ

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `name` | `string` | モード名（`"normal"` または `"decompose"`） |
| `penalty` | `Penalty\|null` | decompose モードのペナルティ。normal モードでは `null` |

モードは変更できません。プロパティに代入すると `Exception` をスローします。`$penalty` は読み出すたびに新しいコピーを返すため、`decompose()` に渡した `Lindera\Penalty` とは `==` で等しくなりますが、`===` では等しくなりません。

### Mode メソッド

| メソッド | 戻り値 | 説明 |
| --- | --- | --- |
| `isNormal()` | `bool` | Normal モードの場合 `true` |
| `isDecompose()` | `bool` | Decompose モードの場合 `true` |
| `__toString()` | `string` | モード名（`$name` と同じ） |

```php
<?php

$penalty = new Lindera\Penalty(kanji_penalty_length_penalty: 0);
$mode = Lindera\Mode::decompose($penalty);
echo $mode->name, ' ', $mode->penalty->kanji_penalty_length_penalty, "\n";
// decompose 0
var_dump($mode->penalty == $penalty, $mode->penalty === $penalty);
// bool(true)
// bool(false)
echo Lindera\Mode::normal(), "\n";
// normal
var_dump(Lindera\Mode::normal()->penalty);
// NULL
```

### Mode の比較

`==` は、Rust の `Mode` の `==` と同じく、名前とペナルティを比べます。`===` が成り立つのは同じオブジェクトどうしだけです。モードは名前に変換されるため、文字列との `==` は名前だけを比べます。decompose モードは、ペナルティによらず `'decompose'` と `==` で等しくなります。ほかのクラスのオブジェクトは、モードと `==` で等しくなりません。

```php
<?php

$decompose = Lindera\Mode::decompose();
$custom = Lindera\Mode::decompose(new Lindera\Penalty(kanji_penalty_length_penalty: 0));

var_dump(Lindera\Mode::fromStr('decompose') == $decompose);
// bool(true)
var_dump($custom == $decompose);
// bool(false)
var_dump($custom == 'decompose');
// bool(true)
var_dump(Lindera\Mode::normal() === Lindera\Mode::normal());
// bool(false)
```

## Penalty

`Penalty` は、文字種と長さのしきい値に基づいて、decompose モードが複合語をどの程度積極的に分割するかを設定します。

```php
<?php

// すべてのパラメータは省略可能で、decompose モードが使用するデフォルト値になります
$penalty = new Lindera\Penalty(
    kanji_penalty_length_threshold: 2,
    kanji_penalty_length_penalty: 3000,
    other_penalty_length_threshold: 7,
    other_penalty_length_penalty: 1700,
);
```

### Penalty プロパティ

| プロパティ | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `$kanji_penalty_length_threshold` | `int` | `2` | 漢字連続のしきい値 |
| `$kanji_penalty_length_penalty` | `int` | `3000` | しきい値を超えた漢字連続に適用されるペナルティ |
| `$other_penalty_length_threshold` | `int` | `7` | その他の文字連続のしきい値 |
| `$other_penalty_length_penalty` | `int` | `1700` | しきい値を超えたその他の文字連続に適用されるペナルティ |

### Penalty の使い方

`Penalty` は [`Lindera\Mode::decompose()`](#mode-の作成) に渡し、そのモードを [`setMode()`](#setmodemode) か [`Tokenizer` のコンストラクタ](#new-linderatokenizerdictionary-mode-user_dictionary-space_penalty) に渡します。長さのペナルティをなくすと、decompose モードでも長い語が分割されずに残ります。

```php
<?php

$text = '関西国際空港限定トートバッグ';
$penalty = new Lindera\Penalty(kanji_penalty_length_penalty: 0, other_penalty_length_penalty: 0);
$surfaces = static fn (array $tokens): string => implode(' / ', array_map(static fn ($token) => $token->surface, $tokens));

$builder = new Lindera\TokenizerBuilder();
$builder->setDictionary('embedded://ipadic');
$builder->setMode(Lindera\Mode::decompose());
echo $surfaces($builder->build()->tokenize($text)), "\n";
// 関西 / 国際 / 空港 / 限定 / トートバッグ

$builder->setMode(Lindera\Mode::decompose($penalty));
echo $surfaces($builder->build()->tokenize($text)), "\n";
// 関西国際空港 / 限定 / トートバッグ

$tokenizer = new Lindera\Tokenizer(Lindera\Dictionary::load('embedded://ipadic'), Lindera\Mode::decompose($penalty));
echo $surfaces($tokenizer->tokenize($text)), "\n";
// 関西国際空港 / 限定 / トートバッグ
```

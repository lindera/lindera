# Tokenizer API

## TokenizerBuilder

`Lindera::TokenizerBuilder` はビルダーパターンを使用して `Tokenizer` インスタンスを設定・構築します。

### コンストラクタ

#### `Lindera::TokenizerBuilder.new`

デフォルト設定か、環境変数 [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) が指すファイルの設定で、新しいビルダーを作成します。ライブラリの中では、環境変数を読まない [`from_config({})`](#linderatokenizerbuilderfrom_configconfig) を使ってください。

```ruby
require 'lindera'

builder = Lindera::TokenizerBuilder.new
```

#### `Lindera::TokenizerBuilder.from_file(file_path)`

YAML か JSON の[設定ファイル](../lindera-analysis/configuration.md)から、新しいビルダーを作成します。これはクラスメソッドであり、既存のインスタンスに対してチェーンするものではありません。

```ruby
builder = Lindera::TokenizerBuilder.from_file('config.json')
```

#### `Lindera::TokenizerBuilder.from_config(config)`

[設定ファイル](../lindera-analysis/configuration.md)と同じ内容の Hash から、新しいビルダーを作成します。環境変数は読みません。どのキーも省略でき、`{}` を渡すと、何も設定していないビルダーになります。Hash でない値を渡すと `TypeError` が、`segmenter` が Hash でないと `RuntimeError` が発生します。キーと値には String を使ってください。フィルタの引数と同じく、Hash の中に Symbol があると `TypeError` が発生します。辞書・モード・フィルタの間違いは、`build()` が報告します。綴りの違うキーなど、そのほかの間違いは、標準エラー出力に警告が出ます。詳しくは[コードで渡す設定](../lindera-analysis/configuration.md#コードで渡す設定)と[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

```ruby
builder = Lindera::TokenizerBuilder.from_config({
  'segmenter' => { 'mode' => 'normal', 'dictionary' => 'embedded://ipadic' },
  'token_filters' => [{ 'kind' => 'lowercase' }]
})
```

### 設定メソッド

これらのメソッドはどれもビルダーを返すので、呼び出しをつなげて書けます：

```ruby
tokenizer = Lindera::TokenizerBuilder.new
                                     .set_mode(Lindera::Mode.normal)
                                     .set_dictionary('embedded://ipadic')
                                     .append_token_filter('lowercase')
                                     .build
```

#### `set_mode(mode)`

トークナイズモードを設定します。`mode` には [`Lindera::Mode`](#mode) を渡します：

- `Lindera::Mode.normal` -- 標準的なトークナイズ（デフォルト）
- `Lindera::Mode.decompose(penalty = nil)` -- [`Lindera::Penalty`](#penalty) の長さのペナルティに従って、複合語をより小さな単位に分解（`nil` では既定のペナルティ）

`Lindera::Mode` でない値（モード文字列 `'normal'`、Symbol、`nil` など）を渡すと `TypeError` が発生します。実行時に読み込んだモード名を `Mode` に変換するには [`Lindera::Mode.from_str`](#linderamodefrom_strname) を使います。

```ruby
builder.set_mode(Lindera::Mode.normal)
builder.set_mode(Lindera::Mode.decompose(Lindera::Penalty.new(nil, 0, nil, nil)))
```

#### `set_dictionary(path)`

システム辞書を設定します。辞書のパスか URI、または読み込んだ `Lindera::Dictionary` を渡します。前に設定した辞書は置き換わります。

```ruby
# 埋め込み辞書を使用
builder.set_dictionary('embedded://ipadic')

# 外部辞書を使用
builder.set_dictionary('/path/to/dictionary')

# 読み込んだ辞書を使用
builder.set_dictionary(Lindera.load_dictionary('/path/to/dictionary'))
```

#### `set_user_dictionary(uri)`

ユーザー辞書を設定します。ユーザー辞書の URI か、読み込んだ `Lindera::UserDictionary` を渡します。前に設定したユーザー辞書は置き換わります。

```ruby
builder.set_user_dictionary('/path/to/user_dictionary.csv')
```

#### `set_keep_whitespace(keep)`

出力に空白トークンを含めるかどうかを制御します。残した空白はラティスにも残るため、他のトークンも、MeCab と同様に空白をラティス上で読み飛ばすデフォルトの出力と変わることがあります。空白を出力せずにラティスにだけ残すには、代わりに [`set_skip_whitespace(false)`](#set_skip_whitespaceskip) を使います。

```ruby
builder.set_keep_whitespace(true)
```

#### `set_skip_whitespace(skip)`

空白をラティス上で読み飛ばすかどうかを設定します。`skip` の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.skip_whitespace` と同じです：

- `true` -- 空白を読み飛ばし、MeCab と同様に空白の前後の語を直接接続します。
- `false` -- 空白を独立したノード（空白の見出し語か `SPACE` の未知語）としてラティスに残します（v7 より前の動作）。空白は引き続き出力から除外されます。
- `nil` -- 辞書の `metadata.json` のデフォルトです。SudachiDict 以外では読み飛ばします。以前の呼び出しを取り消すときに使います。

ここで設定した値は、辞書のデフォルトと、`TokenizerBuilder.from_file` で読み込んだ `skip_whitespace` より優先されます。空白トークンを残すとき（`set_keep_whitespace(true)`）は効果がありません。残した空白は常にラティスに残るためです。それ以外の値は、`set_keep_whitespace` と同じく Ruby の真偽値の規則で扱われ、`false` と `nil` 以外は読み飛ばしを有効にします。

たとえば IPADIC では、`Google が 新しい` の `が` は、デフォルトでは助詞（`助詞`）、`set_skip_whitespace(false)` では接続詞（`接続詞`）と解析されます。詳しくは [Segmenter](../lindera/segmenter.md#空白文字の扱い) を参照してください。

```ruby
# v7 より前と同じく、空白をラティスに残す
builder.set_skip_whitespace(false)
```

#### `set_break_characters(chars)`

区切り文字を設定します。`chars` の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.break_characters` と同じです：

- 文字列 -- 各文字が区切り文字になります。未知語は区切り文字と他の文字の境目をまたがず、decompose モードではシステム辞書の語もまたぎません。ユーザー辞書の語と、区切り文字だけからなる語は残ります。
- `''` -- 区切り文字を使いません。MeCab と同じ分割になります。
- `nil` -- デフォルトの `・` です。以前の呼び出しを取り消すときに使います。

ここで設定した値は、`from_file` で読み込んだ `break_characters` より優先されます。それ以外の値では `TypeError` が送出されます。

たとえば IPADIC では、辞書に無い `レノン・ジョン` は、デフォルトでは `レノン`、`・`、`ジョン` に、`set_break_characters('')` では 1 つの未知語になります。詳しくは [Segmenter](../lindera/segmenter.md#区切り文字) を参照してください。

```ruby
# MeCab と同じく分割する
builder.set_break_characters('')
```

#### `set_space_penalty(value)`

韓国語向けの左側空白ペナルティ（left-space penalty）を設定します。直前に空白がある候補のうち、本来は前の語に空白なしで付く品詞（助詞、語尾など）の候補にコストを加算します。`value` の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.space_penalty` と同じです：

- `nil` -- デフォルト。辞書が `metadata.json` に同梱するルールがあればそれを使います（ko-dic は mecab-ko-dic のルールを同梱し、他の同梱辞書はルールを持ちません）。以前の呼び出しを取り消すときにも使います。
- `false` -- ペナルティをオフにします。
- `true` -- 辞書のルールを要求します。ルールを同梱しない辞書では `build` が `RuntimeError` を発生させます。
- 文字列キーのハッシュ `{ 'rules' => [{ 'pos' => [...], 'cost' => n }, ...] }` -- 辞書のルールの代わりにこのルールを適用します。先頭品詞タグが `pos` に含まれる候補に `cost` を加算し、最初に一致したルールが使われます。

これらの形式に当てはまらない値（`1`、`'false'`、`{ 'rules' => 'JKS' }` など）では `RuntimeError` が発生します。変換できない値では `TypeError` が発生します。該当するのは Symbol（ハッシュのキーや要素に含まれる場合も含むため、`%i[JKS]` ではなく `%w[JKS]` と書きます）、有限でない `Float`（NaN や Infinity）、64 ビットの範囲を超える `Integer`、および `nil`・`true`・`false`・`Integer`・`Float`・`String`・`Array`・`Hash` 以外のオブジェクトです。

```ruby
# ペナルティをオフにする
builder.set_space_penalty(false)

# 明示的なルール
builder.set_space_penalty({
  'rules' => [
    { 'pos' => %w[EC EF EP ETM ETN VCP XSA XSN XSV], 'cost' => 3000 },
    { 'pos' => %w[JC JKB JKC JKG JKO JKQ JKS JKV JX], 'cost' => 6000 }
  ]
})
```

> [!NOTE]
> v6.1.0 から、ko-dic では mecab-ko と同じく左側空白ペナルティがデフォルトで適用されます。たとえば `검색 이 잘 된다` の `이` は感動詞 `IC` と解析されます（ペナルティがなければ主格助詞 `JKS`）。オフにするには `builder.set_space_penalty(false)` を呼び出してください。`Lindera::Tokenizer.new(dictionary, ...)` で直接作成するトークナイザーでは、`space_penalty: false` を渡します。ルールを同梱しているのは Lindera 6.1.0 以降でビルドした ko-dic だけです。v6.0.0 リリースの ko-dic ではペナルティはオフのままで、辞書を再ビルドするまで `true` はエラーになります。詳しくは [Segmenter](../lindera/segmenter.md#左側空白ペナルティ韓国語) を参照してください。

#### `append_character_filter(kind, args = nil)`

前処理パイプラインに文字フィルターを追加します。フィルターの名前と引数か、[`Lindera::CharacterFilter`](#characterfilter) を渡します。`args` は文字列をキーとする hash です。

```ruby
builder.append_character_filter('unicode_normalize', { 'kind' => 'nfkc' })

# 同じフィルターをオブジェクトで渡す
builder.append_character_filter(Lindera::CharacterFilter.new('unicode_normalize', { 'kind' => 'nfkc' }))
```

#### `append_token_filter(kind, args = nil)`

後処理パイプラインにトークンフィルターを追加します。フィルターの名前と引数か、[`Lindera::TokenFilter`](#tokenfilter) を渡します。`args` は文字列をキーとする hash で、フィルターに引数が要らなければ省略できます。

```ruby
builder.append_token_filter('lowercase')

# 同じフィルターをオブジェクトで渡す
builder.append_token_filter(Lindera::TokenFilter.new('lowercase'))
```

フィルターは、どちらの形で渡しても、追加した順に実行されます。名前で渡したフィルターは `build` が作るので、フィルターに無い名前と、フィルターが処理できない引数は、`build` のエラーになります。オブジェクトでは、オブジェクトを作るときのエラーになります。フィルターが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。オブジェクトと一緒に `args` を渡すと `ArgumentError` が発生します。

`set_space_penalty`、`append_character_filter`、`append_token_filter` の引数は、配列と hash の入れ子が 128 段までです。それより深い値や、自分自身を含む値を渡すと `ArgumentError` が発生します。

### ビルド

#### `build`

設定された内容で `Tokenizer` をビルドして返します。

```ruby
tokenizer = builder.build
```

## Tokenizer

`Lindera::Tokenizer` はテキストに対して形態素解析を行います。

### Tokenizer の作成

#### `Lindera::Tokenizer.new(dictionary, mode = nil, user_dictionary = nil, space_penalty: nil)`

読み込み済みの辞書から直接トークナイザーを作成します。`mode` には、[`TokenizerBuilder#set_mode`](#set_modemode) と同じく [`Lindera::Mode`](#mode) を渡します。`nil`（デフォルト）は normal モードを表し、`Lindera::Mode` でない値（モード文字列 `'normal'` など）を渡すと `TypeError` が発生します。`user_dictionary` は省略できます。

キーワード引数 `space_penalty:` には [`TokenizerBuilder#set_space_penalty`](#set_space_penaltyvalue) と同じ値を渡せます。`nil`（デフォルト）では辞書が同梱する左側空白ペナルティのルールを使うため、ko-dic ではペナルティがオンになります。オフにするには `false` を渡します。不正な設定では、`set_space_penalty` や `build` と同じエラーが発生します。

```ruby
require 'lindera'

dictionary = Lindera.load_dictionary('embedded://ipadic')
tokenizer = Lindera::Tokenizer.new(dictionary)

# 左側空白ペナルティなしの ko-dic
ko_tokenizer = Lindera::Tokenizer.new(Lindera.load_dictionary('embedded://ko-dic'), space_penalty: false)
```

ユーザー辞書を使用する場合：

```ruby
dictionary = Lindera.load_dictionary('embedded://ipadic')
user_dict = Lindera.load_user_dictionary_for('/path/to/user_dictionary.csv', dictionary)
tokenizer = Lindera::Tokenizer.new(dictionary, Lindera::Mode.normal, user_dict)
```

### Tokenizer メソッド

#### `tokenize(text)`

入力テキストをトークナイズし、`Token` オブジェクトの配列を返します。

```ruby
tokens = tokenizer.tokenize('形態素解析')
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `text` | `String` | トークナイズするテキスト |

**戻り値:** `Array<Token>`

#### `tokenize_surfaces(text)`

入力テキストをトークナイズし、トークンの surface のみを文字列の配列として返します。分かち書き用途の高速パスです。`Token` オブジェクトを生成せず、形態素の詳細情報もロードしないため、surface 文字列だけが必要な場合は `tokenize` より大幅に高速です。結果は `tokenizer.tokenize(text).map(&:surface)` と一致します。

```ruby
surfaces = tokenizer.tokenize_surfaces('形態素解析')
# ["形態素", "解析"]
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `text` | `String` | トークナイズするテキスト |

**戻り値:** `Array<String>`

#### `tokenize_nbest(text, n, unique, cost_threshold)`

N-best トークナイズ結果を返します。各結果はトータルパスコストとペアになっています。

```ruby
results = tokenizer.tokenize_nbest('すもももももももものうち', 3, false, nil)
results.each do |tokens, cost|
  puts "#{cost}: #{tokens.map(&:surface).join(' / ')}"
end
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `text` | `String` | トークナイズするテキスト |
| `n` | `Integer` | 返す結果の数 |
| `unique` | `Boolean` | 結果の重複を排除（`false` で無効） |
| `cost_threshold` | `Integer` または `nil` | 最良パスからの最大コスト差（`nil` で無制限） |

**戻り値:** `Array<[Array<Token>, Integer]>`

#### `tokenize_batch(texts, max_threads = nil)`

配列の各テキストを `tokenize` と同じくトークナイズし、最大 `max_threads` 個のスレッドで処理して、テキストの順にトークンを返します。結果はスレッドの数によらず同じです。トークナイズは GVL を持ったまま複数のスレッドで動くので、その間ほかの Ruby のスレッドは待ちます。

```ruby
batch = tokenizer.tokenize_batch(['形態素解析', 'すもももももももものうち'])
batch.each do |tokens|
  puts tokens.map(&:surface).inspect
end
```

各テキストは 1 回の呼び出しとしてトークナイズされます。文書の行の配列を渡すと各行のトークンになり、文書全体を 1 つのテキストとしてトークナイズした結果とは違います。短い配列は 1 つのスレッドで処理し（1 スレッドあたり 16 KiB 以上の入力が要ります）、ユーザー辞書があれば各スレッドがそれぞれ複製を持ちます。結果が大きい一括（数 MB のテキストのトークンなど）は、既定より少ないスレッドのほうが速いことがあります。多くのスレッドが同時にトークンのメモリを作ると、時間の多くがカーネルの中で使われるためです。

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `texts` | `Array<String>` | トークナイズするテキスト |
| `max_threads` | `Integer` または `nil` | 最大のスレッドの数。1 以上（デフォルト: `nil`、CPU の数）。ほかの整数は `RangeError` |

**戻り値:** `Array<Array<Token>>`

#### `tokenize_surfaces_batch(texts, max_threads = nil)`

配列の各テキストを `tokenize_surfaces` と同じくトークナイズし、`tokenize_batch` と同じく最大 `max_threads` 個のスレッドで処理します。

**パラメータ:** `tokenize_batch` と同じです。

**戻り値:** `Array<Array<String>>`

#### `tokenize_nbest_batch(texts, n, unique, cost_threshold, max_threads = nil)`

配列の各テキストを `tokenize_nbest` と同じくトークナイズし、`tokenize_batch` と同じく最大 `max_threads` 個のスレッドで処理します。`n`、`unique`、`cost_threshold` は各テキストに当てはまります。

**パラメータ:** `texts` と `max_threads` は `tokenize_batch`、`n`、`unique`、`cost_threshold` は `tokenize_nbest` と同じです。

**戻り値:** `Array<Array<[Array<Token>, Integer]>>`

## Mode

`Lindera::Mode` は、[`TokenizerBuilder#set_mode`](#set_modemode) と [`Tokenizer.new`](#linderatokenizernewdictionary-mode--nil-user_dictionary--nil-space_penalty-nil) が受け取るトークナイズモードです。Rust の `lindera::mode::Mode` に対応し、normal モードか、[`Lindera::Penalty`](#penalty) を持つ decompose モードのどちらかを表します。

### Mode の作成

`Lindera::Mode` には `new` がありません（`Lindera::Mode.new` は `TypeError` を発生させます）。次のクラスメソッドでモードを作成します。

#### `Lindera::Mode.normal`

normal モードを返します。

#### `Lindera::Mode.decompose(penalty = nil)`

`penalty`（`Lindera::Penalty`）を持つ decompose モードを返します。`nil` を渡すか引数を省略すると、既定のペナルティを使います。`Lindera::Penalty` でない値を渡すと `TypeError` が発生します。

#### `Lindera::Mode.from_str(name)`

`name` という名前のモードを、Rust の `Mode` と同じ規則で解析して返します。受け付ける名前は `'normal'` と `'decompose'` だけで、大文字と小文字を区別します。`'decompose'` からは既定のペナルティを持つ decompose モードができます。`'Normal'` などそれ以外の名前を渡すと、メッセージに `Invalid mode` を含む `RuntimeError` が発生します。設定などから実行時に読み込んだモード名の変換に使います。

```ruby
require 'lindera'

normal = Lindera::Mode.normal
decompose = Lindera::Mode.decompose
no_length_penalty = Lindera::Mode.decompose(Lindera::Penalty.new(nil, 0, nil, 0))
from_setting = Lindera::Mode.from_str('decompose')
```

### Mode メソッド

| メソッド | 戻り値 | 説明 |
| --- | --- | --- |
| `name` | `String` | `"normal"` または `"decompose"` |
| `to_s` | `String` | `name` と同じ |
| `inspect` | `String` | 名前と、decompose モードではそのペナルティ |
| `penalty` | `Penalty` または `nil` | decompose モードのペナルティのコピー。normal モードでは `nil` |
| `normal?` | `Boolean` | normal モードの場合 `true` |
| `decompose?` | `Boolean` | decompose モードの場合 `true` |
| `==` | `Boolean` | 相手が名前とペナルティの等しい `Mode` の場合 `true` |

モードは変更できません。setter メソッドはなく、`penalty` はペナルティのコピーを返します。

`==` は名前とペナルティを比較し、文字列 `'normal'` のような別の型の値には `false` を返します。`eql?` と `hash` は同一性による比較のままです。Rust の `Mode` が `Eq` を実装し、`Hash` を実装していないためです。そのため、等しい 2 つのモードも `Hash` のキーとしては別物になり、`uniq` では両方が残ります。

```ruby
mode = Lindera::Mode.decompose(Lindera::Penalty.new(nil, 0, nil, 0))
mode.name                                   # "decompose"
mode.normal?                                # false
mode.decompose?                             # true
mode.penalty.kanji_penalty_length_penalty   # 0
mode.inspect
# "#<Lindera::Mode: decompose Penalty(kanji_threshold=2, kanji_penalty=0, other_threshold=7, other_penalty=0)>"

Lindera::Mode.normal.inspect   # "#<Lindera::Mode: normal>"
Lindera::Mode.normal.penalty   # nil

Lindera::Mode.decompose == Lindera::Mode.from_str('decompose')  # true
Lindera::Mode.decompose == mode                                 # false（ペナルティが異なる）
Lindera::Mode.normal == 'normal'                                # false
```

## Penalty

`Lindera::Penalty` は decompose モードのセグメンテーションで使用される、長さに基づくペナルティのしきい値を設定します。[`Lindera::Mode.decompose`](#linderamodedecomposepenalty--nil) に渡して使います。

### Penalty の作成

#### `Lindera::Penalty.new(kanji_penalty_length_threshold, kanji_penalty_length_penalty, other_penalty_length_threshold, other_penalty_length_penalty)`

4つの位置引数はすべて必須ですが、それぞれ `nil` を渡すとデフォルト値（下記参照）にフォールバックします。

```ruby
require 'lindera'

penalty = Lindera::Penalty.new(2, 3000, 7, 1700)
penalty = Lindera::Penalty.new(nil, nil, nil, nil)  # すべてデフォルト値を使用
```

### Penalty プロパティ

すべてのプロパティは読み取り専用です（setter メソッドはありません）：

| プロパティ | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `kanji_penalty_length_threshold` | `Integer` | `2` | ペナルティが適用される漢字のみの表層形の長さのしきい値 |
| `kanji_penalty_length_penalty` | `Integer` | `3000` | しきい値を超える漢字のみの表層形に加算されるコストペナルティ |
| `other_penalty_length_threshold` | `Integer` | `7` | 漢字のみでない表層形にペナルティが適用される長さのしきい値 |
| `other_penalty_length_penalty` | `Integer` | `1700` | しきい値を超える漢字のみでない表層形に加算されるコストペナルティ |

```ruby
penalty = Lindera::Penalty.new(nil, nil, nil, nil)
penalty.kanji_penalty_length_threshold  # 2
```

### Penalty の使い方

`Penalty` は [`Lindera::Mode.decompose`](#linderamodedecomposepenalty--nil) に渡し、そのモードを [`TokenizerBuilder#set_mode`](#set_modemode) か [`Tokenizer.new`](#linderatokenizernewdictionary-mode--nil-user_dictionary--nil-space_penalty-nil) に渡します。長さのペナルティをなくすと、decompose モードでも長い語が分割されずに残ります。

```ruby
require 'lindera'

text = '関西国際空港限定トートバッグ'
penalty = Lindera::Penalty.new(nil, 0, nil, 0)

builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.set_mode(Lindera::Mode.decompose)
p builder.build.tokenize(text).map(&:surface)
# => ["関西", "国際", "空港", "限定", "トートバッグ"]

builder.set_mode(Lindera::Mode.decompose(penalty))
p builder.build.tokenize(text).map(&:surface)
# => ["関西国際空港", "限定", "トートバッグ"]

dictionary = Lindera.load_dictionary('embedded://ipadic')
tokenizer = Lindera::Tokenizer.new(dictionary, Lindera::Mode.decompose(penalty))
p tokenizer.tokenize(text).map(&:surface)
# => ["関西国際空港", "限定", "トートバッグ"]
```

## Token

`Token` は単一の形態素トークンを表します。

### Token の作成

#### `Lindera::Token.new(surface, byte_start, byte_end, position, position_length: 1, word_id: 0, is_unknown: false, details: nil, dependency: nil)`

トークンは、ふだんはトークナイザーが作ります。[`TokenFilter`](#tokenfilter) を適用するために、プログラムが自分で作ることもできます。引数は下のプロパティと同じで、`is_unknown:` は `unknown?` が返す値です。

```ruby
token = Lindera::Token.new('東京', 0, 6, 0, details: %w[名詞 固有名詞 地域 一般])
```

### プロパティ

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `surface` | `String` | トークンの表層形 |
| `byte_start` | `Integer` | 元テキストでの開始バイト位置 |
| `byte_end` | `Integer` | 元テキストでの終了バイト位置 |
| `position` | `Integer` | トークンの位置インデックス |
| `position_length` | `Integer` | トークンが占める位置の数。ふつうは 1 で、トークンフィルターが複数のトークンから作ったトークンと、部分と一緒に残したトークンでは 2 以上になる |
| `word_id` | `Integer` | 辞書の単語 ID |
| `details` | `Array<String>` | 形態素の詳細情報（品詞、読みなど） |
| `dependency` | `Lindera::TokenDependency` または `nil` | トークンの文節とその係り先。トークンフィルター `japanese_dependency` を使ったときだけ入り、それ以外は `nil` |

さらに、述語メソッド `unknown?` は辞書に登録されていない単語の場合 `true` を返します：

```ruby
token.unknown?  # => false
```

### Token メソッド

#### `get_detail(index)`

指定されたインデックスの詳細文字列を返します。インデックスが最後の詳細より先の場合は `nil` を返します。負のインデックスは `RangeError` を投げます（[整数の引数](../lindera-ruby.md#整数の引数)を参照）。

```ruby
token = tokenizer.tokenize('東京')[0]
pos = token.get_detail(0)        # 例: "名詞"
subpos = token.get_detail(1)     # 例: "固有名詞"
reading = token.get_detail(7)    # 例: "トウキョウ"
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `index` | `Integer` | details 配列へのゼロベースインデックス |

**戻り値:** `String` または `nil`

#### `to_h` / `to_hash`

トークンを Symbol をキーとするプレーンな `Hash` として返します。各フィールドは
Ruby の自然な型を保つため、独自のエンコーダなしでシリアライズできます。
`to_h` と `to_hash` は同一のメソッドです。

```ruby
require 'json'

data = tokenizer.tokenize('東京')[0].to_h
# {surface: "東京", byte_start: 0, byte_end: 6, position: 0,
#  position_length: 1, word_id: 12345, is_unknown: false,
#  details: [...], dependency: nil}

JSON.generate(tokens.map(&:to_h))
```

**戻り値:** `:surface`、`:byte_start`、`:byte_end`、`:position`、
`:position_length`、`:word_id`、`:is_unknown`、`:details`、`:dependency` をキーに
持つ `Hash`。

`details` の構造は辞書によって異なります：

- **IPADIC**: `[品詞, 品詞細分類1, 品詞細分類2, 品詞細分類3, 活用型, 活用形, 原形, 読み, 発音]`
- **UniDic**: UniDic 仕様に準拠した詳細な形態素情報
- **ko-dic / CC-CEDICT / Jieba**: 各辞書固有の詳細フォーマット

## TokenDependency

トークンの文節と、その文節の係り先です。トークンフィルター `japanese_dependency` を使うと、各トークンの `dependency` に入ります。フィルター、モデル、テキストの文への分け方は、[トークンフィルター](../lindera-dependency/token_filter.md)を見てください。

7.1.0 から、配布しているパッケージにフィルターが入っています。`dependency` feature が既定のビルドに入ったためです。モデルは入っていません。フィルターにはモデルファイルのパスを渡します。Lindera が公開している IPADIC のモデルは、各[リリース](https://github.com/lindera/lindera/releases)のページの `lindera-dependency-ipadic-<version>.zip` にある `dependency.model` で、`lindera dependency download ipadic` でもインストールできます（[インストール](../lindera-dependency/installation.md#モデル)）。`unidic`・`unidic-cwj`・`unidic-csj` のモデルもあり、`ipadic` のところが辞書の名前になります。

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `sentence` | `Integer` | テキストの中での文の番号。0 から |
| `bunsetsu` | `Integer` | 文の中での、トークンの文節の番号。0 から |
| `head` | `Integer` または `nil` | その文節の係り先の文節の番号。文の最後の文節では `nil` |
| `role` | `String` | 文節の中での役割。`head`（主辞）、`function`（機能語）、`head_function`（両方）、`other` のどれか |
| `score` | `Float` | その文節を係り先に付けた判定のスコア。判定の無いところは 0 |

```ruby
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('embedded://ipadic')
builder.append_token_filter('japanese_dependency', { 'model' => 'ipadic.model' })
tokenizer = builder.build
tokenizer.tokenize('彼は赤い花を見た。').each do |token|
  dependency = token.dependency
  puts [token.surface, dependency.bunsetsu, dependency.head.inspect, dependency.role].join(' ')
end
```

```text
彼 0 3 head
は 0 3 function
赤い 1 2 head_function
花 2 3 head
を 2 3 function
見 3 nil head
た 3 nil function
。 3 nil other
```

`TokenDependency#to_h`（と `to_hash`）は 5 つのフィールドを Symbol をキーとする `Hash` で返し、`Token#to_h` はそれを `:dependency` に入れます（フィルターなしでは `nil`）。

プログラムが作る `Token` には、`Lindera::TokenDependency.new(sentence, bunsetsu, head, role, score = 0.0)` で係り受けを付けられます。`role` が 4 つのどれでもなければ `RuntimeError` が発生します。

## CharacterFilter

単独で使える文字フィルターです。ほかの部品との組み合わせ方は、[フィルタを単独で使う](./text_processing_pipeline.md#フィルタを単独で使う)を見てください。

フィルターは、作った後に変わりません。1 つのフィルターを、いくつのテキストにも、複数のスレッドからも、複数のビルダーでも使えます。

### `Lindera::CharacterFilter.new(kind, args = nil)`

フィルターを名前と引数から作ります。どちらも [`append_character_filter`](#append_character_filterkind-args--nil) に渡すものと同じです。文字フィルターに無い名前や、そのフィルターが処理できない引数では、`RuntimeError` が発生します。`args` に、Symbol のように変換できない値があれば `TypeError` になります。

### `apply(text)`

フィルターをテキストに適用し、`FilteredText` を返します。

```ruby
normalize = Lindera::CharacterFilter.new('unicode_normalize', { 'kind' => 'nfkc' })
filtered = normalize.apply('㍿の本')
puts filtered.text
# 株式会社の本
puts filtered.correct_end_offset(12)
# 3
```

## FilteredText

文字フィルターをテキストに適用した結果です。

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `text` | `String` | フィルターを適用したテキスト |

### `correct_start_offset(offset)` / `correct_end_offset(offset)`

適用した後のテキストでのトークンの始まりと終わりが、適用する前のテキストのどこに当たるかを返します。位置は `Token` の `byte_start`・`byte_end` と同じく、UTF-8 のバイト単位です。末尾より後ろの位置は、末尾として扱います。負の位置では `RangeError` が発生します（[整数の引数](../lindera-ruby.md#整数の引数)を参照）。

上の例では、`株式会社` が適用後のテキストの 0〜12 バイト、`㍿` が適用前のテキストの 0〜3 バイトなので、終わりの位置 12 は 3 に直ります。

2 つのメソッドの結果が違うのは、フィルターが文字を消したところです。トークンは、消した文字の後ろから始まり、前で終わります。[トークンの始まりと終わり](../concepts/filters_in_each_language.md#トークンの始まりと終わり)を参照してください。

## TokenFilter

単独で使えるトークンフィルターです。`CharacterFilter` と同じく、作った後に変わりません。

### `Lindera::TokenFilter.new(kind, args = nil)`

フィルターを名前と引数から作ります。どちらも [`append_token_filter`](#append_token_filterkind-args--nil) に渡すものと同じです。発生する例外は `CharacterFilter` と同じです。加えて、`japanese_dependency` の `model` のようなファイルを読み込めないときは `RuntimeError` になります。

### `apply(tokens, dictionary)`

フィルターをテキストのトークンに適用し、適用した後のトークンを返します。渡したトークンは変わりません。

```ruby
dictionary = Lindera.load_dictionary('embedded://ipadic')
stop_tags = Lindera::TokenFilter.new('japanese_stop_tags', { 'tags' => ['助詞,係助詞'] })

tokens = Lindera::Tokenizer.new(dictionary).tokenize('彼は本を読んだ。')
p stop_tags.apply(tokens, dictionary).map(&:surface)
# ["彼", "本", "を", "読ん", "だ", "。"]
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `tokens` | `Array<Lindera::Token>` | テキストの順に並べたトークン。トークナイザーが作ったものでも、プログラムが作ったものでもよい |
| `dictionary` | `Lindera::Dictionary` | トークンの辞書。フィルターは、詳細情報の欄の名前を決めるスキーマと、辞書の名前を読む。単語は引かない |

**戻り値:** `Array<Lindera::Token>`

終了が開始より前のトークンと、`position_length` が 0 のトークンでは、`RuntimeError` が発生します。

## Schema

`Lindera::Schema` はフィールド名の順序付きリストを保持し、フィールド名とインデックスの間の相互変換を提供します。辞書のスキーマのフィールド名は、`Metadata#to_h` が返す Hash の `dictionary_schema_fields` と `user_dictionary_schema_fields` に入っています（[辞書管理](./dictionary_management.md) を参照）。

### Schema の作成

#### `Lindera::Schema.new(fields)`

フィールド名の配列からスキーマを作成します。

```ruby
require 'lindera'

schema = Lindera::Schema.new(%w[
  surface
  left_context_id
  right_context_id
  cost
  major_pos
  reading
])
```

#### `Lindera::Schema.create_default`

組み込みのデフォルトスキーマを返します。IPADIC 形式に対応する13フィールド（`surface`、`left_context_id`、`right_context_id`、`cost`、`major_pos`、`pos_detail_1`、`pos_detail_2`、`pos_detail_3`、`conjugation_type`、`conjugation_form`、`base_form`、`reading`、`pronunciation`）です。

```ruby
schema = Lindera::Schema.create_default
```

### Schema メソッド

| メソッド | 戻り値 | 説明 |
| --- | --- | --- |
| `fields` | `Array<String>` | すべてのフィールド名（順序どおり） |
| `get_all_fields` | `Array<String>` | `fields` と同じ |
| `field_count` | `Integer` | フィールドの総数 |
| `get_field_index(name)` | `Integer` または `nil` | `name` という名前のフィールドのインデックス |
| `get_field_name(index)` | `String` または `nil` | `index` にあるフィールド名 |
| `get_custom_fields` | `Array<String>` | 固定の4フィールド（`surface`、`left_context_id`、`right_context_id`、`cost`）以降のフィールド名 |
| `get_field_by_name(name)` | `FieldDefinition` または `nil` | `name` の完全なフィールド定義 |
| `validate_record(record)` | `nil` | `record` がスキーマと一致しない場合 `ArgumentError` を発生 |
| `to_s` | `String` | 例: `"Schema(fields=13)"` |
| `inspect` | `String` | フィールドの全リスト |

```ruby
schema = Lindera::Schema.create_default

schema.field_count                  # 13
schema.get_field_index('cost')      # 3
schema.get_field_name(0)            # "surface"
schema.get_custom_fields            # ["major_pos", "pos_detail_1", ..., "pronunciation"]

field = schema.get_field_by_name('surface')
puts "#{field.index} #{field.name} #{field.field_type}"  # 0 surface surface

schema.validate_record([
  '東京', '1288', '1288', '100',
  '名詞', '固有名詞', '地域', '一般', '*', '*',
  '東京', 'トウキョウ', 'トーキョー'
])
```

## FieldDefinition

`Lindera::FieldDefinition` は `Schema` 内の単一フィールドを表します。インスタンスは `Schema#get_field_by_name` からのみ取得でき、公開コンストラクタはありません（`Lindera::FieldDefinition.new` は `TypeError` を発生させます）。

### FieldDefinition プロパティ

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `index` | `Integer` | スキーマ内でのフィールドの位置（ゼロベース） |
| `name` | `String` | フィールド名 |
| `field_type` | `FieldType` | フィールドタイプ |
| `description` | `String` または `nil` | 説明（任意） |

```ruby
schema = Lindera::Schema.create_default
field = schema.get_field_by_name('surface')

field.index         # 0
field.name          # "surface"
field.field_type    # #<Lindera::FieldType: surface>
field.description    # nil（デフォルトスキーマでは説明は設定されていない）
```

## FieldType

`Lindera::FieldType` はフィールドの種別を列挙します。`FieldDefinition` と同様、インスタンスは `Schema`（`FieldDefinition#field_type` 経由）からのみ取得でき、公開コンストラクタはありません。

`to_s` は次のいずれかを返します。`inspect` は `#<Lindera::FieldType: surface>` の形で返します：

- `"surface"` -- 表層形（単語のテキスト）
- `"left_context_id"` -- 左文脈 ID
- `"right_context_id"` -- 右文脈 ID
- `"cost"` -- 単語コスト
- `"custom"` -- その他の辞書固有フィールド

```ruby
field = Lindera::Schema.create_default.get_field_by_name('surface')
field.field_type.to_s  # "surface"
```

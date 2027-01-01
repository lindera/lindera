# Tokenizer API

## TokenizerBuilder

`TokenizerBuilder` はビルダーパターンを使用して `Tokenizer` インスタンスを設定・構築します。

### コンストラクタ

#### `TokenizerBuilder()`

デフォルト設定か、環境変数 [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) が指すファイルの設定で、新しいビルダーを作成します。ライブラリの中では、環境変数を読まない [`from_config({})`](#tokenizerbuilderfrom_configconfig) を使ってください。

```python
from lindera import TokenizerBuilder

builder = TokenizerBuilder()
```

#### `TokenizerBuilder.from_file(file_path)`

YAML ファイルから設定を読み込み、新しいビルダーを返します。`segmenter`、
`character_filters`、`token_filters` を含む完全な例は
[`lindera-python/resources/lindera.yml`](https://github.com/lindera/lindera/blob/main/lindera-python/resources/lindera.yml)
を参照してください。

```python
builder = TokenizerBuilder.from_file("lindera.yml")
```

#### `TokenizerBuilder.from_config(config)`

[設定ファイル](../lindera-analysis/configuration.md)と同じ内容の dict から、新しいビルダーを作成します。環境変数は読みません。どのキーも省略でき、`{}` を渡すと、何も設定していないビルダーになります。dict でない値を渡すと `TypeError` が、`segmenter` が dict でないと `ValueError` が送出されます。辞書・モード・フィルタの間違いは、`build()` が報告します。綴りの違うキーなど、そのほかの間違いは、標準エラー出力に警告が出ます。詳しくは[コードで渡す設定](../lindera-analysis/configuration.md#コードで渡す設定)と[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

```python
builder = TokenizerBuilder.from_config({
    "segmenter": {"mode": "normal", "dictionary": "embedded://ipadic"},
    "token_filters": [{"kind": "lowercase"}],
})
```

### 設定メソッド

すべてのセッターメソッドはメソッドチェーンのために `self` を返します。

#### `set_mode(mode)`

トークナイズモードを設定します。`mode` は [`Mode`](#mode) です：

- `Mode.normal()` -- 標準的なトークナイズ（デフォルト）
- `Mode.decompose(penalty=None)` -- [`Penalty`](#penalty) の長さのペナルティを使い、複合語をより小さな単位に分解。`None` では既定のペナルティを使います

文字列 `"normal"` など `Mode` でない値を渡すと `TypeError` が送出されます。設定値のようにモードを名前で指定するときは、[`Mode.from_str()`](#modefrom_strname) で `Mode` を作成します。

```python
from lindera import Mode, Penalty

builder.set_mode(Mode.normal())
builder.set_mode(Mode.decompose(Penalty(kanji_penalty_length_penalty=0)))
builder.set_mode(Mode.from_str("decompose"))
```

#### `set_dictionary(path)`

システム辞書を設定します。辞書のパスか URI、または読み込んだ `Dictionary` を渡します。前に設定した辞書は置き換わります。

```python
from lindera import load_dictionary

# 埋め込み辞書を使用
builder.set_dictionary("embedded://ipadic")

# 外部辞書を使用
builder.set_dictionary("/path/to/dictionary")

# 読み込んだ辞書を使用
builder.set_dictionary(load_dictionary("/path/to/dictionary"))
```

#### `set_user_dictionary(uri)`

ユーザー辞書を設定します。ユーザー辞書の URI か、読み込んだ `UserDictionary` を渡します。前に設定したユーザー辞書は置き換わります。

```python
builder.set_user_dictionary("/path/to/user_dictionary.csv")
```

#### `set_keep_whitespace(keep)`

出力に空白トークンを含めるかどうかを制御します。残した空白はラティスにも残るため、他のトークンも、MeCab と同様に空白をラティス上で読み飛ばすデフォルトの出力と変わることがあります。空白を出力せずにラティスにだけ残すには、代わりに [`set_skip_whitespace(False)`](#set_skip_whitespaceskip) を使います。

```python
builder.set_keep_whitespace(True)
```

#### `set_skip_whitespace(skip)`

空白をラティス上で読み飛ばすかどうかを設定します。`skip` の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.skip_whitespace` と同じです：

- `True` -- 空白を読み飛ばし、MeCab と同様に空白の前後の語を直接接続します。
- `False` -- 空白を独立したノード（空白の見出し語か `SPACE` の未知語）としてラティスに残します（v7 より前の動作）。空白は引き続き出力から除外されます。
- `None` -- 辞書の `metadata.json` のデフォルトです。SudachiDict 以外では読み飛ばします。以前の呼び出しを取り消すときに使います。

ここで設定した値は、辞書のデフォルトと、`from_file` で読み込んだ `skip_whitespace` より優先されます。空白トークンを残すとき（`set_keep_whitespace(True)`）は効果がありません。残した空白は常にラティスに残るためです。それ以外の値では `TypeError` が送出されます。

たとえば IPADIC では、`Google が 新しい` の `が` は、デフォルトでは助詞（`助詞`）、`set_skip_whitespace(False)` では接続詞（`接続詞`）と解析されます。詳しくは [Segmenter](../lindera/segmenter.md#空白文字の扱い) を参照してください。

```python
# v7 より前と同じく、空白をラティスに残す
builder.set_skip_whitespace(False)
```

#### `set_break_characters(chars)`

区切り文字を設定します。`chars` の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.break_characters` と同じです：

- 文字列 -- 各文字が区切り文字になります。未知語は区切り文字と他の文字の境目をまたがず、decompose モードではシステム辞書の語もまたぎません。ユーザー辞書の語と、区切り文字だけからなる語は残ります。
- `""` -- 区切り文字を使いません。MeCab と同じ分割になります。
- `None` -- デフォルトの `・` です。以前の呼び出しを取り消すときに使います。

ここで設定した値は、`from_file` で読み込んだ `break_characters` より優先されます。それ以外の値では `TypeError` が送出されます。

たとえば IPADIC では、辞書に無い `レノン・ジョン` は、デフォルトでは `レノン`、`・`、`ジョン` に、`set_break_characters("")` では 1 つの未知語になります。詳しくは [Segmenter](../lindera/segmenter.md#区切り文字) を参照してください。

```python
# MeCab と同じく分割する
builder.set_break_characters("")
```

#### `set_space_penalty(value)`

韓国語向けの左側空白ペナルティ（left-space penalty）を設定します。直前に空白がある候補のうち、本来は前の語に空白なしで付く品詞（助詞、語尾など）の候補にコストを加算します。`value` の意味は[設定ファイル](../lindera-analysis/configuration.md)の `segmenter.space_penalty` と同じです：

- `None` -- デフォルト。辞書が `metadata.json` に同梱するルールがあればそれを使います（ko-dic は mecab-ko-dic のルールを同梱し、他の同梱辞書はルールを持ちません）。以前の呼び出しを取り消すときにも使います。
- `False` -- ペナルティをオフにします。
- `True` -- 辞書のルールを要求します。ルールを同梱しない辞書では `build()` が `ValueError` を送出します。
- `{"rules": [{"pos": [...], "cost": n}, ...]}` 形式の `dict` -- 辞書のルールの代わりにこのルールを適用します。先頭品詞タグが `pos` に含まれる候補に `cost` を加算し、最初に一致したルールが使われます。

それ以外の値では `ValueError` が送出されます（任意のオブジェクトなど JSON に対応しない値は、`append_token_filter` と同様に `TypeError` になります）。

```python
# ペナルティをオフにする
builder.set_space_penalty(False)

# 明示的なルール
builder.set_space_penalty({
    "rules": [
        {"pos": ["EC", "EF", "EP", "ETM", "ETN", "VCP", "XSA", "XSN", "XSV"], "cost": 3000},
        {"pos": ["JC", "JKB", "JKC", "JKG", "JKO", "JKQ", "JKS", "JKV", "JX"], "cost": 6000},
    ]
})
```

> [!NOTE]
> v6.1.0 から、ko-dic では mecab-ko と同じく左側空白ペナルティがデフォルトで適用されます。たとえば `검색 이 잘 된다` の `이` は感動詞 `IC` と解析されます（ペナルティがなければ主格助詞 `JKS`）。オフにするには `builder.set_space_penalty(False)` を呼び出してください。ルールを同梱しているのは Lindera 6.1.0 以降でビルドした ko-dic だけです。v6.0.0 リリースの ko-dic ではペナルティはオフのままで、辞書を再ビルドするまで `True` はエラーになります。詳しくは [Segmenter](../lindera/segmenter.md#左側空白ペナルティ韓国語) を参照してください。

#### `append_character_filter(kind, args=None)`

前処理パイプラインに文字フィルターを追加します。フィルターの名前と引数か、[`CharacterFilter`](#characterfilter) を渡します。

```python
from lindera import CharacterFilter

builder.append_character_filter("unicode_normalize", {"kind": "nfkc"})

# 同じフィルターをオブジェクトで渡す
builder.append_character_filter(CharacterFilter("unicode_normalize", {"kind": "nfkc"}))
```

#### `append_token_filter(kind, args=None)`

後処理パイプラインにトークンフィルターを追加します。フィルターの名前と引数か、[`TokenFilter`](#tokenfilter) を渡します。

```python
from lindera import TokenFilter

builder.append_token_filter("lowercase", {})

# 同じフィルターをオブジェクトで渡す
builder.append_token_filter(TokenFilter("lowercase"))
```

フィルターは、どちらの形で渡しても、追加した順に実行されます。名前で渡したフィルターは `build()` が作るので、フィルターに無い名前と、フィルターが処理できない引数は、`build()` のエラーになります。オブジェクトでは、オブジェクトを作るときのエラーになります。フィルターが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。オブジェクトと一緒に `args` を渡すと `TypeError` が送出されます。

`set_space_penalty`、`append_character_filter`、`append_token_filter` の引数は、list と dict の入れ子が 128 段までです。それより深い値や、自分自身を含む値を渡すと `ValueError` が送出されます。

### ビルド

#### `build()`

設定された内容で `Tokenizer` をビルドして返します。

```python
tokenizer = builder.build()
```

## Tokenizer

`Tokenizer` はテキストに対して形態素解析を行います。

### Tokenizer の作成

#### `Tokenizer(dictionary, mode=None, user_dictionary=None, space_penalty=None)`

読み込み済みの辞書から直接トークナイザーを作成します。

`mode` には、[`TokenizerBuilder.set_mode`](#set_modemode) と同じく [`Mode`](#mode) を渡します。`None`（デフォルト）は normal モードです。文字列 `"normal"` などそれ以外の値を渡すと `TypeError` が送出されます。

`space_penalty` には [`TokenizerBuilder.set_space_penalty`](#set_space_penaltyvalue) と同じ値を渡せます。`None`（デフォルト）では辞書が同梱する左側空白ペナルティのルールを使うため、ko-dic ではペナルティがオンになります。オフにするには `False` を渡します。不正な設定では、`set_space_penalty` や `build()` と同じエラーが送出されます。

```python
from lindera import Mode, Tokenizer, load_dictionary

dictionary = load_dictionary("embedded://ipadic")
tokenizer = Tokenizer(dictionary, mode=Mode.normal())

# 左側空白ペナルティなしの ko-dic
ko_tokenizer = Tokenizer(load_dictionary("embedded://ko-dic"), space_penalty=False)
```

### Tokenizer メソッド

#### `tokenize(text)`

入力テキストをトークナイズし、`Token` オブジェクトのリストを返します。

```python
tokens = tokenizer.tokenize("形態素解析")
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `text` | `str` | トークナイズするテキスト |

**戻り値:** `list[Token]`

#### `tokenize_surfaces(text)`

入力テキストをトークナイズし、トークンの surface のみを文字列のリストとして返します。分かち書き用途の高速パスです。`Token` オブジェクトを生成せず、形態素の詳細情報もロードしないため、surface 文字列だけが必要な場合は `tokenize` より大幅に高速です。結果は `[t.surface for t in tokenizer.tokenize(text)]` と一致します。

```python
surfaces = tokenizer.tokenize_surfaces("形態素解析")
# ["形態素", "解析"]
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `text` | `str` | トークナイズするテキスト |

**戻り値:** `list[str]`

#### `tokenize_nbest(text, n, unique=False, cost_threshold=None)`

N-best トークナイズ結果を返します。各結果はトータルパスコストとペアになっています。

```python
results = tokenizer.tokenize_nbest("すもももももももものうち", n=3)
for tokens, cost in results:
    print(cost, [t.surface for t in tokens])
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `text` | `str` | トークナイズするテキスト |
| `n` | `int` | 返す結果の数 |
| `unique` | `bool` | 結果の重複を排除（デフォルト: `False`） |
| `cost_threshold` | `int` または `None` | 最良パスからの最大コスト差（デフォルト: `None`） |

**戻り値:** `list[tuple[list[Token], int]]`

#### `tokenize_batch(texts, max_threads=None)`

リストの各テキストを `tokenize` と同じくトークナイズし、最大 `max_threads` 個のスレッドで処理して、テキストの順にトークンを返します。結果はスレッドの数によらず同じです。トークナイズの間は GIL を外すので、その間もほかの Python のスレッドは動きます。`Token` のオブジェクトはその後に作ります。

```python
batch = tokenizer.tokenize_batch(["形態素解析", "すもももももももものうち"])
for tokens in batch:
    print([t.surface for t in tokens])
```

各テキストは 1 回の呼び出しとしてトークナイズされます。文書の行のリストを渡すと各行のトークンになり、文書全体を 1 つのテキストとしてトークナイズした結果とは違います。短いリストは 1 つのスレッドで処理し（1 スレッドあたり 16 KiB 以上の入力が要ります）、ユーザー辞書があれば各スレッドがそれぞれ複製を持ちます。結果が大きい一括（数 MB のテキストのトークンなど）は、既定より少ないスレッドのほうが速いことがあります。多くのスレッドが同時にトークンのメモリを作ると、時間の多くがカーネルの中で使われるためです。

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `texts` | `list[str]` | トークナイズするテキスト（`str` を 1 つ渡すと `TypeError`） |
| `max_threads` | `int` または `None` | 最大のスレッドの数。1 以上（デフォルト: `None`、CPU の数）。0 は `ValueError` |

**戻り値:** `list[list[Token]]`

#### `tokenize_surfaces_batch(texts, max_threads=None)`

リストの各テキストを `tokenize_surfaces` と同じくトークナイズし、`tokenize_batch` と同じく最大 `max_threads` 個のスレッドで処理します。

**パラメータ:** `tokenize_batch` と同じです。

**戻り値:** `list[list[str]]`

#### `tokenize_nbest_batch(texts, n, unique=False, cost_threshold=None, max_threads=None)`

リストの各テキストを `tokenize_nbest` と同じくトークナイズし、`tokenize_batch` と同じく最大 `max_threads` 個のスレッドで処理します。`n`、`unique`、`cost_threshold` は各テキストに当てはまります。

**パラメータ:** `texts` と `max_threads` は `tokenize_batch`、`n`、`unique`、`cost_threshold` は `tokenize_nbest` と同じです。

**戻り値:** `list[list[tuple[list[Token], int]]]`

## Mode

`Mode` は、[`TokenizerBuilder.set_mode()`](#set_modemode) と [`Tokenizer` のコンストラクタ](#tokenizerdictionary-modenone-user_dictionarynone-space_penaltynone) が受け取るトークナイズモードです。Rust の `lindera::mode::Mode` に対応し、normal モードか、[`Penalty`](#penalty) を持つ decompose モードのどちらかを表します。

### Mode の作成

`Mode` にはコンストラクタがないため、`Mode()` は `TypeError` を送出します。`Mode.Normal` や `Mode.Decompose` という属性もありません。モードは次のスタティックメソッドで作成します。

#### `Mode.normal()`

normal モード（標準的なトークナイズ）を返します。

#### `Mode.decompose(penalty=None)`

decompose モードを返します。decompose モードは長い語のコストに `penalty` の長さのペナルティを加算し、複合語をより小さな単位に分解します。`None`（デフォルト）では既定のペナルティ `Penalty()` を使います。`Penalty` でない値を渡すと `TypeError` が送出されます。

#### `Mode.from_str(name)`

Rust の `Mode` と同じ規則で名前を解釈し、`name` という名前のモードを返します。`"normal"` は normal モード、`"decompose"` は既定のペナルティを持つ decompose モードです。設定値のように実行時に読み込むモード名に使います。名前は大文字と小文字を区別し、`"Normal"` などそれ以外の名前ではメッセージに `Invalid mode` を含む `ValueError` が送出されます。`str` でない値を渡すと `TypeError` が送出されます。

```python
from lindera import Mode, Penalty

normal = Mode.normal()
decompose = Mode.decompose()
whole_words = Mode.decompose(Penalty(kanji_penalty_length_penalty=0, other_penalty_length_penalty=0))
from_name = Mode.from_str("decompose")  # Mode.decompose() と等しい
```

### Mode のプロパティ

どちらのプロパティも読み取り専用です：

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `name` | `str` | `"normal"` または `"decompose"` |
| `penalty` | `Penalty` または `None` | decompose モードのペナルティのコピー。normal モードでは `None` |

### メソッド

| メソッド | 戻り値 | 説明 |
| --- | --- | --- |
| `__str__()` | `str` | モードの名前（`"normal"` または `"decompose"`） |
| `__repr__()` | `str` | `"Mode.normal()"`、またはペナルティを含む `Mode.decompose(...)` |
| `__eq__(other)` | `bool` | `other` が名前とペナルティの等しい `Mode` の場合 `True` |
| `is_normal()` | `bool` | normal モードの場合 `True` |
| `is_decompose()` | `bool` | decompose モードの場合 `True` |

```python
mode = Mode.decompose()
mode.name              # 'decompose'
mode.penalty           # Penalty(kanji_threshold=2, kanji_penalty=3000, other_threshold=7, other_penalty=1700)
str(mode)              # 'decompose'
repr(mode)             # 'Mode.decompose(Penalty(kanji_threshold=2, kanji_penalty=3000, other_threshold=7, other_penalty=1700))'
mode.is_normal()       # False
mode.is_decompose()    # True
Mode.normal().penalty  # None
repr(Mode.normal())    # 'Mode.normal()'
```

2 つのモードは、Rust の `Mode` と同じく、名前とペナルティが等しいときに等しくなります。文字列 `"normal"` など、ほかの型の値とは等しくなりません：

```python
Mode.from_str("decompose") == Mode.decompose()                               # True
Mode.decompose() == Mode.decompose(Penalty(kanji_penalty_length_penalty=0))  # False
Mode.normal() == "normal"                                                    # False
```

`Mode` は変更できません。プロパティに代入すると `AttributeError` が送出されます。`penalty` はコピーを返すため、返された `Penalty` を変更してもモードは変わりません。`Mode.decompose()` も、受け取った `Penalty` のコピーを保持します。また、Rust の `Mode` が `Eq` を実装し `Hash` を実装しないのと同じく、`Mode` はハッシュ化できません。`hash(mode)` は `TypeError` を送出するため、`Mode` を `dict` のキーや `set` の要素にはできません。

```python
mode = Mode.decompose()
penalty = mode.penalty
penalty.kanji_penalty_length_penalty = 0
mode.penalty.kanji_penalty_length_penalty  # 3000
```

## Penalty

`Penalty` は decompose モードのセグメンテーションで使用される、長さに基づく
ペナルティの閾値を設定します。

### Penalty の作成

#### `Penalty(kanji_penalty_length_threshold=2, kanji_penalty_length_penalty=3000, other_penalty_length_threshold=7, other_penalty_length_penalty=1700)`

すべての引数は省略可能で、上記の値がデフォルトとして使用されます。

```python
from lindera import Penalty

penalty = Penalty(
    kanji_penalty_length_threshold=2,
    kanji_penalty_length_penalty=3000,
    other_penalty_length_threshold=7,
    other_penalty_length_penalty=1700,
)
```

### Penalty のプロパティ

4 つのフィールドはすべて取得・設定の両方をサポートしています：

| プロパティ | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `kanji_penalty_length_threshold` | `int` | `2` | ペナルティが適用される、漢字のみの表層形の長さの閾値 |
| `kanji_penalty_length_penalty` | `int` | `3000` | 閾値を超える漢字のみの表層形に加算されるコストペナルティ |
| `other_penalty_length_threshold` | `int` | `7` | 漢字のみでない表層形にペナルティが適用される長さの閾値 |
| `other_penalty_length_penalty` | `int` | `1700` | 閾値を超える漢字のみでない表層形に加算されるコストペナルティ |

```python
penalty.kanji_penalty_length_threshold = 3
print(penalty.kanji_penalty_length_threshold)  # 3
```

### Penalty の使い方

`Penalty` は [`Mode.decompose()`](#modedecomposepenaltynone) に渡し、そのモードを [`TokenizerBuilder.set_mode()`](#set_modemode) か [`Tokenizer` のコンストラクタ](#tokenizerdictionary-modenone-user_dictionarynone-space_penaltynone) に渡します。長さのペナルティをなくすと、decompose モードでも長い語が分割されずに残ります。

```python
from lindera import Mode, Penalty, Tokenizer, TokenizerBuilder, load_dictionary

text = "関西国際空港限定トートバッグ"
penalty = Penalty(kanji_penalty_length_penalty=0, other_penalty_length_penalty=0)

builder = TokenizerBuilder().set_dictionary("embedded://ipadic")
tokenizer = builder.set_mode(Mode.decompose()).build()
print([token.surface for token in tokenizer.tokenize(text)])
# ['関西', '国際', '空港', '限定', 'トートバッグ']

tokenizer = builder.set_mode(Mode.decompose(penalty)).build()
print([token.surface for token in tokenizer.tokenize(text)])
# ['関西国際空港', '限定', 'トートバッグ']

tokenizer = Tokenizer(load_dictionary("embedded://ipadic"), mode=Mode.decompose(penalty))
print([token.surface for token in tokenizer.tokenize(text)])
# ['関西国際空港', '限定', 'トートバッグ']
```

normal モードはペナルティを持ちません。`Mode.normal()` は引数を取りません。

## Token

`Token` は単一の形態素トークンを表します。

### Token の作成

#### `Token(surface, byte_start, byte_end, position, *, position_length=1, word_id=0, is_unknown=False, details=None, dependency=None)`

トークンは、ふだんはトークナイザーが作ります。[`TokenFilter`](#tokenfilter) を適用するために、プログラムが自分で作ることもできます。引数は下のプロパティと同じで、`position` より後ろの引数は名前を付けて渡します。

```python
from lindera import Token

token = Token("東京", 0, 6, 0, details=["名詞", "固有名詞", "地域", "一般"])
```

### プロパティ

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `surface` | `str` | トークンの表層形 |
| `byte_start` | `int` | 元テキストでの開始バイト位置 |
| `byte_end` | `int` | 元テキストでの終了バイト位置 |
| `position` | `int` | トークンの位置インデックス |
| `position_length` | `int` | トークンが占める位置の数。ふつうは 1 で、トークンフィルターが複数のトークンから作ったトークンと、部分と一緒に残したトークンでは 2 以上になる |
| `word_id` | `int` | 辞書の単語 ID |
| `is_unknown` | `bool` | 辞書に登録されていない単語の場合 `True` |
| `details` | `list[str]` | 形態素の詳細情報（品詞、読みなど） |
| `dependency` | `TokenDependency` または `None` | トークンの文節とその係り先。トークンフィルター `japanese_dependency` を使ったときだけ入り、それ以外は `None` |

### Token メソッド

#### `get_detail(index)`

指定されたインデックスの詳細文字列を返します。インデックスが範囲外の場合は `None` を返します。

```python
token = tokenizer.tokenize("東京")[0]
pos = token.get_detail(0)        # 例: "名詞"
subpos = token.get_detail(1)     # 例: "固有名詞"
reading = token.get_detail(7)    # 例: "トウキョウ"
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `index` | `int` | details リストへのゼロベースインデックス |

**戻り値:** `str` または `None`

#### `to_dict()`

トークンをプレーンな `dict` として返します。各フィールドは Python の自然な型を
保つため、独自のエンコーダなしでシリアライズできます。

```python
import json

data = tokenizer.tokenize("東京")[0].to_dict()
# {'surface': '東京', 'byte_start': 0, 'byte_end': 6, 'position': 0,
#  'position_length': 1, 'word_id': 12345, 'is_unknown': False,
#  'details': [...], 'dependency': None}

json.dumps([token.to_dict() for token in tokens])
```

**戻り値:** `surface`、`byte_start`、`byte_end`、`position`、
`position_length`、`word_id`、`is_unknown`、`details`、`dependency` をキーに持つ
`dict`。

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
| `head` | `int` または `None` | その文節の係り先の文節の番号。文の最後の文節では `None` |
| `role` | `str` | 文節の中での役割。`head`（主辞）、`function`（機能語）、`head_function`（両方）、`other` のどれか |
| `score` | `float` | その文節を係り先に付けた判定のスコア。判定の無いところは 0 |

```python
from lindera import TokenizerBuilder

tokenizer = (
    TokenizerBuilder()
    .set_dictionary("embedded://ipadic")
    .append_token_filter("japanese_dependency", {"model": "ipadic.model"})
    .build()
)
for token in tokenizer.tokenize("彼は赤い花を見た。"):
    dependency = token.dependency
    print(token.surface, dependency.bunsetsu, dependency.head, dependency.role)
```

```text
彼 0 3 head
は 0 3 function
赤い 1 2 head_function
花 2 3 head
を 2 3 function
見 3 None head
た 3 None function
。 3 None other
```

`TokenDependency.to_dict()` は 5 つのフィールドを `dict` で返し、`Token.to_dict()` はそれを `dependency` というキーに入れます（フィルターなしでは `None`）。`TokenDependency` は変更できません。

プログラムが作る `Token` には、`TokenDependency(sentence, bunsetsu, head, role, score=0.0)` で係り受けを付けられます。`role` が 4 つのどれでもなければ `ValueError` が送出されます。

## CharacterFilter

単独で使える文字フィルターです。ほかの部品との組み合わせ方は、[フィルタを単独で使う](./text_processing_pipeline.md#フィルタを単独で使う)を見てください。

フィルターは、作った後に変わりません。1 つのフィルターを、いくつのテキストにも、複数のスレッドからも、複数のビルダーでも使えます。

### `CharacterFilter(kind, args=None)`

フィルターを名前と引数から作ります。どちらも [`append_character_filter`](#append_character_filterkind-argsnone) に渡すものと同じです。文字フィルターに無い名前や、そのフィルターが処理できない引数では、`ValueError` が送出されます。`args` に、タプルのように JSON に対応しない値があれば `TypeError`、符号付き 64 ビット整数に収まらない整数があれば `OverflowError` になります。

### `apply(text)`

フィルターをテキストに適用し、`FilteredText` を返します。

```python
from lindera import CharacterFilter

normalize = CharacterFilter("unicode_normalize", {"kind": "nfkc"})
filtered = normalize.apply("㍿の本")
print(filtered.text)
# 株式会社の本
print(filtered.correct_end_offset(12))
# 3
```

## FilteredText

文字フィルターをテキストに適用した結果です。

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `text` | `str` | フィルターを適用したテキスト |

### `correct_start_offset(offset)` / `correct_end_offset(offset)`

適用した後のテキストでのトークンの始まりと終わりが、適用する前のテキストのどこに当たるかを返します。位置は `Token` の `byte_start`・`byte_end` と同じく、UTF-8 のバイト単位です。末尾より後ろの位置は、末尾として扱います。

上の例では、`株式会社` が適用後のテキストの 0〜12 バイト、`㍿` が適用前のテキストの 0〜3 バイトなので、終わりの位置 12 は 3 に直ります。

2 つのメソッドの結果が違うのは、フィルターが文字を消したところです。トークンは、消した文字の後ろから始まり、前で終わります。[トークンの始まりと終わり](../concepts/filters_in_each_language.md#トークンの始まりと終わり)を参照してください。

## TokenFilter

単独で使えるトークンフィルターです。`CharacterFilter` と同じく、作った後に変わりません。

### `TokenFilter(kind, args=None)`

フィルターを名前と引数から作ります。どちらも [`append_token_filter`](#append_token_filterkind-argsnone) に渡すものと同じです。送出される例外は `CharacterFilter` と同じです。加えて、`japanese_dependency` の `model` のようなファイルを読み込めないときは `IOError` になります。

### `apply(tokens, dictionary)`

フィルターをテキストのトークンに適用し、適用した後のトークンを返します。渡したトークンは変わりません。

```python
from lindera import TokenFilter, Tokenizer, load_dictionary

dictionary = load_dictionary("embedded://ipadic")
stop_tags = TokenFilter("japanese_stop_tags", {"tags": ["助詞,係助詞"]})

tokens = Tokenizer(dictionary).tokenize("彼は本を読んだ。")
print([token.surface for token in stop_tags.apply(tokens, dictionary)])
# ['彼', '本', 'を', '読ん', 'だ', '。']
```

**パラメータ:**

| 名前 | 型 | 説明 |
| --- | --- | --- |
| `tokens` | `list[Token]` | テキストの順に並べたトークン。トークナイザーが作ったものでも、プログラムが作ったものでもよい |
| `dictionary` | `Dictionary` | トークンの辞書。フィルターは、詳細情報の欄の名前を決めるスキーマと、辞書の名前を読む。単語は引かない |

**戻り値:** `list[Token]`

終了が開始より前のトークンと、`position_length` が 0 のトークンでは、`ValueError` が送出されます。

## エラーハンドリング

Lindera が送出するエラーは、すべて `LinderaError` で、標準的な Python の例外でもあります：

- `LinderaValueError`（`LinderaError` であり、`ValueError` でもある） -- ほとんどのエラー。
  不正な設定、パースエラー、トークナイズの失敗のほか、辞書や学習用のファイルが
  存在しない・読み込めないときもこの例外です。`TokenizerBuilder.build()` のエラーは、
  ファイルを読み込めないときも含めて、すべてこの例外です
- `LinderaIOError`（`LinderaError` であり、`IOError`〔`OSError` のエイリアス〕でもある） --
  設定ファイル、`Metadata.from_json_file()` に渡したメタデータのファイル、
  `TokenFilter("japanese_dependency", ...)` に渡したモデルファイルを読み込めないとき

```python
from lindera import LinderaError, load_dictionary

try:
    dictionary = load_dictionary("/path/that/does/not/exist")
except LinderaError as e:
    print(f"Failed to load dictionary: {e}")
```

エラーの文言は `str(e)` で、`e.message` でも取り出せます。

Python が変換できない引数では、Python の例外が送出されます。これらは `LinderaError` ではありません：

- `TypeError` -- 関数が受け取らない型の引数
- `OverflowError` -- 引数の範囲に収まらない整数（負の `max_threads` など）

> [!NOTE]
> この 3 つの例外を使うには、7.5.0 より後のリリースが必要です。7.5.0 までは、エラーはふつうの
> `ValueError` か `IOError` で、`lindera.LinderaError` は例外ではないクラスです。
> `except ValueError` と `except IOError` は、どのリリースでも同じエラーを受け止めます。

# Tokenizer API

## TokenizerBuilder

`TokenizerBuilder` configures and constructs a `Tokenizer` instance using the builder pattern.

### Constructors

#### `TokenizerBuilder()`

Creates a new builder with default configuration, or with that of the file that the environment variable [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) names. A library should use [`from_config({})`](#tokenizerbuilderfrom_configconfig), which does not read the environment.

```python
from lindera import TokenizerBuilder

builder = TokenizerBuilder()
```

#### `TokenizerBuilder.from_file(file_path)`

Loads configuration from a YAML file and returns a new builder. See
[`lindera-python/resources/lindera.yml`](https://github.com/lindera/lindera/blob/main/lindera-python/resources/lindera.yml)
for a complete example covering `segmenter`, `character_filters`, and `token_filters`.

```python
builder = TokenizerBuilder.from_file("lindera.yml")
```

#### `TokenizerBuilder.from_config(config)`

Creates a new builder from a dict with what a [configuration file](../lindera-analysis/configuration.md) holds, without reading the environment. Each key can be left out: `{}` is a builder without settings. A value that is not a dict raises `TypeError`, and a `segmenter` that is not one `ValueError`. `build()` reports a dictionary, a mode or a filter that is invalid. Other mistakes, such as a key that is misspelled, are warnings on standard error. See [Configuration in Code](../lindera-analysis/configuration.md#configuration-in-code) and [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

```python
builder = TokenizerBuilder.from_config({
    "segmenter": {"mode": "normal", "dictionary": "embedded://ipadic"},
    "token_filters": [{"kind": "lowercase"}],
})
```

### Configuration Methods

All setter methods return `self` for method chaining.

#### `set_mode(mode)`

Sets the tokenization mode. `mode` is a [`Mode`](#mode):

- `Mode.normal()` -- Standard tokenization (default)
- `Mode.decompose(penalty=None)` -- Decomposes compound words into smaller units, with the length penalties of a [`Penalty`](#penalty); `None` uses the default penalty

A value that is not a `Mode`, such as the string `"normal"`, raises `TypeError`. To set a mode from its name, such as a configuration value, create it with [`Mode.from_str()`](#modefrom_strname).

```python
from lindera import Mode, Penalty

builder.set_mode(Mode.normal())
builder.set_mode(Mode.decompose(Penalty(kanji_penalty_length_penalty=0)))
builder.set_mode(Mode.from_str("decompose"))
```

#### `set_dictionary(path)`

Sets the system dictionary: its path or URI, or a loaded `Dictionary`. It takes the place of the one set before.

```python
from lindera import load_dictionary

# Use an embedded dictionary
builder.set_dictionary("embedded://ipadic")

# Use an external dictionary
builder.set_dictionary("/path/to/dictionary")

# Use a loaded dictionary
builder.set_dictionary(load_dictionary("/path/to/dictionary"))
```

#### `set_user_dictionary(uri)`

Sets the user dictionary: its URI, or a loaded `UserDictionary`. It takes the place of the one set before.

```python
builder.set_user_dictionary("/path/to/user_dictionary.csv")
```

#### `set_keep_whitespace(keep)`

Controls whether whitespace tokens appear in the output. Kept whitespace also stays in the lattice, so the other tokens can differ from those of the default output, which skips whitespace in the lattice as MeCab does. To keep whitespace in the lattice without outputting it, use [`set_skip_whitespace(False)`](#set_skip_whitespaceskip) instead.

```python
builder.set_keep_whitespace(True)
```

#### `set_skip_whitespace(skip)`

Sets whether whitespace is skipped in the lattice. `skip` has the same meaning as `segmenter.skip_whitespace` in a [configuration file](../lindera-analysis/configuration.md):

- `True` -- Skips whitespace, so the words on either side of it connect directly, as MeCab does.
- `False` -- Keeps whitespace in the lattice as a node of its own (a whitespace dictionary entry or the `SPACE` unknown word), as before v7. Whitespace is still dropped from the output.
- `None` -- The default of the dictionary's `metadata.json`: skipping, except with SudachiDict. Use it to undo an earlier call.

A value set here overrides the dictionary's default and a `skip_whitespace` loaded with `from_file`. It has no effect while whitespace tokens are kept (`set_keep_whitespace(True)`), because kept whitespace always stays in the lattice. Any other value raises `TypeError`.

With IPADIC, for example, `Google が 新しい` reads `が` as a particle (`助詞`) by default and as a conjunction (`接続詞`) with `set_skip_whitespace(False)`. See [Segmenter](../lindera/segmenter.md#whitespace-handling) for details.

```python
# Keep whitespace in the lattice, as before v7
builder.set_skip_whitespace(False)
```

#### `set_break_characters(chars)`

Sets the break characters. `chars` has the same meaning as `segmenter.break_characters` in a [configuration file](../lindera-analysis/configuration.md):

- A string -- Each of its characters is a break character: no unknown word crosses a boundary between a break character and another character, and in decompose mode no system-dictionary word does either. User-dictionary words and words made of break characters only stay.
- `""` -- No break characters, which gives MeCab's segmentation.
- `None` -- The default, `・`. Use it to undo an earlier call.

A value set here overrides a `break_characters` loaded with `from_file`. Any other value raises `TypeError`.

With IPADIC, for example, `レノン・ジョン`, which is not in the dictionary, is `レノン`, `・` and `ジョン` by default and one unknown word with `set_break_characters("")`. See [Segmenter](../lindera/segmenter.md#break-characters) for details.

```python
# Split as MeCab does
builder.set_break_characters("")
```

#### `set_space_penalty(value)`

Sets the left-space penalty for Korean: a candidate that starts right after whitespace and whose part-of-speech tag normally attaches to the preceding word (particles, endings, ...) gets a cost added. `value` has the same meaning as `segmenter.space_penalty` in a [configuration file](../lindera-analysis/configuration.md):

- `None` -- The default: the rules the dictionary ships in its `metadata.json`, if any (ko-dic ships mecab-ko-dic's rules; the other bundled dictionaries ship none). Use it to undo an earlier call.
- `False` -- Turns the penalty off.
- `True` -- Requires the dictionary's rules; `build()` raises `ValueError` for a dictionary that ships none.
- A `dict` of the form `{"rules": [{"pos": [...], "cost": n}, ...]}` -- Applies these rules instead. A candidate whose first part-of-speech tag is listed in `pos` gets `cost` added; the first matching rule wins.

Any other value raises `ValueError` (a value with no JSON equivalent, such as an arbitrary object, raises `TypeError`, as in `append_token_filter`).

```python
# Turn the penalty off
builder.set_space_penalty(False)

# Explicit rules
builder.set_space_penalty({
    "rules": [
        {"pos": ["EC", "EF", "EP", "ETM", "ETN", "VCP", "XSA", "XSN", "XSV"], "cost": 3000},
        {"pos": ["JC", "JKB", "JKC", "JKG", "JKO", "JKQ", "JKS", "JKV", "JX"], "cost": 6000},
    ]
})
```

> [!NOTE]
> Since v6.1.0, ko-dic applies the left-space penalty by default, as mecab-ko does. For example, `검색 이 잘 된다` reads `이` as the interjection `IC`; without the penalty, as the subject particle `JKS`. Call `builder.set_space_penalty(False)` to turn it off. Only a ko-dic built by Lindera 6.1.0 or later ships the rules; with a ko-dic from the v6.0.0 release the penalty stays off and `True` fails until the dictionary is rebuilt. See [Segmenter](../lindera/segmenter.md#left-space-penalty-korean) for details.

#### `append_character_filter(kind, args=None)`

Appends a character filter to the preprocessing pipeline: its name with its arguments, or a [`CharacterFilter`](#characterfilter).

```python
from lindera import CharacterFilter

builder.append_character_filter("unicode_normalize", {"kind": "nfkc"})

# The same filter as an object
builder.append_character_filter(CharacterFilter("unicode_normalize", {"kind": "nfkc"}))
```

#### `append_token_filter(kind, args=None)`

Appends a token filter to the postprocessing pipeline: its name with its arguments, or a [`TokenFilter`](#tokenfilter).

```python
from lindera import TokenFilter

builder.append_token_filter("lowercase", {})

# The same filter as an object
builder.append_token_filter(TokenFilter("lowercase"))
```

The filters run in the order they were appended, whichever way each was given. A filter given by its name is made by `build()`, which raises the error of a name that is no filter or of arguments the filter cannot work with; an object raised it when it was made. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration). `args` next to an object raises `TypeError`.

The arguments of `set_space_penalty`, `append_character_filter` and `append_token_filter` may nest lists and dicts at most 128 levels deep. A deeper value, or one that contains itself, raises `ValueError`.

### Build

#### `build()`

Builds and returns a `Tokenizer` with the configured settings.

```python
tokenizer = builder.build()
```

## Tokenizer

`Tokenizer` performs morphological analysis on text.

### Creating a Tokenizer

#### `Tokenizer(dictionary, mode=None, user_dictionary=None, space_penalty=None)`

Creates a tokenizer directly from a loaded dictionary.

`mode` takes a [`Mode`](#mode), as [`TokenizerBuilder.set_mode`](#set_modemode) does; `None` (the default) is normal mode. Any other value, such as the string `"normal"`, raises `TypeError`.

`space_penalty` takes the same values as [`TokenizerBuilder.set_space_penalty`](#set_space_penaltyvalue). `None` (the default) uses the left-space penalty rules the dictionary ships, so with ko-dic the penalty is on; pass `False` to turn it off. An invalid setting raises the same errors as `set_space_penalty` and `build()`.

```python
from lindera import Mode, Tokenizer, load_dictionary

dictionary = load_dictionary("embedded://ipadic")
tokenizer = Tokenizer(dictionary, mode=Mode.normal())

# ko-dic without the left-space penalty
ko_tokenizer = Tokenizer(load_dictionary("embedded://ko-dic"), space_penalty=False)
```

### Tokenizer Methods

#### `tokenize(text)`

Tokenizes the input text and returns a list of `Token` objects.

```python
tokens = tokenizer.tokenize("形態素解析")
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `text` | `str` | Text to tokenize |

**Returns:** `list[Token]`

#### `tokenize_surfaces(text)`

Tokenizes the input text and returns only the token surfaces, as a list of strings. This is the fast path for wakati-style use: no `Token` objects are created and no morphological details are loaded, so it is significantly faster than `tokenize` when only the surface strings are needed. The result equals `[t.surface for t in tokenizer.tokenize(text)]`.

```python
surfaces = tokenizer.tokenize_surfaces("形態素解析")
# ["形態素", "解析"]
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `text` | `str` | Text to tokenize |

**Returns:** `list[str]`

#### `tokenize_nbest(text, n, unique=False, cost_threshold=None)`

Returns the N-best tokenization results, each paired with its total path cost.

```python
results = tokenizer.tokenize_nbest("すもももももももものうち", n=3)
for tokens, cost in results:
    print(cost, [t.surface for t in tokens])
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `text` | `str` | Text to tokenize |
| `n` | `int` | Number of results to return |
| `unique` | `bool` | Deduplicate results (default: `False`) |
| `cost_threshold` | `int` or `None` | Maximum cost difference from the best path (default: `None`) |

**Returns:** `list[tuple[list[Token], int]]`

#### `tokenize_batch(texts, max_threads=None)`

Tokenizes every text of a list, each as `tokenize` does, on up to `max_threads` threads, and returns their tokens in the order of the texts. The results are the same for every number of threads. The texts are tokenized with the GIL released, so other Python threads run meanwhile; the `Token` objects are made afterwards.

```python
batch = tokenizer.tokenize_batch(["形態素解析", "すもももももももものうち"])
for tokens in batch:
    print([t.surface for t in tokens])
```

Every text is tokenized as a call of its own: a list of the lines of a document gives the tokens of each line, not those of the whole document as one text. A short list runs on one thread (a thread needs at least 16 KiB of input), and every thread holds its own copy of the user dictionary, if any. A batch whose results are large, such as the tokens of several megabytes of text, can run faster on fewer threads than the default: when many threads make the memory of the tokens at once, much of the time goes to the kernel.

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `texts` | `list[str]` | Texts to tokenize (a single `str` raises `TypeError`) |
| `max_threads` | `int` or `None` | The most threads, 1 or more (default: `None`, the number of CPUs); 0 raises `ValueError` |

**Returns:** `list[list[Token]]`

#### `tokenize_surfaces_batch(texts, max_threads=None)`

Tokenizes every text of a list as `tokenize_surfaces` does, on up to `max_threads` threads, as `tokenize_batch` does.

**Parameters:** as `tokenize_batch`.

**Returns:** `list[list[str]]`

#### `tokenize_nbest_batch(texts, n, unique=False, cost_threshold=None, max_threads=None)`

Tokenizes every text of a list as `tokenize_nbest` does, on up to `max_threads` threads, as `tokenize_batch` does. `n`, `unique` and `cost_threshold` apply to each text.

**Parameters:** `texts` and `max_threads` as `tokenize_batch`; `n`, `unique` and `cost_threshold` as `tokenize_nbest`.

**Returns:** `list[list[tuple[list[Token], int]]]`

## Mode

`Mode` is the tokenization mode that [`TokenizerBuilder.set_mode()`](#set_modemode) and the [`Tokenizer` constructor](#tokenizerdictionary-modenone-user_dictionarynone-space_penaltynone) take. It is the counterpart of the Rust `lindera::mode::Mode`: normal mode, or decompose mode with its [`Penalty`](#penalty).

### Creating a Mode

`Mode` has no constructor, so `Mode()` raises `TypeError`, and it has no `Mode.Normal` or `Mode.Decompose` attributes. Create a mode with one of the following static methods.

#### `Mode.normal()`

Returns normal mode: standard tokenization.

#### `Mode.decompose(penalty=None)`

Returns decompose mode, which adds the length penalties of `penalty` to the cost of long words, so that compound words are decomposed into smaller units. `None` (the default) uses the default penalty, `Penalty()`. A value that is not a `Penalty` raises `TypeError`.

#### `Mode.from_str(name)`

Returns the mode named `name`, as the Rust `Mode` parses a name: `"normal"` for normal mode, and `"decompose"` for decompose mode with the default penalty. Use it for a mode name read at run time, such as a configuration value. The name is case sensitive: any other name, such as `"Normal"`, raises `ValueError` with the message `Invalid mode`. A value that is not a `str` raises `TypeError`.

```python
from lindera import Mode, Penalty

normal = Mode.normal()
decompose = Mode.decompose()
whole_words = Mode.decompose(Penalty(kanji_penalty_length_penalty=0, other_penalty_length_penalty=0))
from_name = Mode.from_str("decompose")  # equal to Mode.decompose()
```

### Mode Properties

Both properties are read-only:

| Property | Type | Description |
| --- | --- | --- |
| `name` | `str` | `"normal"` or `"decompose"` |
| `penalty` | `Penalty` or `None` | A copy of the penalty of decompose mode; `None` for normal mode |

### Methods

| Method | Returns | Description |
| --- | --- | --- |
| `__str__()` | `str` | The name: `"normal"` or `"decompose"` |
| `__repr__()` | `str` | `"Mode.normal()"`, or `Mode.decompose(...)` with the penalty |
| `__eq__(other)` | `bool` | `True` if `other` is a `Mode` with the same name and penalty |
| `is_normal()` | `bool` | `True` for normal mode |
| `is_decompose()` | `bool` | `True` for decompose mode |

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

Two modes are equal when their names and penalties are, as the Rust `Mode` compares them. A `Mode` is never equal to a value of another type, such as the string `"normal"`:

```python
Mode.from_str("decompose") == Mode.decompose()                               # True
Mode.decompose() == Mode.decompose(Penalty(kanji_penalty_length_penalty=0))  # False
Mode.normal() == "normal"                                                    # False
```

A `Mode` cannot be changed. Setting a property raises `AttributeError`, and `penalty` returns a copy, so changing the returned `Penalty` leaves the mode as it was; `Mode.decompose()` keeps a copy of the `Penalty` it is given as well. A `Mode` is not hashable, as the Rust `Mode` implements `Eq` but not `Hash`: `hash(mode)` raises `TypeError`, so a `Mode` cannot be a `dict` key or a `set` member.

```python
mode = Mode.decompose()
penalty = mode.penalty
penalty.kanji_penalty_length_penalty = 0
mode.penalty.kanji_penalty_length_penalty  # 3000
```

## Penalty

`Penalty` configures the length-based penalty thresholds used by decompose mode
segmentation.

### Creating a Penalty

#### `Penalty(kanji_penalty_length_threshold=2, kanji_penalty_length_penalty=3000, other_penalty_length_threshold=7, other_penalty_length_penalty=1700)`

All arguments are optional and default to the values shown above.

```python
from lindera import Penalty

penalty = Penalty(
    kanji_penalty_length_threshold=2,
    kanji_penalty_length_penalty=3000,
    other_penalty_length_threshold=7,
    other_penalty_length_penalty=1700,
)
```

### Penalty Properties

All four fields support both getting and setting:

| Property | Type | Default | Description |
| --- | --- | --- | --- |
| `kanji_penalty_length_threshold` | `int` | `2` | Kanji-only surface length above which the penalty applies |
| `kanji_penalty_length_penalty` | `int` | `3000` | Cost penalty added for kanji-only surfaces longer than the threshold |
| `other_penalty_length_threshold` | `int` | `7` | Surface length above which the penalty applies for non-kanji-only surfaces |
| `other_penalty_length_penalty` | `int` | `1700` | Cost penalty added for non-kanji-only surfaces longer than the threshold |

```python
penalty.kanji_penalty_length_threshold = 3
print(penalty.kanji_penalty_length_threshold)  # 3
```

### Using a Penalty

Pass a `Penalty` to [`Mode.decompose()`](#modedecomposepenaltynone), and the mode to [`TokenizerBuilder.set_mode()`](#set_modemode) or to the [`Tokenizer` constructor](#tokenizerdictionary-modenone-user_dictionarynone-space_penaltynone). Without length penalties, decompose mode keeps long words whole:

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

Normal mode has no penalty: `Mode.normal()` takes no arguments.

## Token

`Token` represents a single morphological token.

### Creating a Token

#### `Token(surface, byte_start, byte_end, position, *, position_length=1, word_id=0, is_unknown=False, details=None, dependency=None)`

A tokenizer makes the tokens. A program can make its own to apply a [`TokenFilter`](#tokenfilter) to them. The arguments are the properties below; the ones after `position` are given by name.

```python
from lindera import Token

token = Token("東京", 0, 6, 0, details=["名詞", "固有名詞", "地域", "一般"])
```

### Properties

| Property | Type | Description |
| --- | --- | --- |
| `surface` | `str` | Surface form of the token |
| `byte_start` | `int` | Start byte position in the original text |
| `byte_end` | `int` | End byte position in the original text |
| `position` | `int` | Token position index |
| `position_length` | `int` | Number of positions the token spans: 1, or more for a token that a token filter made of several or kept beside its parts |
| `word_id` | `int` | Dictionary word ID |
| `is_unknown` | `bool` | `True` if the word is not in the dictionary |
| `details` | `list[str]` | Morphological details (part of speech, reading, etc.) |
| `dependency` | `TokenDependency` or `None` | The bunsetsu of the token and its head; `None` unless the token filter `japanese_dependency` ran |

### Token Methods

#### `get_detail(index)`

Returns the detail string at the specified index, or `None` if the index is out of range.

```python
token = tokenizer.tokenize("東京")[0]
pos = token.get_detail(0)        # e.g., "名詞"
subpos = token.get_detail(1)     # e.g., "固有名詞"
reading = token.get_detail(7)    # e.g., "トウキョウ"
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `index` | `int` | Zero-based index into the details list |

**Returns:** `str` or `None`

#### `to_dict()`

Returns the token as a plain `dict`, keeping each field's natural Python type,
so it serializes without a custom encoder.

```python
import json

data = tokenizer.tokenize("東京")[0].to_dict()
# {'surface': '東京', 'byte_start': 0, 'byte_end': 6, 'position': 0,
#  'position_length': 1, 'word_id': 12345, 'is_unknown': False,
#  'details': [...], 'dependency': None}

json.dumps([token.to_dict() for token in tokens])
```

**Returns:** `dict` with the keys `surface`, `byte_start`, `byte_end`,
`position`, `position_length`, `word_id`, `is_unknown`, `details`, and
`dependency`.

The structure of `details` depends on the dictionary:

- **IPADIC**: `[品詞, 品詞細分類1, 品詞細分類2, 品詞細分類3, 活用型, 活用形, 原形, 読み, 発音]`
- **UniDic**: Detailed morphological features following the UniDic specification
- **ko-dic / CC-CEDICT / Jieba**: Dictionary-specific detail formats

## TokenDependency

The bunsetsu of a token and the bunsetsu it depends on. The token filter `japanese_dependency` puts it in the `dependency` of every token; see [Token Filter](../lindera-dependency/token_filter.md) for the filter, its model, and how a text is cut into sentences.

The distributed packages have the filter, from 7.1.0 on: the `dependency` feature is in the default build. They have no model. The filter takes the path of a model file: the one Lindera releases for IPADIC is `dependency.model` in `lindera-dependency-ipadic-<version>.zip`, on the page of each [release](https://github.com/lindera/lindera/releases), which `lindera dependency download ipadic` also installs ([Installation](../lindera-dependency/installation.md#the-model)). There is one for each of `unidic`, `unidic-cwj` and `unidic-csj` too, with the name of the dictionary in place of `ipadic`.

| Property | Type | Description |
| --- | --- | --- |
| `sentence` | `int` | The number of the sentence in the text, from 0 |
| `bunsetsu` | `int` | The number of the bunsetsu of the token in its sentence, from 0 |
| `head` | `int` or `None` | The number of the bunsetsu that one depends on; `None` for the last bunsetsu of a sentence |
| `role` | `str` | What the token is in its bunsetsu: `head` (the head word), `function` (the function word), `head_function` (both) or `other` |
| `score` | `float` | The score of the decision that attached the bunsetsu to its head; 0 where nothing was decided |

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

`TokenDependency.to_dict()` returns the five fields as a `dict`, and `Token.to_dict()` has it under the key `dependency` (`None` without the filter). A `TokenDependency` cannot be changed.

`TokenDependency(sentence, bunsetsu, head, role, score=0.0)` makes one for a `Token` of a program. A `role` that is not one of the four raises `ValueError`.

## CharacterFilter

A character filter on its own. See [Filters on Their Own](./text_processing_pipeline.md#filters-on-their-own) for how the parts go together.

A filter does not change after it is made. One filter can be used for any number of texts, by several threads, and in several builders.

### `CharacterFilter(kind, args=None)`

Makes a filter from its name and its arguments, which are the ones [`append_character_filter`](#append_character_filterkind-argsnone) takes. A name that is not a character filter and arguments the filter cannot work with raise `ValueError`. A value in `args` that has no JSON equivalent, such as a tuple, raises `TypeError`, and an integer that does not fit in a signed 64-bit integer raises `OverflowError`.

### `apply(text)`

Applies the filter to a text and returns a `FilteredText`.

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

What a character filter made of a text.

| Property | Type | Description |
| --- | --- | --- |
| `text` | `str` | The filtered text |

### `correct_start_offset(offset)` / `correct_end_offset(offset)`

Return where the start and the end of a token of the filtered text are in the text before the filter. The offsets are in bytes of UTF-8, as `byte_start` and `byte_end` of a `Token` are. An offset past the end is taken as the end.

In the example above, `株式会社` takes the bytes 0 to 12 of the filtered text and `㍿` the bytes 0 to 3 of the text before it, so the end 12 is corrected to 3.

The two methods differ where the filter deleted characters: a token starts after these and ends before them. See [The start and the end of a token](../concepts/filters_in_each_language.md#the-start-and-the-end-of-a-token).

## TokenFilter

A token filter on its own. Like a `CharacterFilter`, it does not change after it is made.

### `TokenFilter(kind, args=None)`

Makes a filter from its name and its arguments, which are the ones [`append_token_filter`](#append_token_filterkind-argsnone) takes. The errors are those of a `CharacterFilter`, and `IOError` for a file that cannot be read, such as the `model` of `japanese_dependency`.

### `apply(tokens, dictionary)`

Applies the filter to the tokens of a text and returns the filtered tokens. The tokens given stay as they are.

```python
from lindera import TokenFilter, Tokenizer, load_dictionary

dictionary = load_dictionary("embedded://ipadic")
stop_tags = TokenFilter("japanese_stop_tags", {"tags": ["助詞,係助詞"]})

tokens = Tokenizer(dictionary).tokenize("彼は本を読んだ。")
print([token.surface for token in stop_tags.apply(tokens, dictionary)])
# ['彼', '本', 'を', '読ん', 'だ', '。']
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `tokens` | `list[Token]` | The tokens, of a tokenizer or made by the program, in the order of the text |
| `dictionary` | `Dictionary` | The dictionary of the tokens. The filter reads its schema, which names the details of a token, and its name. It does not look a word up |

**Returns:** `list[Token]`

A token that ends before its start or has a `position_length` of 0 raises `ValueError`.

## Error Handling

Every error that Lindera raises is a `LinderaError`, and a standard Python
exception as well:

- `LinderaValueError`, a `LinderaError` and a `ValueError` -- for most errors,
  such as an invalid configuration, a parse error, a failed tokenization, and a
  dictionary or a training file that is missing or cannot be read. Every error
  of `TokenizerBuilder.build()` is one, also for a file it cannot read
- `LinderaIOError`, a `LinderaError` and an `IOError` (an alias of `OSError`) --
  for a configuration file, a metadata file given to
  `Metadata.from_json_file()`, or a model file given to
  `TokenFilter("japanese_dependency", ...)` that cannot be read

```python
from lindera import LinderaError, load_dictionary

try:
    dictionary = load_dictionary("/path/that/does/not/exist")
except LinderaError as e:
    print(f"Failed to load dictionary: {e}")
```

`str(e)` is the message, and so is `e.message`.

An argument that Python cannot convert raises an exception of Python, which is
no `LinderaError`:

- `TypeError` -- for an argument of a type that the function does not take
- `OverflowError` -- for an integer outside the range of its argument, such as
  a negative `max_threads`

> [!NOTE]
> The three exceptions need a release after 7.5.0. Up to 7.5.0, the errors are a
> plain `ValueError` or `IOError`, and `lindera.LinderaError` is a class that is
> no exception. `except ValueError` and `except IOError` catch the same errors
> in every release.

# Tokenizer API

## TokenizerBuilder

`Lindera::TokenizerBuilder` configures and constructs a `Tokenizer` instance using the builder pattern.

### Constructors

#### `Lindera::TokenizerBuilder.new`

Creates a new builder with default configuration, or with that of the file that the environment variable [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) names. A library should use [`from_config({})`](#linderatokenizerbuilderfrom_configconfig), which does not read the environment.

```ruby
require 'lindera'

builder = Lindera::TokenizerBuilder.new
```

#### `Lindera::TokenizerBuilder.from_file(file_path)`

Creates a new builder from a [configuration file](../lindera-analysis/configuration.md) in YAML or JSON. This is a class
method, not chained off an existing instance.

```ruby
builder = Lindera::TokenizerBuilder.from_file('config.json')
```

#### `Lindera::TokenizerBuilder.from_config(config)`

Creates a new builder from a Hash with what a [configuration file](../lindera-analysis/configuration.md) holds, without reading the environment. Each key can be left out: `{}` is a builder without settings. A value that is not a Hash raises `TypeError`, and a `segmenter` that is not one `RuntimeError`. The keys and the values are Strings: a Symbol in the Hash raises `TypeError`, as in the arguments of a filter. `build()` reports a dictionary, a mode or a filter that is invalid. Other mistakes, such as a key that is misspelled, are warnings on standard error. See [Configuration in Code](../lindera-analysis/configuration.md#configuration-in-code) and [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

```ruby
builder = Lindera::TokenizerBuilder.from_config({
  'segmenter' => { 'mode' => 'normal', 'dictionary' => 'embedded://ipadic' },
  'token_filters' => [{ 'kind' => 'lowercase' }]
})
```

### Configuration Methods

Each of these methods returns the builder, so the calls can be chained:

```ruby
tokenizer = Lindera::TokenizerBuilder.new
                                     .set_mode(Lindera::Mode.normal)
                                     .set_dictionary('embedded://ipadic')
                                     .append_token_filter('lowercase')
                                     .build
```

#### `set_mode(mode)`

Sets the tokenization mode. `mode` is a [`Lindera::Mode`](#mode):

- `Lindera::Mode.normal` -- Standard tokenization (default)
- `Lindera::Mode.decompose(penalty = nil)` -- Decomposes compound words into smaller units, with the length penalties of a [`Lindera::Penalty`](#penalty) (the default penalty for `nil`)

A value that is not a `Lindera::Mode`, such as a mode string (`'normal'`), a Symbol or `nil`, raises `TypeError`. To turn a mode name read at run time into a `Mode`, use [`Lindera::Mode.from_str`](#linderamodefrom_strname).

```ruby
builder.set_mode(Lindera::Mode.normal)
builder.set_mode(Lindera::Mode.decompose(Lindera::Penalty.new(nil, 0, nil, nil)))
```

#### `set_dictionary(path)`

Sets the system dictionary: its path or URI, or a loaded `Lindera::Dictionary`. It takes the place of the one set before.

```ruby
# Use an embedded dictionary
builder.set_dictionary('embedded://ipadic')

# Use an external dictionary
builder.set_dictionary('/path/to/dictionary')

# Use a loaded dictionary
builder.set_dictionary(Lindera.load_dictionary('/path/to/dictionary'))
```

#### `set_user_dictionary(uri)`

Sets the user dictionary: its URI, or a loaded `Lindera::UserDictionary`. It takes the place of the one set before.

```ruby
builder.set_user_dictionary('/path/to/user_dictionary.csv')
```

#### `set_keep_whitespace(keep)`

Controls whether whitespace tokens appear in the output. Kept whitespace also stays in the lattice, so the other tokens can differ from those of the default output, which skips whitespace in the lattice as MeCab does. To keep whitespace in the lattice without outputting it, use [`set_skip_whitespace(false)`](#set_skip_whitespaceskip) instead.

```ruby
builder.set_keep_whitespace(true)
```

#### `set_skip_whitespace(skip)`

Sets whether whitespace is skipped in the lattice. `skip` has the same meaning as `segmenter.skip_whitespace` in a [configuration file](../lindera-analysis/configuration.md):

- `true` -- Skips whitespace, so the words on either side of it connect directly, as MeCab does.
- `false` -- Keeps whitespace in the lattice as a node of its own (a whitespace dictionary entry or the `SPACE` unknown word), as before v7. Whitespace is still dropped from the output.
- `nil` -- The default of the dictionary's `metadata.json`: skipping, except with SudachiDict. Use it to undo an earlier call.

A value set here overrides the dictionary's default and a `skip_whitespace` loaded with `TokenizerBuilder.from_file`. It has no effect while whitespace tokens are kept (`set_keep_whitespace(true)`), because kept whitespace always stays in the lattice. Other values count by Ruby truthiness, as in `set_keep_whitespace`: anything but `false` and `nil` turns skipping on.

With IPADIC, for example, `Google が 新しい` reads `が` as a particle (`助詞`) by default and as a conjunction (`接続詞`) with `set_skip_whitespace(false)`. See [Segmenter](../lindera/segmenter.md#whitespace-handling) for details.

```ruby
# Keep whitespace in the lattice, as before v7
builder.set_skip_whitespace(false)
```

#### `set_break_characters(chars)`

Sets the break characters. `chars` has the same meaning as `segmenter.break_characters` in a [configuration file](../lindera-analysis/configuration.md):

- A string -- Each of its characters is a break character: no unknown word crosses a boundary between a break character and another character, and in decompose mode no system-dictionary word does either. User-dictionary words and words made of break characters only stay.
- `''` -- No break characters, which gives MeCab's segmentation.
- `nil` -- The default, `・`. Use it to undo an earlier call.

A value set here overrides a `break_characters` loaded with `from_file`. Any other value raises `TypeError`.

With IPADIC, for example, `レノン・ジョン`, which is not in the dictionary, is `レノン`, `・` and `ジョン` by default and one unknown word with `set_break_characters('')`. See [Segmenter](../lindera/segmenter.md#break-characters) for details.

```ruby
# Split as MeCab does
builder.set_break_characters('')
```

#### `set_space_penalty(value)`

Sets the left-space penalty for Korean: a candidate that starts right after whitespace and whose part-of-speech tag normally attaches to the preceding word (particles, endings, ...) gets a cost added. `value` has the same meaning as `segmenter.space_penalty` in a [configuration file](../lindera-analysis/configuration.md):

- `nil` -- The default: the rules the dictionary ships in its `metadata.json`, if any (ko-dic ships mecab-ko-dic's rules; the other bundled dictionaries ship none). Use it to undo an earlier call.
- `false` -- Turns the penalty off.
- `true` -- Requires the dictionary's rules; `build` raises `RuntimeError` for a dictionary that ships none.
- A hash with string keys, `{ 'rules' => [{ 'pos' => [...], 'cost' => n }, ...] }` -- Applies these rules instead. A candidate whose first part-of-speech tag is listed in `pos` gets `cost` added; the first matching rule wins.

A value that is not one of these forms, such as `1`, `'false'` or `{ 'rules' => 'JKS' }`, raises `RuntimeError`. A value that cannot be converted raises `TypeError`: a Symbol (also as a hash key or an element, so write `%w[JKS]` rather than `%i[JKS]`), a non-finite `Float` (NaN or Infinity), an `Integer` outside the 64-bit range, or an object other than `nil`, `true`, `false`, an `Integer`, a `Float`, a `String`, an `Array` or a `Hash`.

```ruby
# Turn the penalty off
builder.set_space_penalty(false)

# Explicit rules
builder.set_space_penalty({
  'rules' => [
    { 'pos' => %w[EC EF EP ETM ETN VCP XSA XSN XSV], 'cost' => 3000 },
    { 'pos' => %w[JC JKB JKC JKG JKO JKQ JKS JKV JX], 'cost' => 6000 }
  ]
})
```

> [!NOTE]
> Since v6.1.0, ko-dic applies the left-space penalty by default, as mecab-ko does. For example, `검색 이 잘 된다` reads `이` as the interjection `IC`; without the penalty, as the subject particle `JKS`. Call `builder.set_space_penalty(false)` to turn it off. For a tokenizer created directly with `Lindera::Tokenizer.new(dictionary, ...)`, pass `space_penalty: false`. Only a ko-dic built by Lindera 6.1.0 or later ships the rules; with a ko-dic from the v6.0.0 release the penalty stays off and `true` fails until the dictionary is rebuilt. See [Segmenter](../lindera/segmenter.md#left-space-penalty-korean) for details.

#### `append_character_filter(kind, args = nil)`

Appends a character filter to the preprocessing pipeline: its name with its arguments, or a [`Lindera::CharacterFilter`](#characterfilter). The `args` parameter is a hash with string keys.

```ruby
builder.append_character_filter('unicode_normalize', { 'kind' => 'nfkc' })

# The same filter as an object
builder.append_character_filter(Lindera::CharacterFilter.new('unicode_normalize', { 'kind' => 'nfkc' }))
```

#### `append_token_filter(kind, args = nil)`

Appends a token filter to the postprocessing pipeline: its name with its arguments, or a [`Lindera::TokenFilter`](#tokenfilter). The `args` parameter is a hash with string keys, and can be left out if the filter requires no arguments.

```ruby
builder.append_token_filter('lowercase')

# The same filter as an object
builder.append_token_filter(Lindera::TokenFilter.new('lowercase'))
```

The filters run in the order they were appended, whichever way each was given. A filter given by its name is made by `build`, which raises the error of a name that is no filter or of arguments the filter cannot work with; an object raised it when it was made. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration). `args` next to an object raises `ArgumentError`.

The arguments of `set_space_penalty`, `append_character_filter` and `append_token_filter` may nest arrays and hashes at most 128 levels deep. A deeper value, or one that contains itself, raises `ArgumentError`.

### Build

#### `build`

Builds and returns a `Tokenizer` with the configured settings.

```ruby
tokenizer = builder.build
```

## Tokenizer

`Lindera::Tokenizer` performs morphological analysis on text.

### Creating a Tokenizer

#### `Lindera::Tokenizer.new(dictionary, mode = nil, user_dictionary = nil, space_penalty: nil)`

Creates a tokenizer directly from a loaded dictionary. `mode` is a [`Lindera::Mode`](#mode), as [`TokenizerBuilder#set_mode`](#set_modemode) takes it; `nil` (the default) means normal mode, and a value that is not a `Lindera::Mode`, such as a mode string (`'normal'`), raises `TypeError`. `user_dictionary` is optional.

The `space_penalty:` keyword takes the same values as [`TokenizerBuilder#set_space_penalty`](#set_space_penaltyvalue). `nil` (the default) uses the left-space penalty rules the dictionary ships, so with ko-dic the penalty is on; pass `false` to turn it off. An invalid setting raises the same errors as `set_space_penalty` and `build`.

```ruby
require 'lindera'

dictionary = Lindera.load_dictionary('embedded://ipadic')
tokenizer = Lindera::Tokenizer.new(dictionary)

# ko-dic without the left-space penalty
ko_tokenizer = Lindera::Tokenizer.new(Lindera.load_dictionary('embedded://ko-dic'), space_penalty: false)
```

With a user dictionary:

```ruby
dictionary = Lindera.load_dictionary('embedded://ipadic')
user_dict = Lindera.load_user_dictionary_for('/path/to/user_dictionary.csv', dictionary)
tokenizer = Lindera::Tokenizer.new(dictionary, Lindera::Mode.normal, user_dict)
```

### Tokenizer Methods

#### `tokenize(text)`

Tokenizes the input text and returns an array of `Token` objects.

```ruby
tokens = tokenizer.tokenize('形態素解析')
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `text` | `String` | Text to tokenize |

**Returns:** `Array<Token>`

#### `tokenize_surfaces(text)`

Tokenizes the input text and returns only the token surfaces, as an array of strings. This is the fast path for wakati-style use: no `Token` objects are created and no morphological details are loaded, so it is significantly faster than `tokenize` when only the surface strings are needed. The result equals `tokenizer.tokenize(text).map(&:surface)`.

```ruby
surfaces = tokenizer.tokenize_surfaces('形態素解析')
# ["形態素", "解析"]
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `text` | `String` | Text to tokenize |

**Returns:** `Array<String>`

#### `tokenize_nbest(text, n, unique, cost_threshold)`

Returns the N-best tokenization results, each paired with its total path cost.

```ruby
results = tokenizer.tokenize_nbest('すもももももももものうち', 3, false, nil)
results.each do |tokens, cost|
  puts "#{cost}: #{tokens.map(&:surface).inspect}"
end
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `text` | `String` | Text to tokenize |
| `n` | `Integer` | Number of results to return |
| `unique` | `Boolean` or `nil` | Deduplicate results (default: `false`) |
| `cost_threshold` | `Integer` or `nil` | Maximum cost difference from the best path (default: `nil`) |

**Returns:** `Array<Array(Array<Token>, Integer)>`

#### `tokenize_batch(texts, max_threads = nil)`

Tokenizes every text of an array, each as `tokenize` does, on up to `max_threads` threads, and returns their tokens in the order of the texts. The results are the same for every number of threads. The tokenization runs on several threads while the call holds the GVL, so other Ruby threads wait for it.

```ruby
batch = tokenizer.tokenize_batch(['形態素解析', 'すもももももももものうち'])
batch.each do |tokens|
  puts tokens.map(&:surface).inspect
end
```

Every text is tokenized as a call of its own: an array of the lines of a document gives the tokens of each line, not those of the whole document as one text. A short array runs on one thread (a thread needs at least 16 KiB of input), and every thread holds its own copy of the user dictionary, if any. A batch whose results are large, such as the tokens of several megabytes of text, can run faster on fewer threads than the default: when many threads make the memory of the tokens at once, much of the time goes to the kernel.

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `texts` | `Array<String>` | Texts to tokenize |
| `max_threads` | `Integer` or `nil` | The most threads, 1 or more (default: `nil`, the number of CPUs); any other integer raises `RangeError` |

**Returns:** `Array<Array<Token>>`

#### `tokenize_surfaces_batch(texts, max_threads = nil)`

Tokenizes every text of an array as `tokenize_surfaces` does, on up to `max_threads` threads, as `tokenize_batch` does.

**Parameters:** as `tokenize_batch`.

**Returns:** `Array<Array<String>>`

#### `tokenize_nbest_batch(texts, n, unique, cost_threshold, max_threads = nil)`

Tokenizes every text of an array as `tokenize_nbest` does, on up to `max_threads` threads, as `tokenize_batch` does. `n`, `unique` and `cost_threshold` apply to each text.

**Parameters:** `texts` and `max_threads` as `tokenize_batch`; `n`, `unique` and `cost_threshold` as `tokenize_nbest`.

**Returns:** `Array<Array<Array(Array<Token>, Integer)>>`

## Mode

`Lindera::Mode` is the tokenization mode that [`TokenizerBuilder#set_mode`](#set_modemode) and [`Tokenizer.new`](#linderatokenizernewdictionary-mode--nil-user_dictionary--nil-space_penalty-nil) take. It is the Ruby counterpart of the Rust `lindera::mode::Mode`: normal mode, or decompose mode with the [`Lindera::Penalty`](#penalty) it uses.

### Creating a Mode

`Lindera::Mode` has no `new` (`Lindera::Mode.new` raises `TypeError`). The following class methods create a mode.

#### `Lindera::Mode.normal`

Returns normal mode.

#### `Lindera::Mode.decompose(penalty = nil)`

Returns decompose mode with `penalty`, a `Lindera::Penalty`. `nil` or no argument uses the default penalty. A value that is not a `Lindera::Penalty` raises `TypeError`.

#### `Lindera::Mode.from_str(name)`

Returns the mode named `name`, as the Rust `Mode` parses it: `'normal'`, or `'decompose'` with the default penalty. The name is case sensitive; any other name, such as `'Normal'`, raises `RuntimeError` with an `Invalid mode` message. Use it for a mode name read at run time, such as from a setting.

```ruby
require 'lindera'

normal = Lindera::Mode.normal
decompose = Lindera::Mode.decompose
no_length_penalty = Lindera::Mode.decompose(Lindera::Penalty.new(nil, 0, nil, 0))
from_setting = Lindera::Mode.from_str('decompose')
```

### Mode Methods

| Method | Returns | Description |
| --- | --- | --- |
| `name` | `String` | `"normal"` or `"decompose"` |
| `to_s` | `String` | Same as `name` |
| `inspect` | `String` | The name, followed by the penalty for decompose mode |
| `penalty` | `Penalty` or `nil` | A copy of the penalty of decompose mode; `nil` for normal mode |
| `normal?` | `Boolean` | `true` for normal mode |
| `decompose?` | `Boolean` | `true` for decompose mode |
| `==` | `Boolean` | `true` if the other value is a `Mode` with the same name and penalty |

A mode cannot be changed: it has no setter methods, and `penalty` returns a copy.

`==` compares the name and the penalty, and returns `false` for a value of another type, such as the string `'normal'`. `eql?` and `hash` stay by identity, as the Rust `Mode` is `Eq` but not `Hash`: two equal modes are different `Hash` keys, and `uniq` keeps both.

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
Lindera::Mode.decompose == mode                                 # false (the penalties differ)
Lindera::Mode.normal == 'normal'                                # false
```

## Penalty

`Lindera::Penalty` configures the length-based penalty thresholds used by decompose mode segmentation. Pass it to [`Lindera::Mode.decompose`](#linderamodedecomposepenalty--nil).

### Creating a Penalty

#### `Lindera::Penalty.new(kanji_penalty_length_threshold, kanji_penalty_length_penalty, other_penalty_length_threshold, other_penalty_length_penalty)`

All four positional arguments are required, but each may be `nil` to fall back to its default (shown below).

```ruby
require 'lindera'

penalty = Lindera::Penalty.new(2, 3000, 7, 1700)
penalty = Lindera::Penalty.new(nil, nil, nil, nil)  # uses all defaults
```

### Penalty Properties

All properties are read-only (there are no setter methods):

| Property | Type | Default | Description |
| --- | --- | --- | --- |
| `kanji_penalty_length_threshold` | `Integer` | `2` | Kanji-only surface length above which the penalty applies |
| `kanji_penalty_length_penalty` | `Integer` | `3000` | Cost penalty added for kanji-only surfaces longer than the threshold |
| `other_penalty_length_threshold` | `Integer` | `7` | Surface length above which the penalty applies for non-kanji-only surfaces |
| `other_penalty_length_penalty` | `Integer` | `1700` | Cost penalty added for non-kanji-only surfaces longer than the threshold |

```ruby
penalty = Lindera::Penalty.new(nil, nil, nil, nil)
penalty.kanji_penalty_length_threshold  # 2
```

### Using a Penalty

Pass a `Penalty` to [`Lindera::Mode.decompose`](#linderamodedecomposepenalty--nil), and the mode to [`TokenizerBuilder#set_mode`](#set_modemode) or [`Tokenizer.new`](#linderatokenizernewdictionary-mode--nil-user_dictionary--nil-space_penalty-nil). Without length penalties, decompose mode keeps long words whole:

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

`Token` represents a single morphological token.

### Creating a Token

#### `Lindera::Token.new(surface, byte_start, byte_end, position, position_length: 1, word_id: 0, is_unknown: false, details: nil, dependency: nil)`

A tokenizer makes the tokens. A program can make its own to apply a [`TokenFilter`](#tokenfilter) to them. The arguments are the properties below, and `is_unknown:` is what `unknown?` returns.

```ruby
token = Lindera::Token.new('東京', 0, 6, 0, details: %w[名詞 固有名詞 地域 一般])
```

### Properties

| Property | Type | Description |
| --- | --- | --- |
| `surface` | `String` | Surface form of the token |
| `byte_start` | `Integer` | Start byte position in the original text |
| `byte_end` | `Integer` | End byte position in the original text |
| `position` | `Integer` | Token position index |
| `position_length` | `Integer` | Number of positions the token spans: 1, or more for a token that a token filter made of several or kept beside its parts |
| `word_id` | `Integer` | Dictionary word ID |
| `details` | `Array<String>` | Morphological details (part of speech, reading, etc.) |
| `dependency` | `Lindera::TokenDependency` or `nil` | The bunsetsu of the token and its head; `nil` unless the token filter `japanese_dependency` ran |

Additionally, the predicate method `unknown?` returns `true` if the word is not in the dictionary:

```ruby
token.unknown?  # => false
```

### Token Methods

#### `get_detail(index)`

Returns the detail string at the specified index, or `nil` if the index is past the last detail. A negative index raises `RangeError` (see [Integer arguments](../lindera-ruby.md#integer-arguments)).

```ruby
token = tokenizer.tokenize('東京')[0]
pos = token.get_detail(0)        # e.g., "名詞"
subpos = token.get_detail(1)     # e.g., "固有名詞"
reading = token.get_detail(7)    # e.g., "トウキョウ"
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `index` | `Integer` | Zero-based index into the details array |

**Returns:** `String` or `nil`

#### `to_h` / `to_hash`

Returns the token as a plain `Hash` keyed by Symbols, keeping each field's
natural Ruby type, so it serializes without a custom encoder. `to_h` and
`to_hash` are the same method.

```ruby
require 'json'

data = tokenizer.tokenize('東京')[0].to_h
# {surface: "東京", byte_start: 0, byte_end: 6, position: 0,
#  position_length: 1, word_id: 12345, is_unknown: false,
#  details: [...], dependency: nil}

JSON.generate(tokens.map(&:to_h))
```

**Returns:** `Hash` with the keys `:surface`, `:byte_start`, `:byte_end`,
`:position`, `:position_length`, `:word_id`, `:is_unknown`, `:details`, and
`:dependency`.

The structure of `details` depends on the dictionary:

- **IPADIC**: `[品詞, 品詞細分類1, 品詞細分類2, 品詞細分類3, 活用型, 活用形, 原形, 読み, 発音]`
- **UniDic**: Detailed morphological features following the UniDic specification
- **ko-dic / CC-CEDICT / Jieba**: Dictionary-specific detail formats

## TokenDependency

The bunsetsu of a token and the bunsetsu it depends on. The token filter `japanese_dependency` puts it in the `dependency` of every token; see [Token Filter](../lindera-dependency/token_filter.md) for the filter, its model, and how a text is cut into sentences.

The distributed packages have the filter, from 7.1.0 on: the `dependency` feature is in the default build. They have no model. The filter takes the path of a model file: the one Lindera releases for IPADIC is `dependency.model` in `lindera-dependency-ipadic-<version>.zip`, on the page of each [release](https://github.com/lindera/lindera/releases), which `lindera dependency download ipadic` also installs ([Installation](../lindera-dependency/installation.md#the-model)). There is one for each of `unidic`, `unidic-cwj` and `unidic-csj` too, with the name of the dictionary in place of `ipadic`.

| Property | Type | Description |
| --- | --- | --- |
| `sentence` | `Integer` | The number of the sentence in the text, from 0 |
| `bunsetsu` | `Integer` | The number of the bunsetsu of the token in its sentence, from 0 |
| `head` | `Integer` or `nil` | The number of the bunsetsu that one depends on; `nil` for the last bunsetsu of a sentence |
| `role` | `String` | What the token is in its bunsetsu: `head` (the head word), `function` (the function word), `head_function` (both) or `other` |
| `score` | `Float` | The score of the decision that attached the bunsetsu to its head; 0 where nothing was decided |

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

`TokenDependency#to_h` (and `to_hash`) returns the five fields as a `Hash` keyed by Symbols, and `Token#to_h` has it under `:dependency` (`nil` without the filter).

`Lindera::TokenDependency.new(sentence, bunsetsu, head, role, score = 0.0)` makes one for a `Token` of a program. A `role` that is not one of the four raises `RuntimeError`.

## CharacterFilter

A character filter on its own. See [Filters on Their Own](./text_processing_pipeline.md#filters-on-their-own) for how the parts go together.

A filter does not change after it is made. One filter can be used for any number of texts, by several threads, and in several builders.

### `Lindera::CharacterFilter.new(kind, args = nil)`

Makes a filter from its name and its arguments, which are the ones [`append_character_filter`](#append_character_filterkind-args--nil) takes. A name that is not a character filter and arguments the filter cannot work with raise `RuntimeError`. A value in `args` that cannot be converted, such as a Symbol, raises `TypeError`.

### `apply(text)`

Applies the filter to a text and returns a `FilteredText`.

```ruby
normalize = Lindera::CharacterFilter.new('unicode_normalize', { 'kind' => 'nfkc' })
filtered = normalize.apply('㍿の本')
puts filtered.text
# 株式会社の本
puts filtered.correct_end_offset(12)
# 3
```

## FilteredText

What a character filter made of a text.

| Property | Type | Description |
| --- | --- | --- |
| `text` | `String` | The filtered text |

### `correct_start_offset(offset)` / `correct_end_offset(offset)`

Return where the start and the end of a token of the filtered text are in the text before the filter. The offsets are in bytes of UTF-8, as `byte_start` and `byte_end` of a `Token` are. An offset past the end is taken as the end. A negative offset raises `RangeError` (see [Integer arguments](../lindera-ruby.md#integer-arguments)).

In the example above, `株式会社` takes the bytes 0 to 12 of the filtered text and `㍿` the bytes 0 to 3 of the text before it, so the end 12 is corrected to 3.

The two methods differ where the filter deleted characters: a token starts after these and ends before them. See [The start and the end of a token](../concepts/filters_in_each_language.md#the-start-and-the-end-of-a-token).

## TokenFilter

A token filter on its own. Like a `CharacterFilter`, it does not change after it is made.

### `Lindera::TokenFilter.new(kind, args = nil)`

Makes a filter from its name and its arguments, which are the ones [`append_token_filter`](#append_token_filterkind-args--nil) takes. The errors are those of a `CharacterFilter`, and `RuntimeError` for a file that cannot be read, such as the `model` of `japanese_dependency`.

### `apply(tokens, dictionary)`

Applies the filter to the tokens of a text and returns the filtered tokens. The tokens given stay as they are.

```ruby
dictionary = Lindera.load_dictionary('embedded://ipadic')
stop_tags = Lindera::TokenFilter.new('japanese_stop_tags', { 'tags' => ['助詞,係助詞'] })

tokens = Lindera::Tokenizer.new(dictionary).tokenize('彼は本を読んだ。')
p stop_tags.apply(tokens, dictionary).map(&:surface)
# ["彼", "本", "を", "読ん", "だ", "。"]
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `tokens` | `Array<Lindera::Token>` | The tokens, of a tokenizer or made by the program, in the order of the text |
| `dictionary` | `Lindera::Dictionary` | The dictionary of the tokens. The filter reads its schema, which names the details of a token, and its name. It does not look a word up |

**Returns:** `Array<Lindera::Token>`

A token that ends before its start or has a `position_length` of 0 raises `RuntimeError`.

## Schema

`Lindera::Schema` holds an ordered list of field names and provides lookups between field name and index. The field names of the schemas of a dictionary are in the Hash that `Metadata#to_h` returns, as `dictionary_schema_fields` and `user_dictionary_schema_fields` (see [Dictionary Management](./dictionary_management.md)).

### Creating a Schema

#### `Lindera::Schema.new(fields)`

Creates a schema from an array of field names.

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

Returns the built-in default schema: 13 fields matching the IPADIC-style layout (`surface`, `left_context_id`, `right_context_id`, `cost`, `major_pos`, `pos_detail_1`, `pos_detail_2`, `pos_detail_3`, `conjugation_type`, `conjugation_form`, `base_form`, `reading`, `pronunciation`).

```ruby
schema = Lindera::Schema.create_default
```

### Schema Methods

| Method | Returns | Description |
| --- | --- | --- |
| `fields` | `Array<String>` | All field names, in order |
| `get_all_fields` | `Array<String>` | Same as `fields` |
| `field_count` | `Integer` | Total number of fields |
| `get_field_index(name)` | `Integer` or `nil` | Index of the field named `name` |
| `get_field_name(index)` | `String` or `nil` | Field name at `index` |
| `get_custom_fields` | `Array<String>` | Field names after the four fixed fields (`surface`, `left_context_id`, `right_context_id`, `cost`) |
| `get_field_by_name(name)` | `FieldDefinition` or `nil` | Full field definition for `name` |
| `validate_record(record)` | `nil` | Raises `ArgumentError` if `record` does not match the schema |
| `to_s` | `String` | e.g. `"Schema(fields=13)"` |
| `inspect` | `String` | Full field list |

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

`Lindera::FieldDefinition` describes a single field within a `Schema`. Instances are only obtained from `Schema#get_field_by_name` -- there is no public constructor (`Lindera::FieldDefinition.new` raises `TypeError`).

### FieldDefinition Properties

| Property | Type | Description |
| --- | --- | --- |
| `index` | `Integer` | Zero-based position of the field within the schema |
| `name` | `String` | Field name |
| `field_type` | `FieldType` | Field type |
| `description` | `String` or `nil` | Optional human-readable description |

```ruby
schema = Lindera::Schema.create_default
field = schema.get_field_by_name('surface')

field.index         # 0
field.name          # "surface"
field.field_type    # #<Lindera::FieldType: surface>
field.description    # nil (the default schema does not set descriptions)
```

## FieldType

`Lindera::FieldType` enumerates the category of a single field. Like `FieldDefinition`, instances are only obtained from a `Schema` (via `FieldDefinition#field_type`) -- there is no public constructor.

`to_s` returns one of the following, and `inspect` returns it in the form `#<Lindera::FieldType: surface>`:

- `"surface"` -- surface form (word text)
- `"left_context_id"` -- left context ID
- `"right_context_id"` -- right context ID
- `"cost"` -- word cost
- `"custom"` -- any other, dictionary-specific field

```ruby
field = Lindera::Schema.create_default.get_field_by_name('surface')
field.field_type.to_s  # "surface"
```

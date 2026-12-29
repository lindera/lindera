# Tokenizer API

## TokenizerBuilder

`Lindera\TokenizerBuilder` configures and constructs a `Tokenizer` instance using the builder pattern.

### Constructors

#### `new Lindera\TokenizerBuilder()`

Creates a new builder with default configuration, or with that of the file that the environment variable [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) names. A library should use [`fromConfig([])`](#linderatokenizerbuilderfromconfigconfig), which does not read the environment.

```php
<?php

$builder = new Lindera\TokenizerBuilder();
```

#### `Lindera\TokenizerBuilder::fromFile($file_path)`

Creates a new builder from a [configuration file](../lindera-analysis/configuration.md) in YAML or JSON. It is a static method: called on a builder, it returns a new one too, and leaves that builder as it is. The new builder is always a `Lindera\TokenizerBuilder`, also when the method is called on a class that extends it.

```php
<?php

$builder = Lindera\TokenizerBuilder::fromFile('config.json');
```

#### `Lindera\TokenizerBuilder::fromConfig($config)`

Creates a new builder from an associative array with what a [configuration file](../lindera-analysis/configuration.md) holds, without reading the environment. Each key can be left out: `[]` is a builder without settings. A value that is not an array throws a `TypeError`, and a list, or a `segmenter` that is not an associative array, a `ValueError`. The keys of the arrays `character_filters` and `token_filters` can have gaps, as after `array_filter`. `build()` reports a dictionary, a mode or a filter that is invalid. Other mistakes, such as a key that is misspelled, are warnings on standard error. See [Configuration in Code](../lindera-analysis/configuration.md#configuration-in-code) and [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

```php
<?php

$builder = Lindera\TokenizerBuilder::fromConfig([
    'segmenter' => ['mode' => 'normal', 'dictionary' => 'embedded://ipadic'],
    'token_filters' => [['kind' => 'lowercase']],
]);
```

### Configuration Methods

Each of these methods returns the builder, so the calls can be chained:

```php
<?php

$tokenizer = (new Lindera\TokenizerBuilder())
    ->setMode(Lindera\Mode::normal())
    ->setDictionary('embedded://ipadic')
    ->appendTokenFilter('lowercase')
    ->build();
```

#### `setMode($mode)`

Sets the tokenization mode, a [`Lindera\Mode`](#mode):

- `Lindera\Mode::normal()` -- Standard tokenization (default)
- `Lindera\Mode::decompose($penalty)` -- Decomposes compound words into smaller units, with a [`Lindera\Penalty`](#penalty) or, without one, the default penalty

`$mode` takes only a `Lindera\Mode`: a string such as `'normal'`, `null` or an object of another class throws a `TypeError`. To select a mode by its name, pass [`Lindera\Mode::fromStr($name)`](#creating-a-mode).

```php
<?php

$builder->setMode(Lindera\Mode::normal());
$builder->setMode(Lindera\Mode::decompose(new Lindera\Penalty(kanji_penalty_length_penalty: 0)));
```

#### `setDictionary($path)`

Sets the system dictionary: its path or URI, or a loaded `Lindera\Dictionary`. It takes the place of the one set before.

```php
<?php

// Use an embedded dictionary
$builder->setDictionary('embedded://ipadic');

// Use an external dictionary
$builder->setDictionary('/path/to/dictionary');

// Use a loaded dictionary
$builder->setDictionary(Lindera\Dictionary::load('/path/to/dictionary'));
```

#### `setUserDictionary($uri)`

Sets the user dictionary: its URI, or a loaded `Lindera\UserDictionary`. It takes the place of the one set before.

```php
<?php

$builder->setUserDictionary('/path/to/user_dictionary.csv');
```

#### `setKeepWhitespace($keep)`

Controls whether whitespace tokens appear in the output. Kept whitespace also stays in the lattice, so the other tokens can differ from those of the default output, which skips whitespace in the lattice as MeCab does. To keep whitespace in the lattice without outputting it, use [`setSkipWhitespace(false)`](#setskipwhitespaceskip) instead.

```php
<?php

$builder->setKeepWhitespace(true);
```

#### `setSkipWhitespace($skip)`

Sets whether whitespace is skipped in the lattice. `$skip` has the same meaning as `segmenter.skip_whitespace` in a [configuration file](../lindera-analysis/configuration.md):

- `true` -- Skips whitespace, so the words on either side of it connect directly, as MeCab does.
- `false` -- Keeps whitespace in the lattice as a node of its own (a whitespace dictionary entry or the `SPACE` unknown word), as before v7. Whitespace is still dropped from the output.
- `null` -- The default of the dictionary's `metadata.json`: skipping, except with SudachiDict. Use it to undo an earlier call.

A value set here overrides the dictionary's default and a `skip_whitespace` loaded with `fromFile`. It has no effect while whitespace tokens are kept (`setKeepWhitespace(true)`), because kept whitespace always stays in the lattice. The argument is required; a value of any other type throws `TypeError`.

With IPADIC, for example, `Google が 新しい` reads `が` as a particle (`助詞`) by default and as a conjunction (`接続詞`) with `setSkipWhitespace(false)`. See [Segmenter](../lindera/segmenter.md#whitespace-handling) for details.

```php
<?php

// Keep whitespace in the lattice, as before v7
$builder->setSkipWhitespace(false);
```

#### `setBreakCharacters($chars)`

Sets the break characters. `$chars` has the same meaning as `segmenter.break_characters` in a [configuration file](../lindera-analysis/configuration.md):

- A string -- Each of its characters is a break character: no unknown word crosses a boundary between a break character and another character, and in decompose mode no system-dictionary word does either. User-dictionary words and words made of break characters only stay.
- `''` -- No break characters, which gives MeCab's segmentation.
- `null` -- The default, `・`. Use it to undo an earlier call.

The argument is required. A value set here overrides a `break_characters` loaded with `fromFile`. A value of another type throws a `TypeError`.

With IPADIC, for example, `レノン・ジョン`, which is not in the dictionary, is `レノン`, `・` and `ジョン` by default and one unknown word with `setBreakCharacters('')`. See [Segmenter](../lindera/segmenter.md#break-characters) for details.

```php
// Split as MeCab does
$builder->setBreakCharacters('');
```

#### `setSpacePenalty($value)`

Sets the left-space penalty for Korean: a candidate that starts right after whitespace and whose part-of-speech tag normally attaches to the preceding word (particles, endings, ...) gets a cost added. `$value` has the same meaning as `segmenter.space_penalty` in a [configuration file](../lindera-analysis/configuration.md):

- `null` -- The default: the rules the dictionary ships in its `metadata.json`, if any (ko-dic ships mecab-ko-dic's rules; the other bundled dictionaries ship none). Use it to undo an earlier call.
- `false` -- Turns the penalty off.
- `true` -- Requires the dictionary's rules; `build()` throws a `ValueError` for a dictionary that ships none.
- An associative array, `['rules' => [['pos' => [...], 'cost' => n], ...]]` -- Applies these rules instead. A candidate whose first part-of-speech tag is listed in `pos` gets `cost` added; the first matching rule wins.

`rules` and each `pos` must be lists, with keys `0, 1, 2, ...` (apply `array_values()` after `array_filter()` or `array_unique()`), and `cost` must be an `int` in the 32-bit range; a float such as `6000.0` is rejected. Any other value throws a `ValueError`, including objects (a `stdClass`, or `json_decode()` without `true`) and `NAN` or `INF`.

```php
<?php

$builder->setDictionary('embedded://ko-dic');

// Turn the penalty off
$builder->setSpacePenalty(false);

// Apply explicit rules
$builder->setSpacePenalty([
    'rules' => [
        ['pos' => ['EC', 'EF', 'EP', 'ETM', 'ETN', 'VCP', 'XSA', 'XSN', 'XSV'], 'cost' => 3000],
        ['pos' => ['JC', 'JKB', 'JKC', 'JKG', 'JKO', 'JKQ', 'JKS', 'JKV', 'JX'], 'cost' => 6000],
    ],
]);

// Back to the dictionary's default
$builder->setSpacePenalty(null);
```

> [!NOTE]
> Since v6.1.0, ko-dic applies the left-space penalty by default, as mecab-ko does. For example, `검색 이 잘 된다` reads `이` as the interjection `IC`; without the penalty, as the subject particle `JKS`. Call `$builder->setSpacePenalty(false)` to turn it off; for a tokenizer created with [`new Lindera\Tokenizer(...)`](#new-linderatokenizerdictionary-mode-user_dictionary-space_penalty), pass `space_penalty: false`. Only a ko-dic built by Lindera 6.1.0 or later ships the rules; with a ko-dic from the v6.0.0 release the penalty stays off and `true` fails until the dictionary is rebuilt. See [Segmenter](../lindera/segmenter.md#left-space-penalty-korean) for details.

#### `appendCharacterFilter($kind, $args = null)`

Appends a character filter to the preprocessing pipeline: its name with its arguments, or a [`Lindera\CharacterFilter`](#characterfilter).

```php
<?php

$builder->appendCharacterFilter('unicode_normalize', ['kind' => 'nfkc']);

// The same filter as an object
$builder->appendCharacterFilter(new Lindera\CharacterFilter('unicode_normalize', ['kind' => 'nfkc']));
```

#### `appendTokenFilter($kind, $args = null)`

Appends a token filter to the postprocessing pipeline: its name with its arguments, or a [`Lindera\TokenFilter`](#tokenfilter). The `$args` parameter can be left out if the filter requires no arguments.

```php
<?php

$builder->appendTokenFilter('lowercase');

// The same filter as an object
$builder->appendTokenFilter(new Lindera\TokenFilter('lowercase'));
```

The filters run in the order they were appended, whichever way each was given. A filter given by its name is made by `build()`, which throws the error of a name that is no filter or of arguments the filter cannot work with; an object threw it when it was made. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration). `$args` next to an object throws a `ValueError`.

The arguments of `setSpacePenalty`, `appendCharacterFilter` and `appendTokenFilter` may nest arrays at most 128 levels deep. A deeper array throws a `ValueError`.

### Build

#### `build()`

Builds and returns a `Tokenizer` with the configured settings.

```php
<?php

$tokenizer = $builder->build();
```

## Tokenizer

`Lindera\Tokenizer` performs morphological analysis on text.

### Creating a Tokenizer

#### `new Lindera\Tokenizer($dictionary, $mode, $user_dictionary, $space_penalty)`

Creates a tokenizer directly from a loaded dictionary. `$mode`, `$user_dictionary` and `$space_penalty` are optional and default to `null`.

`$mode` takes a [`Lindera\Mode`](#mode), as [`setMode()`](#setmodemode) does; `null` means normal mode. A value of another type, such as the string `'normal'`, throws a `TypeError`.

`$space_penalty` takes the same values as [`setSpacePenalty()`](#setspacepenaltyvalue). `null` uses the left-space penalty rules the dictionary ships (ko-dic ships them); pass `false` to turn the penalty off. Pass it by name to skip the other optional arguments. An invalid setting throws a `ValueError`, as `setSpacePenalty()` and `build()` do.

```php
<?php

$dictionary = Lindera\Dictionary::load('embedded://ipadic');
$tokenizer = new Lindera\Tokenizer($dictionary, Lindera\Mode::normal());

// ko-dic without the left-space penalty
$koTokenizer = new Lindera\Tokenizer(Lindera\Dictionary::load('embedded://ko-dic'), space_penalty: false);
```

With a user dictionary:

```php
<?php

$dictionary = Lindera\Dictionary::load('embedded://ipadic');
$userDict = Lindera\Dictionary::loadUserFor('/path/to/user_dictionary.csv', $dictionary);
$tokenizer = new Lindera\Tokenizer($dictionary, Lindera\Mode::normal(), $userDict);
```

### Tokenizer Methods

#### `tokenize($text)`

Tokenizes the input text and returns an array of `Token` objects.

```php
<?php

$tokens = $tokenizer->tokenize('形態素解析');
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `$text` | `string` | Text to tokenize |

**Returns:** `array<Token>`

#### `tokenizeSurfaces($text)`

Tokenizes the input text and returns only the token surfaces, as an array of strings. This is the fast path for wakati-style use: no `Token` objects are created and no morphological details are loaded, so it is significantly faster than `tokenize` when only the surface strings are needed. The result equals `array_map(fn ($t) => $t->surface, $tokenizer->tokenize($text))`.

```php
<?php

$surfaces = $tokenizer->tokenizeSurfaces('形態素解析');
// ["形態素", "解析"]
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `$text` | `string` | Text to tokenize |

**Returns:** `array<string>`

#### `tokenizeNbest($text, $n, $unique, $cost_threshold)`

Returns the N-best tokenization results as an array of `NbestResult` objects.

```php
<?php

$results = $tokenizer->tokenizeNbest('すもももももももものうち', 3);
foreach ($results as $result) {
    echo "Cost: {$result->cost}\n";
    foreach ($result->tokens as $token) {
        echo "  {$token->surface}\n";
    }
}
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `$text` | `string` | Text to tokenize |
| `$n` | `int` | Number of results to return, 0 or more |
| `$unique` | `bool\|null` | Deduplicate results (default: `false`) |
| `$cost_threshold` | `int\|null` | Maximum cost difference from the best path (default: `null`) |

**Returns:** `array<NbestResult>`

#### `tokenizeBatch($texts, $max_threads)`

Tokenizes every text of an array, each as `tokenize` does, on up to `$max_threads` threads, and returns their tokens in the order of the texts. The results are the same for every number of threads. The call waits until every text is tokenized, while the tokenization runs on several threads.

```php
<?php

$batch = $tokenizer->tokenizeBatch(['形態素解析', 'すもももももももものうち']);
foreach ($batch as $tokens) {
    echo implode(' ', array_map(fn($token) => $token->surface, $tokens)), "\n";
}
```

Every text is tokenized as a call of its own: an array of the lines of a document gives the tokens of each line, not those of the whole document as one text. A short array runs on one thread (a thread needs at least 16 KiB of input), and every thread holds its own copy of the user dictionary, if any. A batch whose results are large, such as the tokens of several megabytes of text, can run faster on fewer threads than the default: when many threads make the memory of the tokens at once, much of the time goes to the kernel.

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `$texts` | `array<string>` | Texts to tokenize |
| `$max_threads` | `int\|null` | The most threads, 1 or more (default: `null`, the number of CPUs); a value below 1 throws `ValueError` |

**Returns:** `array<array<Token>>`

#### `tokenizeSurfacesBatch($texts, $max_threads)`

Tokenizes every text of an array as `tokenizeSurfaces` does, on up to `$max_threads` threads, as `tokenizeBatch` does.

**Parameters:** as `tokenizeBatch`.

**Returns:** `array<array<string>>`

#### `tokenizeNbestBatch($texts, $n, $unique, $cost_threshold, $max_threads)`

Tokenizes every text of an array as `tokenizeNbest` does, on up to `$max_threads` threads, as `tokenizeBatch` does. `$n`, `$unique` and `$cost_threshold` apply to each text.

**Parameters:** `$texts` and `$max_threads` as `tokenizeBatch`; `$n`, `$unique` and `$cost_threshold` as `tokenizeNbest`.

**Returns:** `array<array<NbestResult>>`

## NbestResult

`Lindera\NbestResult` represents a single N-best tokenization result.

### NbestResult Properties

| Property | Type | Description |
| --- | --- | --- |
| `$tokens` | `array<Token>` | The tokens in this result |
| `$cost` | `int` | The total cost of this segmentation |

## Token

`Lindera\Token` represents a single morphological token.

### Creating a Token

#### `new Lindera\Token($surface, $byte_start, $byte_end, $position, $position_length = null, $word_id = null, $is_unknown = null, $details = null, $dependency = null)`

A tokenizer makes the tokens. A program can make its own to apply a [`TokenFilter`](#tokenfilter) to them. The arguments are the properties below. Left out or `null`, `$position_length` is 1, `$word_id` 0, `$is_unknown` `false` and `$details` an empty array.

```php
$token = new Lindera\Token('東京', 0, 6, 0, details: ['名詞', '固有名詞', '地域', '一般']);
```

### Token Properties

| Property | Type | Description |
| --- | --- | --- |
| `$surface` | `string` | Surface form of the token |
| `$byte_start` | `int` | Start byte position in the original text |
| `$byte_end` | `int` | End byte position in the original text |
| `$position` | `int` | Token position index |
| `$position_length` | `int` | Number of positions the token spans: 1, or more for a token that a token filter made of several |
| `$word_id` | `int` | Dictionary word ID |
| `$is_unknown` | `bool` | `true` if the word is not in the dictionary |
| `$details` | `array<string>` | Morphological details (part of speech, reading, etc.) |
| `$dependency` | `Lindera\TokenDependency` or `null` | The bunsetsu of the token and its head; `null` unless the token filter `japanese_dependency` ran |

### Token Methods

#### `getDetail($index)`

Returns the detail string at the specified index, or `null` if the token has no detail there. A negative index throws a `ValueError`.

```php
<?php

$token = $tokenizer->tokenize('東京')[0];
$pos = $token->getDetail(0);        // e.g., "名詞"
$subpos = $token->getDetail(1);     // e.g., "固有名詞"
$reading = $token->getDetail(7);    // e.g., "トウキョウ"
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `$index` | `int` | Zero-based index into the details array |

**Returns:** `string|null`

#### `toArray()`

Returns the token as an associative array, keeping each field's natural PHP
type, so it serializes without a custom encoder.

```php
<?php

$data = $tokenizer->tokenize('東京')[0]->toArray();
// ['surface' => '東京', 'byte_start' => 0, 'byte_end' => 6, 'position' => 0,
//  'position_length' => 1, 'word_id' => 12345, 'is_unknown' => false,
//  'details' => [...], 'dependency' => null]

echo json_encode(array_map(fn($t) => $t->toArray(), $tokens));
```

**Returns:** `array` with the keys `surface`, `byte_start`, `byte_end`,
`position`, `position_length`, `word_id`, `is_unknown`, `details`, and
`dependency`.

> [!NOTE]
> `Lindera\Token` does not implement `JsonSerializable`, so passing a token
> object straight to `json_encode` does not produce these fields -- call
> `toArray()` first. The extension is built with ext-php-rs, whose
> `#[php_class]` cannot declare implemented interfaces yet (upstream
> [ext-php-rs#326](https://github.com/davidcole1340/ext-php-rs/issues/326)).

The structure of `details` depends on the dictionary:

- **IPADIC**: `[品詞, 品詞細分類1, 品詞細分類2, 品詞細分類3, 活用型, 活用形, 原形, 読み, 発音]`
- **UniDic**: Detailed morphological features following the UniDic specification
- **ko-dic / CC-CEDICT / Jieba**: Dictionary-specific detail formats

## TokenDependency

The bunsetsu of a token and the bunsetsu it depends on. The token filter `japanese_dependency` puts it in the `$dependency` of every token; see [Token Filter](../lindera-dependency/token_filter.md) for the filter, its model, and how a text is cut into sentences.

The distributed packages have the filter, from 7.1.0 on: the `dependency` feature is in the default build. They have no model. The filter takes the path of a model file: the one Lindera releases for IPADIC is `dependency.model` in `lindera-dependency-ipadic-<version>.zip`, on the page of each [release](https://github.com/lindera/lindera/releases), which `lindera dependency download ipadic` also installs ([Installation](../lindera-dependency/installation.md#the-model)). There is one for each of `unidic`, `unidic-cwj` and `unidic-csj` too, with the name of the dictionary in place of `ipadic`.

| Property | Type | Description |
| --- | --- | --- |
| `$sentence` | `int` | The number of the sentence in the text, from 0 |
| `$bunsetsu` | `int` | The number of the bunsetsu of the token in its sentence, from 0 |
| `$head` | `int` or `null` | The number of the bunsetsu that one depends on; `null` for the last bunsetsu of a sentence |
| `$role` | `string` | What the token is in its bunsetsu: `head` (the head word), `function` (the function word), `head_function` (both) or `other` |
| `$score` | `float` | The score of the decision that attached the bunsetsu to its head; 0 where nothing was decided |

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

`TokenDependency::toArray()` returns the five fields as an array, and `Token::toArray()` has it under the key `dependency` (`null` without the filter).

`new Lindera\TokenDependency($sentence, $bunsetsu, $head, $role, $score = null)` makes one for a `Token` of a program; without a `$score`, it is 0. A `$role` that is not one of the four throws a `ValueError`.

## CharacterFilter

A character filter on its own. See [Filters on Their Own](./text_processing_pipeline.md#filters-on-their-own) for how the parts go together.

A filter does not change after it is made. One filter can be used for any number of texts and in several builders.

### `new Lindera\CharacterFilter($kind, $args = null)`

Makes a filter from its name and its arguments, which are the ones [`appendCharacterFilter`](#appendcharacterfilterkind-args--null) takes. A name that is not a character filter and arguments the filter cannot work with throw a `ValueError`, and so do arrays nested more than 128 levels deep. A value in `$args` that is not `null`, a `bool`, an `int`, a finite `float`, a `string` or an array of these throws a `TypeError`.

### `CharacterFilter::apply($text)`

Applies the filter to a text and returns a `FilteredText`.

```php
$normalize = new Lindera\CharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
$filtered = $normalize->apply('㍿の本');
echo $filtered->text, "\n";
// 株式会社の本
echo $filtered->correctEndOffset(12), "\n";
// 3
```

## FilteredText

What a character filter made of a text.

| Property | Type | Description |
| --- | --- | --- |
| `$text` | `string` | The filtered text |

### `correctStartOffset($offset)` / `correctEndOffset($offset)`

Return where the start and the end of a token of the filtered text are in the text before the filter. The offsets are in bytes of UTF-8, as `$byte_start` and `$byte_end` of a `Token` are. An offset past the end is taken as the end. A negative offset throws a `ValueError`.

In the example above, `株式会社` takes the bytes 0 to 12 of the filtered text and `㍿` the bytes 0 to 3 of the text before it, so the end 12 is corrected to 3.

The two methods differ where the filter deleted characters: a token starts after these and ends before them. See [The start and the end of a token](../concepts/filters_in_each_language.md#the-start-and-the-end-of-a-token).

## TokenFilter

A token filter on its own. Like a `CharacterFilter`, it does not change after it is made.

### `new Lindera\TokenFilter($kind, $args = null)`

Makes a filter from its name and its arguments, which are the ones [`appendTokenFilter`](#appendtokenfilterkind-args--null) takes. The errors are those of a `CharacterFilter`, and a `ValueError` for a file that cannot be read, such as the `model` of `japanese_dependency`.

### `TokenFilter::apply($tokens, $dictionary)`

Applies the filter to the tokens of a text and returns the filtered tokens. The tokens given stay as they are.

```php
$dictionary = Lindera\Dictionary::load('embedded://ipadic');
$stopTags = new Lindera\TokenFilter('japanese_stop_tags', ['tags' => ['助詞,係助詞']]);

$tokens = (new Lindera\Tokenizer($dictionary))->tokenize('彼は本を読んだ。');
$tokens = $stopTags->apply($tokens, $dictionary);
echo implode(' ', array_map(fn($token) => $token->surface, $tokens)), "\n";
// 彼 本 を 読ん だ 。
```

**Parameters:**

| Name | Type | Description |
| --- | --- | --- |
| `$tokens` | `array<Lindera\Token>` | The tokens, of a tokenizer or made by the program, in the order of the text. The keys of the array are not read |
| `$dictionary` | `Lindera\Dictionary` | The dictionary of the tokens. The filter reads its schema, which names the details of a token, and its name. It does not look a word up |

**Returns:** `array<Lindera\Token>`

A token that ends before its start or has a `$position_length` of 0 throws a `ValueError`. An element that is not a `Lindera\Token` throws a `TypeError`.

## Mode

`Lindera\Mode` is the tokenization mode: normal, or decompose with a [`Lindera\Penalty`](#penalty). It is the counterpart of the Rust [`lindera::mode::Mode`](../lindera/segmenter.md#tokenization-modes), and [`setMode()`](#setmodemode) and the [`Tokenizer` constructor](#new-linderatokenizerdictionary-mode-user_dictionary-space_penalty) take it.

### Creating a Mode

`Lindera\Mode` has no public constructor: `new Lindera\Mode()` throws an `Exception` (`You cannot instantiate this class from PHP.`). Create a mode with a static factory:

- `Lindera\Mode::normal()` -- Normal mode.
- `Lindera\Mode::decompose($penalty)` -- Decompose mode with `$penalty`, a [`Lindera\Penalty`](#penalty). `null` (the default) uses the default penalty; a value of another type throws a `TypeError`.
- `Lindera\Mode::fromStr($name)` -- The mode named `$name`: `'normal'`, or `'decompose'` with the default penalty. The name is case sensitive, as the Rust `Mode` parses it: any other name, such as `'Normal'`, throws a `ValueError`.

```php
<?php

$normal = Lindera\Mode::normal();
$decompose = Lindera\Mode::decompose();  // the default penalty
$custom = Lindera\Mode::decompose(new Lindera\Penalty(kanji_penalty_length_penalty: 0));
$parsed = Lindera\Mode::fromStr('decompose');  // the default penalty

try {
    Lindera\Mode::fromStr('Normal');
} catch (ValueError $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
    // ValueError: LinderaError(kind=Mode, source=Invalid mode: Normal)
}
```

### Mode Properties

| Property | Type | Description |
| --- | --- | --- |
| `$name` | `string` | The mode name (`"normal"` or `"decompose"`) |
| `$penalty` | `Penalty\|null` | The penalty of decompose mode; `null` for normal mode |

A mode cannot be changed: assigning a property throws an `Exception`. `$penalty` returns a new copy each time it is read, so it is `==` to the `Lindera\Penalty` passed to `decompose()` but not `===`.

### Mode Methods

| Method | Return Type | Description |
| --- | --- | --- |
| `isNormal()` | `bool` | `true` if the mode is normal |
| `isDecompose()` | `bool` | `true` if the mode is decompose |
| `__toString()` | `string` | The mode name, as `$name` |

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

### Comparing Modes

`==` compares the name and the penalty, as `==` of the Rust `Mode` does; `===` holds only for the same object. Because a mode converts to its name, `==` with a string compares the name alone: a decompose mode with any penalty is `==` to `'decompose'`. An object of another class is never `==` to a mode.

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

`Lindera\Penalty` configures how aggressively `decompose` mode splits compound words, based on character type and length thresholds.

```php
<?php

// All parameters are optional and default to the values used by decompose mode
$penalty = new Lindera\Penalty(
    kanji_penalty_length_threshold: 2,
    kanji_penalty_length_penalty: 3000,
    other_penalty_length_threshold: 7,
    other_penalty_length_penalty: 1700,
);
```

### Penalty Properties

| Property | Type | Default | Description |
| --- | --- | --- | --- |
| `$kanji_penalty_length_threshold` | `int` | `2` | Length threshold for kanji sequences |
| `$kanji_penalty_length_penalty` | `int` | `3000` | Penalty applied to kanji sequences exceeding the threshold |
| `$other_penalty_length_threshold` | `int` | `7` | Length threshold for other character sequences |
| `$other_penalty_length_penalty` | `int` | `1700` | Penalty applied to other character sequences exceeding the threshold |

### Using a Penalty

Pass a `Penalty` to [`Lindera\Mode::decompose()`](#creating-a-mode), and the mode to [`setMode()`](#setmodemode) or to the [`Tokenizer` constructor](#new-linderatokenizerdictionary-mode-user_dictionary-space_penalty). Without length penalties, decompose mode keeps long words whole:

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

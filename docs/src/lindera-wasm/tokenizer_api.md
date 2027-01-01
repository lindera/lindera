# Tokenizer API

This page documents the JavaScript/TypeScript API exposed by lindera-wasm.

## TokenizerBuilder

Builder class for creating a configured `Tokenizer` instance.

### Constructor

```javascript
const builder = new TokenizerBuilder();
```

Creates a new builder with default settings.

#### `TokenizerBuilder.fromConfig(config)`

Creates a new builder from an object with what a [configuration file](../lindera-analysis/configuration.md) holds.

- **Parameters**: `config` (object) -- The configuration, with the keys `segmenter`, `character_filters` and `token_filters`. Each can be left out: `{}` is a builder without settings
- **Returns**: `TokenizerBuilder`

```javascript
const builder = TokenizerBuilder.fromConfig({
  segmenter: { mode: "normal", dictionary: "embedded://ipadic" },
  token_filters: [{ kind: "lowercase" }],
});
```

A `config` or a `segmenter` that is not an object throws. `build()` reports a dictionary, a mode or a filter that is invalid. Other mistakes, such as a key that is misspelled, are warnings on the console (`console.warn`). See [Configuration in Code](../lindera-analysis/configuration.md#configuration-in-code) and [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

What is bytes or an object in WebAssembly is set on the builder afterwards: a loaded dictionary with `setDictionary()`, a user dictionary with `setUserDictionary()`, and the filter `japanese_dependency` with the bytes of its model with `appendTokenFilter()`. A filter that is appended runs after those of the configuration.

### Methods

Every setter returns a builder handle that shares the same configuration, so
the calls can be chained (`builder.setMode(Mode.normal()).setDictionary(...)`) or
made one statement at a time. The returned handle is a new object, but it
configures the same underlying builder.

#### `setMode(mode)`

Sets the tokenization mode. A builder that is not given one uses normal mode.

- **Parameters**: `mode` (Mode) -- The [`Mode`](#mode): `Mode.normal()`, or `Mode.decompose()` with the [`Penalty`](#penalty) of decompose mode. The `Mode` stays usable, so the same one can be passed again.
- **Returns**: `TokenizerBuilder`

A value that is not a `Mode`, such as a mode name, throws `Error("expected instance of Mode")`. To select a mode by its name, create it with [`Mode.fromStr()`](#mode).

```javascript
builder.setMode(Mode.normal());
builder.setMode(Mode.decompose(new Penalty(undefined, 0)));
builder.setMode(Mode.fromStr("decompose"));
```

#### `setDictionary(uri)`

Sets the dictionary to use for tokenization: its URI, or a loaded `Dictionary`. It takes the place of the one set before.

- **Parameters**: `uri` (string | Dictionary) -- Dictionary URI (e.g., `"embedded://ipadic"`), or a dictionary object as [`setDictionaryInstance()`](#setdictionaryinstancedictionary) takes it
- **Returns**: `TokenizerBuilder`

```javascript
builder.setDictionary("embedded://ipadic");

// A loaded dictionary
builder.setDictionary(loadDictionary("embedded://ipadic"));
```

#### `setDictionaryInstance(dictionary)`

Sets a pre-loaded dictionary instance for tokenization.
Use this when the dictionary has been loaded from bytes (e.g., via [`loadDictionaryFromBytes()`](#loaddictionaryfrombytesfiles)) instead of from a URI.
It replaces a dictionary set with `setDictionary()`: whichever of the two is called last sets the dictionary. Every other setting of the builder (the mode, `setUserDictionaryInstance()`, `setKeepWhitespace()`, `setSkipWhitespace()`, `setSpacePenalty()` and the appended filters) applies to it as to a dictionary set by URI.

- **Parameters**: `dictionary` (Dictionary) -- A loaded dictionary object. It stays usable, so the same one can be passed to several tokenizers and builders.
- **Returns**: `TokenizerBuilder`

```javascript
import { loadDictionaryFromBytes } from 'lindera-wasm';
import { loadDictionaryFiles } from 'lindera-wasm/opfs';

const files = await loadDictionaryFiles("ipadic");
const dictionary = loadDictionaryFromBytes(files);

builder.setDictionaryInstance(dictionary);
```

#### `setUserDictionaryInstance(userDictionary)`

Sets a pre-loaded user dictionary instance. Load one from bytes with `loadUserDictionaryFromBytesFor()` or `loadUserDictionaryFromBytes()` (CSV) or `loadUserDictionaryBinFromBytes()` (prebuilt `.bin`); URI-based user dictionaries are not available on WebAssembly. The user dictionary applies to a dictionary set with either `setDictionary()` or `setDictionaryInstance()`.

- **Parameters**: `userDictionary` (UserDictionary) -- A loaded user dictionary object. It stays usable, so the same one can be passed to several tokenizers and builders.
- **Returns**: `TokenizerBuilder`

#### `setUserDictionary(userDictionary)`

The same as `setUserDictionaryInstance()`, by the name the method has in the other bindings. Those take a URI too. Here a string throws an error that names the functions which load a user dictionary.

- **Parameters**: `userDictionary` (UserDictionary) -- As `setUserDictionaryInstance()`
- **Returns**: `TokenizerBuilder`

#### `setKeepWhitespace(keep)`

Sets whether whitespace tokens are preserved in the output. Kept whitespace also stays in the lattice, so the other tokens can differ from those of the default output, which skips whitespace in the lattice as MeCab does. To keep whitespace in the lattice without outputting it, use [`setSkipWhitespace(false)`](#setskipwhitespaceskip) instead.

- **Parameters**: `keep` (boolean) -- `true` to keep whitespace tokens
- **Returns**: `TokenizerBuilder`

```javascript
builder.setKeepWhitespace(true);
```

#### `setSkipWhitespace(skip)`

Sets whether whitespace is skipped in the lattice, with the same meaning as `segmenter.skip_whitespace` in a [configuration file](../lindera-analysis/configuration.md). `true` skips whitespace, so the words on either side of it connect directly, as MeCab does. `false` keeps whitespace in the lattice as a node of its own (a whitespace dictionary entry or the `SPACE` unknown word), as before v7; whitespace is still dropped from the output. `null` or `undefined` goes back to the default of the dictionary's `metadata.json`: skipping, except with SudachiDict.

A value set here overrides the dictionary's default, for a dictionary set with `setDictionary()` or `setDictionaryInstance()`. It has no effect while whitespace tokens are kept (`setKeepWhitespace(true)`), because kept whitespace always stays in the lattice. With IPADIC, for example, `Google が 新しい` reads `が` as a particle (`助詞`) by default and as a conjunction (`接続詞`) with `setSkipWhitespace(false)`. See [Segmenter](../lindera/segmenter.md#whitespace-handling) for details.

- **Parameters**: `skip` (boolean | null | undefined) -- The setting; `null` or `undefined` for the dictionary's default. The argument is required in the TypeScript declaration. Other values count by JavaScript truthiness.
- **Returns**: `TokenizerBuilder`

```javascript
// Keep whitespace in the lattice, as before v7
builder.setSkipWhitespace(false);
```

#### `setBreakCharacters(chars)`

Sets the break characters. `chars` has the same meaning as `segmenter.break_characters` in a [configuration file](../lindera-analysis/configuration.md):

- A string -- Each of its characters is a break character: no unknown word crosses a boundary between a break character and another character, and in decompose mode no system-dictionary word does either. User-dictionary words and words made of break characters only stay.
- `""` -- No break characters, which gives MeCab's segmentation.
- `null` or `undefined` -- The default, `・`. Use it to undo an earlier call.

The argument is required. It applies both to a dictionary set with `setDictionary()` and to one set with `setDictionaryInstance()`. Any other value throws.

With IPADIC, for example, `レノン・ジョン`, which is not in the dictionary, is `レノン`, `・` and `ジョン` by default and one unknown word with `setBreakCharacters("")`. See [Segmenter](../lindera/segmenter.md#break-characters) for details.

```javascript
// Split as MeCab does
builder.setBreakCharacters("");
```

#### `setSpacePenalty(value)`

Sets the left-space penalty for Korean: a candidate that starts right after whitespace and whose part-of-speech tag normally attaches to the preceding word (particles, endings, ...) gets a cost added.

- **Parameters**: `value` (boolean | object | null | undefined) -- The setting, with the same meaning as `segmenter.space_penalty` in a [configuration file](../lindera-analysis/configuration.md)
- **Returns**: `TokenizerBuilder`

`value` takes one of these forms; any other value throws an error string:

- `null` or `undefined` -- The default: the rules the dictionary ships in its `metadata.json`, if any (ko-dic ships mecab-ko-dic's rules; the other bundled dictionaries ship none). Use it to undo an earlier call.
- `false` -- Turns the penalty off.
- `true` -- Requires the dictionary's rules; `build()` throws for a dictionary that ships none.
- An object of the form `{ rules: [{ pos: [...], cost: n }, ...] }` -- Applies these rules instead. A candidate whose first part-of-speech tag is listed in `pos` gets `cost` added; the first matching rule wins.

The setting applies both to a dictionary set with `setDictionary()` and to one set with `setDictionaryInstance()`, such as a ko-dic loaded from OPFS with `loadDictionaryFromBytes()`. The dictionary object itself is not changed. The `Tokenizer` constructor takes the same setting as its `spacePenalty` argument.

```javascript
// Turn the penalty off
builder.setSpacePenalty(false);

// Explicit rules
builder.setSpacePenalty({
    rules: [
        { pos: ["EC", "EF", "EP", "ETM", "ETN", "VCP", "XSA", "XSN", "XSV"], cost: 3000 },
        { pos: ["JC", "JKB", "JKC", "JKG", "JKO", "JKQ", "JKS", "JKV", "JX"], cost: 6000 },
    ],
});
```

> [!NOTE]
> Since v6.1.0, ko-dic applies the left-space penalty by default, as mecab-ko does. For example, `검색 이 잘 된다` reads `이` as the interjection `IC`; without the penalty, as the subject particle `JKS`. Call `builder.setSpacePenalty(false)` to turn it off. Only a ko-dic built by Lindera 6.1.0 or later ships the rules; with a ko-dic from the v6.0.0 release the penalty stays off and `true` fails until the dictionary is rebuilt. See [Segmenter](../lindera/segmenter.md#left-space-penalty-korean) for details.

#### `appendCharacterFilter(kind, args?)`

Appends a character filter to the preprocessing pipeline: its name with its arguments, or a [`CharacterFilter`](#characterfilter).

- **Parameters**:
  - `kind` (string | CharacterFilter) -- Filter name (e.g., `"unicode_normalize"`, `"japanese_iteration_mark"`), or a filter object, which stays usable
  - `args` (object, optional) -- Filter configuration, only with a name
- **Returns**: `TokenizerBuilder`

```javascript
builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });

// The same filter as an object
builder.appendCharacterFilter(new CharacterFilter("unicode_normalize", { kind: "nfkc" }));
```

#### `appendTokenFilter(kind, args?)`

Appends a token filter to the postprocessing pipeline: its name with its arguments, or a [`TokenFilter`](#tokenfilter).

- **Parameters**:
  - `kind` (string | TokenFilter) -- Filter name (e.g., `"japanese_stop_tags"`, `"lowercase"`), or a filter object, which stays usable
  - `args` (object, optional) -- Filter configuration, only with a name
- **Returns**: `TokenizerBuilder`

```javascript
builder.appendTokenFilter("japanese_stop_tags", {
    tags: ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"]
});

// A filter as an object
builder.appendTokenFilter(new TokenFilter("lowercase"));
```

The filters run in the order they were appended, whichever way each was given. A filter given by its name is made by `build()`, which throws the error of a name that is no filter or of arguments the filter cannot work with; an object threw it when it was made. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration). `args` next to an object throws an error string.

The arguments of `setSpacePenalty`, `appendCharacterFilter` and `appendTokenFilter` may nest arrays, objects and `Map`s at most 128 levels deep. A deeper value, or one that contains itself, throws an error string.

#### `build()`

Builds and returns a configured `Tokenizer` instance. Every setting applies
whether the dictionary was set with `setDictionary()` or with
`setDictionaryInstance()`. The builder remains usable afterwards, so
multiple tokenizers can be built from the same configuration.

- **Returns**: `Tokenizer`

```javascript
const tokenizer = builder.build();
```

## Tokenizer

The main tokenizer class. Can be created via `TokenizerBuilder.build()` or directly via the constructor.

### Tokenizer Constructor

```javascript
const tokenizer = new Tokenizer(dictionary, mode, userDictionary, spacePenalty);
```

- **Parameters**:
  - `dictionary` (Dictionary) -- A loaded dictionary object. It stays usable, so the same one can be passed to several tokenizers and builders.
  - `mode` (Mode, optional) -- The [`Mode`](#mode), as [`setMode()`](#setmodemode) takes it. `null` or `undefined` (the default) is normal mode. The `Mode` stays usable, so the same one can be passed to several tokenizers and builders. A value that is not a `Mode` throws `Error("expected instance of Mode")`.
  - `userDictionary` (UserDictionary, optional) -- A loaded user dictionary, or `null` or `undefined` (the default) for none. It stays usable, as `dictionary` does. A value that is not a `UserDictionary` throws `Error("expected instance of UserDictionary")`.
  - `spacePenalty` (boolean | object, optional) -- The left-space penalty, in the forms [`setSpacePenalty()`](#setspacepenaltyvalue) accepts. `null` or `undefined` (the default) uses the rules the dictionary ships. An invalid setting throws an error string, as `setSpacePenalty()` and `build()` do.

### Tokenizer Methods

#### `tokenize(text)`

Tokenizes the input text.

- **Parameters**: `text` (string) -- Text to tokenize
- **Returns**: `Token[]` -- Array of token objects

```javascript
const tokens = tokenizer.tokenize("関西国際空港");
```

#### `tokenizeSurfaces(text)`

Tokenizes the input text and returns only the token surfaces. This is the fast path for wakati-style use: no token objects are created and no morphological details are loaded, so it is significantly faster than `tokenize` when only the surface strings are needed. The result equals `tokenizer.tokenize(text).map((t) => t.surface)`. (Unrelated to Web Workers.)

- **Parameters**: `text` (string) -- Text to tokenize
- **Returns**: `string[]` -- Array of surface strings

```javascript
const surfaces = tokenizer.tokenizeSurfaces("関西国際空港");
// ["関西国際空港"]
```

#### `tokenizeNbest(text, n, unique?, costThreshold?)`

Returns N-best tokenization results ordered by total path cost.

- **Parameters**:
  - `text` (string) -- Text to tokenize
  - `n` (number) -- Number of results to return, an integer of 0 or more
  - `unique` (boolean, optional) -- Deduplicate results with identical segmentation (default: `false`)
  - `costThreshold` (bigint, optional) -- Only return paths within `bestCost + threshold`; it must fit in 64 bits
- **Returns**: Array of `{ tokens: Token[], cost: number }`

```javascript
const results = tokenizer.tokenizeNbest("すもももももももものうち", 3);

// With a cost threshold -- note that it must be passed as a bigint literal
const resultsWithThreshold = tokenizer.tokenizeNbest("すもももももももものうち", 3, false, 100n);
```

#### `tokenizeBatch(texts, maxThreads?)`

Tokenizes every text of an array, each as `tokenize` does, and returns their tokens in the order of the texts. WASM has no threads: the texts are tokenized one after the other on the calling thread. `maxThreads` is checked and otherwise ignored, so that code written for the other bindings, which run a batch on several threads, runs unchanged; the batch saves crossing into WASM once per text. For the same reason, there are no `Promise` versions such as the Node.js binding's `tokenizeBatchAsync`: here the batch would still run on the JavaScript thread.

- **Parameters**:
  - `texts` (string[]) -- Texts to tokenize
  - `maxThreads` (number, optional) -- An integer of 1 or more; any other number throws
- **Returns**: Array of `Token[]`, one per text

```javascript
const batch = tokenizer.tokenizeBatch(["形態素解析", "すもももももももものうち"]);
```

#### `tokenizeSurfacesBatch(texts, maxThreads?)`

Tokenizes every text of an array as `tokenizeSurfaces` does, as `tokenizeBatch` does.

- **Parameters**: as `tokenizeBatch`
- **Returns**: Array of `string[]`, one per text

#### `tokenizeNbestBatch(texts, n, unique?, costThreshold?, maxThreads?)`

Tokenizes every text of an array as `tokenizeNbest` does, as `tokenizeBatch` does. `n`, `unique` and `costThreshold` apply to each text.

- **Parameters**: `texts` and `maxThreads` as `tokenizeBatch`; `n`, `unique` and `costThreshold` as `tokenizeNbest`
- **Returns**: Array of the N-best results of each text, each an array of `{ tokens: Token[], cost: number }`

## Token

A single token produced by the tokenizer, as a plain JavaScript object.

### Properties

| Property | Type | Description |
| --- | --- | --- |
| `surface` | `string` | Surface form of the token |
| `byteStart` | `number` | Start byte offset in the original text |
| `byteEnd` | `number` | End byte offset in the original text |
| `position` | `number` | Position index of the token |
| `positionLength` | `number` | Number of positions the token spans: 1, or more for a token that a token filter made of several or kept beside its parts |
| `wordId` | `number` | Word ID in the dictionary |
| `isUnknown` | `boolean` | Whether the token is an unknown word |
| `details` | `string[]` | Morphological detail fields |
| `dependency` | `object` (optional) | The bunsetsu of the token and its head; the property is there only when the token filter `japanese_dependency` ran |

> [!NOTE]
> Tokens are plain objects, not `wasm_bindgen` class instances. A class instance keeps its data on the Rust heap until the JavaScript side drops it, so a synchronous loop that tokenizes without yielding accumulates memory; nothing is allocated on the Rust side for a plain object, and the result passes through `JSON.stringify`, `structuredClone`, and worker transfer without conversion. Field names are camelCase, matching the `lindera-nodejs` binding.

### Reading Details

Index `details` directly. Out-of-range indexes yield `undefined`.

```javascript
const pos = token.details[0];     // e.g., "名詞"
const reading = token.details[7]; // e.g., "トウキョウ"
```

### Serializing a Token

A token is already a plain object, so it serializes as-is.

```javascript
console.log(JSON.stringify(token, null, 2));
```

## TokenDependency

The bunsetsu of a token and the bunsetsu it depends on. The token filter `japanese_dependency` puts it in the `dependency` of every token; see [Token Filter](../lindera-dependency/token_filter.md) for the filter, its model, and how a text is cut into sentences.

The distributed packages have the filter, from 7.1.0 on: the `dependency` feature is in the default build. They have no model. The filter takes the bytes of a model file: the one Lindera releases for IPADIC is `dependency.model` in `lindera-dependency-ipadic-<version>.zip`, on the page of each [release](https://github.com/lindera/lindera/releases), which `lindera dependency download ipadic` also installs ([Installation](../lindera-dependency/installation.md#the-model)). There is one for each of `unidic`, `unidic-cwj` and `unidic-csj` too, with the name of the dictionary in place of `ipadic`.

| Property | Type | Description |
| --- | --- | --- |
| `sentence` | `number` | The number of the sentence in the text, from 0 |
| `bunsetsu` | `number` | The number of the bunsetsu of the token in its sentence, from 0 |
| `head` | `number \| null` | The number of the bunsetsu that one depends on; `null` for the last bunsetsu of a sentence |
| `role` | `string` | What the token is in its bunsetsu: `head` (the head word), `function` (the function word), `head_function` (both) or `other` |
| `score` | `number` | The score of the decision that attached the bunsetsu to its head; 0 where nothing was decided |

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

There is no file system in WebAssembly, so the model is given as its bytes, a `Uint8Array`, where the other bindings take a path. `appendTokenFilter("japanese_dependency", { model })` does the same as `appendDependencyFilter(model)` (`append_dependency_filter` is its snake\_case alias), and `new TokenFilter("japanese_dependency", { model })` makes the filter as an [object](#tokenfilter). All three read the model at once, and throw an error string for bytes that are not a model. A path is refused with an error that says to give the bytes. The filter and `appendDependencyFilter` are in builds with the `dependency` feature only. A token without the filter has no `dependency` property.

## Filters on Their Own

A filter is also an object: a [`CharacterFilter`](#characterfilter) or a [`TokenFilter`](#tokenfilter). It takes the same name and arguments as the methods of the builder, and can be applied without them:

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

`correctStartOffset` and `correctEndOffset` give the offsets in the text before the filter: the offsets of the tokens are those of `filtered.text`, where `㍿` has become `株式会社`. Correct them after the token filters, and, with several character filters, by the last one first.

Appended to a `TokenizerBuilder`, as in [Filters as Objects](./quickstart.md#filters-as-objects), the same filters give the tokens above. The tokenizer corrects the offsets itself, so they are those of the original text.

One filter can be used any number of times and in several builders. Each Web Worker makes its own filters, as it makes its own tokenizer: a filter cannot be sent to another thread. Tokens can.

## CharacterFilter

A character filter on its own. It does not change after it is made, and one filter can be used for any number of texts and in several builders.

### `new CharacterFilter(kind, args?)`

Makes a filter from its name and its arguments, which are the ones [`appendCharacterFilter()`](#appendcharacterfilterkind-args) takes. It throws an error string for a name that is not a character filter and for arguments the filter cannot work with.

### `characterFilter.apply(text)`

Applies the filter to a text and returns a [`FilteredText`](#filteredtext).

- **Parameters**: `text` (string) -- The text
- **Returns**: `FilteredText`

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

What a character filter made of a text. It is a plain object, as a [`Token`](#token) is, so nothing of it stays on the Rust heap.

| Property | Type | Description |
| --- | --- | --- |
| `text` | `string` | The filtered text |
| `correctStartOffset` | `(offset: number) => number` | Where the start of a token of the filtered text is in the text before the filter |
| `correctEndOffset` | `(offset: number) => number` | Where the end of a token of the filtered text is in the text before the filter |

The offsets are in bytes of UTF-8, as `byteStart` and `byteEnd` of a `Token` are. An offset past the end is taken as the end; one that is not an integer of 0 or more throws an error string. The two functions need no `this`, so they can be taken out of the object, as above.

In the example above, `株式会社` takes the bytes 0 to 12 of the filtered text and `㍿` the bytes 0 to 3 of the text before it, so the end 12 is corrected to 3.

The two functions differ where the filter deleted characters: a token starts after these and ends before them. See [The start and the end of a token](../concepts/filters_in_each_language.md#the-start-and-the-end-of-a-token).

`JSON.stringify` keeps only `text`, and `structuredClone` throws, because the other two properties are functions. Correct the offsets of the tokens before they are sent to another thread.

## TokenFilter

A token filter on its own. Like a `CharacterFilter`, it does not change after it is made.

### `new TokenFilter(kind, args?)`

Makes a filter from its name and its arguments, which are the ones [`appendTokenFilter()`](#appendtokenfilterkind-args) takes. The errors are those of a `CharacterFilter`. The `model` of `japanese_dependency` is a `Uint8Array` (see [TokenDependency](#tokendependency)).

### `tokenFilter.apply(tokens, dictionary)`

Applies the filter to the tokens of a text and returns the filtered tokens. The tokens given stay as they are.

- **Parameters**:
  - `tokens` (TokenInit[]) -- The tokens, of a tokenizer or made by the program, in the order of the text
  - `dictionary` (Dictionary) -- The dictionary of the tokens. The filter reads its schema, which names the details of a token, and its name. It does not look a word up
- **Returns**: `Token[]`

```javascript
import { TokenFilter, Tokenizer, loadDictionary } from '@your-scope/lindera-wasm-ipadic';

const dictionary = loadDictionary("embedded://ipadic");
const stopTags = new TokenFilter("japanese_stop_tags", { tags: ["助詞,係助詞"] });

const tokens = new Tokenizer(dictionary).tokenize("彼は本を読んだ。");
console.log(stopTags.apply(tokens, dictionary).map((token) => token.surface));
// [ '彼', '本', 'を', '読ん', 'だ', '。' ]
```

A token that ends before its start or has a `positionLength` of 0 throws an error string. The error of a property with a wrong value says where it is, such as `tokens[1].byteStart must be an integer between 0 and 4294967295, got -1`.

### `TokenInit`

A token a program gives to `apply`: a plain object with the properties of a [`Token`](#token), of which only `surface`, `byteStart`, `byteEnd` and `position` are required. Every `Token` is a `TokenInit`.

| Property | When left out or `undefined` |
| --- | --- |
| `positionLength` | `1` |
| `wordId` | `0` |
| `isUnknown` | `false` |
| `details` | `[]` |
| `dependency` | The token has none |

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

The TypeScript declarations have `Token`, `TokenDependency`, `TokenInit` and `FilteredText` as interfaces.

## Helper Functions

> [!NOTE]
> The examples below that load `embedded://ipadic` import from `@your-scope/lindera-wasm-ipadic`, a package of one's own: a local build with the `embed-ipadic` feature, named as [NPM Package Naming Convention](./installation.md#npm-package-naming-convention) says; the others import from `lindera-wasm`. Only `lindera-wasm` is published by this project, with no dictionary; the unscoped names such as `lindera-wasm-ipadic` on npm are old 2.x builds, not this package.

### `loadDictionary(uri)`

Loads a dictionary from the specified URI.

- **Parameters**: `uri` (string) -- Dictionary URI (e.g., `"embedded://ipadic"`)
- **Returns**: `Dictionary`

```javascript
import { loadDictionary } from '@your-scope/lindera-wasm-ipadic';

const dict = loadDictionary("embedded://ipadic");
```

### `loadDictionaryFromBytes(files)`

Loads a dictionary from the contents of its files, such as those that `loadDictionaryFiles()` reads from OPFS. See [Loading from Bytes](./dictionary_management.md#loading-from-bytes), also for the form of 7.5.0.

- **Parameters**: `files` (`Record<string, Uint8Array | ArrayBuffer>`) -- The content of each file by its name
- **Returns**: `Dictionary`

### `loadUserDictionaryFromBytes(csv, metadata)`

Builds a user dictionary from CSV bytes (UTF-8), obtained via `fetch`, a file input, or OPFS.

- **Parameters**:
  - `csv` (Uint8Array | ArrayBuffer | number[]) -- The user dictionary CSV content
  - `metadata` (Metadata) -- Metadata of the system dictionary the user dictionary will be used with (e.g. `dictionary.metadata`). It stays usable, so the same one can be passed again.
- **Returns**: `UserDictionary`

### `loadUserDictionaryFromBytesFor(csv, dictionary)`

Builds a user dictionary from CSV bytes (UTF-8) for a loaded system dictionary: the CSV is built with the dictionary's metadata and checked against its connection matrix, so a row whose context ID lies outside the matrix fails with an error that names its CSV line and surface. The dictionary is borrowed and stays usable.

- **Parameters**:
  - `csv` (Uint8Array | ArrayBuffer | number[]) -- The user dictionary CSV content
  - `dictionary` (Dictionary) -- The system dictionary the user dictionary will be used with
- **Returns**: `UserDictionary`

### `loadUserDictionaryBinFromBytes(bytes)`

Loads a prebuilt user dictionary (the output of `lindera dictionary build --user`) from bytes.

- **Parameters**: `bytes` (Uint8Array | ArrayBuffer | number[]) -- The `.bin` content
- **Returns**: `UserDictionary`

### `version()` / `getVersion()`

Returns the version string of the lindera-wasm package.

- **Returns**: `string`

```javascript
import { version } from 'lindera-wasm';

console.log(version()); // e.g., "7.5.0"
```

## Utility Classes

### Mode

The tokenization mode: normal, or decompose with a [`Penalty`](#penalty). It is the counterpart of the Rust `Mode` (see [Tokenization Modes](../lindera/segmenter.md#tokenization-modes)), and [`setMode()`](#setmodemode) and the [`Tokenizer` constructor](#tokenizer-constructor) take it.

`Mode` has no public constructor: `new Mode()` is a TypeScript error, and in JavaScript it creates an object whose methods throw. Create a mode with a static method instead:

| Static method | Description |
| --- | --- |
| `Mode.normal()` | Normal mode: standard tokenization based on dictionary cost |
| `Mode.decompose(penalty?)` | Decompose mode: compound words are decomposed using penalty-based segmentation. `penalty` is a [`Penalty`](#penalty); `null` or `undefined` (the default) uses the default penalty. A value that is not a `Penalty` throws an error string (`penalty must be a Penalty`) |
| `Mode.fromStr(name)` | The mode named `"normal"` or `"decompose"` (with the default penalty). The name is case sensitive; any other name throws an error string that contains `Invalid mode` |

| Property / Method | Type | Description |
| --- | --- | --- |
| `name` | `string` | `"normal"` or `"decompose"` (read-only) |
| `penalty` | `Penalty` or `undefined` | A copy of the penalty of decompose mode, or `undefined` for normal mode (read-only) |
| `isNormal()` | `boolean` | Whether this is normal mode |
| `isDecompose()` | `boolean` | Whether this is decompose mode |
| `equals(other)` | `boolean` | Whether `other` has the same name and penalty. A value that is not a `Mode` throws `Error("expected instance of Mode")` |
| `toString()` | `string` | The name, as `name` returns it |

A `Mode` cannot be changed. `Mode.decompose()` keeps its own copy of the `Penalty`, and `penalty` returns another copy, so changing either `Penalty` afterwards does not change the mode. The `Penalty` passed to `Mode.decompose()` stays usable, and so does a `Mode` passed to `setMode()` or to the `Tokenizer` constructor.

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

Configuration for decompose mode. Controls how aggressively compound words are decomposed.

```javascript
const penalty = new Penalty(
    kanjiThreshold?,     // Kanji length threshold (default: 2)
    kanjiPenalty?,       // Kanji length penalty (default: 3000)
    otherThreshold?,     // Other character length threshold (default: 7)
    otherPenalty?,       // Other character length penalty (default: 1700)
);
```

| Property | Type | Default | Description |
| --- | --- | --- | --- |
| `kanji_penalty_length_threshold` | `number` | `2` | Length threshold for kanji compound splitting |
| `kanji_penalty_length_penalty` | `number` | `3000` | Penalty cost for kanji compounds exceeding threshold |
| `other_penalty_length_threshold` | `number` | `7` | Length threshold for non-kanji compound splitting |
| `other_penalty_length_penalty` | `number` | `1700` | Penalty cost for non-kanji compounds exceeding threshold |

Pass it to [`Mode.decompose()`](#mode), and the mode to [`setMode()`](#setmodemode) or to the [`Tokenizer` constructor](#tokenizer-constructor). The `Penalty` is read, not consumed, so the same one can be passed again. Without length penalties, decompose mode keeps long words whole, as normal mode does:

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

Error type for Lindera operations.

```javascript
const error = new LinderaError("message");
console.log(error.message);    // "message"
console.log(error.toString()); // "message"
```

| Property / Method | Type | Description |
| --- | --- | --- |
| `message` | `string` | Error message |
| `toString()` | `string` | Returns the error message |

> [!NOTE]
> `LinderaError` is exported as a utility class, but the current error paths in `TokenizerBuilder`, `Tokenizer`, `Mode`, and the dictionary-loading functions (`lindera-wasm/src/tokenizer.rs`, `lindera-wasm/src/mode.rs`, `lindera-wasm/src/dictionary.rs`) all reject with `JsValue::from_str(...)`, not a `JsLinderaError`/`LinderaError` instance. In practice, failures thrown by these APIs surface in JavaScript as plain strings. The exception is an argument that is not an instance of the class a method takes, such as a mode name passed to `setMode()`: the JS glue checks it before calling into Rust and throws an `Error` whose message is `expected instance of <class>` (here, `expected instance of Mode`). Catch them with `catch (e) { ... }` and treat `e` as a `string` or an `Error`, not as a `LinderaError` instance.

## Snake-Case Aliases

For consistency with the Python API, these methods are also available in snake\_case form:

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

The methods of `Mode` (`fromStr()`, `isNormal()`, `isDecompose()`) have no snake\_case aliases. Neither have the names of the filter objects, of a `FilteredText` and of a token.

# Tokenizer API

The types and the functions of the package `lindera` for tokenizing: the dictionary and the user dictionary, the mode, the builder, the tokenizer and the tokens. What they share (who closes an object, how an error is returned, what goroutines may do) is in [Lindera Go](../lindera-go.md#how-the-package-works).

The examples load the dictionary `embedded://ipadic`, which names a dictionary a library was built with; with the library of a release it is the path of a directory.

## Versions and features

| Name | What it is |
| --- | --- |
| `ModuleVersion` | The version of the module, a constant string |
| `Version() string` | The version of the library the program runs with |
| `HasFeature(name string) bool` | Whether the library was built with a feature: `"train"`, `"dependency"`, `"embed-<dictionary>"` or `"embed-dependency-<dictionary>"`. `false` for a name that is no feature |

## Dictionary

A dictionary that is loaded.

| Function or method | What it does |
| --- | --- |
| `LoadDictionary(uri string) (*Dictionary, error)` | Loads the dictionary at `uri` |
| `(*Dictionary).Name() string` | The name the metadata of the dictionary records (`"ipadic"`) |
| `(*Dictionary).Encoding() string` | The character encoding the metadata records (`"UTF-8"`) |
| `(*Dictionary).Close() error` | Frees the dictionary |

`uri` is the path of a directory that holds a built dictionary, or `embedded://<name>` (for example `embedded://ipadic`) for a dictionary the library was built with. `LoadDictionary` fails with an error of the kind `KindIO` when the path does not exist, and of the kind `KindDictionary` when the library was not built with the embedded dictionary. A program that has the files of a dictionary in memory, such as those it embeds with `go:embed`, loads them with `LoadDictionaryFromBytes` (see [Dictionaries in memory](./dictionary_management.md#dictionaries-in-memory)).

A dictionary that is loaded makes a tokenizer with [`NewTokenizer`](#a-tokenizer-from-a-dictionary), and a user dictionary is loaded for it. A tokenizer that was made from the dictionary does not need it afterwards. The whole metadata of a dictionary (its `Metadata` method), with its schema, and building a dictionary are in [Dictionary Management](./dictionary_management.md).

## UserDictionary

A user dictionary: words a program adds to those of a dictionary.

| Function or method | What it does |
| --- | --- |
| `LoadUserDictionaryFor(uri string, dictionary *Dictionary) (*UserDictionary, error)` | Loads the file at `uri` for `dictionary` |
| `(*UserDictionary).Close() error` | Frees the user dictionary |

`uri` is the path of a `.csv` file, which is built with the metadata of the dictionary and checked against its connection matrix, or of a `.bin` file, a user dictionary that was built before. A line of a CSV that the dictionary cannot hold fails the call, and the message names the line and the surface (`line 2 (surface: '東武スカイツリーライン')`).

A line of the simplest CSV is a surface, a part of speech and a reading:

```csv
東京スカイツリー,カスタム名詞,トウキョウスカイツリー
```

A tokenizer is given the user dictionary when it is made, and has a copy of it:

```go
userDictionary, err := lindera.LoadUserDictionaryFor(file, dictionary)
if err != nil {
	log.Fatal(err)
}
defer userDictionary.Close()

tokenizer, err := lindera.NewTokenizer(dictionary, lindera.WithUserDictionary(userDictionary))
if err != nil {
	log.Fatal(err)
}
defer tokenizer.Close()

tokens, err := tokenizer.Tokenize("東京スカイツリーの最寄り駅")
if err != nil {
	log.Fatal(err)
}
for _, token := range tokens {
	fmt.Printf("%s\t%s\n", token.Surface, token.Details[0])
}
```

With the line above, `東京スカイツリー` is one token, whose first detail is `カスタム名詞`:

```text
東京スカイツリー	カスタム名詞
の	助詞
最寄り駅	名詞
```

Building a user dictionary into a `.bin` file, and loading one with a metadata in place of a dictionary (`LoadUserDictionary`), are in [Dictionary Management](./dictionary_management.md#building-a-user-dictionary). So are the functions that load one [from memory](./dictionary_management.md#dictionaries-in-memory).

## Penalty and Mode

A tokenizer runs in the normal mode, or in the decompose mode, which prefers the shorter words a long word is made of. The decompose mode has a penalty: a word of more characters than a threshold costs the penalty for each character over it, and words of kanji alone have a threshold and a penalty of their own.

`Penalty` is a struct:

| Field | Type | Default | What it is |
| --- | --- | --- | --- |
| `KanjiPenaltyLengthThreshold` | `int` | 2 | The number of characters over which a word of kanji alone is penalized |
| `KanjiPenaltyLengthPenalty` | `int32` | 3000 | The cost of each character of such a word over the threshold |
| `OtherPenaltyLengthThreshold` | `int` | 7 | The number of characters over which another word is penalized |
| `OtherPenaltyLengthPenalty` | `int32` | 1700 | The cost of each character of such a word over the threshold |

`Mode` is a value, which does not change and holds nothing of the library; its zero value is the normal mode.

| Function | Returns |
| --- | --- |
| `DefaultPenalty() (Penalty, error)` | The penalty with the default values, which are those of the library |
| `NormalMode() Mode` | The normal mode |
| `DecomposeMode() Mode` | The decompose mode with the default penalty |
| `DecomposeModeWithPenalty(penalty Penalty) Mode` | The decompose mode with a penalty |
| `ParseMode(name string) (Mode, error)` | The mode a name stands for, `"normal"` or `"decompose"` (with the default penalty); an error of the kind `KindInvalidArgument` for another name |

| Method of `Mode` | Returns |
| --- | --- |
| `String() string` | `"normal"` or `"decompose"` |
| `IsNormal() bool`, `IsDecompose() bool` | Whether the mode is that one |
| `Penalty() (Penalty, bool)` | The penalty of a decompose mode; `false` for the normal mode, which has none |
| `Equal(other Mode) bool` | Whether two modes are both normal, or both decompose with the same penalty |

```go
mode, err := lindera.ParseMode("decompose")
if err != nil {
	log.Fatal(err)
}
fmt.Println(mode, mode.IsDecompose(), mode.Equal(lindera.DecomposeMode()))

penalty, ok := mode.Penalty()
fmt.Println(ok, penalty.KanjiPenaltyLengthThreshold, penalty.KanjiPenaltyLengthPenalty)
fmt.Println(penalty.OtherPenaltyLengthThreshold, penalty.OtherPenaltyLengthPenalty)

_, ok = lindera.NormalMode().Penalty()
fmt.Println(lindera.NormalMode(), ok)
```

```text
decompose true true
true 2 3000
7 1700
normal false
```

A penalty that is not valid (a negative threshold) is reported where the mode is used: `NewTokenizer` fails, and a builder keeps the error. Such a mode equals none.

With IPADIC, `関西国際空港限定トートバッグ` gives:

| Mode | Tokens |
| --- | --- |
| Normal | `関西国際空港` / `限定` / `トートバッグ` |
| Decompose, with the default penalty | `関西` / `国際` / `空港` / `限定` / `トートバッグ` |
| Decompose, with `OtherPenaltyLengthThreshold` 4 and `OtherPenaltyLengthPenalty` 3000 | `関西` / `国際` / `空港` / `限定` / `トー` / `トバッグ` |
| Decompose, with both penalties 0 | `関西国際空港` / `限定` / `トートバッグ` |

The third row is this tokenizer:

```go
penalty, err := lindera.DefaultPenalty()
if err != nil {
	log.Fatal(err)
}
// A word that is not of kanji alone is long over 4 characters.
penalty.OtherPenaltyLengthThreshold = 4
penalty.OtherPenaltyLengthPenalty = 3000

tokenizer, err := lindera.NewTokenizerBuilder().
	SetDictionary("embedded://ipadic").
	SetMode(lindera.DecomposeModeWithPenalty(penalty)).
	Build()
```

## TokenizerBuilder

A builder collects the settings of a tokenizer. A builder is for one goroutine at a time.

### Making and closing

| Function or method | What it does |
| --- | --- |
| `NewTokenizerBuilder() *TokenizerBuilder` | Makes a builder with the default settings, or with those of the file that the environment variable [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) names |
| `NewTokenizerBuilderFromFile(path string) (*TokenizerBuilder, error)` | Makes a builder from a YAML configuration file |
| `NewTokenizerBuilderFromConfig(config any) (*TokenizerBuilder, error)` | Makes a builder from a configuration, without reading the environment |
| `(*TokenizerBuilder).Close() error` | Frees the builder. The tokenizers it built do not need it |

`config` has what a [configuration file](../lindera-analysis/configuration.md) holds: `nil` for a builder without settings, or a Go value that `encoding/json` encodes as a JSON object (a map, or a struct with `json` tags). A library should use it rather than `NewTokenizerBuilder`, so that its tokens do not depend on the environment.

```go
builder, err := lindera.NewTokenizerBuilderFromConfig(map[string]any{
	"segmenter":     map[string]any{"mode": "normal", "dictionary": "embedded://ipadic"},
	"token_filters": []any{map[string]any{"kind": "lowercase"}},
})
```

A configuration, or a `segmenter` in it, that is not a JSON object is an error of the kind `KindInvalidArgument`. `Build` reports a dictionary, a mode or a filter that is invalid. Other mistakes, such as a key that is misspelled, are warnings on standard error. See [Configuration in Code](../lindera-analysis/configuration.md#configuration-in-code) and [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

### Settings

Each of these methods returns the builder, so that the calls can be chained. None returns an error: the builder keeps the first one, does nothing after it, and `Build` returns it.

| Method | What it sets |
| --- | --- |
| `SetDictionary(uri string)` | The dictionary: a path, or `embedded://<name>`. It is loaded when the tokenizer is built |
| `SetDictionaryInstance(dictionary *Dictionary)` | A dictionary that is loaded, in place of the one set before |
| `SetMode(mode Mode)` | The mode. The default is the normal mode |
| `SetUserDictionary(uri string)` | The user dictionary: the path of a `.csv` or of a `.bin` file. It is loaded when the tokenizer is built |
| `SetUserDictionaryInstance(userDictionary *UserDictionary)` | A user dictionary that is loaded, in place of the one set before. It is one that was loaded for the dictionary of the builder |
| `SetSpacePenalty(penalty any)` | The left-space penalty (Korean): `nil` for the default (the rules the dictionary ships, if any), `false` for no penalty, `true` for the rules of the dictionary, which must ship some, or a value that `encoding/json` encodes as an object such as `{"rules":[{"pos":["JKS"],"cost":6000}]}` |
| `SetSpacePenaltyJSON(text string)` | The same as JSON text. `null` and an empty text are the default |
| `SetKeepWhitespace(keep bool)` | Whether whitespace tokens are in the output. Kept whitespace also stays in the lattice, so the other tokens can differ from those of the default output |
| `SetSkipWhitespace(skip bool)` | Whether whitespace is skipped in the lattice: `true` connects the words on either side directly, as MeCab does; `false` keeps the whitespace as a node of its own, which is still left out of the output. It has no effect while whitespace tokens are kept |
| `ResetSkipWhitespace()` | Removes that setting, so that the default of the dictionary applies (skipping, except with SudachiDict) |
| `SetBreakCharacters(characters string)` | The break characters: no unknown word, nor, in decompose mode, any word of the dictionary, crosses a boundary between one of them and another character. An empty text turns the rule off, which gives the segmentation of MeCab |
| `ResetBreakCharacters()` | Removes that setting, so that the default (`・`) applies |
| `AppendCharacterFilter(kind string, args any)` | Appends a character filter |
| `AppendTokenFilter(kind string, args any)` | Appends a token filter |
| `AppendCharacterFilterInstance(filter *CharacterFilter)` | Appends a [character filter](#characterfilter) that was made as an object |
| `AppendTokenFilterInstance(filter *TokenFilter)` | Appends a [token filter](#tokenfilter) that was made as an object |

`kind` is the name of a filter, and `args` its arguments: `nil` for none, or a Go value that `encoding/json` encodes as a JSON object (a map, or a struct with `json` tags). The filters run in the order they were appended. A name that is no filter, and arguments a filter cannot work with, are reported when the tokenizer is built. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration). [Text Processing Pipeline](./text_processing_pipeline.md) shows the filters at work, and all of them are listed with their arguments in [Filters](../lindera-analysis/filters.md).

The methods whose names end in `Instance` take an object the program made. The program can close it before the builder and its tokenizers, and pass it to other builders. For no object (`nil`) the error of the builder is of the kind `KindInvalidArgument`, and for a closed one it is `ErrClosed`.

With IPADIC, the break characters and the skipping of whitespace give:

| Text | Setting | Tokens |
| --- | --- | --- |
| `レノン・ジョン` | Default (`・` is a break character) | `レノン` / `・` / `ジョン` |
| `レノン・ジョン` | `SetBreakCharacters("")` | `レノン・ジョン` |
| `Google が 新しい` | Default (whitespace skipped) | `が` is a particle (`助詞`) |
| `Google が 新しい` | `SetSkipWhitespace(false)` | `が` is a conjunction (`接続詞`) |

### Building

| Method | What it does |
| --- | --- |
| `Build() (*Tokenizer, error)` | Builds a tokenizer from the settings |
| `Err() error` | The first error of the methods that set something, or `nil` |

The builder is not changed by `Build` and can build again; the tokenizer does not need it afterwards. `Build` returns the first error of the settings, if there is one, and fails when no dictionary is set, when the dictionary cannot be loaded, or when a setting or a filter is not valid.

## Tokenizer

### A tokenizer from a dictionary

`NewTokenizer(dictionary *Dictionary, opts ...TokenizerOption) (*Tokenizer, error)` makes a tokenizer from a dictionary that is loaded, without a builder. What it can be told and does not need is an option:

| Option | What it sets |
| --- | --- |
| `WithMode(mode Mode)` | The mode. The default is the normal mode |
| `WithUserDictionary(userDictionary *UserDictionary)` | A user dictionary. `nil`, which is the default, is none |
| `WithSpacePenalty(penalty any)` | The left-space penalty, in the forms `SetSpacePenalty` takes. The default is the rules the dictionary ships, if any |
| `WithSpacePenaltyJSON(text string)` | The same as JSON text, in the forms `SetSpacePenaltyJSON` takes |

The tokenizer takes what it needs of the dictionary and of the user dictionary, which the program still closes, before or after the tokenizer.

A tokenizer made this way has no filters; a builder makes one with filters.

```go
dictionary, err := lindera.LoadDictionary("embedded://ipadic")
if err != nil {
	log.Fatal(err)
}
defer dictionary.Close()

tokenizer, err := lindera.NewTokenizer(dictionary, lindera.WithMode(lindera.DecomposeMode()))
if err != nil {
	log.Fatal(err)
}
defer tokenizer.Close()
```

`NewTokenizer` fails with an error of the kind `KindInvalidArgument` for no dictionary (`nil`), and with `ErrClosed` for a dictionary or a user dictionary that is closed.

### Tokenizing

| Method | What it does |
| --- | --- |
| `Tokenize(text string) ([]Token, error)` | Tokenizes a text, and returns its tokens in the order of the text |
| `Close() error` | Frees the tokenizer. It waits for the calls that are tokenizing |

```go
tokens, err := tokenizer.Tokenize(text)
if err != nil {
	return err
}
for _, token := range tokens {
	fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
}
```

The tokens are Go values: the result of the library is freed before `Tokenize` returns. A text without a token gives no token. `Tokenize` fails with an error of the kind `KindInvalidArgument` for a text that is not UTF-8, and with `ErrClosed` after `Close`.

Goroutines may tokenize with one tokenizer at the same time, and their calls run in parallel: see [Lindera Go](../lindera-go.md#goroutines).

### The other forms

| Method | Arguments | Returns |
| --- | --- | --- |
| `Tokenize` | `text string` | `[]Token` |
| `TokenizeSurfaces` | `text string` | `[]SurfaceToken` |
| `TokenizeNBest` | `text string`, `n int`, `opts ...NBestOption` | `[]NBestResult` |
| `TokenizeBatch` | `texts []string`, `opts ...BatchOption` | `[][]Token` |
| `TokenizeSurfacesBatch` | `texts []string`, `opts ...BatchOption` | `[][]SurfaceToken` |
| `TokenizeNBestBatch` | `texts []string`, `n int`, `opts ...NBestBatchOption` | `[][]NBestResult` |

Each returns an `error` as its second value. The options are:

| Option | Of | What it does |
| --- | --- | --- |
| `WithUnique()` | The N best | Leaves out a tokenization whose word boundaries are those of one before it |
| `WithCostThreshold(threshold int64)` | The N best | Leaves out the tokenizations that cost more than the best one plus `threshold` |
| `WithMaxThreads(n int)` | Several texts | The most threads the call runs on. 0, which is the default, is the number of threads the system reports |

`TokenizeNBestBatch` takes the options of both.

**The surfaces alone.** `TokenizeSurfaces` gives the surface and the position of each token, without the details: the fast way for a program that needs the words and no part of speech. The surfaces are those `Tokenize` gives.

```go
surfaces, err := tokenizer.TokenizeSurfaces("関西国際空港限定トートバッグ")
if err != nil {
	log.Fatal(err)
}
for _, surface := range surfaces {
	fmt.Println(surface.Surface, surface.ByteStart, surface.ByteEnd)
}
```

```text
関西国際空港 0 18
限定 18 24
トートバッグ 24 42
```

**The N best.** `TokenizeNBest` gives up to `n` tokenizations, the best first, each with its cost. The first is the one `Tokenize` gives.

```go
results, err := tokenizer.TokenizeNBest("東京都に住む", 3, lindera.WithUnique())
if err != nil {
	log.Fatal(err)
}
for _, result := range results {
	var surfaces []string
	for _, token := range result.Tokens {
		surfaces = append(surfaces, token.Surface)
	}
	fmt.Println(result.Cost, strings.Join(surfaces, " "))
}
```

```text
6327 東京 都 に 住む
11287 東 京都 に 住む
20019 東 京 都 に 住む
```

Without `WithUnique`, the third tokenization of this text has the words of the first, with other details.

**Several texts.** The batch forms tokenize each text as the form for one text does, on threads of the library, and return one list for each text, in the order of the texts. The first text that fails, in that order, fails the call, and the message names it by its index (`texts[2] is not valid UTF-8`).

```go
texts := []string{"関西国際空港限定トートバッグ", "東京都に住む"}
batch, err := tokenizer.TokenizeBatch(texts, lindera.WithMaxThreads(2))
if err != nil {
	log.Fatal(err)
}
for i, tokens := range batch {
	fmt.Println(texts[i], len(tokens))
}
```

```text
関西国際空港限定トートバッグ 3
東京都に住む 4
```

Every text is tokenized as a call of its own: a slice of the lines of a document gives the tokens of each line, not those of the whole document as one text. A short slice runs on one thread (a thread needs at least 16 KiB of input), and every thread holds its own copy of the user dictionary, if any.

The threads tokenize the texts and pack their tokens into the result; the result is copied into Go values on the goroutine that called. For a large input, goroutines that each call `Tokenize` use the CPUs better than one batch does: see [Lindera Go](../lindera-go.md#goroutines).

A batch already runs on several threads, so the batches of one tokenizer take turns: a batch that starts while another runs waits for it. The calls that tokenize one text do not wait for a batch.

### Token

| Field | Type | What it is |
| --- | --- | --- |
| `Surface` | `string` | The surface form |
| `ByteStart` | `int` | Where the token starts in the text, in bytes |
| `ByteEnd` | `int` | Where the token ends in the text (exclusive), in bytes |
| `Position` | `int` | The position of the token among the tokens, from 0 |
| `PositionLength` | `int` | The number of positions the token spans: 1, or more for a token that a token filter made of several or kept beside its parts |
| `Details` | `[]string` | The details: the fields of the word in the dictionary (the part of speech, the reading and so on) |
| `WordID` | `uint32` | The ID of the word in the dictionary |
| `Unknown` | `bool` | Whether the word is not in the dictionary |
| `Dependency` | `*Dependency` | The dependency of the token, or `nil` unless the token filter `japanese_dependency` wrote one |

A word that is not in the dictionary has the details of its line of the unknown word definition (`名詞,一般,*,*,*,*,*,*,*` for a katakana word with IPADIC).

The strings of the tokens of a text are parts of one copy of the bytes of the result, so a string that is kept keeps the bytes of its text alive; `strings.Clone` makes a string that stands alone. In a batch each text has a copy of its own, and so has each of the N best tokenizations.

### SurfaceToken and NBestResult

| Field of `SurfaceToken` | Type | What it is |
| --- | --- | --- |
| `Surface` | `string` | The surface form |
| `ByteStart` | `int` | Where the token starts in the text, in bytes |
| `ByteEnd` | `int` | Where the token ends in the text (exclusive), in bytes |

| Field of `NBestResult` | Type | What it is |
| --- | --- | --- |
| `Tokens` | `[]Token` | The tokens of this tokenization |
| `Cost` | `int64` | Its cost: the lower, the better |

### Dependency

What the token filter `japanese_dependency` writes: the bunsetsu of a token, and the bunsetsu that one depends on. See [Token Filter](../lindera-dependency/token_filter.md) for the filter and its model.

| Field | Type | What it is |
| --- | --- | --- |
| `Score` | `float64` | The score of the decision that attached the bunsetsu to its head |
| `Sentence` | `int` | The number of the sentence in the text, from 0 |
| `Bunsetsu` | `int` | The number of the bunsetsu of the token in its sentence, from 0 |
| `Head` | `int` | The number of the bunsetsu that one depends on, or `NoHead` for the last bunsetsu of a sentence |
| `Role` | `BunsetsuRole` | What the token is in its bunsetsu: `RoleHead`, `RoleFunction`, `RoleHeadFunction` or `RoleOther` |

The `String` method of a `BunsetsuRole` returns the name of the role: `"head"`, `"function"`, `"head_function"` or `"other"`.

The filter takes the path of a model file as its argument: `AppendTokenFilter("japanese_dependency", map[string]any{"model": "/path/to/ipadic.model"})`.

## CharacterFilter

A character filter on its own. See [Filters on Their Own](./text_processing_pipeline.md#filters-on-their-own) for a program that puts the parts together.

| Function or method | What it does |
| --- | --- |
| `NewCharacterFilter(kind string, args any) (*CharacterFilter, error)` | Makes a filter from its name and its arguments, which are those `AppendCharacterFilter` takes |
| `(*CharacterFilter).Apply(text string) (FilteredText, error)` | Applies the filter to a text |
| `(*CharacterFilter).Close() error` | Frees the filter. It waits for the calls that are using it |

`NewCharacterFilter` fails for a name that is no character filter and for arguments the filter cannot work with. `Apply` fails with an error of the kind `KindInvalidArgument` for a text that is not UTF-8, and with `ErrClosed` after `Close`.

A filter does not change after it is made. One filter can be used for any number of texts, by several goroutines at the same time, and in several builders.

### FilteredText

What a character filter made of a text. It is a Go value: there is nothing to close, and it does not need the filter.

| Field or method | Type | What it is |
| --- | --- | --- |
| `Text` | `string` | The filtered text |
| `CorrectStartOffset(offset int)` | `int` | Where the start of a token of `Text` is in the text before the filter. Both are in bytes, as `ByteStart` of a token is. A negative offset is taken as 0, and one past the end as the end |
| `CorrectEndOffset(offset int)` | `int` | The same for the end of a token. The two differ where the filter deleted characters (see [The start and the end of a token](../concepts/filters_in_each_language.md#the-start-and-the-end-of-a-token)) |

```go
filtered, err := normalize.Apply("㍿の本")
if err != nil {
	log.Fatal(err)
}
// The end of 株式会社, and that of ㍿.
end := len("株式会社")
fmt.Println(filtered.Text, end, filtered.CorrectEndOffset(end))
```

This prints `株式会社の本 12 3`: `株式会社` takes the bytes 0 to 12 of the filtered text, and `㍿` the bytes 0 to 3 of the text before it.

## TokenFilter

A token filter on its own. Like a `CharacterFilter`, it does not change after it is made.

| Function or method | What it does |
| --- | --- |
| `NewTokenFilter(kind string, args any) (*TokenFilter, error)` | Makes a filter from its name and its arguments, which are those `AppendTokenFilter` takes |
| `(*TokenFilter).Apply(tokens []Token, dictionary *Dictionary) ([]Token, error)` | Applies the filter to tokens, in the order of the text, and returns the filtered tokens |
| `(*TokenFilter).Close() error` | Frees the filter. It waits for the calls that are using it |

`NewTokenFilter` fails for a name that is no token filter, for arguments the filter cannot work with, and for a file that cannot be read, such as the `model` of `japanese_dependency`.

`dictionary` is the dictionary of the tokens: the filter reads its schema, which names the details, and its name, and does not look a word up. The tokens passed in stay as they are, and the ones returned share nothing with them.

The tokens are those of a tokenizer, or tokens the program makes:

```go
tokens := []lindera.Token{
	{Surface: "東京", ByteStart: 0, ByteEnd: 6, Position: 0, Details: []string{"名詞", "固有名詞", "地域", "一般"}},
	{Surface: "は", ByteStart: 6, ByteEnd: 9, Position: 1, Details: []string{"助詞", "係助詞", "*", "*"}},
}
tokens, err = stopTags.Apply(tokens, dictionary)
if err != nil {
	log.Fatal(err)
}
```

With a `japanese_stop_tags` filter of the tag `助詞,係助詞`, this leaves `東京`. For the tokens a program makes:

- A field that is left out is its zero value. A `PositionLength` of 0 is taken as 1.
- The strings are UTF-8, no number is negative (except `NoHead` as the `Head` of a dependency), and `ByteEnd` is not less than `ByteStart`. The filters carry the offsets as they are, also when they do not fit the surface.

A token that breaks one of these rules, or has a `Role` that is none, fails the call with an error of the kind `KindInvalidArgument`. So does no dictionary (`nil`). A closed filter or a closed dictionary is `ErrClosed`.

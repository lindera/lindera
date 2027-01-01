# Tokenizer API

The types of the package `Lindera` that tokenize: the dictionary, the user dictionary, the mode, the builder, the tokenizer and the tokens. [Lindera .NET](../lindera-dotnet.md) has what they share: lifetimes, offsets, errors and threads.

What a method can be told and does not need is in an options type (`TokenizerOptions`, `NBestOptions`, `BatchOptions`), whose properties are `init`-only and default to what the library does; null is the defaults.

## Versions and features

| Member of `LinderaLibrary` | What it gives |
| --- | --- |
| `Version` | The version of the library the program runs with |
| `PackageVersion` | The version of the package, which is the version of Lindera it goes with |
| `HasFeature(string name)` | Whether the library was built with a feature: `"train"`, `"dependency"`, `"embed-ipadic"` and so on |

## Dictionary

| Member | What it does |
| --- | --- |
| `static Dictionary Load(string uri)` | Loads a dictionary: the path of a directory that holds a built dictionary, or `embedded://<name>` for a dictionary the library was built with |
| `static Dictionary LoadFromBytes(IReadOnlyDictionary<string, byte[]> files)` | Loads a dictionary from the contents of its files, such as those a program embeds as resources ([Dictionary Management](./dictionary_management.md#dictionaries-in-memory)) |
| `Name`, `Encoding` | The name and the encoding of the dictionary, from its metadata |
| `GetMetadata()` | A copy of the metadata of the dictionary ([Dictionary Management](./dictionary_management.md#metadata)) |
| `Dispose()` | Frees the dictionary |

A path that does not exist is a `LinderaException` of the kind `IO`, and an embedded dictionary the library does not have one of the kind `Dictionary`.

## UserDictionary

| Member | What it does |
| --- | --- |
| `static UserDictionary LoadFor(string uri, Dictionary dictionary)` | Loads a user dictionary for a dictionary: the path of a CSV file of words, built with the metadata of the dictionary, or of a built user dictionary. The context IDs of its words are checked against the connection matrix of the dictionary |
| `static UserDictionary Load(string uri, Metadata metadata)` | Loads a user dictionary with a metadata, without checking the context IDs of a CSV ([Dictionary Management](./dictionary_management.md#building-a-user-dictionary)) |
| `static UserDictionary LoadFromBytesFor(byte[] csv, Dictionary dictionary)`, `static UserDictionary LoadFromBytes(byte[] csv, Metadata metadata)`, `static UserDictionary LoadBinFromBytes(byte[] bin)` | Load a user dictionary from the content of a file ([Dictionary Management](./dictionary_management.md#dictionaries-in-memory)) |
| `Dispose()` | Frees the user dictionary |

A tokenizer made with a user dictionary keeps a copy of it, so the user dictionary can be disposed before the tokenizer.

## Penalty and Mode

`Mode` is the mode of a tokenizer: the normal mode, which takes the words of the dictionary as they are, or the decompose mode, which prefers the shorter words a long word is made of. `Penalty` is the penalty of the decompose mode: what a word longer than a threshold costs, for the words of kanji and for the others.

| Member | What it gives |
| --- | --- |
| `Mode.Normal` | The normal mode, which is also the default value of `Mode` |
| `Mode.Decompose` | The decompose mode with the default penalty of the library |
| `Mode.DecomposeWith(Penalty penalty)` | The decompose mode with a penalty |
| `Mode.Parse(string name)` | The mode a name stands for, `normal` or `decompose`, as the library reads it; another name is a `LinderaException` of the kind `InvalidArgument` |
| `IsNormal`, `IsDecompose` | Which mode it is |
| `Penalty` | The penalty of a decompose mode (the default of the library for `Mode.Decompose`), or null for the normal mode |
| `ToString()` | The name the library gives the mode |
| `Equals`, `==`, `!=` | Whether two modes are the same, as the library compares them: both normal, or both decompose with the same penalty |
| `Penalty.Default` | The default penalty of the library |

```csharp
Mode mode = Mode.Parse("decompose");
Console.WriteLine($"{mode} {mode.Penalty}");
Penalty shortKatakana = Penalty.Default with { OtherPenaltyLengthThreshold = 4, OtherPenaltyLengthPenalty = 3000 };
Mode custom = Mode.DecomposeWith(shortKatakana);
Console.WriteLine(custom == Mode.Decompose);
```

This prints:

```text
decompose Penalty { KanjiPenaltyLengthThreshold = 2, KanjiPenaltyLengthPenalty = 3000, OtherPenaltyLengthThreshold = 7, OtherPenaltyLengthPenalty = 1700 }
False
```

A mode is a value, which holds nothing of the library. A penalty with a negative threshold is refused, with an `ArgumentOutOfRangeException`, where the mode is used (`SetMode`, `Tokenizer.Create`).

With IPADIC, `関西国際空港限定トートバッグ` gives `関西国際空港` / `限定` / `トートバッグ` in the normal mode, `関西` / `国際` / `空港` / `限定` / `トートバッグ` in the decompose mode, and `関西` / `国際` / `空港` / `限定` / `トー` / `トバッグ` with the penalty `shortKatakana` above.

## TokenizerBuilder

### Making and disposing

| Member | What it does |
| --- | --- |
| `new TokenizerBuilder()` | A builder with the settings of the library (the normal mode, no filters, and no dictionary yet), or with those of the file that the environment variable [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) names |
| `static TokenizerBuilder FromFile(string path)` | A builder with the settings of a configuration file (YAML or JSON), as the CLI of Lindera reads it |
| `static TokenizerBuilder FromConfig(IReadOnlyDictionary<string, object?> config)` | A builder with the settings of a configuration, without reading the environment |
| `static TokenizerBuilder FromConfig(string configJson)` | The same, from a JSON object |
| `Dispose()` | Frees the builder; the tokenizers it built do not need it |

A configuration has what a [configuration file](../lindera-analysis/configuration.md) holds. Each key can be left out: an empty dictionary and `"{}"` are a builder without settings. A library should use `FromConfig` rather than `new TokenizerBuilder()`, so that its tokens do not depend on the environment.

```csharp
using TokenizerBuilder builder = TokenizerBuilder.FromConfig(new Dictionary<string, object?>
{
    ["segmenter"] = new Dictionary<string, object?> { ["mode"] = "normal", ["dictionary"] = "embedded://ipadic" },
    ["token_filters"] = new[] { new Dictionary<string, object?> { ["kind"] = "lowercase" } },
});
```

A configuration, or a `segmenter` in it, that is not an object throws a `LinderaException`. `Build` reports a dictionary, a mode or a filter that is invalid. Other mistakes, such as a key that is misspelled, are warnings on standard error. See [Configuration in Code](../lindera-analysis/configuration.md#configuration-in-code) and [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

### Settings

The setters return the builder, so that they follow each other, and throw at once when the library refuses a value.

| Method | What it sets |
| --- | --- |
| `SetMode(Mode mode)` | The mode |
| `SetDictionary(string uri)` | The dictionary, loaded by `Build` |
| `SetDictionary(Dictionary dictionary)` | A dictionary that is loaded, in place of the one set before |
| `SetUserDictionary(string uri)` | The user dictionary: the path of a CSV file or of a built user dictionary, loaded by `Build` |
| `SetUserDictionary(UserDictionary userDictionary)` | A user dictionary that is loaded, in place of the one set before. It is one that was loaded for the dictionary of the builder |
| `SetSpacePenalty(bool enabled)`, `SetSpacePenalty(IReadOnlyDictionary<string, object?>? penalty)` | The left-space penalty (Korean): `false` for none, `true` for the rules the dictionary ships, or a dictionary of values with rules of the program, in the form of the JSON below; null is the default of the dictionary |
| `SetSpacePenaltyJson(string json)` | The same as JSON: `false`, `true`, or an object such as `{"rules":[{"pos":["JKS"],"cost":6000}]}`; `null` or an empty text is the default of the dictionary |
| `SetKeepWhitespace(bool keep)` | Whether the tokens keep the whitespace of the text |
| `SetSkipWhitespace(bool skip)`, `ResetSkipWhitespace()` | Whether whitespace is skipped before the tokenization, instead of the default of the dictionary |
| `SetBreakCharacters(string characters)`, `ResetBreakCharacters()` | The characters that break a run of unknown words |
| `AppendCharacterFilter(string kind, string? argsJson = null)`, `AppendTokenFilter(string kind, string? argsJson = null)` | A filter, by its name, with its arguments as a JSON object ([Text Processing Pipeline](./text_processing_pipeline.md)) |
| `AppendCharacterFilter(string kind, IReadOnlyDictionary<string, object?> args)`, `AppendTokenFilter(string kind, IReadOnlyDictionary<string, object?> args)` | The same, with the arguments as values |
| `AppendCharacterFilter(CharacterFilter filter)`, `AppendTokenFilter(TokenFilter filter)` | A [character filter](#characterfilter) or a [token filter](#tokenfilter) that was made as an object |

The program can dispose an object it passed before the builder and its tokenizers, and pass it to other builders.

### Building

`Build()` loads the dictionary and the user dictionary, makes the filters, and returns a `Tokenizer`. The builder can build again, and be changed. No dictionary, a dictionary that cannot be loaded, and a filter that cannot be made with its arguments are a `LinderaException`.

## Tokenizer

### A tokenizer from a dictionary

`Tokenizer.Create(Dictionary dictionary, TokenizerOptions? options = null)` makes a tokenizer from a dictionary that is loaded, without a builder. The options are the mode (`Mode`), a user dictionary (`UserDictionary`) and the left-space penalty (`SpacePenalty`, a `bool` or a dictionary of values as `SetSpacePenalty` takes, or `SpacePenaltyJson`; only one of the two can be set). The tokenizer takes what it needs of the dictionary and of the user dictionary, which can be disposed before it. It has no filters; a builder makes one with filters.

```csharp
using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
using UserDictionary userDictionary = UserDictionary.LoadFor(userDictionaryFile, dictionary);
using Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions
{
    Mode = Mode.Decompose,
    UserDictionary = userDictionary,
});
Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("東京スカイツリーは関西国際空港の東です").Select(t => t.Surface)));
```

With the user dictionary of the repository (`resources/user_dict/ipadic_simple_userdic.csv`), this prints:

```text
東京スカイツリー / は / 関西 / 国際 / 空港 / の / 東 / です
```

### Tokenizing

`Tokenize(string text)` returns the tokens of a text, in the order of the text, as .NET values. A text without a token gives none.

### The other forms

| Method | What it returns |
| --- | --- |
| `TokenizeSurfaces(string text)` | The surfaces of the tokens alone (`SurfaceToken`), with where they are, without their details: the fast way for a program that needs the words and no part of speech |
| `TokenizeNBest(string text, int n, NBestOptions? options = null)` | Up to `n` best tokenizations (`NBestResult`), the best first, each with its cost. `Unique` leaves out a tokenization whose word boundaries are those of one before it, and `CostThreshold` the ones that cost more than the best plus it |
| `TokenizeBatch(IReadOnlyList<string> texts, BatchOptions? options = null)` | The tokens of each text, in the order of the texts: for each text what `Tokenize` gives |
| `TokenizeSurfacesBatch(IReadOnlyList<string> texts, BatchOptions? options = null)` | The surfaces of each text |
| `TokenizeNBestBatch(IReadOnlyList<string> texts, int n, NBestOptions? nbest = null, BatchOptions? options = null)` | The N best tokenizations of each text |

The methods that tokenize several texts run on threads of the library: `MaxThreads` is their number, and 0, the default, is the number of threads the system reports. The calls of one tokenizer that tokenize several texts take turns, on one tokenizer of the library, which keeps its threads. A failure on one text fails the call: the first text that fails, in the order of the texts. A negative `n` or `MaxThreads` is an `ArgumentOutOfRangeException`.

A batch is not the fastest way to tokenize many texts: the tokens of the texts are made into .NET values one text after the other, on the thread that called. With 1,024 texts of 144 characters on 32 processors, `TokenizeBatch` took about 27 ms, 1,024 calls of `Tokenize` on one thread about 25 ms, and one tokenizer that 16 threads called `Tokenize` on about 3.5 ms. Threads that share one `Tokenizer` are the way for many texts.

```csharp
foreach (SurfaceToken surface in tokenizer.TokenizeSurfaces("関西国際空港限定トートバッグ"))
{
    Console.WriteLine($"{surface.Surface} {surface.Start}..{surface.End}");
}

foreach (NBestResult result in tokenizer.TokenizeNBest("すもももももももものうち", 2))
{
    Console.WriteLine($"{result.Cost} {string.Join(" / ", result.Tokens.Select(t => t.Surface))}");
}

string[] texts = ["東京都に住む", "関西国際空港"];
IReadOnlyList<IReadOnlyList<Token>> batch = tokenizer.TokenizeBatch(texts, new BatchOptions { MaxThreads = 2 });
for (int i = 0; i < texts.Length; i++)
{
    Console.WriteLine($"{texts[i]}: {batch[i].Count} tokens");
}
```

With IPADIC, the surfaces are `関西国際空港 0..6`, `限定 6..8` and `トートバッグ 8..14`, the best tokenization of `すもももももももものうち` is `すもも` / `も` / `もも` / `も` / `もも` / `の` / `うち`, and the batch has 4 tokens and 1 token.

### Token

| Property | What it is |
| --- | --- |
| `Surface` | The surface form: the text of the token, after the filters |
| `Start`, `End` | The range of the token in the text, as indexes of the .NET string ([Offsets](../lindera-dotnet.md#offsets)) |
| `ByteStart`, `ByteEnd` | The range of the token in the UTF-8 of the text, as the library gives it |
| `Position` | The position of the token among the tokens, from 0 |
| `PositionLength` | The number of positions the token spans: 1, or more for a token that a token filter made of several or kept beside its parts |
| `Details` | The fields of the word in the dictionary (the part of speech, the reading and so on), made strings when they are first read |
| `WordId` | The ID of the word in the dictionary |
| `IsUnknown` | Whether the word is not in the dictionary |
| `Dependency` | The bunsetsu of the token and what it depends on, or null unless the token filter `japanese_dependency` wrote it |

A program makes tokens of its own for a [token filter](#tokenfilter).

### SurfaceToken and NBestResult

`SurfaceToken` is a value with `Surface`, `Start`, `End`, `ByteStart` and `ByteEnd`, as a `Token` has them. `NBestResult` has the tokens of a tokenization (`Tokens`) and its cost (`Cost`): the lower, the better. The tokens of each tokenization keep the bytes of their own details, not those of the others.

### Dependency

`Dependency` is a value that the token filter `japanese_dependency` writes:

| Property | What it is |
| --- | --- |
| `Score` | The score of the decision that attached the bunsetsu to its head |
| `Sentence` | The number of the sentence in the text, from 0 |
| `Bunsetsu` | The number of the bunsetsu of the token in its sentence, from 0 |
| `Head` | The number of the bunsetsu that one depends on, or null for the last bunsetsu of a sentence |
| `Role` | What the token is in its bunsetsu: `BunsetsuRole.Head`, `Function`, `HeadFunction` or `Other` |

`LinderaNames.Of(BunsetsuRole role)` is the name the library gives a role, such as `head`.

## CharacterFilter

A character filter on its own. See [Filters on Their Own](./text_processing_pipeline.md#filters-on-their-own) for a program that puts the parts together.

| Member | What it does |
| --- | --- |
| `new CharacterFilter(string kind, string? argsJson = null)`, `new CharacterFilter(string kind, IReadOnlyDictionary<string, object?> args)` | Makes a filter from its name and its arguments, which are those `AppendCharacterFilter` takes |
| `Apply(string text)` | Applies the filter to a text, and returns a `FilteredText` |
| `Dispose()` | Frees the filter |

A name that is no character filter, and arguments the filter cannot work with, are a `LinderaException` when the filter is made. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

A filter does not change after it is made. One filter can be used for any number of texts, by several threads at the same time, and in several builders.

### FilteredText

What a character filter made of a text. It is a .NET value: there is nothing to dispose, and it does not need the filter.

| Member | What it is |
| --- | --- |
| `Text` | The filtered text |
| `CorrectStartOffset(int offset)` | Where the start of a token of `Text` is in the text before the filter. Both are indexes of a .NET string, as `Start` of a token is. A negative offset is taken as 0, and one past the end as the end |
| `CorrectEndOffset(int offset)` | The same for the end of a token |

```csharp
FilteredText filtered = normalize.Apply("㍿の本");
// The end of 株式会社, and that of ㍿.
int end = "株式会社".Length;
Console.WriteLine($"{filtered.Text} {end} {filtered.CorrectEndOffset(end)}");
```

This prints `株式会社の本 4 1`: `株式会社` is the first four characters of the filtered text, and `㍿` the first character of the text before it. The two methods differ in two cases. For an offset between the characters the filter wrote for one character, such as 2, inside `株式会社`, `CorrectStartOffset` gives 0, the start of `㍿`, and `CorrectEndOffset` 1, its end. Where the filter deleted characters, `CorrectStartOffset` gives the offset after these, and `CorrectEndOffset` the one before them: see [The start and the end of a token](../concepts/filters_in_each_language.md#the-start-and-the-end-of-a-token).

## TokenFilter

A token filter on its own. Like a `CharacterFilter`, it does not change after it is made.

| Member | What it does |
| --- | --- |
| `new TokenFilter(string kind, string? argsJson = null)`, `new TokenFilter(string kind, IReadOnlyDictionary<string, object?> args)` | Makes a filter from its name and its arguments, which are those `AppendTokenFilter` takes |
| `Apply(IReadOnlyList<Token> tokens, Dictionary dictionary)` | Applies the filter to tokens, in the order of the text, and returns the filtered tokens |
| `Dispose()` | Frees the filter |

A name that is no token filter, arguments the filter cannot work with, and a file that cannot be read, such as the `model` of `japanese_dependency`, are a `LinderaException` when the filter is made.

`dictionary` is the dictionary of the tokens: the filter reads its schema, which names the details, and its name, and does not look a word up. The tokens passed in stay as they are, and the ones returned share nothing with them.

The tokens are those of a tokenizer, or tokens the program makes:

```csharp
Token[] tokens =
[
    new("東京", 0, 2, 0) { Details = ["名詞", "固有名詞", "地域", "一般"] },
    new("は", 2, 3, 1) { Details = ["助詞", "係助詞", "*", "*"] },
];
IReadOnlyList<Token> filtered = stopTags.Apply(tokens, dictionary);
```

With a `japanese_stop_tags` filter of the tag `助詞,係助詞`, this leaves `東京`. For the tokens a program makes:

- The constructor takes the surface, the start, the end and the position. The initializer can set `PositionLength` (1 unless it is set), `Details`, `WordId`, `IsUnknown` and `Dependency`.
- No number is negative, `PositionLength` is 1 or more, and `End` is not less than `Start`. The filters carry the offsets as they are, also when they do not fit the surface.
- `ByteStart` and `ByteEnd` are -1, as the program does not give the offsets in UTF-8. They are -1 also in a token that a filter makes of such a token.

`Apply` throws a `LinderaException` of the kind `InvalidArgument` for a token that breaks one of these rules, or has a `Role` that is none.

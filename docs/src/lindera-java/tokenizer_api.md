# Tokenizer API

The classes of the package `dev.lindera`. The classes that hold memory of the native library are `AutoCloseable` (see [Lifetimes](../lindera-java.md#lifetimes)); the others are values.

## Dictionary

| Member | What it does |
| --- | --- |
| `static Dictionary load(String uri)` | Loads a dictionary: a directory that holds a built dictionary, or `embedded://<name>` |
| `static Dictionary loadFromBytes(Map<String, byte[]> files)` | Loads a dictionary from the contents of its files, such as those in the resources of a jar ([Dictionary Management](./dictionary_management.md#dictionaries-in-memory)) |
| `String name()`, `String encoding()` | The name and the encoding of the metadata of the dictionary |
| `void close()` | Frees it; a tokenizer made with it keeps what it needs of it |

## UserDictionary

| Member | What it does |
| --- | --- |
| `static UserDictionary loadFor(String uri, Dictionary dictionary)` | Loads a user dictionary (a CSV file of words, or a built user dictionary) with the metadata of a dictionary |
| `static UserDictionary loadFromBytesFor(byte[] csv, Dictionary dictionary)`, `static UserDictionary loadFromBytes(byte[] csv, Metadata metadata)`, `static UserDictionary loadBinFromBytes(byte[] bin)` | Load a user dictionary from the content of a file ([Dictionary Management](./dictionary_management.md#dictionaries-in-memory)) |
| `void close()` | Frees it; a tokenizer made with it keeps a copy |

## Penalty and Mode

`Penalty` is a record of the four numbers of the penalty of the decompose mode; `Penalty.defaults()` is the penalty the library uses when none is given, `Penalty(2, 3000, 7, 1700)`. A negative threshold is an `IllegalArgumentException`.

`Mode` is a value: `Mode.NORMAL`, `Mode.DECOMPOSE` (with the default penalty), `Mode.decomposeWith(Penalty)`, and `Mode.parse(String)`, which reads `normal` or `decompose` and throws a `LinderaException` of the kind `INVALID_ARGUMENT` for another name. `isDecompose()` and `penalty()` tell what it is; two modes are equal when both are normal, or both decompose with equal penalties.

In the decompose mode, IPADIC splits the long words of kanji:

```java
try (TokenizerBuilder builder = new TokenizerBuilder()
        .setDictionary("embedded://ipadic")
        .setMode(Mode.DECOMPOSE);
    Tokenizer tokenizer = builder.build()) {
  tokenizer.tokenize("関西国際空港限定トートバッグ");
  // 関西 / 国際 / 空港 / 限定 / トートバッグ
}
```

## TokenizerBuilder

### Making and closing

`new TokenizerBuilder()` has the default settings, or those of the configuration file that the environment variable `LINDERA_CONFIG_FILE` names; `TokenizerBuilder.fromFile(Path)` has those of a YAML configuration file. `close()` frees it; a tokenizer it built does not need it.

`TokenizerBuilder.fromConfig(Map<String, ?>)` makes a builder from a map with what a [configuration file](../lindera-analysis/configuration.md) holds, without reading the environment. Each key can be left out: `Map.of()` is a builder without settings. A library should use it rather than `new TokenizerBuilder()`, so that its tokens do not depend on the environment.

```java
TokenizerBuilder builder = TokenizerBuilder.fromConfig(Map.of(
    "segmenter", Map.of("mode", "normal", "dictionary", "embedded://ipadic"),
    "token_filters", List.of(Map.of("kind", "lowercase"))));
```

`TokenizerBuilder.fromConfig(String)` takes the same as a JSON object. A configuration, or a `segmenter` in it, that is not an object throws a `LinderaException`. `build()` reports a dictionary, a mode or a filter that is invalid. Other mistakes, such as a key that is misspelled, are warnings on standard error, or in the log (logcat) on Android. See [Configuration in Code](../lindera-analysis/configuration.md#configuration-in-code) and [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

### Settings

Each setter returns the builder:

| Setter | What it sets |
| --- | --- |
| `setDictionary(String uri)` | The dictionary, loaded by `build` |
| `setDictionary(Dictionary dictionary)` | A dictionary that is loaded, in place of the one set before |
| `setUserDictionary(String uri)` | A user dictionary, which the tokenizer loads with the metadata of its dictionary |
| `setUserDictionary(UserDictionary userDictionary)` | A user dictionary that is loaded, in place of the one set before. It is one that was loaded for the dictionary of the builder |
| `setMode(Mode mode)` | The mode |
| `setKeepWhitespace(boolean)` | Whether whitespace is kept as tokens |
| `setSkipWhitespace(boolean)`, `resetSkipWhitespace()` | Whether whitespace between words is skipped, or the default of the dictionary |
| `setBreakCharacters(String)`, `resetBreakCharacters()` | The break characters, whose default is `・` with every dictionary. An unknown word does not cross from one of them to another character, and in decompose mode a word of the dictionary does not either. An empty text turns the rule off |
| `setSpacePenalty(boolean enabled)`, `setSpacePenalty(@Nullable Map<String, ?> penalty)` | The space penalty (Korean): `false` for none, `true` for the rules the dictionary ships, or a map with rules of the program, in the form of the JSON below; null is the default of the dictionary |
| `setSpacePenaltyJson(String json)` | The same as JSON: `true`, `false`, or an object such as `{"rules":[{"pos":["JKS"],"cost":6000}]}`; `null` or an empty text is the default of the dictionary |
| `appendCharacterFilter(String kind)`, `appendTokenFilter(String kind)` | A filter, by its name, without arguments ([Text Processing Pipeline](./text_processing_pipeline.md)) |
| `appendCharacterFilter(String kind, String argsJson)`, `appendTokenFilter(String kind, String argsJson)` | The same, with the arguments as a JSON object |
| `appendCharacterFilter(String kind, Map<String, ?> args)`, `appendTokenFilter(String kind, Map<String, ?> args)` | The same, with the arguments as values |
| `appendCharacterFilter(CharacterFilter filter)`, `appendTokenFilter(TokenFilter filter)` | A [character filter](#characterfilter) or a [token filter](#tokenfilter) that was made as an object |

The program can close an object it passed before the builder and its tokenizers, and pass it to other builders.

### Building

`build()` makes a tokenizer with the settings, and the builder can build more. It throws a `LinderaException` when the dictionary cannot be loaded, or a filter cannot be made.

## Tokenizer

### A tokenizer from a dictionary

`Tokenizer.create(Dictionary)` and `Tokenizer.create(Dictionary, TokenizerOptions)` make a tokenizer of a dictionary that is loaded, with no filter. `TokenizerOptions.builder()` sets the mode, a user dictionary and the space penalty (`spacePenalty`, as `setSpacePenalty` takes it, or `spacePenaltyJson`; the one that is set last counts):

```java
try (Dictionary dictionary = Dictionary.load("/path/to/lindera-ipadic");
    UserDictionary user = UserDictionary.loadFor("/path/to/userdic.csv", dictionary);
    Tokenizer tokenizer = Tokenizer.create(dictionary, TokenizerOptions.builder()
        .mode(Mode.DECOMPOSE)
        .userDictionary(user)
        .build())) {
  // ...
}
```

### Tokenizing

`tokenize(String text)` returns the tokens of a text, in a list that cannot be changed.

### The other forms

| Method | What it returns |
| --- | --- |
| `tokenizeSurfaces(String text)` | The surfaces of the tokens and their offsets (`SurfaceToken`), without the details of the dictionary, which the library then does not read |
| `tokenizeNBest(String text, int n)`, `tokenizeNBest(String text, int n, NBestOptions)` | The N best tokenizations, the best first (`NBestResult`) |
| `tokenizeBatch(List<String> texts)`, with `BatchOptions` | The tokens of each text |
| `tokenizeSurfacesBatch(List<String> texts)`, with `BatchOptions` | The surfaces of the tokens of each text |
| `tokenizeNBestBatch(List<String> texts, int n)`, with `NBestOptions` and `BatchOptions` | The N best tokenizations of each text |

`NBestOptions.builder()` sets `unique(true)`, for results that never share their segmentation, and `costThreshold(long)`, which leaves out a result that costs more than the best by more than it. `BatchOptions.builder().maxThreads(int)` sets the number of threads of the library a batch runs on; 0, the default, is as many as the system has processors. A batch runs on the first tokenizer of the library, which keeps those threads, so the batches of one tokenizer take turns.

The threads of a batch tokenize the texts and pack the tokens of each text into the bytes the Java library reads. The tokens are then made into Java values one text after the other, on the thread that called, so a batch is not the fastest way to tokenize many texts. With 1,024 texts of 144 characters on 32 processors, reading the surface and the details of every token, `tokenizeBatch` took about 25 ms, 1,024 calls of `tokenize` on one thread about 40 ms, and one tokenizer that 16 threads called `tokenize` on about 5.4 ms. Threads that share one `Tokenizer` are the way for many texts.

### Token

| Member | What it is |
| --- | --- |
| `surface()` | The surface |
| `start()`, `end()` | The range in the Java string (UTF-16 code units) |
| `byteStart()`, `byteEnd()` | The range in the UTF-8 of the text |
| `position()`, `positionLength()` | The position, and the number of positions the token spans |
| `wordId()` | The ID of the word in the dictionary, an unsigned 32-bit number in a `long` |
| `isUnknown()` | Whether the dictionary does not have the word |
| `details()` | The details of the word from the dictionary |
| `dependency()` | What the token filter `japanese_dependency` wrote, or empty |
| `static Builder builder(String surface, int start, int end, int position)` | A builder of a token of the program, for a [token filter](#tokenfilter) |

### SurfaceToken and NBestResult

`SurfaceToken` is a record of the surface and the four offsets of a token. `NBestResult` is a record of the tokens of a result and its cost, lower for a better one.

### Dependency

`Dependency` is a record of the number of the sentence, the number of the bunsetsu of the token in its sentence, the number of the bunsetsu it depends on (empty for the last bunsetsu of a sentence), the role of the token in its bunsetsu (`BunsetsuRole`: `HEAD`, `FUNCTION`, `HEAD_FUNCTION` or `OTHER`), and the score of the decision.

## CharacterFilter

A character filter on its own. See [Filters on Their Own](./text_processing_pipeline.md#filters-on-their-own) for a program that puts the parts together.

| Member | What it does |
| --- | --- |
| `static CharacterFilter create(String kind)`, `create(String kind, String argsJson)`, `create(String kind, Map<String, ?> args)` | Makes a filter from its name and its arguments, which are those `appendCharacterFilter` takes |
| `FilteredText apply(String text)` | Applies the filter to a text |
| `void close()` | Frees the filter |

A name that is no character filter, and arguments the filter cannot work with, are a `LinderaException` when the filter is made. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

A filter does not change after it is made. One filter can be used for any number of texts, by several threads at the same time, and in several builders.

### FilteredText

What a character filter made of a text. It is a Java value: there is nothing to close, and it does not need the filter.

| Member | What it is |
| --- | --- |
| `text()` | The filtered text |
| `correctStartOffset(int offset)` | Where the start of a token of `text()` is in the text before the filter. Both are indexes of a Java string, as `start()` of a token is. A negative offset is taken as 0, and one past the end as the end |
| `correctEndOffset(int offset)` | The same for the end of a token |

```java
FilteredText filtered = normalize.apply("㍿の本");
// The end of 株式会社, and that of ㍿.
int end = "株式会社".length();
System.out.println(filtered.text() + " " + end + " " + filtered.correctEndOffset(end));
```

This prints `株式会社の本 4 1`: `株式会社` is the first four characters of the filtered text, and `㍿` the first character of the text before it. The two methods differ in two cases. For an offset between the characters the filter wrote for one character, such as 2, inside `株式会社`, `correctStartOffset` gives 0, the start of `㍿`, and `correctEndOffset` 1, its end. Where the filter deleted characters, `correctStartOffset` gives the offset after these, and `correctEndOffset` the one before them: see [The start and the end of a token](../concepts/filters_in_each_language.md#the-start-and-the-end-of-a-token).

## TokenFilter

A token filter on its own. Like a `CharacterFilter`, it does not change after it is made.

| Member | What it does |
| --- | --- |
| `static TokenFilter create(String kind)`, `create(String kind, String argsJson)`, `create(String kind, Map<String, ?> args)` | Makes a filter from its name and its arguments, which are those `appendTokenFilter` takes |
| `List<Token> apply(List<Token> tokens, Dictionary dictionary)` | Applies the filter to tokens, in the order of the text, and returns the filtered tokens |
| `void close()` | Frees the filter |

A name that is no token filter, arguments the filter cannot work with, and a file that cannot be read, such as the `model` of `japanese_dependency`, are a `LinderaException` when the filter is made.

`dictionary` is the dictionary of the tokens: the filter reads its schema, which names the details, and its name, and does not look a word up. The tokens passed in stay as they are, and the ones returned share nothing with them.

The tokens are those of a tokenizer, or tokens the program makes:

```java
List<Token> tokens = List.of(
    Token.builder("東京", 0, 2, 0).details(List.of("名詞", "固有名詞", "地域", "一般")).build(),
    Token.builder("は", 2, 3, 1).details(List.of("助詞", "係助詞", "*", "*")).build());
List<Token> filtered = stopTags.apply(tokens, dictionary);
```

With a `japanese_stop_tags` filter of the tag `助詞,係助詞`, this leaves `東京`. For the tokens a program makes:

- `Token.builder` takes the surface, the start, the end and the position. The builder can set `positionLength` (1 unless it is set), `details`, `wordId`, `unknown` and `dependency`.
- No number is negative, `positionLength` is 1 or more, and the end is not less than the start. The filters carry the offsets as they are, also when they do not fit the surface.
- `byteStart()` and `byteEnd()` are -1, as the program does not give the offsets in UTF-8. They are -1 also in a token that a filter makes of such a token.

`apply` throws a `LinderaException` of the kind `INVALID_ARGUMENT` for a token that breaks one of these rules. `wordId` of the builder throws `IllegalArgumentException` for a number that is not an unsigned 32-bit one.

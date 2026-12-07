# Tokenizer API

The classes of the package `dev.lindera`. The classes that hold memory of the native library are `AutoCloseable` (see [Lifetimes](../lindera-java.md#lifetimes)); the others are values.

## Dictionary

| Member | What it does |
| --- | --- |
| `static Dictionary load(String uri)` | Loads a dictionary: a directory that holds a built dictionary, or `embedded://<name>` |
| `String name()`, `String encoding()` | The name and the encoding of the metadata of the dictionary |
| `void close()` | Frees it; a tokenizer made with it keeps what it needs of it |

## UserDictionary

| Member | What it does |
| --- | --- |
| `static UserDictionary loadFor(String uri, Dictionary dictionary)` | Loads a user dictionary (a CSV file of words, or a built user dictionary) with the metadata of a dictionary |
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

### Settings

Each setter returns the builder:

| Setter | What it sets |
| --- | --- |
| `setDictionary(String uri)` | The dictionary |
| `setUserDictionary(String uri)` | A user dictionary, which the tokenizer loads with the metadata of its dictionary |
| `setMode(Mode mode)` | The mode |
| `setKeepWhitespace(boolean)` | Whether whitespace is kept as tokens |
| `setSkipWhitespace(boolean)`, `resetSkipWhitespace()` | Whether whitespace between words is skipped, or the default of the dictionary |
| `setBreakCharacters(String)`, `resetBreakCharacters()` | The characters that break a word, or the default of the dictionary |
| `setSpacePenaltyJson(String json)` | The space penalty, as JSON: `true`, `false`, `null` or an object with the rules |
| `appendCharacterFilter(...)`, `appendTokenFilter(...)` | A filter ([Text Processing Pipeline](./text_processing_pipeline.md)) |

### Building

`build()` makes a tokenizer with the settings, and the builder can build more. It throws a `LinderaException` when the dictionary cannot be loaded, or a filter cannot be made.

## Tokenizer

### A tokenizer from a dictionary

`Tokenizer.create(Dictionary)` and `Tokenizer.create(Dictionary, TokenizerOptions)` make a tokenizer of a dictionary that is loaded, with no filter. `TokenizerOptions.builder()` sets the mode, a user dictionary and the space penalty:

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

### SurfaceToken and NBestResult

`SurfaceToken` is a record of the surface and the four offsets of a token. `NBestResult` is a record of the tokens of a result and its cost, lower for a better one.

### Dependency

`Dependency` is a record of the number of the sentence, the number of the bunsetsu of the token in its sentence, the number of the bunsetsu it depends on (empty for the last bunsetsu of a sentence), the role of the token in its bunsetsu (`BunsetsuRole`: `HEAD`, `FUNCTION`, `HEAD_FUNCTION` or `OTHER`), and the score of the decision.

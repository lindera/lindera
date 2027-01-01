# Tokenizer API

The functions and the types of `lindera.h` for tokenizing: the dictionary and the user dictionary, the mode, the builder, the tokenizer, the tokens, and the filters on their own. The rules they share (who frees an object, how an error is returned, how text is passed, which thread may call what) are in [Lindera C](../lindera-c.md#the-rules-of-the-api).

In the prototypes below, text is a pair of arguments, `const uint8_t *ptr, size_t len`: `len` bytes of UTF-8, with no NUL needed at the end.

## Versions and features

```c
const char *lindera_version(void);
uint32_t lindera_version_number(void);
uint32_t lindera_abi_version(void);
bool lindera_has_feature(const uint8_t *name, size_t name_len);
```

| Function | Returns |
| --- | --- |
| `lindera_version` | The version of Lindera, as static text that ends with a NUL (for example `"1.2.3"`) |
| `lindera_version_number` | `major * 10000 + minor * 100 + patch` (10203 for 1.2.3) |
| `lindera_abi_version` | The version of the binary interface of the library, to compare with `LINDERA_ABI_VERSION` |
| `lindera_has_feature` | Whether the library was built with a feature: `"train"`, `"dependency"`, `"embed-<dictionary>"` or `"embed-dependency-<dictionary>"`. `false` for a name that is no feature |

## Errors

```c
void lindera_error_free(LinderaError *error);
LinderaStatus lindera_error_status(const LinderaError *error);
LinderaStr lindera_error_message(const LinderaError *error);
const char *lindera_status_name(LinderaStatus status);
```

| Function | Returns |
| --- | --- |
| `lindera_error_status` | The status the failed call returned; `LINDERA_STATUS_OK` for `NULL` |
| `lindera_error_message` | The message, valid until the error is freed; no string (`ptr` is `NULL`) for `NULL` |
| `lindera_status_name` | The name of a status in lower case, as static text: `"ok"`, `"invalid_argument"`, `"dictionary"`, `"build"`, `"io"`, `"parse"`, `"validation"`, `"runtime"`, `"panic"`, or `"unknown"` for another value |

`lindera_error_free` frees an error; `NULL` does nothing.

## LinderaDictionary

A dictionary that is loaded.

```c
LinderaStatus lindera_dictionary_load(const uint8_t *uri, size_t uri_len,
                                      LinderaDictionary **out, LinderaError **error);
void lindera_dictionary_free(LinderaDictionary *dictionary);
LinderaStr lindera_dictionary_metadata_name(const LinderaDictionary *dictionary);
LinderaStr lindera_dictionary_metadata_encoding(const LinderaDictionary *dictionary);
```

`lindera_dictionary_load` loads the dictionary at `uri`: the path of a directory that holds a built dictionary, or `embedded://<name>` (for example `embedded://ipadic`) for a dictionary the library was built with. It fails with `LINDERA_STATUS_IO` when the path does not exist, and with `LINDERA_STATUS_DICTIONARY` when the library was not built with the embedded dictionary. A program that has the files of a dictionary in memory loads them with `lindera_dictionary_load_from_bytes` (see [Dictionaries in memory](./dictionary_management.md#dictionaries-in-memory)).

`lindera_dictionary_metadata_name` and `lindera_dictionary_metadata_encoding` return the name (`"ipadic"`) and the character encoding (`"UTF-8"`) the metadata of the dictionary records. The strings are valid until the dictionary is freed.

A dictionary that is loaded makes a tokenizer with [`lindera_tokenizer_new`](#a-tokenizer-from-a-dictionary) or, through a [builder](#settings), one with filters, and a user dictionary is loaded for it. The whole metadata of a dictionary (`lindera_dictionary_metadata`), with its schema, and building a dictionary are in [Dictionary Management](./dictionary_management.md).

## LinderaUserDictionary

A user dictionary: words a program adds to those of a dictionary.

```c
LinderaStatus lindera_user_dictionary_load_for(const uint8_t *uri, size_t uri_len,
                                               const LinderaDictionary *dictionary,
                                               LinderaUserDictionary **out,
                                               LinderaError **error);
void lindera_user_dictionary_free(LinderaUserDictionary *user_dictionary);
```

`lindera_user_dictionary_load_for` loads the file at `uri` for `dictionary`: a `.csv` file, which is built with the metadata of the dictionary and checked against its connection matrix, or a `.bin` file, a user dictionary that was built before. A line of a CSV that the dictionary cannot hold fails the call, and the message names the line and the surface (`line 2 (surface: '東京スカイツリー')`).

A line of the simplest CSV is a surface, a part of speech and a reading:

```csv
東京スカイツリー,カスタム名詞,トウキョウスカイツリー
```

With it, `東京スカイツリー` is one token, whose first detail is `カスタム名詞`.

Building a user dictionary into a `.bin` file, and loading one with a metadata in place of a dictionary (`lindera_user_dictionary_load`), are in [Dictionary Management](./dictionary_management.md#building-a-user-dictionary). So are the functions that load one [from memory](./dictionary_management.md#dictionaries-in-memory).

## LinderaPenalty and LinderaMode

A tokenizer runs in the normal mode, or in the decompose mode, which prefers the shorter words a long word is made of. The decompose mode has a penalty: a word of more characters than a threshold costs the penalty for each character over it, and words of kanji alone have a threshold and a penalty of their own.

```c
LinderaPenalty *lindera_penalty_new(void);
void lindera_penalty_free(LinderaPenalty *penalty);

LinderaMode *lindera_mode_normal(void);
LinderaMode *lindera_mode_decompose(const LinderaPenalty *penalty);
LinderaStatus lindera_mode_from_str(const uint8_t *name, size_t name_len, LinderaMode **out,
                                    LinderaError **error);
void lindera_mode_free(LinderaMode *mode);
```

`lindera_penalty_new` makes a penalty with the default values. Each value has a function that reads it, `lindera_penalty_<value>`, and one that sets it, `lindera_penalty_set_<value>`, which returns a `LinderaStatus`:

| Value | Type | Default | What it is |
| --- | --- | --- | --- |
| `kanji_penalty_length_threshold` | `size_t` | 2 | The number of characters over which a word of kanji alone is penalized |
| `kanji_penalty_length_penalty` | `int32_t` | 3000 | The cost of each character of such a word over the threshold |
| `other_penalty_length_threshold` | `size_t` | 7 | The number of characters over which another word is penalized |
| `other_penalty_length_penalty` | `int32_t` | 1700 | The cost of each character of such a word over the threshold |

`lindera_mode_normal` makes the normal mode and `lindera_mode_decompose` the decompose mode, with a copy of `penalty`; `NULL` is the default penalty. `lindera_mode_from_str` makes the mode a name stands for, `"normal"` or `"decompose"` (with the default penalty); another name is `LINDERA_STATUS_INVALID_ARGUMENT`.

| Function | Returns |
| --- | --- |
| `lindera_mode_name` | `"normal"` or `"decompose"`, as static text; `NULL` for `NULL` |
| `lindera_mode_penalty` | A copy of the penalty of a decompose mode, which the caller frees with `lindera_penalty_free`; `NULL` for the normal mode |
| `lindera_mode_is_normal`, `lindera_mode_is_decompose` | Whether the mode is that one |
| `lindera_mode_equals` | Whether two modes are both normal, or both decompose with the same penalty |

With IPADIC, `関西国際空港限定トートバッグ` gives:

| Mode | Tokens |
| --- | --- |
| Normal | `関西国際空港` / `限定` / `トートバッグ` |
| Decompose, with the default penalty | `関西` / `国際` / `空港` / `限定` / `トートバッグ` |
| Decompose, with `other_penalty_length_threshold` 4 and `other_penalty_length_penalty` 3000 | `関西` / `国際` / `空港` / `限定` / `トー` / `トバッグ` |
| Decompose, with both penalties 0 | `関西国際空港` / `限定` / `トートバッグ` |

## LinderaTokenizerBuilder

A builder collects the settings of a tokenizer. The functions that change a builder must not run at the same time on the same builder.

### Making and freeing

```c
LinderaStatus lindera_tokenizer_builder_new(LinderaTokenizerBuilder **out, LinderaError **error);
LinderaStatus lindera_tokenizer_builder_from_file(const uint8_t *path, size_t path_len,
                                                  LinderaTokenizerBuilder **out,
                                                  LinderaError **error);
LinderaStatus lindera_tokenizer_builder_from_config(const uint8_t *config_json,
                                                    size_t config_json_len,
                                                    LinderaTokenizerBuilder **out,
                                                    LinderaError **error);
void lindera_tokenizer_builder_free(LinderaTokenizerBuilder *builder);
```

`lindera_tokenizer_builder_new` makes a builder with the default settings, or with those of the file that the environment variable [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) names, and `lindera_tokenizer_builder_from_file` one from a YAML configuration file.

`lindera_tokenizer_builder_from_config` makes a builder from a configuration, without reading the environment. `config_json` is a JSON object with what a [configuration file](../lindera-analysis/configuration.md) holds, such as `{"segmenter":{"dictionary":"embedded://ipadic"},"token_filters":[{"kind":"lowercase"}]}`; an empty text and `{}` are a builder without settings. A library should use it rather than `lindera_tokenizer_builder_new`, so that its tokens do not depend on the environment. A text, or a `segmenter` in it, that is not a JSON object is `LINDERA_STATUS_INVALID_ARGUMENT`; building the tokenizer reports a dictionary, a mode or a filter that is invalid. Other mistakes, such as a key that is misspelled, are warnings on standard error. See [Configuration in Code](../lindera-analysis/configuration.md#configuration-in-code) and [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

### Settings

Each of these functions returns a `LinderaStatus` and takes `LinderaError **error` as its last argument.

| Function | Arguments | What it sets |
| --- | --- | --- |
| `lindera_tokenizer_builder_set_dictionary` | `uri` | The dictionary: a path, or `embedded://<name>`. It is loaded when the tokenizer is built |
| `lindera_tokenizer_builder_set_dictionary_instance` | `const LinderaDictionary *dictionary` | A dictionary that is loaded, in place of the one set before |
| `lindera_tokenizer_builder_set_mode` | `const LinderaMode *mode` | The mode, of which the builder takes a copy. The default is the normal mode |
| `lindera_tokenizer_builder_set_user_dictionary` | `uri` | The user dictionary: the path of a `.csv` or of a `.bin` file. It is loaded when the tokenizer is built |
| `lindera_tokenizer_builder_set_user_dictionary_instance` | `const LinderaUserDictionary *user_dictionary` | A user dictionary that is loaded, in place of the one set before |
| `lindera_tokenizer_builder_set_space_penalty` | `json` | The left-space penalty (Korean), as JSON text: `null` or an empty text for the default (the rules the dictionary ships, if any), `false` for no penalty, `true` for the rules of the dictionary, which must ship some, or an object such as `{"rules":[{"pos":["JKS"],"cost":6000}]}` |
| `lindera_tokenizer_builder_set_keep_whitespace` | `bool keep_whitespace` | Whether whitespace tokens are in the output. Kept whitespace also stays in the lattice, so the other tokens can differ from those of the default output |
| `lindera_tokenizer_builder_set_skip_whitespace` | `bool skip_whitespace` | Whether whitespace is skipped in the lattice: `true` connects the words on either side directly, as MeCab does; `false` keeps the whitespace as a node of its own, which is still left out of the output. It has no effect while whitespace tokens are kept |
| `lindera_tokenizer_builder_reset_skip_whitespace` | | Removes that setting, so that the default of the dictionary applies (skipping, except with SudachiDict) |
| `lindera_tokenizer_builder_set_break_characters` | `break_characters` | The break characters: no unknown word, nor, in decompose mode, any word of the dictionary, crosses a boundary between one of them and another character. An empty text turns the rule off, which gives the segmentation of MeCab |
| `lindera_tokenizer_builder_reset_break_characters` | | Removes that setting, so that the default (`・`) applies |
| `lindera_tokenizer_builder_append_character_filter` | `kind`, `args_json` | Appends a character filter |
| `lindera_tokenizer_builder_append_character_filter_instance` | `const LinderaCharacterFilter *filter` | Appends a character filter that is already made |
| `lindera_tokenizer_builder_append_token_filter` | `kind`, `args_json` | Appends a token filter |
| `lindera_tokenizer_builder_append_token_filter_instance` | `const LinderaTokenFilter *filter` | Appends a token filter that is already made |

`kind` is the name of a filter, and `args_json` its arguments as a JSON object; an empty text (`NULL, 0`) is no arguments. Text that is not a JSON object is `LINDERA_STATUS_INVALID_ARGUMENT`. The filters run in the order they were appended. A name that is no filter, and arguments a filter cannot work with, are reported when the tokenizer is built. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration). [Text Processing Pipeline](./text_processing_pipeline.md) shows the filters at work, and all of them are listed with their arguments in [Filters](../lindera-analysis/filters.md).

The functions that end with `_instance` take an object the program made ([`LinderaDictionary`](#linderadictionary), [`LinderaUserDictionary`](#linderauserdictionary), [`LinderaCharacterFilter`](#linderacharacterfilter), [`LinderaTokenFilter`](#linderatokenfilter)). The builder takes what it needs of it: the program still frees the object, before or after the builder and its tokenizers. A dictionary is not loaded again.

With IPADIC, the break characters and the skipping of whitespace give:

| Text | Setting | Tokens |
| --- | --- | --- |
| `レノン・ジョン` | Default (`・` is a break character) | `レノン` / `・` / `ジョン` |
| `レノン・ジョン` | `set_break_characters` with an empty text | `レノン・ジョン` |
| `Google が 新しい` | Default (whitespace skipped) | `が` is a particle (`助詞`) |
| `Google が 新しい` | `set_skip_whitespace(false)` | `が` is a conjunction (`接続詞`) |

### Building

```c
LinderaStatus lindera_tokenizer_builder_build(const LinderaTokenizerBuilder *builder,
                                              LinderaTokenizer **out, LinderaError **error);
```

Builds a tokenizer from the settings. The builder is not changed and can build again; the tokenizer does not need it afterwards. It fails when no dictionary is set, when the dictionary cannot be loaded, or when a setting or a filter is not valid.

## LinderaTokenizer

### A tokenizer from a dictionary

```c
LinderaStatus lindera_tokenizer_new(const LinderaDictionary *dictionary, const LinderaMode *mode,
                                    const LinderaUserDictionary *user_dictionary,
                                    const uint8_t *space_penalty_json,
                                    size_t space_penalty_json_len, LinderaTokenizer **out,
                                    LinderaError **error);
```

Makes a tokenizer from a dictionary that is loaded, without a builder. `mode` is the mode, and `NULL` the normal mode. `user_dictionary` is a user dictionary, and `NULL` none. `space_penalty_json` is the left-space penalty, in the forms `lindera_tokenizer_builder_set_space_penalty` takes; an empty text (`NULL, 0`) is the default of the dictionary. The tokenizer takes what it needs of the three objects, which the program still frees, before or after the tokenizer.

A tokenizer made this way has no filters; a builder makes one with filters.

```c
LinderaDictionary *dictionary = NULL;
LinderaMode *mode = lindera_mode_decompose(NULL);
LinderaTokenizer *tokenizer = NULL;

lindera_dictionary_load(uri, uri_len, &dictionary, &error);
lindera_tokenizer_new(dictionary, mode, NULL, NULL, 0, &tokenizer, &error);
lindera_mode_free(mode);
lindera_dictionary_free(dictionary);
```

### A copy of a tokenizer

```c
LinderaStatus lindera_tokenizer_clone(const LinderaTokenizer *tokenizer, LinderaTokenizer **out,
                                      LinderaError **error);
```

Makes a tokenizer with the same dictionary, mode, filters and settings, which gives the same tokens. The calls on one tokenizer take turns, so threads that tokenize in parallel each need a tokenizer of their own, and a copy is one that does not load the dictionary again: it shares the dictionary of the tokenizer it was made from, and has a copy of its user dictionary. The program frees each of the two with `lindera_tokenizer_free`, in any order.

```c
LinderaTokenizer *copy = NULL;

/* One for each thread. */
lindera_tokenizer_clone(tokenizer, &copy, &error);
/* ... */
lindera_tokenizer_free(copy);
```

### Tokenizing

```c
LinderaStatus lindera_tokenizer_tokenize(const LinderaTokenizer *tokenizer,
                                         const uint8_t *text, size_t text_len,
                                         LinderaResult **out_result, LinderaTokens *out_tokens,
                                         LinderaError **error);
void lindera_tokenizer_free(LinderaTokenizer *tokenizer);
void lindera_result_free(LinderaResult *result);
```

`lindera_tokenizer_tokenize` tokenizes `text`. On success it stores a result in `out_result` and fills `out_tokens`:

```c
LinderaResult *result = NULL;
LinderaTokens tokens;

if (lindera_tokenizer_tokenize(tokenizer, text, text_len, &result, &tokens, &error) ==
    LINDERA_STATUS_OK) {
    for (size_t i = 0; i < tokens.len; i++) {
        const LinderaToken *token = &tokens.tokens[i];
        /* ... */
    }
    lindera_result_free(result);
}
```

Everything `tokens` points to (the tokens, their details, their strings) belongs to the result, and is valid until `lindera_result_free`. The program frees the result once; the result outlives the tokenizer. A text without a token gives a result whose `len` is 0. On a failure, `*out_result` is `NULL` and `out_tokens->len` is 0.

Several threads may call `lindera_tokenizer_tokenize` with the same tokenizer at the same time; the calls take turns. To tokenize in parallel, each thread has [a copy](#a-copy-of-a-tokenizer).

### The other forms

Every form gives one result, which owns all its arrays and is freed once with `lindera_result_free`, and fills one struct; on a failure the result is `NULL` and the `len` of the struct is 0.

| Function | Arguments after the tokenizer | Fills |
| --- | --- | --- |
| `lindera_tokenizer_tokenize` | `text` | `LinderaTokens` |
| `lindera_tokenizer_tokenize_surfaces` | `text` | `LinderaSurfaces` |
| `lindera_tokenizer_tokenize_nbest` | `text`, `size_t n`, `bool unique`, `const int64_t *cost_threshold` | `LinderaNbest` |
| `lindera_tokenizer_tokenize_batch` | `const LinderaStr *texts`, `size_t texts_len`, `size_t max_threads` | `LinderaTokensBatch` |
| `lindera_tokenizer_tokenize_surfaces_batch` | `texts`, `texts_len`, `max_threads` | `LinderaSurfacesBatch` |
| `lindera_tokenizer_tokenize_nbest_batch` | `texts`, `texts_len`, `n`, `unique`, `cost_threshold`, `max_threads` | `LinderaNbestBatch` |

Each takes `LinderaResult **out_result`, a pointer to the struct it fills and `LinderaError **error` as its last three arguments.

**The surfaces alone.** `lindera_tokenizer_tokenize_surfaces` gives the surface and the position of each token, without the details: the fast way for a program that needs the words and no part of speech. The surfaces are those `lindera_tokenizer_tokenize` gives.

**The N best.** `lindera_tokenizer_tokenize_nbest` gives up to `n` tokenizations, the best first, each with its cost. `unique` leaves out a tokenization whose word boundaries are those of one before it. `cost_threshold` is `NULL`, or points to a number: tokenizations that cost more than the best one plus that number are left out.

```c
LinderaResult *result = NULL;
LinderaNbest nbest;

if (lindera_tokenizer_tokenize_nbest(tokenizer, text, text_len, 3, false, NULL, &result, &nbest,
                                     &error) == LINDERA_STATUS_OK) {
    for (size_t i = 0; i < nbest.len; i++) {
        const LinderaNbestResult *candidate = &nbest.results[i];
        /* candidate->cost, and candidate->tokens.tokens[j] for j < candidate->tokens.len */
    }
    lindera_result_free(result);
}
```

**Several texts.** The batch forms tokenize each of `texts_len` texts as the form for one text does, on up to `max_threads` threads; 0 is the number of threads the system reports. `texts[i]` is a `LinderaStr`, a pointer and a length. The threads also pack the tokens of their texts into the form of the result, and the calling thread joins them into the one block of the result. The struct they fill has one entry for each text, in the order of `texts`, and the first text that fails, in that order, fails the call.

```c
LinderaStr texts[2] = {{first, first_len}, {second, second_len}};
LinderaResult *result = NULL;
LinderaTokensBatch batch;

if (lindera_tokenizer_tokenize_batch(tokenizer, texts, 2, 0, &result, &batch, &error) ==
    LINDERA_STATUS_OK) {
    for (size_t i = 0; i < batch.len; i++) {
        const LinderaTokens *tokens = &batch.texts[i];
        /* tokens->tokens[j] for j < tokens->len */
    }
    lindera_result_free(result);
}
```

### LinderaTokens

| Field | Type | What it is |
| --- | --- | --- |
| `tokens` | `const LinderaToken *` | The tokens, in the order of the text. `NULL` when `len` is 0 |
| `len` | `size_t` | The number of tokens |
| `arena` | `LinderaStr` | The one block of bytes every string of the result points into. A program that copies the strings can copy this block once, and find each string by its distance from `arena.ptr`. The lists of one result (the texts of a batch, the tokenizations of an N-best result) give the same block, in which the bytes of one list are one run |

### LinderaToken

| Field | Type | What it is |
| --- | --- | --- |
| `surface` | `LinderaStr` | The surface form |
| `byte_start` | `size_t` | Where the token starts in the text, in bytes |
| `byte_end` | `size_t` | Where the token ends in the text (exclusive), in bytes |
| `position` | `size_t` | The position of the token among the tokens, from 0 |
| `position_length` | `size_t` | The number of positions the token spans: 1, or more for a token that a token filter made of several or kept beside its parts |
| `details` | `const LinderaStr *` | The details: the fields of the word in the dictionary (the part of speech, the reading and so on) |
| `details_len` | `size_t` | The number of details |
| `dependency` | `const LinderaTokenDependency *` | The dependency of the token, or `NULL` unless the token filter `japanese_dependency` wrote one |
| `word_id` | `uint32_t` | The ID of the word in the dictionary |
| `flags` | `uint32_t` | Bits. `LINDERA_TOKEN_FLAG_UNKNOWN` is set when the word is not in the dictionary |

A word that is not in the dictionary has the details of its line of the unknown word definition (`名詞,一般,*,*,*,*,*,*,*` for a katakana word with IPADIC).

### LinderaSurfaces and LinderaSurface

`LinderaSurfaces` has `surfaces` (`const LinderaSurface *`, `NULL` when `len` is 0), `len` and `arena`, as `LinderaTokens` has.

| Field of `LinderaSurface` | Type | What it is |
| --- | --- | --- |
| `surface` | `LinderaStr` | The surface form |
| `byte_start` | `size_t` | Where the token starts in the text, in bytes |
| `byte_end` | `size_t` | Where the token ends in the text (exclusive), in bytes |

### LinderaNbest and LinderaNbestResult

`LinderaNbest` has `results` (`const LinderaNbestResult *`, `NULL` when `len` is 0) and `len`.

| Field of `LinderaNbestResult` | Type | What it is |
| --- | --- | --- |
| `tokens` | `LinderaTokens` | The tokens of this tokenization |
| `cost` | `int64_t` | Its cost: the lower, the better |

### The batches

`LinderaTokensBatch`, `LinderaSurfacesBatch` and `LinderaNbestBatch` have `texts` and `len`: `texts[i]` is the `LinderaTokens`, the `LinderaSurfaces` or the `LinderaNbest` of the text `i`. `texts` is `NULL` when `len` is 0.

### LinderaTokenDependency

What the token filter `japanese_dependency` writes: the bunsetsu of a token, and the bunsetsu that one depends on. See [Token Filter](../lindera-dependency/token_filter.md) for the filter and its model.

| Field | Type | What it is |
| --- | --- | --- |
| `score` | `double` | The score of the decision that attached the bunsetsu to its head |
| `sentence` | `uint32_t` | The number of the sentence in the text, from 0 |
| `bunsetsu` | `uint32_t` | The number of the bunsetsu of the token in its sentence, from 0 |
| `head` | `uint32_t` | The number of the bunsetsu that one depends on, or `LINDERA_NO_HEAD` for the last bunsetsu of a sentence |
| `role` | `LinderaBunsetsuRole` | What the token is in its bunsetsu: `LINDERA_BUNSETSU_ROLE_HEAD`, `_FUNCTION`, `_HEAD_FUNCTION` or `_OTHER` |

`lindera_bunsetsu_role_name` returns the name of a role as static text: `"head"`, `"function"`, `"head_function"` or `"other"`.

The filter takes the path of a model file as its argument:

```c
static const char kind[] = "japanese_dependency";
static const char args[] = "{\"model\":\"/path/to/ipadic.model\"}";

lindera_tokenizer_builder_append_token_filter(builder, (const uint8_t *)kind, strlen(kind),
                                              (const uint8_t *)args, strlen(args), &error);
```

## LinderaCharacterFilter

A character filter on its own. See [Filters on Their Own](./text_processing_pipeline.md#filters-on-their-own) for a program that puts the parts together.

```c
LinderaStatus lindera_character_filter_new(const uint8_t *kind, size_t kind_len,
                                           const uint8_t *args_json, size_t args_json_len,
                                           LinderaCharacterFilter **out, LinderaError **error);
LinderaStatus lindera_character_filter_apply(const LinderaCharacterFilter *filter,
                                             const uint8_t *text, size_t text_len,
                                             LinderaFilteredText **out, LinderaError **error);
void lindera_character_filter_free(LinderaCharacterFilter *filter);
```

`lindera_character_filter_new` makes a filter from its name and its arguments, which are those `lindera_tokenizer_builder_append_character_filter` takes. A name that is no character filter and arguments the filter cannot work with fail here. `lindera_character_filter_apply` applies the filter to a text and stores a filtered text in `out`.

A filter does not change after it is made. One filter can be used for any number of texts, by several threads at the same time, and in several builders.

## LinderaFilteredText

What a character filter made of a text. It needs neither the filter nor the text it was made from.

```c
LinderaStr lindera_filtered_text_text(const LinderaFilteredText *filtered_text);
size_t lindera_filtered_text_correct_start_offset(const LinderaFilteredText *filtered_text,
                                                  size_t offset);
size_t lindera_filtered_text_correct_end_offset(const LinderaFilteredText *filtered_text,
                                                size_t offset);
LinderaOffsetCorrections
lindera_filtered_text_corrections(const LinderaFilteredText *filtered_text);
LinderaStatus
lindera_filtered_text_corrections_utf16(const LinderaFilteredText *filtered_text,
                                        const uint8_t *original, size_t original_len,
                                        LinderaOffsetCorrections *out, LinderaError **error);
void lindera_filtered_text_free(LinderaFilteredText *filtered_text);
```

| Function | Returns |
| --- | --- |
| `lindera_filtered_text_text` | The filtered text, valid until the object is freed; no string (`ptr` is `NULL`) for `NULL` |
| `lindera_filtered_text_correct_start_offset` | Where the start of a token of the filtered text is in the text before the filter. Both are in bytes, as `byte_start` of a token is. An offset past the end is taken as the end. 0 for `NULL` |
| `lindera_filtered_text_correct_end_offset` | The same for the end of a token. The two differ where the filter deleted characters (see [The start and the end of a token](../concepts/filters_in_each_language.md#the-start-and-the-end-of-a-token)) |
| `lindera_filtered_text_corrections` | The same corrections as a table (below), valid until the object is freed; no entry for `NULL` |
| `lindera_filtered_text_corrections_utf16` | A status, and in `out` the table in code units of UTF-16 (below), valid until the object is freed |

```c
static const char kind[] = "unicode_normalize";
static const char args[] = "{\"kind\":\"nfkc\"}";
static const char text[] = "㍿の本";
LinderaCharacterFilter *normalize = NULL;
LinderaFilteredText *filtered = NULL;

lindera_character_filter_new((const uint8_t *)kind, strlen(kind), (const uint8_t *)args, strlen(args),
                             &normalize, &error);
lindera_character_filter_apply(normalize, (const uint8_t *)text, strlen(text), &filtered, &error);
/* lindera_filtered_text_text(filtered) is 株式会社の本, and
 * lindera_filtered_text_correct_end_offset(filtered, 12) is 3. */
```

`株式会社` takes the bytes 0 to 12 of the filtered text, and `㍿` the bytes 0 to 3 of the text before it, so the end 12 is corrected to 3.

The table is for a program that copies the filtered text out of the library, such as a binding for another language, and corrects offsets without it. `LinderaOffsetCorrections` has the entries (`corrections`) and their number (`len`):

| Field of `LinderaOffsetCorrection` | Type | What it is |
| --- | --- | --- |
| `offset` | `size_t` | From which offset of the filtered text on the entry applies |
| `start` | `size_t` | That offset in the text before the filter, when a token starts there |
| `end` | `size_t` | The same, when a token ends there. It is less than `start` where the filter deleted characters. In UTF-16 it can also be more |

An offset belongs to the last entry whose `offset` is not greater, and is corrected to `start` plus the difference of the two when it is the start of a token, and to `end` plus the difference when it is the end of one. Take an offset past the end of the filtered text as the end first.

`lindera_filtered_text_corrections_utf16` gives the table for a program whose strings count UTF-16. `original` is the text the filter was applied to, which the object does not keep. UTF-16 cannot point inside a character, so where the filter replaced a character by several, a start between these is moved to the start of the character, and an end to its end.

## LinderaTokenFilter

A token filter on its own. Like a `LinderaCharacterFilter`, it does not change after it is made.

```c
LinderaStatus lindera_token_filter_new(const uint8_t *kind, size_t kind_len,
                                       const uint8_t *args_json, size_t args_json_len,
                                       LinderaTokenFilter **out, LinderaError **error);
LinderaStatus lindera_token_filter_apply(const LinderaTokenFilter *filter,
                                         const LinderaToken *tokens, size_t tokens_len,
                                         const LinderaDictionary *dictionary,
                                         LinderaResult **out_result, LinderaTokens *out_tokens,
                                         LinderaError **error);
void lindera_token_filter_free(LinderaTokenFilter *filter);
```

`lindera_token_filter_new` makes a filter from its name and its arguments, which are those `lindera_tokenizer_builder_append_token_filter` takes. A name that is no token filter, arguments the filter cannot work with, and a file that cannot be read, such as the `model` of `japanese_dependency`, fail here.

`lindera_token_filter_apply` applies the filter to `tokens_len` tokens, in the order of the text, and stores a result and its tokens as `lindera_tokenizer_tokenize` does. `dictionary` is the dictionary of the tokens: the filter reads its schema, which names the details, and its name, and does not look a word up. The tokens passed in, and what they point to, are read during the call and stay as they are. The new result has copies of all it holds, so it does not need them afterwards.

The tokens are those of a result (`tokens.tokens`, `tokens.len`), or tokens the program fills itself. For the program's own tokens:

- `position_length` is 1 or more. Every other field may be 0 or `NULL`.
- A string is UTF-8, without a NUL at its end, and `flags` is 0 or `LINDERA_TOKEN_FLAG_UNKNOWN`.
- `byte_end` is not less than `byte_start`. The filters carry the offsets as they are, also when they do not fit the surface.

A token that breaks one of these rules, or has a `role` that is none, fails the call with `LINDERA_STATUS_INVALID_ARGUMENT`, and the message has the index of the token.

```c
LinderaStr details[4] = {
    {(const uint8_t *)"名詞", 6}, {(const uint8_t *)"数", 3},
    {(const uint8_t *)"*", 1},    {(const uint8_t *)"*", 1},
};
LinderaToken token;

/* Everything the program does not set is 0 or NULL. */
memset(&token, 0, sizeof(token));
token.surface.ptr = (const uint8_t *)"一〇";
token.surface.len = 6;
token.byte_end = 6;
token.position_length = 1;
token.details = details;
token.details_len = 4;

/* The token and the strings live until the call returns. */
lindera_token_filter_apply(filter, &token, 1, dictionary, &result, &tokens, &error);
```

### Offsets in UTF-16

A program whose strings count UTF-16, such as a binding for another language, passes the offsets of the tokens in UTF-16 next to those in bytes:

```c
#define LINDERA_NO_OFFSET ~(size_t)0

typedef struct LinderaUtf16Range { size_t start; size_t end; } LinderaUtf16Range;
typedef struct LinderaUtf16Tokens {
    LinderaTokens tokens;
    const LinderaUtf16Range *ranges;
} LinderaUtf16Tokens;

LinderaStatus lindera_token_filter_apply_utf16(const LinderaTokenFilter *filter,
                                               const LinderaToken *tokens,
                                               const LinderaUtf16Range *ranges, size_t tokens_len,
                                               const LinderaDictionary *dictionary,
                                               LinderaResult **out_result,
                                               LinderaUtf16Tokens *out_tokens,
                                               LinderaError **error);
```

`ranges` has the offsets of each token, `tokens_len` of them, and `out_tokens->ranges` those of each filtered token. The filter gives what `lindera_token_filter_apply` gives, and a token keeps both kinds of offsets.

A token the program made may have no offsets in bytes: its `byte_start` and its `byte_end` are `LINDERA_NO_OFFSET`. The filters then compare its offsets in UTF-16. A filtered token that was made of such a token has no offsets in bytes either. The rule for `byte_end` above holds for the `end` of a range too.

## The layout of the structs

The structs of the header have a fixed layout, which is part of the binary interface: a program in another language reads them by their offsets. A change of a layout changes `LINDERA_ABI_VERSION`. On a 64-bit system their sizes are:

| Struct | Bytes |
| --- | --- |
| `LinderaStr`, `LinderaStrs` | 16 |
| `LinderaFile` | 32 |
| `LinderaToken` | 80 |
| `LinderaTokenDependency` | 24 |
| `LinderaOffsetCorrection` | 24 |
| `LinderaOffsetCorrections` | 16 |
| `LinderaUtf16Range` | 16 |
| `LinderaUtf16Tokens` | 40 |
| `LinderaTokens`, `LinderaSurface`, `LinderaSurfaces` | 32 |
| `LinderaNbestResult` | 40 |
| `LinderaNbest`, `LinderaTokensBatch`, `LinderaSurfacesBatch`, `LinderaNbestBatch` | 16 |

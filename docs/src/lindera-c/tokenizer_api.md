# Tokenizer API

The functions and the types of `lindera.h` for tokenizing: the dictionary, the builder, the tokenizer and the tokens. The rules they share (who frees an object, how an error is returned, how text is passed, which thread may call what) are in [Lindera C](../lindera-c.md#the-rules-of-the-api).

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
| `lindera_version` | The version of Lindera, as static text that ends with a NUL (`"7.3.0"`) |
| `lindera_version_number` | `major * 10000 + minor * 100 + patch` (70300 for 7.3.0) |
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

`lindera_dictionary_load` loads the dictionary at `uri`: the path of a directory that holds a built dictionary, or `embedded://<name>` (for example `embedded://ipadic`) for a dictionary the library was built with. It fails with `LINDERA_STATUS_IO` when the path does not exist, and with `LINDERA_STATUS_DICTIONARY` when the library was not built with the embedded dictionary.

`lindera_dictionary_metadata_name` and `lindera_dictionary_metadata_encoding` return the name (`"ipadic"`) and the character encoding (`"UTF-8"`) the metadata of the dictionary records. The strings are valid until the dictionary is freed.

In this version a tokenizer is built from the URI of a dictionary, which the builder loads; a tokenizer from a `LinderaDictionary` follows.

## LinderaTokenizerBuilder

A builder collects the settings of a tokenizer. The functions that change a builder must not run at the same time on the same builder.

### Making and freeing

```c
LinderaStatus lindera_tokenizer_builder_new(LinderaTokenizerBuilder **out, LinderaError **error);
LinderaStatus lindera_tokenizer_builder_from_file(const uint8_t *path, size_t path_len,
                                                  LinderaTokenizerBuilder **out,
                                                  LinderaError **error);
void lindera_tokenizer_builder_free(LinderaTokenizerBuilder *builder);
```

`lindera_tokenizer_builder_new` makes a builder with the default settings, and `lindera_tokenizer_builder_from_file` one from a YAML configuration file.

### Settings

Each of these functions returns a `LinderaStatus` and takes `LinderaError **error` as its last argument.

| Function | Arguments | What it sets |
| --- | --- | --- |
| `lindera_tokenizer_builder_set_dictionary` | `uri` | The dictionary: a path, or `embedded://<name>`. It is loaded when the tokenizer is built |
| `lindera_tokenizer_builder_set_keep_whitespace` | `bool keep_whitespace` | Whether whitespace tokens are in the output. Kept whitespace also stays in the lattice, so the other tokens can differ from those of the default output |
| `lindera_tokenizer_builder_set_skip_whitespace` | `bool skip_whitespace` | Whether whitespace is skipped in the lattice: `true` connects the words on either side directly, as MeCab does; `false` keeps the whitespace as a node of its own, which is still left out of the output. It has no effect while whitespace tokens are kept |
| `lindera_tokenizer_builder_reset_skip_whitespace` | | Removes that setting, so that the default of the dictionary applies (skipping, except with SudachiDict) |
| `lindera_tokenizer_builder_set_break_characters` | `break_characters` | The break characters: no unknown word, nor, in decompose mode, any word of the dictionary, crosses a boundary between one of them and another character. An empty text turns the rule off, which gives the segmentation of MeCab |
| `lindera_tokenizer_builder_reset_break_characters` | | Removes that setting, so that the default (`・`) applies |
| `lindera_tokenizer_builder_append_character_filter` | `kind`, `args_json` | Appends a character filter |
| `lindera_tokenizer_builder_append_token_filter` | `kind`, `args_json` | Appends a token filter |

`kind` is the name of a filter, and `args_json` its arguments as a JSON object; an empty text (`NULL, 0`) is no arguments. Text that is not a JSON object is `LINDERA_STATUS_INVALID_ARGUMENT`. The filters run in the order they were appended. A name or arguments a filter does not accept are reported when the tokenizer is built. The filters and their arguments are listed in [Filters](../lindera-analysis/filters.md).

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

Several threads may call `lindera_tokenizer_tokenize` with the same tokenizer at the same time; the calls take turns.

### LinderaTokens

| Field | Type | What it is |
| --- | --- | --- |
| `tokens` | `const LinderaToken *` | The tokens, in the order of the text. `NULL` when `len` is 0 |
| `len` | `size_t` | The number of tokens |
| `arena` | `LinderaStr` | The one block of bytes every string of these tokens points into. A program that copies the strings can copy this block once, and find each string by its distance from `arena.ptr` |

### LinderaToken

| Field | Type | What it is |
| --- | --- | --- |
| `surface` | `LinderaStr` | The surface form |
| `byte_start` | `size_t` | Where the token starts in the text, in bytes |
| `byte_end` | `size_t` | Where the token ends in the text (exclusive), in bytes |
| `position` | `size_t` | The position of the token among the tokens, from 0 |
| `details` | `const LinderaStr *` | The details: the fields of the word in the dictionary (the part of speech, the reading and so on) |
| `details_len` | `size_t` | The number of details |
| `dependency` | `const LinderaTokenDependency *` | The dependency of the token, or `NULL` unless the token filter `japanese_dependency` wrote one |
| `word_id` | `uint32_t` | The ID of the word in the dictionary |
| `flags` | `uint32_t` | Bits. `LINDERA_TOKEN_FLAG_UNKNOWN` is set when the word is not in the dictionary |

A word that is not in the dictionary has the details of its line of the unknown word definition (`名詞,一般,*,*,*,*,*,*,*` for a katakana word with IPADIC).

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

## The layout of the structs

`LinderaStr`, `LinderaToken`, `LinderaTokenDependency` and `LinderaTokens` have a fixed layout, which is part of the binary interface: a program in another language reads them by their offsets. On a 64-bit system their sizes are 16, 72, 24 and 32 bytes. A change of a layout changes `LINDERA_ABI_VERSION`.

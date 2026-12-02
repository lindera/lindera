/*
 * lindera.h: the C API of Lindera, a morphological analysis library.
 *
 * The rules every function follows:
 *
 * - An object is an opaque struct behind a pointer. The functions that end in
 *   _new, _load, _from_* or _build make one, and lindera_<type>_free frees it.
 *   Freeing NULL does nothing. No other function takes the ownership of an
 *   argument.
 * - A function that can fail returns a LinderaStatus (LINDERA_STATUS_OK is 0)
 *   and takes `LinderaError **error` as its last argument. When it fails and
 *   `error` is not NULL, it stores an error object there, which the caller
 *   frees with lindera_error_free. Nothing is kept per thread.
 * - Text goes in as a pointer and a length: UTF-8, with no NUL needed at the
 *   end. Text that is not UTF-8 is LINDERA_STATUS_INVALID_ARGUMENT.
 * - Text comes out as a LinderaStr, which borrows from the object it was read
 *   from: it is valid until that object is freed, and does not end with a
 *   NUL. Only static text (a version, the name of a status) is a
 *   `const char *`.
 * - Any thread may use or free any object. Functions that take a `const`
 *   pointer may run at the same time on the same object; the others need the
 *   caller to keep them apart.
 * - A panic inside the library does not leave it: the function returns
 *   LINDERA_STATUS_PANIC, or the value its comment gives.
 *
 * The interface is experimental: it can change in a minor version of
 * Lindera, and LINDERA_ABI_VERSION changes with it. Compare
 * lindera_abi_version() with LINDERA_ABI_VERSION when the program starts.
 */

#ifndef LINDERA_H
#define LINDERA_H

/* Made by cbindgen from the sources of lindera-c (make header-lindera-c). Do not edit. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

/**
 * The `head` of the last bunsetsu of a sentence, which depends on no other.
 */
#define LINDERA_NO_HEAD UINT32_MAX

/**
 * The bit of `LinderaToken.flags` that is set when the word is not in the
 * dictionary.
 */
#define LINDERA_TOKEN_FLAG_UNKNOWN 1

/**
 * The major version of Lindera this header belongs to.
 */
#define LINDERA_VERSION_MAJOR 7

/**
 * The minor version of Lindera this header belongs to.
 */
#define LINDERA_VERSION_MINOR 3

/**
 * The patch version of Lindera this header belongs to.
 */
#define LINDERA_VERSION_PATCH 0

/**
 * The version of the binary interface this header describes. A library
 * agrees with the header when `lindera_abi_version` returns this value. It
 * changes when a function is removed or changes its arguments, or when a
 * struct or a constant of the header changes.
 */
#define LINDERA_ABI_VERSION 1

/**
 * A dictionary that is loaded. `lindera_dictionary_load` gives one and
 * `lindera_dictionary_free` frees it.
 */
typedef struct LinderaDictionary LinderaDictionary;

/**
 * An error: the status of the failed call and a message. A function gives
 * one through its `error` argument, and `lindera_error_free` frees it.
 */
typedef struct LinderaError LinderaError;

/**
 * What owns the memory of one tokenization. `lindera_result_free` frees it,
 * and with it every array and string the call gave.
 */
typedef struct LinderaResult LinderaResult;

/**
 * A tokenizer. `lindera_tokenizer_builder_build` gives one and
 * `lindera_tokenizer_free` frees it.
 *
 * Several threads may tokenize with the same tokenizer at the same time:
 * the calls take turns. For tokenizing in parallel, give each thread a
 * tokenizer of its own.
 */
typedef struct LinderaTokenizer LinderaTokenizer;

/**
 * A builder of a tokenizer: it collects the settings, and
 * `lindera_tokenizer_builder_build` builds a tokenizer from them.
 * `lindera_tokenizer_builder_new` and `lindera_tokenizer_builder_from_file`
 * make one, and `lindera_tokenizer_builder_free` frees it.
 *
 * The functions that change a builder must not run at the same time on the
 * same builder.
 */
typedef struct LinderaTokenizerBuilder LinderaTokenizerBuilder;

/**
 * What a function that can fail returns: `LINDERA_STATUS_OK`, or the kind
 * of the failure (one of the `LINDERA_STATUS_*` constants).
 */
typedef uint32_t LinderaStatus;

/**
 * A string the library lends: `len` bytes of UTF-8 at `ptr`, with no NUL at
 * the end. It is valid until the object it was read from is freed. `ptr` is
 * null, and `len` is 0, when there is no string.
 */
typedef struct LinderaStr {
    /**
     * The first byte, or null when there is no string.
     */
    const uint8_t *ptr;
    /**
     * The number of bytes.
     */
    size_t len;
} LinderaStr;

/**
 * What a token is in its bunsetsu: one of the `LINDERA_BUNSETSU_ROLE_*`
 * constants.
 */
typedef uint32_t LinderaBunsetsuRole;

/**
 * The bunsetsu of a token and what that bunsetsu depends on, which the
 * token filter `japanese_dependency` writes.
 */
typedef struct LinderaTokenDependency {
    /**
     * The score of the decision that attached the bunsetsu to its head.
     */
    double score;
    /**
     * The number of the sentence in the text, from 0.
     */
    uint32_t sentence;
    /**
     * The number of the bunsetsu of the token in its sentence, from 0.
     */
    uint32_t bunsetsu;
    /**
     * The number of the bunsetsu that one depends on, or `LINDERA_NO_HEAD`
     * for the last bunsetsu of a sentence.
     */
    uint32_t head;
    /**
     * What the token is in its bunsetsu.
     */
    LinderaBunsetsuRole role;
} LinderaTokenDependency;

/**
 * A token. Its pointers are into the result it was read from, and are valid
 * until that result is freed.
 */
typedef struct LinderaToken {
    /**
     * The surface form.
     */
    struct LinderaStr surface;
    /**
     * Where the token starts in the text that was tokenized, in bytes.
     */
    size_t byte_start;
    /**
     * Where the token ends in that text (exclusive), in bytes.
     */
    size_t byte_end;
    /**
     * The position of the token among the tokens, from 0.
     */
    size_t position;
    /**
     * The details: the fields of the word in the dictionary (the part of
     * speech, the reading and so on), `details_len` of them.
     */
    const struct LinderaStr *details;
    /**
     * The number of details.
     */
    size_t details_len;
    /**
     * The dependency of the token, or null unless the token filter
     * `japanese_dependency` wrote one.
     */
    const struct LinderaTokenDependency *dependency;
    /**
     * The ID of the word in the dictionary.
     */
    uint32_t word_id;
    /**
     * Bits: `LINDERA_TOKEN_FLAG_UNKNOWN`. The other bits are 0.
     */
    uint32_t flags;
} LinderaToken;

/**
 * The tokens of a text: what `lindera_tokenizer_tokenize` fills. The arrays
 * belong to the result the same call gave, and are valid until
 * `lindera_result_free` frees it.
 */
typedef struct LinderaTokens {
    /**
     * The tokens, `len` of them, in the order of the text. Null when `len`
     * is 0.
     */
    const struct LinderaToken *tokens;
    /**
     * The number of tokens.
     */
    size_t len;
    /**
     * The one block of bytes every string of these tokens points into. A
     * caller that copies the strings can copy this block once and find each
     * string by its distance from `arena.ptr`.
     */
    struct LinderaStr arena;
} LinderaTokens;

/**
 * The call succeeded.
 */
#define LINDERA_STATUS_OK 0

/**
 * An argument is not valid.
 */
#define LINDERA_STATUS_INVALID_ARGUMENT 1

/**
 * A dictionary could not be found, loaded or resolved.
 */
#define LINDERA_STATUS_DICTIONARY 2

/**
 * A tokenizer or another component could not be built.
 */
#define LINDERA_STATUS_BUILD 3

/**
 * An input or output operation failed.
 */
#define LINDERA_STATUS_IO 4

/**
 * Data could not be parsed or decoded.
 */
#define LINDERA_STATUS_PARSE 5

/**
 * A schema or a record is not valid.
 */
#define LINDERA_STATUS_VALIDATION 6

/**
 * A failure of no other kind.
 */
#define LINDERA_STATUS_RUNTIME 7

/**
 * The library panicked, which is a bug of the library. What the call did
 * before the panic is not undone; the objects it was given can still be
 * freed.
 */
#define LINDERA_STATUS_PANIC 8

/**
 * The head word of the bunsetsu.
 */
#define LINDERA_BUNSETSU_ROLE_HEAD 0

/**
 * The function word of the bunsetsu.
 */
#define LINDERA_BUNSETSU_ROLE_FUNCTION 1

/**
 * The head word and the function word at once.
 */
#define LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION 2

/**
 * Neither of the two.
 */
#define LINDERA_BUNSETSU_ROLE_OTHER 3

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

/**
 * Loads a dictionary, and stores it in `out`.
 *
 * `uri` is `uri_len` bytes of UTF-8: the path of a directory that holds a
 * built dictionary, or `embedded://<name>` (for example
 * `embedded://ipadic`) for a dictionary the library was built with.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null or `uri`
 * is not UTF-8, with `LINDERA_STATUS_IO` when the path does not exist, and
 * with `LINDERA_STATUS_DICTIONARY` when the library was not built with the
 * embedded dictionary that is named.
 *
 * # Safety
 *
 * `uri` is null with a `uri_len` of 0, or points to `uri_len` readable
 * bytes. `out` and `error` are null or pointers the function may write a
 * pointer through.
 */
LinderaStatus lindera_dictionary_load(const uint8_t *uri,
                                      size_t uri_len,
                                      struct LinderaDictionary **out,
                                      struct LinderaError **error);

/**
 * Frees a dictionary. Null does nothing. A tokenizer that was built from
 * the dictionary keeps what it needs of it.
 *
 * # Safety
 *
 * `dictionary` is null or a dictionary a function of this library gave,
 * which was not freed before.
 */
void lindera_dictionary_free(struct LinderaDictionary *dictionary);

/**
 * The name of a dictionary, from its metadata (for example `"ipadic"`). It
 * is valid until the dictionary is freed. No string for null.
 *
 * # Safety
 *
 * `dictionary` is null or a dictionary that was not freed.
 */
struct LinderaStr lindera_dictionary_metadata_name(const struct LinderaDictionary *dictionary);

/**
 * The character encoding the metadata of a dictionary records (for example
 * `"UTF-8"`). It is valid until the dictionary is freed. No string for
 * null.
 *
 * # Safety
 *
 * `dictionary` is null or a dictionary that was not freed.
 */
struct LinderaStr lindera_dictionary_metadata_encoding(const struct LinderaDictionary *dictionary);

/**
 * Frees an error. Null does nothing.
 *
 * # Safety
 *
 * `error` is null or an error a function of this library gave, which was
 * not freed before.
 */
void lindera_error_free(struct LinderaError *error);

/**
 * The status of an error: the one the failed call returned.
 * `LINDERA_STATUS_OK` for null.
 *
 * # Safety
 *
 * `error` is null or an error that was not freed.
 */
LinderaStatus lindera_error_status(const struct LinderaError *error);

/**
 * The message of an error. It is valid until the error is freed. No string
 * for null.
 *
 * # Safety
 *
 * `error` is null or an error that was not freed.
 */
struct LinderaStr lindera_error_message(const struct LinderaError *error);

/**
 * The name of a status, in lower case (`"ok"`, `"invalid_argument"`,
 * `"dictionary"`, `"build"`, `"io"`, `"parse"`, `"validation"`,
 * `"runtime"`, `"panic"`), or `"unknown"` for a value that is no status. The
 * text ends with a NUL and is static.
 */
const char *lindera_status_name(LinderaStatus status);

/**
 * Frees a result, and with it every array and string that was read from
 * it. Null does nothing.
 *
 * # Safety
 *
 * `result` is null or a result a function of this library gave, which was
 * not freed before. Nothing that was read from it is used afterwards.
 */
void lindera_result_free(struct LinderaResult *result);

/**
 * The name of the role of a token in its bunsetsu, in lower case (`"head"`,
 * `"function"`, `"head_function"`, `"other"`), or `"unknown"` for a value
 * that is no role. The text ends with a NUL and is static.
 */
const char *lindera_bunsetsu_role_name(LinderaBunsetsuRole role);

/**
 * Makes a builder with the default settings, and stores it in `out`.
 *
 * # Safety
 *
 * `out` and `error` are null or pointers the function may write a pointer
 * through.
 */
LinderaStatus lindera_tokenizer_builder_new(struct LinderaTokenizerBuilder **out,
                                            struct LinderaError **error);

/**
 * Makes a builder from a YAML configuration file, and stores it in `out`.
 *
 * `path` is `path_len` bytes of UTF-8.
 *
 * # Safety
 *
 * `path` is null with a `path_len` of 0, or points to `path_len` readable
 * bytes. `out` and `error` are null or pointers the function may write a
 * pointer through.
 */
LinderaStatus lindera_tokenizer_builder_from_file(const uint8_t *path,
                                                  size_t path_len,
                                                  struct LinderaTokenizerBuilder **out,
                                                  struct LinderaError **error);

/**
 * Frees a builder. Null does nothing. A tokenizer that was built from the
 * builder does not need it.
 *
 * # Safety
 *
 * `builder` is null or a builder a function of this library gave, which was
 * not freed before.
 */
void lindera_tokenizer_builder_free(struct LinderaTokenizerBuilder *builder);

/**
 * Sets the dictionary: `uri` is `uri_len` bytes of UTF-8, the path of a
 * directory that holds a built dictionary, or `embedded://<name>` for a
 * dictionary the library was built with. The dictionary is loaded when the
 * tokenizer is built.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `uri` is null with a
 * `uri_len` of 0, or points to `uri_len` readable bytes. `error` is null or
 * a pointer the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_set_dictionary(struct LinderaTokenizerBuilder *builder,
                                                       const uint8_t *uri,
                                                       size_t uri_len,
                                                       struct LinderaError **error);

/**
 * Sets whether whitespace tokens are in the output. Kept whitespace also
 * stays in the lattice, so the other tokens can differ from those of the
 * default output, which skips whitespace as MeCab does.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_set_keep_whitespace(struct LinderaTokenizerBuilder *builder,
                                                            bool keep_whitespace,
                                                            struct LinderaError **error);

/**
 * Sets whether whitespace is skipped in the lattice: `true` skips it, so
 * that the words on either side connect directly, as MeCab does; `false`
 * keeps it as a node of its own, which is still left out of the output.
 * The setting overrides the default of the dictionary and a configuration
 * file; `lindera_tokenizer_builder_reset_skip_whitespace` removes it. It
 * has no effect while whitespace tokens are kept.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_set_skip_whitespace(struct LinderaTokenizerBuilder *builder,
                                                            bool skip_whitespace,
                                                            struct LinderaError **error);

/**
 * Removes the setting of `lindera_tokenizer_builder_set_skip_whitespace`,
 * so that the default of the dictionary applies (skipping, except with
 * SudachiDict).
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_reset_skip_whitespace(struct LinderaTokenizerBuilder *builder,
                                                              struct LinderaError **error);

/**
 * Sets the break characters: each character of `break_characters`
 * (`break_characters_len` bytes of UTF-8) becomes one. No unknown word, nor,
 * in decompose mode, any word of the dictionary, crosses a boundary between
 * a break character and another character. An empty text turns the rule
 * off, which gives the segmentation of MeCab;
 * `lindera_tokenizer_builder_reset_break_characters` restores the default.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `break_characters` is
 * null with a `break_characters_len` of 0, or points to
 * `break_characters_len` readable bytes. `error` is null or a pointer the
 * function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_set_break_characters(struct LinderaTokenizerBuilder *builder,
                                                             const uint8_t *break_characters,
                                                             size_t break_characters_len,
                                                             struct LinderaError **error);

/**
 * Removes the setting of `lindera_tokenizer_builder_set_break_characters`,
 * so that the default (the middle dot `・`) applies.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_reset_break_characters(struct LinderaTokenizerBuilder *builder,
                                                               struct LinderaError **error);

/**
 * Appends a character filter. `kind` (`kind_len` bytes of UTF-8) is the
 * name of the filter, for example `unicode_normalize`, and `args_json`
 * (`args_json_len` bytes) its arguments as a JSON object, for example
 * `{"kind":"nfkc"}`; an empty text is no arguments. The filters run in the
 * order they were appended. A name or arguments the filter does not accept
 * are reported when the tokenizer is built.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `kind` and `args_json`
 * are null with a length of 0, or point to that many readable bytes.
 * `error` is null or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_append_character_filter(struct LinderaTokenizerBuilder *builder,
                                                                const uint8_t *kind,
                                                                size_t kind_len,
                                                                const uint8_t *args_json,
                                                                size_t args_json_len,
                                                                struct LinderaError **error);

/**
 * Appends a token filter. `kind` (`kind_len` bytes of UTF-8) is the name of
 * the filter, for example `lowercase`, and `args_json` (`args_json_len`
 * bytes) its arguments as a JSON object, for example `{"min":2}` for
 * `length`; an empty text is no arguments. The filters run in the order
 * they were appended. A name or arguments the filter does not accept are
 * reported when the tokenizer is built.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `kind` and `args_json`
 * are null with a length of 0, or point to that many readable bytes.
 * `error` is null or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_append_token_filter(struct LinderaTokenizerBuilder *builder,
                                                            const uint8_t *kind,
                                                            size_t kind_len,
                                                            const uint8_t *args_json,
                                                            size_t args_json_len,
                                                            struct LinderaError **error);

/**
 * Builds a tokenizer from the settings of a builder, and stores it in
 * `out`. The builder is not changed, and can build again.
 *
 * Fails when no dictionary is set, when the dictionary cannot be loaded, or
 * when a setting or a filter is not valid.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `out` and `error` are
 * null or pointers the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_build(const struct LinderaTokenizerBuilder *builder,
                                              struct LinderaTokenizer **out,
                                              struct LinderaError **error);

/**
 * Frees a tokenizer. Null does nothing. The results it gave stay valid
 * until each of them is freed.
 *
 * # Safety
 *
 * `tokenizer` is null or a tokenizer a function of this library gave, which
 * was not freed before and which no other call is using.
 */
void lindera_tokenizer_free(struct LinderaTokenizer *tokenizer);

/**
 * Tokenizes `text` (`text_len` bytes of UTF-8).
 *
 * On success it stores a result in `out_result` and fills `out_tokens` with
 * the array of the tokens: `out_tokens->tokens[i]` for `i` below
 * `out_tokens->len`. Everything `out_tokens` points to belongs to the
 * result, and is valid until `lindera_result_free` frees it; the caller
 * frees the result once. A text without a token gives a result with a `len`
 * of 0.
 *
 * On a failure, `*out_result` is null and `out_tokens->len` is 0.
 *
 * # Safety
 *
 * `tokenizer` is null or a tokenizer that was not freed. `text` is null
 * with a `text_len` of 0, or points to `text_len` readable bytes.
 * `out_result`, `out_tokens` and `error` are null or pointers the function
 * may write through.
 */
LinderaStatus lindera_tokenizer_tokenize(const struct LinderaTokenizer *tokenizer,
                                         const uint8_t *text,
                                         size_t text_len,
                                         struct LinderaResult **out_result,
                                         struct LinderaTokens *out_tokens,
                                         struct LinderaError **error);

/**
 * The version of Lindera, as text that ends with a NUL (for example
 * `"7.3.0"`). The text is static.
 */
const char *lindera_version(void);

/**
 * The version of Lindera as one number: `major * 10000 + minor * 100 +
 * patch` (70300 for 7.3.0), which is
 * `LINDERA_VERSION_MAJOR * 10000 + LINDERA_VERSION_MINOR * 100 +
 * LINDERA_VERSION_PATCH` of the header the library was built with.
 */
uint32_t lindera_version_number(void);

/**
 * The version of the binary interface of the library. A program compares it
 * with `LINDERA_ABI_VERSION` of the header it was compiled with, and does
 * not use a library that returns another value.
 */
uint32_t lindera_abi_version(void);

/**
 * Tells whether the library was built with a feature: `"train"`,
 * `"dependency"`, `"embed-<dictionary>"` (for example `"embed-ipadic"`) or
 * `"embed-dependency-<dictionary>"`.
 * The library has the same functions in every build; one that needs a
 * feature the build lacks returns `LINDERA_STATUS_RUNTIME`.
 *
 * `name` is `name_len` bytes of UTF-8. `false` for a name that is no
 * feature.
 *
 * # Safety
 *
 * `name` is null with a `name_len` of 0, or points to `name_len` readable
 * bytes.
 */
bool lindera_has_feature(const uint8_t *name, size_t name_len);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* LINDERA_H */

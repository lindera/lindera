/*
 * lindera.h: the C API of Lindera, a morphological analysis library.
 *
 * The rules every function follows:
 *
 * - An object is an opaque struct behind a pointer. A function that returns
 *   such a pointer, or stores one through its `out` argument, makes an
 *   object, which the caller frees with lindera_<type>_free. Freeing NULL
 *   does nothing. No other function takes the ownership of an argument.
 * - A function that can fail returns a LinderaStatus (LINDERA_STATUS_OK is 0)
 *   and takes `LinderaError **error` as its last argument. When it fails and
 *   `error` is not NULL, it stores an error object there, which the caller
 *   frees with lindera_error_free. Nothing is kept per thread.
 * - Text goes in as a pointer and a length: UTF-8, with no NUL needed at the
 *   end. Text that is not UTF-8 is LINDERA_STATUS_INVALID_ARGUMENT.
 * - The content of a file, for a function that takes it in place of a path
 *   (*_from_bytes), goes in as a pointer and a length too, of any bytes. The
 *   library copies what it keeps, so the content can be freed when the
 *   function returns.
 * - Text comes out as a LinderaStr, which borrows from the object it was read
 *   from: it is valid until that object is freed, or the value is set again,
 *   and does not end with a NUL. Only static text (a version, the name of a
 *   status) is a `const char *`.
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
 * The `byte_start` and the `byte_end` of a token whose offsets in bytes are
 * not known. Only `lindera_token_filter_apply_utf16` takes and gives such
 * tokens.
 */
#define LINDERA_NO_OFFSET ~(size_t)0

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
#define LINDERA_VERSION_MINOR 6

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
#define LINDERA_ABI_VERSION 2

/**
 * A character filter on its own. `lindera_character_filter_new` makes one
 * and `lindera_character_filter_free` frees it.
 *
 * A filter does not change after it is made: several threads may apply one
 * filter at the same time, and one filter can be appended to several
 * builders (`lindera_tokenizer_builder_append_character_filter_instance`).
 */
typedef struct LinderaCharacterFilter LinderaCharacterFilter;

/**
 * The settings of the training of the chunker of a dependency model.
 * `lindera_chunker_trainer_config_new` makes one with the default values
 * and `lindera_chunker_trainer_config_free` frees it.
 */
typedef struct LinderaChunkerTrainerConfig LinderaChunkerTrainerConfig;

/**
 * A dictionary that is loaded. `lindera_dictionary_load` and
 * `lindera_dictionary_load_from_bytes` give one and
 * `lindera_dictionary_free` frees it.
 */
typedef struct LinderaDictionary LinderaDictionary;

/**
 * An error: the status of the failed call and a message. A function gives
 * one through its `error` argument, and `lindera_error_free` frees it.
 */
typedef struct LinderaError LinderaError;

/**
 * The definition of one field of a schema: its index, its name, what it
 * holds and a description. `lindera_schema_field_by_name` and
 * `lindera_field_definition_new` make one and
 * `lindera_field_definition_free` frees it.
 */
typedef struct LinderaFieldDefinition LinderaFieldDefinition;

/**
 * What a character filter made of a text, with the offsets of that text.
 * `lindera_character_filter_apply` gives one and
 * `lindera_filtered_text_free` frees it. It needs neither the filter nor the
 * text it was made from.
 */
typedef struct LinderaFilteredText LinderaFilteredText;

/**
 * The metadata of a dictionary: what its `metadata.json` holds.
 * `lindera_metadata_new` makes one with the default values,
 * `lindera_metadata_from_json_file` reads one, `lindera_dictionary_metadata`
 * copies that of a loaded dictionary, and `lindera_metadata_free` frees it.
 *
 * A metadata keeps the settings of a `metadata.json` that have no function
 * here (the left-space penalty rules, the relabelling of the context IDs,
 * the formats of the files), so a dictionary built with a metadata that was
 * read from a file is built as `lindera dictionary build` builds it.
 */
typedef struct LinderaMetadata LinderaMetadata;

/**
 * The mode of a tokenizer: normal, or decompose with its penalty.
 * `lindera_mode_normal`, `lindera_mode_decompose` and
 * `lindera_mode_from_str` make one and `lindera_mode_free` frees it.
 */
typedef struct LinderaMode LinderaMode;

/**
 * The settings of the training of the parser of a dependency model.
 * `lindera_parser_trainer_config_new` makes one with the default values
 * and `lindera_parser_trainer_config_free` frees it.
 */
typedef struct LinderaParserTrainerConfig LinderaParserTrainerConfig;

/**
 * The penalty of decompose mode: what a long word costs, which makes the
 * tokenizer prefer the shorter words it is made of. `lindera_penalty_new`
 * makes one with the default values and `lindera_penalty_free` frees it.
 *
 * A word of more characters than a threshold costs the penalty for each
 * character over it. Words of kanji alone have their own threshold and
 * penalty.
 */
typedef struct LinderaPenalty LinderaPenalty;

/**
 * What owns the memory of one call that tokenizes (one text or a batch,
 * with details or surfaces alone, the best tokenization or the N best) or
 * that applies a token filter.
 * `lindera_result_free` frees it, and with it every array and string the
 * call gave.
 *
 * Each field is one allocation, whatever the number of texts and of
 * tokens. The fields a call does not need are empty. The arrays point into
 * one another, which is why most fields are read by nothing but the tests.
 *
 * The arrays are `Vec`s that are never changed once they are filled, and
 * not boxed slices: moving a `Box` asserts that it is the only pointer to
 * its allocation, which would end the validity of the pointers the other
 * arrays hold into it (Miri reports it). A `Vec` owns its buffer through a
 * raw pointer, so those pointers stay valid when the result is assembled
 * and moved.
 */
typedef struct LinderaResult LinderaResult;

/**
 * The schema of a dictionary: the names of its fields, in their order.
 * `lindera_schema_new` and `lindera_schema_default` make one, the metadata
 * gives copies of its two (`lindera_metadata_dictionary_schema`), and
 * `lindera_schema_free` frees it. A schema does not change once it is made.
 */
typedef struct LinderaSchema LinderaSchema;

/**
 * A token filter on its own. `lindera_token_filter_new` makes one and
 * `lindera_token_filter_free` frees it.
 *
 * A filter does not change after it is made: several threads may apply one
 * filter at the same time, and one filter can be appended to several
 * builders (`lindera_tokenizer_builder_append_token_filter_instance`).
 */
typedef struct LinderaTokenFilter LinderaTokenFilter;

/**
 * A tokenizer. `lindera_tokenizer_builder_build` gives one and
 * `lindera_tokenizer_free` frees it.
 *
 * Several threads may tokenize with the same tokenizer at the same time:
 * the calls take turns. For tokenizing in parallel, give each thread a
 * tokenizer of its own: `lindera_tokenizer_clone` makes one from a
 * tokenizer.
 */
typedef struct LinderaTokenizer LinderaTokenizer;

/**
 * A builder of a tokenizer: it collects the settings, and
 * `lindera_tokenizer_builder_build` builds a tokenizer from them.
 * `lindera_tokenizer_builder_new`, `lindera_tokenizer_builder_from_file` and
 * `lindera_tokenizer_builder_from_config` make one, and
 * `lindera_tokenizer_builder_free` frees it.
 *
 * The functions that change a builder must not run at the same time on the
 * same builder.
 */
typedef struct LinderaTokenizerBuilder LinderaTokenizerBuilder;

/**
 * The settings of a training: the files it reads and writes, and how it
 * regularizes and stops. `lindera_trainer_config_new` makes one with the
 * default values and `lindera_trainer_config_free` frees it.
 */
typedef struct LinderaTrainerConfig LinderaTrainerConfig;

/**
 * A user dictionary that is loaded: words a program adds to those of a
 * dictionary. `lindera_user_dictionary_load`,
 * `lindera_user_dictionary_load_for` and the functions that load one from
 * bytes give one and `lindera_user_dictionary_free` frees it.
 */
typedef struct LinderaUserDictionary LinderaUserDictionary;

/**
 * What a function that can fail returns: `LINDERA_STATUS_OK`, or the kind
 * of the failure (one of the `LINDERA_STATUS_*` constants).
 */
typedef uint32_t LinderaStatus;

/**
 * A string: `len` bytes of UTF-8 at `ptr`, with no NUL at the end.
 *
 * One the library gives is lent: it is valid until the object it was read
 * from is freed, and `ptr` is null, with a `len` of 0, when there is no
 * string. One a caller passes (the texts of a batch, the strings of a token)
 * is read during the call alone.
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
 * From where on the offsets of a filtered text are corrected by one
 * difference: an entry of `lindera_filtered_text_corrections` and of
 * `lindera_filtered_text_corrections_utf16`.
 */
typedef struct LinderaOffsetCorrection {
    /**
     * An offset in the filtered text.
     */
    size_t offset;
    /**
     * That offset in the text before the filter, for the start of a token.
     */
    size_t start;
    /**
     * The same for the end of a token. It is less than `start` where the
     * filter deleted characters, which are before a start and after an end.
     * In UTF-16 it is more than `start` where the filter replaced a character
     * by several. Everywhere else it is `start`.
     */
    size_t end;
} LinderaOffsetCorrection;

/**
 * How the offsets of a filtered text are corrected: `len` entries at
 * `corrections`, by their offsets. They are valid until the filtered text
 * is freed.
 */
typedef struct LinderaOffsetCorrections {
    /**
     * The first entry, whose `offset` is 0, or null when there is none.
     */
    const struct LinderaOffsetCorrection *corrections;
    /**
     * The number of entries.
     */
    size_t len;
} LinderaOffsetCorrections;

/**
 * A file in memory: its name, and its content as `content_len` bytes at
 * `content`. A function that takes files reads them during the call alone
 * and copies what it keeps, so the caller can free the contents when it
 * returns.
 */
typedef struct LinderaFile {
    /**
     * The name of the file, without a directory (for example `dict.trie`).
     */
    struct LinderaStr name;
    /**
     * The first byte of the content, or null when `content_len` is 0. The
     * content is any bytes, not only UTF-8.
     */
    const uint8_t *content;
    /**
     * The number of bytes of the content.
     */
    size_t content_len;
} LinderaFile;

/**
 * What a token is in its bunsetsu: one of the `LINDERA_BUNSETSU_ROLE_*`
 * constants.
 */
typedef uint32_t LinderaBunsetsuRole;

/**
 * Strings the library lends: `len` strings at `ptr`. They are valid until
 * the object they were read from is freed. `ptr` is null, with a `len` of
 * 0, when there is none.
 */
typedef struct LinderaStrs {
    /**
     * The first string, or null when there is none.
     */
    const struct LinderaStr *ptr;
    /**
     * The number of strings.
     */
    size_t len;
} LinderaStrs;

/**
 * What a field of a schema holds: one of the `LINDERA_FIELD_TYPE_*`
 * constants.
 */
typedef uint32_t LinderaFieldType;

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
 * A token.
 *
 * The pointers of one the library gives are into the result it was read
 * from, and are valid until that result is freed. A program can also fill
 * one, or change a copy of one, for `lindera_token_filter_apply`, which
 * reads what it points to during the call alone.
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
     * The number of positions the token spans: 1, or more for a token that a
     * token filter made of several. Never 0.
     */
    size_t position_length;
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
     * The one block of bytes every string of the result points into. A
     * caller that copies the strings can copy this block once and find each
     * string by its distance from `arena.ptr`.
     *
     * The lists of one result (the texts of a batch, the tokenizations of
     * an N-best result) all give this same block. In it the bytes of the
     * tokens follow each other in the order of the lists, so those of one
     * list are one run of bytes, which can be copied alone.
     */
    struct LinderaStr arena;
} LinderaTokens;

/**
 * Where a token is in its text, in code units of UTF-16.
 */
typedef struct LinderaUtf16Range {
    /**
     * Where the token starts.
     */
    size_t start;
    /**
     * Where the token ends (exclusive).
     */
    size_t end;
} LinderaUtf16Range;

/**
 * Tokens with their offsets in UTF-16, which
 * `lindera_token_filter_apply_utf16` fills. The arrays belong to the result
 * the same call gave.
 */
typedef struct LinderaUtf16Tokens {
    /**
     * The tokens.
     */
    struct LinderaTokens tokens;
    /**
     * The offsets of each token in UTF-16, `tokens.len` of them. Null when
     * `tokens.len` is 0.
     */
    const struct LinderaUtf16Range *ranges;
} LinderaUtf16Tokens;

/**
 * A token without its details: the surface form and where it is in the
 * text. Its string is valid until the result it was read from is freed.
 */
typedef struct LinderaSurface {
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
} LinderaSurface;

/**
 * The surfaces of a text: what `lindera_tokenizer_tokenize_surfaces` fills.
 * The array belongs to the result the same call gave.
 */
typedef struct LinderaSurfaces {
    /**
     * The surfaces, `len` of them, in the order of the text. Null when
     * `len` is 0.
     */
    const struct LinderaSurface *surfaces;
    /**
     * The number of surfaces.
     */
    size_t len;
    /**
     * The one block of bytes every string of the result points into. The
     * lists of a batch all give this same block, in which the bytes of one
     * list are one run, as for `LinderaTokens`.
     */
    struct LinderaStr arena;
} LinderaSurfaces;

/**
 * One of the N-best tokenizations of a text: its tokens and its cost.
 */
typedef struct LinderaNbestResult {
    /**
     * The tokens of this tokenization.
     */
    struct LinderaTokens tokens;
    /**
     * Its cost: the lower, the better.
     */
    int64_t cost;
} LinderaNbestResult;

/**
 * The N-best tokenizations of a text: what
 * `lindera_tokenizer_tokenize_nbest` fills. The array belongs to the result
 * the same call gave.
 */
typedef struct LinderaNbest {
    /**
     * The tokenizations, `len` of them, the best first. Null when `len` is
     * 0.
     */
    const struct LinderaNbestResult *results;
    /**
     * The number of tokenizations.
     */
    size_t len;
} LinderaNbest;

/**
 * The tokens of several texts: what `lindera_tokenizer_tokenize_batch`
 * fills. The array belongs to the result the same call gave.
 */
typedef struct LinderaTokensBatch {
    /**
     * The tokens of each text, `len` of them, in the order of the texts.
     * Null when `len` is 0.
     */
    const struct LinderaTokens *texts;
    /**
     * The number of texts.
     */
    size_t len;
} LinderaTokensBatch;

/**
 * The surfaces of several texts: what
 * `lindera_tokenizer_tokenize_surfaces_batch` fills. The array belongs to
 * the result the same call gave.
 */
typedef struct LinderaSurfacesBatch {
    /**
     * The surfaces of each text, `len` of them, in the order of the texts.
     * Null when `len` is 0.
     */
    const struct LinderaSurfaces *texts;
    /**
     * The number of texts.
     */
    size_t len;
} LinderaSurfacesBatch;

/**
 * The N-best tokenizations of several texts: what
 * `lindera_tokenizer_tokenize_nbest_batch` fills. The array belongs to the
 * result the same call gave.
 */
typedef struct LinderaNbestBatch {
    /**
     * The N-best tokenizations of each text, `len` of them, in the order of
     * the texts. Null when `len` is 0.
     */
    const struct LinderaNbest *texts;
    /**
     * The number of texts.
     */
    size_t len;
} LinderaNbestBatch;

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

/**
 * The surface of the word: the first field.
 */
#define LINDERA_FIELD_TYPE_SURFACE 0

/**
 * The left context ID: the second field.
 */
#define LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID 1

/**
 * The right context ID: the third field.
 */
#define LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID 2

/**
 * The cost of the word: the fourth field.
 */
#define LINDERA_FIELD_TYPE_COST 3

/**
 * A field of the dictionary's own (a part of speech, a reading): every
 * field after the fourth.
 */
#define LINDERA_FIELD_TYPE_CUSTOM 4

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

/**
 * Makes a character filter, and stores it in `out`. `kind` (`kind_len`
 * bytes of UTF-8) is the name of the filter, for example
 * `unicode_normalize`, and `args_json` (`args_json_len` bytes) its arguments
 * as a JSON object, for example `{"kind":"nfkc"}`; an empty text is no
 * arguments.
 *
 * Fails when the name is not that of a character filter, and when the filter
 * cannot work with the arguments. Some mistakes, such as an argument that the
 * filter does not know, are ignored with a warning in v7, and will be errors
 * in v8.0.0.
 *
 * # Safety
 *
 * `kind` and `args_json` are null with a length of 0, or point to that many
 * readable bytes. `out` and `error` are null or pointers the function may
 * write a pointer through.
 */
LinderaStatus lindera_character_filter_new(const uint8_t *kind,
                                           size_t kind_len,
                                           const uint8_t *args_json,
                                           size_t args_json_len,
                                           struct LinderaCharacterFilter **out,
                                           struct LinderaError **error);

/**
 * Frees a character filter. Null does nothing. The texts it gave and the
 * builders it was appended to do not need it.
 *
 * # Safety
 *
 * `filter` is null or a character filter a function of this library gave,
 * which was not freed before and which no other call is using.
 */
void lindera_character_filter_free(struct LinderaCharacterFilter *filter);

/**
 * Applies a character filter to `text` (`text_len` bytes of UTF-8), and
 * stores the filtered text in `out`, which the caller frees with
 * `lindera_filtered_text_free`.
 *
 * # Safety
 *
 * `filter` is null or a character filter that was not freed. `text` is null
 * with a `text_len` of 0, or points to `text_len` readable bytes. `out` and
 * `error` are null or pointers the function may write a pointer through.
 */
LinderaStatus lindera_character_filter_apply(const struct LinderaCharacterFilter *filter,
                                             const uint8_t *text,
                                             size_t text_len,
                                             struct LinderaFilteredText **out,
                                             struct LinderaError **error);

/**
 * The filtered text. It is valid until the object is freed. For null it is
 * no string.
 *
 * # Safety
 *
 * `filtered_text` is null or a filtered text that was not freed.
 */
struct LinderaStr lindera_filtered_text_text(const struct LinderaFilteredText *filtered_text);

/**
 * Where the start of a token of the filtered text is in the text before the
 * filter, as a tokenizer with the filter corrects it. Both are in bytes, as
 * `byte_start` of a token is.
 *
 * Where the filter deleted characters, it is the offset after them, as the
 * token starts after them, and `lindera_filtered_text_correct_end_offset`
 * gives the one before them. Everywhere else the two give the same.
 *
 * `offset` is an offset in the filtered text; one past the end is taken as
 * the end. After several character filters, correct an offset with the text
 * of the last one first. For null it is 0.
 *
 * # Safety
 *
 * `filtered_text` is null or a filtered text that was not freed.
 */
size_t lindera_filtered_text_correct_start_offset(const struct LinderaFilteredText *filtered_text,
                                                  size_t offset);

/**
 * Where the end of a token of the filtered text is in the text before the
 * filter, as a tokenizer with the filter corrects it. Both are in bytes, as
 * `byte_end` of a token is.
 *
 * Where the filter deleted characters, it is the offset before them. The
 * rest is as in `lindera_filtered_text_correct_start_offset`.
 *
 * Where the filter deleted characters, the end of an empty range comes out
 * before its start. A tokenizer takes the start for both.
 *
 * # Safety
 *
 * `filtered_text` is null or a filtered text that was not freed.
 */
size_t lindera_filtered_text_correct_end_offset(const struct LinderaFilteredText *filtered_text,
                                                size_t offset);

/**
 * How `lindera_filtered_text_correct_start_offset` and
 * `lindera_filtered_text_correct_end_offset` correct every offset, as a
 * table: for a program that copies the filtered text out of the library and
 * corrects offsets without it.
 *
 * An offset in the filtered text belongs to the last entry whose `offset` is
 * not greater. With `distance` as the difference of the two, it is
 * `start + distance` in the text before the filter for the start of a token,
 * and `end + distance` for the end of one. An offset past the end of the
 * filtered text has to be taken as the end first: the table does not know
 * where that is.
 *
 * The first entry has the `offset` 0. A filter that changed no offset gives
 * that entry alone, with a `start` and an `end` of 0. The entries are valid
 * until the object is freed. For null there is no entry.
 *
 * # Safety
 *
 * `filtered_text` is null or a filtered text that was not freed.
 */
struct LinderaOffsetCorrections lindera_filtered_text_corrections(const struct LinderaFilteredText *filtered_text);

/**
 * The table of `lindera_filtered_text_corrections` in code units of UTF-16,
 * for a program whose strings count these, such as a binding for another
 * language.
 *
 * `original` (`original_len` bytes of UTF-8) is the text the filter was
 * applied to, which the object does not keep. The first call reads it and
 * makes the table; later calls give the same table.
 *
 * The table is read as the one in bytes, with offsets in `original`. UTF-16
 * cannot point inside a character, so where the filter replaced a character
 * by several, a start between these is moved to the start of the character,
 * and an end to its end. On a failure, `out->len` is 0.
 *
 * # Safety
 *
 * `filtered_text` is null or a filtered text that was not freed. `original`
 * is null with an `original_len` of 0, or points to `original_len` readable
 * bytes. `out` and `error` are null or pointers the function may write
 * through.
 */
LinderaStatus lindera_filtered_text_corrections_utf16(const struct LinderaFilteredText *filtered_text,
                                                      const uint8_t *original,
                                                      size_t original_len,
                                                      struct LinderaOffsetCorrections *out,
                                                      struct LinderaError **error);

/**
 * Frees a filtered text, and with it what was read from it: the string and
 * the corrections. Null does nothing.
 *
 * # Safety
 *
 * `filtered_text` is null or a filtered text a function of this library
 * gave, which was not freed before and which no other call is using.
 */
void lindera_filtered_text_free(struct LinderaFilteredText *filtered_text);

/**
 * Makes the settings of the training of a chunker, with the default values
 * of `lindera dependency train-chunker`: the dictionary `ipadic`, its
 * columns, template and coefficient, L1 regularization, at most 1000
 * iterations, a convergence tolerance of 0.00005, as many threads as the
 * machine has CPUs, and the texts made from the sentences. The input and
 * the output have no default. Null when the library panics.
 */
struct LinderaChunkerTrainerConfig *lindera_chunker_trainer_config_new(void);

/**
 * Frees the settings of the training of a chunker. Null does nothing.
 *
 * # Safety
 *
 * `config` is null or settings a function of this library gave, which were
 * not freed before.
 */
void lindera_chunker_trainer_config_free(struct LinderaChunkerTrainerConfig *config);

/**
 * Sets the training data: a file in the lattice format, with the bunsetsu
 * of every sentence. `path` is `path_len` bytes of UTF-8; the empty text
 * takes the file out of the settings.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_set_input(struct LinderaChunkerTrainerConfig *config,
                                                       const uint8_t *path,
                                                       size_t path_len,
                                                       struct LinderaError **error);

/**
 * Sets the model file the training writes. `path` is `path_len` bytes of
 * UTF-8; the empty text takes the file out of the settings.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_set_output(struct LinderaChunkerTrainerConfig *config,
                                                        const uint8_t *path,
                                                        size_t path_len,
                                                        struct LinderaError **error);

/**
 * Sets a file with the template of the features, in the format of CRF++.
 * `path` is `path_len` bytes of UTF-8; the empty text takes the file out of
 * the settings, so that the template of the dictionary applies.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_set_template(struct LinderaChunkerTrainerConfig *config,
                                                          const uint8_t *path,
                                                          size_t path_len,
                                                          struct LinderaError **error);

/**
 * Sets the dictionary the model is for, whose schema and defaults the
 * training takes: `ipadic` (the default), `unidic`, `unidic-cwj` or
 * `unidic-csj`, in lower case. `name` is `name_len` bytes of UTF-8.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
 * any other name.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `name` is null with a
 * `name_len` of 0, or points to `name_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_set_dictionary(struct LinderaChunkerTrainerConfig *config,
                                                            const uint8_t *name,
                                                            size_t name_len,
                                                            struct LinderaError **error);

/**
 * Sets the columns the template reads, as `surface,pos,cform`: `surface`,
 * `pos`, `ctype`, `cform` and `base`. `columns` is `columns_len` bytes of
 * UTF-8; the empty text restores the columns of the dictionary.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
 * columns that cannot be read, and with `LINDERA_STATUS_RUNTIME` in a
 * library that was built without the feature `train`.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `columns` is null with
 * a `columns_len` of 0, or points to `columns_len` readable bytes. `error`
 * is null or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_set_columns(struct LinderaChunkerTrainerConfig *config,
                                                         const uint8_t *columns,
                                                         size_t columns_len,
                                                         struct LinderaError **error);

/**
 * Sets the regularization by its name: `l1` (the default) or `l2`, in any
 * ASCII case. `name` is `name_len` bytes of UTF-8.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
 * any other name.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `name` is null with a
 * `name_len` of 0, or points to `name_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_set_regularization(struct LinderaChunkerTrainerConfig *config,
                                                                const uint8_t *name,
                                                                size_t name_len,
                                                                struct LinderaError **error);

/**
 * Sets the regularization coefficient: a finite number, 0 or more. Without
 * it, the coefficient is the one of the dictionary: 0.5 for IPADIC, 0.25
 * for the three UniDic dictionaries;
 * `lindera_chunker_trainer_config_reset_lambda` restores that.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
 * value outside the range.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_set_lambda(struct LinderaChunkerTrainerConfig *config,
                                                        double lambda,
                                                        struct LinderaError **error);

/**
 * Removes the setting of `lindera_chunker_trainer_config_set_lambda`, so
 * that the coefficient of the dictionary applies.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_reset_lambda(struct LinderaChunkerTrainerConfig *config,
                                                          struct LinderaError **error);

/**
 * Sets the largest number of iterations: 1 or more (1000 by default).
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for 0.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_set_max_iterations(struct LinderaChunkerTrainerConfig *config,
                                                                uint64_t max_iterations,
                                                                struct LinderaError **error);

/**
 * Sets the tolerance of the convergence test: a finite number, 0 or more
 * (0.00005 by default). The training stops before the largest number of
 * iterations once the relative change of the objective stays below it for
 * 3 iterations in a row. Zero turns the test off.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
 * value outside the range.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_set_eta(struct LinderaChunkerTrainerConfig *config,
                                                     double eta,
                                                     struct LinderaError **error);

/**
 * Sets the number of threads. 0, the default, is as many as the machine
 * has CPUs. The model does not depend on it.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_set_threads(struct LinderaChunkerTrainerConfig *config,
                                                         size_t threads,
                                                         struct LinderaError **error);

/**
 * Sets whether the training reads the sentences alone (`true`), without
 * the texts that do not end as a sentence, which it makes from them by
 * default (`false`).
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_config_set_sentences_only(struct LinderaChunkerTrainerConfig *config,
                                                                bool sentences_only,
                                                                struct LinderaError **error);

/**
 * Trains a chunker on the training data of the settings and writes a model
 * file with it, as `lindera dependency train-chunker` does. The call
 * returns when the training is over, and writes a line an iteration of the
 * optimizer and the summary of the command to the standard error.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `config` is null, its
 * input or its output is not set, or its template cannot be parsed; with
 * `LINDERA_STATUS_IO` when a file cannot be opened, read or written; and
 * with `LINDERA_STATUS_RUNTIME` when the training data cannot be trained
 * on, and in a library that was built without the feature `train`.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_chunker_trainer_train(const struct LinderaChunkerTrainerConfig *config,
                                            struct LinderaError **error);

/**
 * Makes the settings of the training of a parser, with the default values
 * of `lindera dependency train-parser`: the dictionary `ipadic`, every
 * group of features but `agree`, dual coordinate descent with its cost
 * (0.0015), a hashed table of 2^22 weights, features seen once or more,
 * weights of 1 byte (`i8`) and the seed 1. The input, the output and the
 * model file of a chunker have no default. Null when the library panics.
 */
struct LinderaParserTrainerConfig *lindera_parser_trainer_config_new(void);

/**
 * Frees the settings of the training of a parser. Null does nothing.
 *
 * # Safety
 *
 * `config` is null or settings a function of this library gave, which were
 * not freed before.
 */
void lindera_parser_trainer_config_free(struct LinderaParserTrainerConfig *config);

/**
 * Sets the training data: a file in the lattice format, with the bunsetsu
 * of every sentence and the head of every bunsetsu. `path` is `path_len`
 * bytes of UTF-8; the empty text takes the file out of the settings.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_input(struct LinderaParserTrainerConfig *config,
                                                      const uint8_t *path,
                                                      size_t path_len,
                                                      struct LinderaError **error);

/**
 * Sets the model file the training writes. `path` is `path_len` bytes of
 * UTF-8; the empty text takes the file out of the settings.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_output(struct LinderaParserTrainerConfig *config,
                                                       const uint8_t *path,
                                                       size_t path_len,
                                                       struct LinderaError **error);

/**
 * Sets the model file of a chunker for the same dictionary, which the
 * model file the training writes starts from: the training adds the parser
 * to it. `path` is `path_len` bytes of UTF-8; the empty text takes the file
 * out of the settings, so that the training writes a model file with the
 * parser alone.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_chunker(struct LinderaParserTrainerConfig *config,
                                                        const uint8_t *path,
                                                        size_t path_len,
                                                        struct LinderaError **error);

/**
 * Sets the dictionary the model is for, whose schema the training takes:
 * `ipadic` (the default), `unidic`, `unidic-cwj` or `unidic-csj`, in lower
 * case. `name` is `name_len` bytes of UTF-8.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
 * any other name.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `name` is null with a
 * `name_len` of 0, or points to `name_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_dictionary(struct LinderaParserTrainerConfig *config,
                                                           const uint8_t *name,
                                                           size_t name_len,
                                                           struct LinderaError **error);

/**
 * Sets the groups of features, as `lindera dependency train-parser
 * --features` takes them: names among `distance`, `source`, `target`,
 * `left`, `right`, `children`, `gap`, `after` and `agree`, separated by
 * commas. `features` is `features_len` bytes of UTF-8; the empty text
 * restores the default, every group but `agree`.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
 * groups that cannot be read, and with `LINDERA_STATUS_RUNTIME` in a
 * library that was built without the feature `train`.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `features` is null
 * with a `features_len` of 0, or points to `features_len` readable bytes.
 * `error` is null or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_features(struct LinderaParserTrainerConfig *config,
                                                         const uint8_t *features,
                                                         size_t features_len,
                                                         struct LinderaError **error);

/**
 * Sets the algorithm by its name, in any ASCII case: `dcd` (dual
 * coordinate descent on a support vector machine, as CaboCha trains; the
 * default) or `pa` (passive-aggressive, as J.DepP trains). `name` is
 * `name_len` bytes of UTF-8.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
 * any other name.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `name` is null with a
 * `name_len` of 0, or points to `name_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_algorithm(struct LinderaParserTrainerConfig *config,
                                                          const uint8_t *name,
                                                          size_t name_len,
                                                          struct LinderaError **error);

/**
 * Sets the cost: the most one training decision adds to the weights, a
 * finite number above 0. Without it, the cost is the one of the
 * algorithm: 0.0015 for `dcd`, 0.001 for `pa`;
 * `lindera_parser_trainer_config_reset_cost` restores that.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
 * value outside the range.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_cost(struct LinderaParserTrainerConfig *config,
                                                     double cost,
                                                     struct LinderaError **error);

/**
 * Removes the setting of `lindera_parser_trainer_config_set_cost`, so that
 * the cost of the algorithm applies.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_reset_cost(struct LinderaParserTrainerConfig *config,
                                                       struct LinderaError **error);

/**
 * Sets the passes over the training decisions of `pa`: 1 or more (10 by
 * default).
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for 0.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_iterations(struct LinderaParserTrainerConfig *config,
                                                           uint32_t iterations,
                                                           struct LinderaError **error);

/**
 * Sets whether `pa` averages the weights after every decision (`false` by
 * default).
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_averaged(struct LinderaParserTrainerConfig *config,
                                                         bool averaged,
                                                         struct LinderaError **error);

/**
 * Sets the table of the pairs of features by its name, in any ASCII case:
 * `hashed` (a table of a fixed size the pairs share; the default) or
 * `exact` (a weight for every pair). `name` is `name_len` bytes of UTF-8.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
 * any other name.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `name` is null with a
 * `name_len` of 0, or points to `name_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_pairs(struct LinderaParserTrainerConfig *config,
                                                      const uint8_t *name,
                                                      size_t name_len,
                                                      struct LinderaError **error);

/**
 * Sets, for `exact`, the training decisions a pair has to be in to get a
 * weight (1 by default).
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_min_support(struct LinderaParserTrainerConfig *config,
                                                            uint32_t min_support,
                                                            struct LinderaError **error);

/**
 * Sets, for `hashed`, the bits of the table, which has 2^bits weights: 1
 * to 30 (22 by default).
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
 * value outside the range.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_bits(struct LinderaParserTrainerConfig *config,
                                                     uint32_t bits,
                                                     struct LinderaError **error);

/**
 * Sets the training decisions a feature has to be in to be used (1 by
 * default).
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_min_count(struct LinderaParserTrainerConfig *config,
                                                          uint32_t min_count,
                                                          struct LinderaError **error);

/**
 * Sets, for `exact`, the threshold under which a pair is left out: a pair
 * whose weight is closer to 0 is. A finite number, 0 or more (0 by
 * default).
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
 * value outside the range.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_pair_threshold(struct LinderaParserTrainerConfig *config,
                                                               double pair_threshold,
                                                               struct LinderaError **error);

/**
 * Sets the weights in the file by their name, in any ASCII case: `f32` as
 * they are, or `i16` or `i8` (the default) as whole numbers times a scale.
 * `name` is `name_len` bytes of UTF-8.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
 * any other name.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `name` is null with a
 * `name_len` of 0, or points to `name_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_quantization(struct LinderaParserTrainerConfig *config,
                                                             const uint8_t *name,
                                                             size_t name_len,
                                                             struct LinderaError **error);

/**
 * Sets, for `dcd`, the seed of the order of the training decisions (1 by
 * default).
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_config_set_seed(struct LinderaParserTrainerConfig *config,
                                                     uint64_t seed,
                                                     struct LinderaError **error);

/**
 * Trains a parser on the training data of the settings and writes a model
 * file with it, as `lindera dependency train-parser` does: the parser is
 * added to the model file of the chunker when one is set. The call returns
 * when the training is over, and writes the summary of the command to the
 * standard error.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `config` is null, its
 * input or its output is not set, or the model file of the chunker is for
 * another dictionary or has no chunker; with `LINDERA_STATUS_IO` when a
 * file cannot be opened, read or written; and with
 * `LINDERA_STATUS_RUNTIME` when the training data cannot be trained on, and
 * in a library that was built without the feature `train`.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_parser_trainer_train(const struct LinderaParserTrainerConfig *config,
                                           struct LinderaError **error);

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
 * Loads a dictionary from the contents of its files, and stores it in
 * `out`. For a program that has the files in memory and no directory with
 * them.
 *
 * `files` is `files_len` files, in any order. Their names are those in the
 * directory of a built dictionary, without the directory: `metadata.json`,
 * `char_def.bin`, `matrix.mtx`, `dict.trie`, `dict.valsidx`, `dict.vals`,
 * `dict.wordsidx`, `dict.words` and `unk.bin`. Other files, such as
 * `NOTICE.txt`, are ignored, so all the files of the directory can be
 * given. The library copies the contents, which can be freed when the
 * function returns.
 *
 * Where there is a directory, prefer `lindera_dictionary_load`: it maps the
 * large files into memory, while a dictionary loaded from bytes stays in
 * memory as a whole.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null or a name
 * is not UTF-8, with `LINDERA_STATUS_DICTIONARY` when a file is missing,
 * which the message names, and with `LINDERA_STATUS_PARSE` when the
 * dictionary has another format version than the library reads or a content
 * cannot be read. The message of the last two starts with
 * `Failed to load dictionary from bytes: `.
 *
 * # Safety
 *
 * `files` is null with a `files_len` of 0, or points to `files_len`
 * readable files. The name and the content of each are null with a length
 * of 0, or point to that many readable bytes. `out` and `error` are null or
 * pointers the function may write a pointer through.
 */
LinderaStatus lindera_dictionary_load_from_bytes(const struct LinderaFile *files,
                                                 size_t files_len,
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
 * A copy of the metadata of a dictionary: what its `metadata.json` holds.
 * The caller frees it with `lindera_metadata_free`. Null for null.
 *
 * # Safety
 *
 * `dictionary` is null or a dictionary that was not freed.
 */
struct LinderaMetadata *lindera_dictionary_metadata(const struct LinderaDictionary *dictionary);

/**
 * Loads a user dictionary with a metadata, and stores it in `out`.
 *
 * `uri` is `uri_len` bytes of UTF-8: the path of a `.csv` file, which is
 * built with `metadata` (normally that of the dictionary the user
 * dictionary is used with), or of a `.bin` file, a user dictionary that was
 * built before. The context IDs of a CSV are not checked here: a tokenizer
 * checks them when it is made with the user dictionary, and names an entry
 * outside the connection matrix by its word ID.
 * `lindera_user_dictionary_load_for` checks them as it builds the CSV, and
 * names the line.
 *
 * # Safety
 *
 * `uri` is null with a `uri_len` of 0, or points to `uri_len` readable
 * bytes. `metadata` is null or a metadata that was not freed. `out` and
 * `error` are null or pointers the function may write a pointer through.
 */
LinderaStatus lindera_user_dictionary_load(const uint8_t *uri,
                                           size_t uri_len,
                                           const struct LinderaMetadata *metadata,
                                           struct LinderaUserDictionary **out,
                                           struct LinderaError **error);

/**
 * Loads a user dictionary for a dictionary, and stores it in `out`.
 *
 * `uri` is `uri_len` bytes of UTF-8: the path of a `.csv` file, which is
 * built with the metadata of `dictionary` and checked against its
 * connection matrix, or of a `.bin` file, a user dictionary that was built
 * before. A line of a CSV that the dictionary cannot hold (a context ID
 * outside its matrix, for one) fails the call, with the line and the
 * surface in the message.
 *
 * # Safety
 *
 * `uri` is null with a `uri_len` of 0, or points to `uri_len` readable
 * bytes. `dictionary` is null or a dictionary that was not freed. `out` and
 * `error` are null or pointers the function may write a pointer through.
 */
LinderaStatus lindera_user_dictionary_load_for(const uint8_t *uri,
                                               size_t uri_len,
                                               const struct LinderaDictionary *dictionary,
                                               struct LinderaUserDictionary **out,
                                               struct LinderaError **error);

/**
 * Loads a user dictionary from the content of a CSV file with a metadata,
 * and stores it in `out`, as `lindera_user_dictionary_load` loads one from
 * the path of the file.
 *
 * `csv` is `csv_len` bytes, the content of the file. The CSV is built with
 * `metadata`, normally that of the dictionary the user dictionary is used
 * with. The context IDs are not checked here: a tokenizer checks them when
 * it is made with the user dictionary, and names an entry outside the
 * connection matrix by its word ID.
 * `lindera_user_dictionary_load_from_bytes_for` checks them as it builds the
 * CSV, and names the line. The library copies what it keeps of the content,
 * which can be freed when the function returns.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` or `metadata` is
 * null, with `LINDERA_STATUS_PARSE` when the content is not a CSV of a user
 * dictionary, in UTF-8, and with `LINDERA_STATUS_BUILD` when more than 255
 * rows have the same surface. The message of the last two starts with
 * `Failed to load user dictionary from bytes: `.
 *
 * # Safety
 *
 * `csv` is null with a `csv_len` of 0, or points to `csv_len` readable
 * bytes. `metadata` is null or a metadata that was not freed. `out` and
 * `error` are null or pointers the function may write a pointer through.
 */
LinderaStatus lindera_user_dictionary_load_from_bytes(const uint8_t *csv,
                                                      size_t csv_len,
                                                      const struct LinderaMetadata *metadata,
                                                      struct LinderaUserDictionary **out,
                                                      struct LinderaError **error);

/**
 * Loads a user dictionary from the content of a CSV file for a dictionary,
 * and stores it in `out`, as `lindera_user_dictionary_load_for` loads one
 * from the path of the file.
 *
 * `csv` is `csv_len` bytes, the content of the file. The CSV is built with
 * the metadata of `dictionary` and checked against its connection matrix. A
 * line the dictionary cannot hold (a context ID outside its matrix, for one)
 * fails the call, with the line and the surface in the message. The library
 * copies what it keeps of the content, which can be freed when the function
 * returns.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` or `dictionary` is
 * null, with `LINDERA_STATUS_PARSE` when the content is not a CSV of a user
 * dictionary for `dictionary`, in UTF-8, and with `LINDERA_STATUS_BUILD`
 * when more than 255 rows have the same surface. The message of the last two
 * starts with `Failed to load user dictionary from bytes: `.
 *
 * # Safety
 *
 * `csv` is null with a `csv_len` of 0, or points to `csv_len` readable
 * bytes. `dictionary` is null or a dictionary that was not freed. `out` and
 * `error` are null or pointers the function may write a pointer through.
 */
LinderaStatus lindera_user_dictionary_load_from_bytes_for(const uint8_t *csv,
                                                          size_t csv_len,
                                                          const struct LinderaDictionary *dictionary,
                                                          struct LinderaUserDictionary **out,
                                                          struct LinderaError **error);

/**
 * Loads a user dictionary from the content of a `.bin` file, a user
 * dictionary that was built before (`lindera_user_dictionary_build`,
 * `lindera_user_dictionary_build_for`), and stores it in `out`.
 *
 * `bytes` is `bytes_len` bytes, the content of the file. The library copies
 * what it keeps of the content, which can be freed when the function
 * returns.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null, and with
 * `LINDERA_STATUS_PARSE` when the content is not a user dictionary that the
 * library reads. The message of the latter starts with
 * `Failed to load user dictionary from bytes: `.
 *
 * # Safety
 *
 * `bytes` is null with a `bytes_len` of 0, or points to `bytes_len` readable
 * bytes. `out` and `error` are null or pointers the function may write a
 * pointer through.
 */
LinderaStatus lindera_user_dictionary_load_bin_from_bytes(const uint8_t *bytes,
                                                          size_t bytes_len,
                                                          struct LinderaUserDictionary **out,
                                                          struct LinderaError **error);

/**
 * Frees a user dictionary. Null does nothing. A tokenizer that was made
 * with the user dictionary has a copy of it.
 *
 * # Safety
 *
 * `user_dictionary` is null or a user dictionary a function of this library
 * gave, which was not freed before.
 */
void lindera_user_dictionary_free(struct LinderaUserDictionary *user_dictionary);

/**
 * Builds a dictionary from its source files, as `lindera dictionary build`
 * does.
 *
 * `input_dir` is the directory of the source files (the lexicons as CSV,
 * `matrix.def`, `char.def`, `unk.def`), `output_dir` the directory the
 * built dictionary is written to, which is made if it is not there, and
 * `metadata` the metadata of the dictionary, such as that of its
 * `metadata.json`. `context_id_freq` is the path of a histogram of the
 * context IDs, such as the `context_id_freq.txt` of a dictionary, or the
 * empty text (`NULL, 0`) for none: when the metadata turns
 * `connection_id_mapping` on, as that of ko-dic and UniDic does, the build
 * relabels the context IDs by how often they are read, by the counts of the
 * histogram or, without one, by the count of the entries. The relabelling
 * changes the speed of tokenizing, never its result. The paths are UTF-8.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `metadata` is null or
 * a path is not UTF-8, with `LINDERA_STATUS_IO` when the source directory
 * or the histogram cannot be read, and with the status of what went wrong
 * when the source does not build. The message starts with
 * `Failed to build dictionary: `.
 *
 * # Safety
 *
 * Each path is null with a length of 0, or points to that many readable
 * bytes. `metadata` is null or a metadata that was not freed. `error` is
 * null or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_dictionary_build(const uint8_t *input_dir,
                                       size_t input_dir_len,
                                       const uint8_t *output_dir,
                                       size_t output_dir_len,
                                       const struct LinderaMetadata *metadata,
                                       const uint8_t *context_id_freq,
                                       size_t context_id_freq_len,
                                       struct LinderaError **error);

/**
 * Builds a user dictionary from a CSV file with a metadata, and writes it
 * to a file.
 *
 * `input_file` is the path of the CSV, and `output_file` the path of the
 * file to write: the loaders choose how to load a user dictionary by its
 * extension, so end it with `.bin`. `metadata` is the metadata to build
 * with, normally that of the dictionary the user dictionary is used with;
 * null is the default metadata (`lindera_metadata_new`). The paths are
 * UTF-8.
 *
 * The context IDs of the rows are not checked here: a tokenizer checks
 * them when it is made with the user dictionary.
 * `lindera_user_dictionary_build_for` checks them as it builds.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when a path is not UTF-8,
 * and with `LINDERA_STATUS_IO` when the CSV cannot be read. The message
 * starts with `Failed to build user dictionary: `.
 *
 * # Safety
 *
 * Each path is null with a length of 0, or points to that many readable
 * bytes. `metadata` is null or a metadata that was not freed. `error` is
 * null or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_user_dictionary_build(const uint8_t *input_file,
                                            size_t input_file_len,
                                            const uint8_t *output_file,
                                            size_t output_file_len,
                                            const struct LinderaMetadata *metadata,
                                            struct LinderaError **error);

/**
 * Builds a user dictionary from a CSV file for a dictionary, and writes it
 * to a file.
 *
 * `input_file` is the path of the CSV, and `output_file` the path of the
 * file to write, which should end with `.bin`. The CSV is built with the
 * metadata of `dictionary`, and the context IDs of every row are checked
 * against its connection matrix: a row outside the matrix fails the build
 * with `LINDERA_STATUS_PARSE`, with the line and the surface in the
 * message, and no file is written. The paths are UTF-8.
 *
 * # Safety
 *
 * Each path is null with a length of 0, or points to that many readable
 * bytes. `dictionary` is null or a dictionary that was not freed. `error`
 * is null or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_user_dictionary_build_for(const uint8_t *input_file,
                                                size_t input_file_len,
                                                const uint8_t *output_file,
                                                size_t output_file_len,
                                                const struct LinderaDictionary *dictionary,
                                                struct LinderaError **error);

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
 * Makes a metadata with the default values: the name `default`, the
 * encoding `UTF-8`, a default word cost of -10000, default context IDs of
 * 1288, a default field value of `*`, the two flags off, the default
 * schema (`lindera_schema_default`) for the dictionary and the schema
 * `surface`, `reading`, `pronunciation` for the user dictionary. Null when
 * the library panics.
 */
struct LinderaMetadata *lindera_metadata_new(void);

/**
 * Reads a metadata from a JSON file, such as the `metadata.json` of a
 * dictionary, and stores it in `out`.
 *
 * `path` is `path_len` bytes of UTF-8. Fails with
 * `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null or `path` is not
 * UTF-8, with `LINDERA_STATUS_IO` when the file cannot be read, and with
 * `LINDERA_STATUS_PARSE` when it is not the JSON of a metadata.
 *
 * # Safety
 *
 * `path` is null with a `path_len` of 0, or points to `path_len` readable
 * bytes. `out` and `error` are null or pointers the function may write a
 * pointer through.
 */
LinderaStatus lindera_metadata_from_json_file(const uint8_t *path,
                                              size_t path_len,
                                              struct LinderaMetadata **out,
                                              struct LinderaError **error);

/**
 * Frees a metadata. Null does nothing.
 *
 * # Safety
 *
 * `metadata` is null or a metadata a function of this library gave, which
 * was not freed before.
 */
void lindera_metadata_free(struct LinderaMetadata *metadata);

/**
 * The name of the dictionary. It is valid until the name is set again or
 * the metadata is freed. No string for null.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed.
 */
struct LinderaStr lindera_metadata_name(const struct LinderaMetadata *metadata);

/**
 * Sets the name of the dictionary. `name` is `name_len` bytes of UTF-8.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed. `name` is null with
 * a `name_len` of 0, or points to `name_len` readable bytes. `error` is
 * null or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_metadata_set_name(struct LinderaMetadata *metadata,
                                        const uint8_t *name,
                                        size_t name_len,
                                        struct LinderaError **error);

/**
 * The character encoding of the source files of the dictionary (for
 * example `"UTF-8"` or `"EUC-JP"`). It is valid until the encoding is set
 * again or the metadata is freed. No string for null.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed.
 */
struct LinderaStr lindera_metadata_encoding(const struct LinderaMetadata *metadata);

/**
 * Sets the character encoding of the source files of the dictionary.
 * `encoding` is `encoding_len` bytes of UTF-8. A name that is no encoding
 * fails when a dictionary is built with the metadata.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed. `encoding` is null
 * with an `encoding_len` of 0, or points to `encoding_len` readable bytes.
 * `error` is null or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_metadata_set_encoding(struct LinderaMetadata *metadata,
                                            const uint8_t *encoding,
                                            size_t encoding_len,
                                            struct LinderaError **error);

/**
 * The cost of an entry of a user dictionary that gives none (a simple
 * entry). 0 for null.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed.
 */
int16_t lindera_metadata_default_word_cost(const struct LinderaMetadata *metadata);

/**
 * Sets the cost of an entry of a user dictionary that gives none.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed. `error` is null or
 * a pointer the function may write a pointer through.
 */
LinderaStatus lindera_metadata_set_default_word_cost(struct LinderaMetadata *metadata,
                                                     int16_t cost,
                                                     struct LinderaError **error);

/**
 * The left context ID of an entry of a user dictionary that gives none. 0
 * for null.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed.
 */
uint16_t lindera_metadata_default_left_context_id(const struct LinderaMetadata *metadata);

/**
 * Sets the left context ID of an entry of a user dictionary that gives
 * none.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed. `error` is null or
 * a pointer the function may write a pointer through.
 */
LinderaStatus lindera_metadata_set_default_left_context_id(struct LinderaMetadata *metadata,
                                                           uint16_t id,
                                                           struct LinderaError **error);

/**
 * The right context ID of an entry of a user dictionary that gives none. 0
 * for null.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed.
 */
uint16_t lindera_metadata_default_right_context_id(const struct LinderaMetadata *metadata);

/**
 * Sets the right context ID of an entry of a user dictionary that gives
 * none.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed. `error` is null or
 * a pointer the function may write a pointer through.
 */
LinderaStatus lindera_metadata_set_default_right_context_id(struct LinderaMetadata *metadata,
                                                            uint16_t id,
                                                            struct LinderaError **error);

/**
 * The value of the fields a simple entry of a user dictionary lacks (`*`
 * by default). It is valid until the value is set again or the metadata is
 * freed. No string for null.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed.
 */
struct LinderaStr lindera_metadata_default_field_value(const struct LinderaMetadata *metadata);

/**
 * Sets the value of the fields a simple entry of a user dictionary lacks.
 * `value` is `value_len` bytes of UTF-8.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed. `value` is null
 * with a `value_len` of 0, or points to `value_len` readable bytes. `error`
 * is null or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_metadata_set_default_field_value(struct LinderaMetadata *metadata,
                                                       const uint8_t *value,
                                                       size_t value_len,
                                                       struct LinderaError **error);

/**
 * Whether the rows of the CSV files may have a varying number of columns.
 * `false` for null.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed.
 */
bool lindera_metadata_flexible_csv(const struct LinderaMetadata *metadata);

/**
 * Sets whether the rows of the CSV files may have a varying number of
 * columns.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed. `error` is null or
 * a pointer the function may write a pointer through.
 */
LinderaStatus lindera_metadata_set_flexible_csv(struct LinderaMetadata *metadata,
                                                bool flexible_csv,
                                                struct LinderaError **error);

/**
 * Whether a build skips the rows with an invalid cost or context ID (one
 * that is no number, or a context ID outside the connection matrix),
 * instead of failing. `false` for null.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed.
 */
bool lindera_metadata_skip_invalid_cost_or_id(const struct LinderaMetadata *metadata);

/**
 * Sets whether a build skips the rows with an invalid cost or context ID,
 * instead of failing.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed. `error` is null or
 * a pointer the function may write a pointer through.
 */
LinderaStatus lindera_metadata_set_skip_invalid_cost_or_id(struct LinderaMetadata *metadata,
                                                           bool skip_invalid_cost_or_id,
                                                           struct LinderaError **error);

/**
 * A copy of the schema of the dictionary: the fields of the rows of its
 * lexicons. The caller frees it with `lindera_schema_free`. Null for null.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed.
 */
struct LinderaSchema *lindera_metadata_dictionary_schema(const struct LinderaMetadata *metadata);

/**
 * Sets the schema of the dictionary. The metadata copies the schema.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed. `schema` is null or
 * a schema that was not freed. `error` is null or a pointer the function
 * may write a pointer through.
 */
LinderaStatus lindera_metadata_set_dictionary_schema(struct LinderaMetadata *metadata,
                                                     const struct LinderaSchema *schema,
                                                     struct LinderaError **error);

/**
 * A copy of the schema of the user dictionaries: the fields of a simple
 * entry of a CSV. The caller frees it with `lindera_schema_free`. Null for
 * null.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed.
 */
struct LinderaSchema *lindera_metadata_user_dictionary_schema(const struct LinderaMetadata *metadata);

/**
 * Sets the schema of the user dictionaries. The metadata copies the
 * schema.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed. `schema` is null or
 * a schema that was not freed. `error` is null or a pointer the function
 * may write a pointer through.
 */
LinderaStatus lindera_metadata_set_user_dictionary_schema(struct LinderaMetadata *metadata,
                                                          const struct LinderaSchema *schema,
                                                          struct LinderaError **error);

/**
 * The left-space penalty rules the dictionary ships (those of ko-dic, for
 * one), as JSON text such as `{"rules":[{"pos":["JKS"],"cost":6000}]}`:
 * what `lindera_tokenizer_builder_set_space_penalty` takes. It is valid
 * until the metadata is freed. No string for null and for a metadata
 * without rules.
 *
 * # Safety
 *
 * `metadata` is null or a metadata that was not freed.
 */
struct LinderaStr lindera_metadata_space_penalty_json(const struct LinderaMetadata *metadata);

/**
 * Makes a penalty with the default values: a threshold of 2 characters and
 * a penalty of 3000 for words of kanji alone, a threshold of 7 characters
 * and a penalty of 1700 for the other words. Null when the library panics.
 */
struct LinderaPenalty *lindera_penalty_new(void);

/**
 * Frees a penalty. Null does nothing. A mode that was made from the penalty
 * has a copy of it.
 *
 * # Safety
 *
 * `penalty` is null or a penalty a function of this library gave, which was
 * not freed before.
 */
void lindera_penalty_free(struct LinderaPenalty *penalty);

/**
 * The number of characters over which a word of kanji alone is penalized.
 * 0 for null.
 *
 * # Safety
 *
 * `penalty` is null or a penalty that was not freed.
 */
size_t lindera_penalty_kanji_penalty_length_threshold(const struct LinderaPenalty *penalty);

/**
 * The cost of each character of a word of kanji alone over its threshold.
 * 0 for null.
 *
 * # Safety
 *
 * `penalty` is null or a penalty that was not freed.
 */
int32_t lindera_penalty_kanji_penalty_length_penalty(const struct LinderaPenalty *penalty);

/**
 * The number of characters over which a word that is not of kanji alone is
 * penalized. 0 for null.
 *
 * # Safety
 *
 * `penalty` is null or a penalty that was not freed.
 */
size_t lindera_penalty_other_penalty_length_threshold(const struct LinderaPenalty *penalty);

/**
 * The cost of each character of a word that is not of kanji alone over its
 * threshold. 0 for null.
 *
 * # Safety
 *
 * `penalty` is null or a penalty that was not freed.
 */
int32_t lindera_penalty_other_penalty_length_penalty(const struct LinderaPenalty *penalty);

/**
 * Sets the number of characters over which a word of kanji alone is
 * penalized.
 *
 * # Safety
 *
 * `penalty` is null or a penalty that was not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_penalty_set_kanji_penalty_length_threshold(struct LinderaPenalty *penalty,
                                                                 size_t threshold,
                                                                 struct LinderaError **error);

/**
 * Sets the cost of each character of a word of kanji alone over its
 * threshold.
 *
 * # Safety
 *
 * `penalty` is null or a penalty that was not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_penalty_set_kanji_penalty_length_penalty(struct LinderaPenalty *penalty,
                                                               int32_t cost,
                                                               struct LinderaError **error);

/**
 * Sets the number of characters over which a word that is not of kanji
 * alone is penalized.
 *
 * # Safety
 *
 * `penalty` is null or a penalty that was not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_penalty_set_other_penalty_length_threshold(struct LinderaPenalty *penalty,
                                                                 size_t threshold,
                                                                 struct LinderaError **error);

/**
 * Sets the cost of each character of a word that is not of kanji alone
 * over its threshold.
 *
 * # Safety
 *
 * `penalty` is null or a penalty that was not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_penalty_set_other_penalty_length_penalty(struct LinderaPenalty *penalty,
                                                               int32_t cost,
                                                               struct LinderaError **error);

/**
 * Makes the normal mode. Null when the library panics.
 */
struct LinderaMode *lindera_mode_normal(void);

/**
 * Makes the decompose mode with a penalty, of which it takes a copy; null
 * is the default penalty. Null when the library panics.
 *
 * # Safety
 *
 * `penalty` is null or a penalty that was not freed.
 */
struct LinderaMode *lindera_mode_decompose(const struct LinderaPenalty *penalty);

/**
 * Makes the mode a name stands for, and stores it in `out`: `"normal"`, or
 * `"decompose"` with the default penalty. `name` is `name_len` bytes of
 * UTF-8. Another name is `LINDERA_STATUS_INVALID_ARGUMENT`.
 *
 * # Safety
 *
 * `name` is null with a `name_len` of 0, or points to `name_len` readable
 * bytes. `out` and `error` are null or pointers the function may write a
 * pointer through.
 */
LinderaStatus lindera_mode_from_str(const uint8_t *name,
                                    size_t name_len,
                                    struct LinderaMode **out,
                                    struct LinderaError **error);

/**
 * Frees a mode. Null does nothing. A builder or a tokenizer that was given
 * the mode has a copy of it.
 *
 * # Safety
 *
 * `mode` is null or a mode a function of this library gave, which was not
 * freed before.
 */
void lindera_mode_free(struct LinderaMode *mode);

/**
 * The name of a mode: `"normal"` or `"decompose"`. The text ends with a NUL
 * and is static. Null for null.
 *
 * # Safety
 *
 * `mode` is null or a mode that was not freed.
 */
const char *lindera_mode_name(const struct LinderaMode *mode);

/**
 * A copy of the penalty of a decompose mode, which the caller frees with
 * `lindera_penalty_free`. Null for the normal mode and for null.
 *
 * # Safety
 *
 * `mode` is null or a mode that was not freed.
 */
struct LinderaPenalty *lindera_mode_penalty(const struct LinderaMode *mode);

/**
 * Tells whether a mode is the normal mode. `false` for null.
 *
 * # Safety
 *
 * `mode` is null or a mode that was not freed.
 */
bool lindera_mode_is_normal(const struct LinderaMode *mode);

/**
 * Tells whether a mode is the decompose mode. `false` for null.
 *
 * # Safety
 *
 * `mode` is null or a mode that was not freed.
 */
bool lindera_mode_is_decompose(const struct LinderaMode *mode);

/**
 * Tells whether two modes are the same: both normal, or both decompose
 * with the same penalty. `false` when either is null.
 *
 * # Safety
 *
 * `a` and `b` are null or modes that were not freed.
 */
bool lindera_mode_equals(const struct LinderaMode *a, const struct LinderaMode *b);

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
 * Makes a schema from the names of its fields, and stores it in `out`.
 *
 * `fields` is an array of `fields_len` strings, each UTF-8: the names, in
 * the order of the columns. The first four fields of a schema are the
 * surface, the left context ID, the right context ID and the cost, whatever
 * their names; the others are the fields of the dictionary's own. The
 * schema copies the names.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null, when
 * `fields` is null with a `fields_len` that is not 0, or when a name is
 * not UTF-8.
 *
 * # Safety
 *
 * `fields` is null with a `fields_len` of 0, or points to `fields_len`
 * strings, each of which is null with a length of 0 or points to that many
 * readable bytes. `out` and `error` are null or pointers the function may
 * write a pointer through.
 */
LinderaStatus lindera_schema_new(const struct LinderaStr *fields,
                                 size_t fields_len,
                                 struct LinderaSchema **out,
                                 struct LinderaError **error);

/**
 * Makes the default schema, of 13 fields: `surface`, `left_context_id`,
 * `right_context_id`, `cost`, `major_pos`, `pos_detail_1`, `pos_detail_2`,
 * `pos_detail_3`, `conjugation_type`, `conjugation_form`, `base_form`,
 * `reading` and `pronunciation`. Null when the library panics.
 */
struct LinderaSchema *lindera_schema_default(void);

/**
 * Frees a schema. Null does nothing. A metadata that was given the schema
 * has a copy of it.
 *
 * # Safety
 *
 * `schema` is null or a schema a function of this library gave, which was
 * not freed before.
 */
void lindera_schema_free(struct LinderaSchema *schema);

/**
 * The number of fields of a schema. 0 for null.
 *
 * # Safety
 *
 * `schema` is null or a schema that was not freed.
 */
size_t lindera_schema_field_count(const struct LinderaSchema *schema);

/**
 * The names of the fields of a schema, in their order. They are valid
 * until the schema is freed. No strings for null.
 *
 * # Safety
 *
 * `schema` is null or a schema that was not freed.
 */
struct LinderaStrs lindera_schema_fields(const struct LinderaSchema *schema);

/**
 * The names of the fields of a schema after the first four (the surface,
 * the two context IDs and the cost), in their order: the fields a token
 * gives as its details. They are valid until the schema is freed. No
 * strings for null and for a schema of four fields or fewer.
 *
 * # Safety
 *
 * `schema` is null or a schema that was not freed.
 */
struct LinderaStrs lindera_schema_custom_fields(const struct LinderaSchema *schema);

/**
 * Looks for a field by its name, and stores its index in `out_index`.
 *
 * `name` is `name_len` bytes of UTF-8. Returns `true` when the schema has
 * the field, and `false`, with `out_index` as it was, when it has none,
 * when `schema` is null, or when `name` is not UTF-8. `out_index` may be
 * null, to only ask whether the field is there.
 *
 * # Safety
 *
 * `schema` is null or a schema that was not freed. `name` is null with a
 * `name_len` of 0, or points to `name_len` readable bytes. `out_index` is
 * null or a pointer the function may write through.
 */
bool lindera_schema_field_index(const struct LinderaSchema *schema,
                                const uint8_t *name,
                                size_t name_len,
                                size_t *out_index);

/**
 * The name of the field at an index. It is valid until the schema is
 * freed. No string for null and for an index the schema does not have.
 *
 * # Safety
 *
 * `schema` is null or a schema that was not freed.
 */
struct LinderaStr lindera_schema_field_name(const struct LinderaSchema *schema, size_t index);

/**
 * The definition of the field of a name: its index and what it holds (the
 * first four fields are the surface, the context IDs and the cost, the
 * others are custom). It has no description. The caller frees it with
 * `lindera_field_definition_free`.
 *
 * `name` is `name_len` bytes of UTF-8. Null when the schema has no such
 * field, when `schema` is null, or when `name` is not UTF-8.
 *
 * # Safety
 *
 * `schema` is null or a schema that was not freed. `name` is null with a
 * `name_len` of 0, or points to `name_len` readable bytes.
 */
struct LinderaFieldDefinition *lindera_schema_field_by_name(const struct LinderaSchema *schema,
                                                            const uint8_t *name,
                                                            size_t name_len);

/**
 * Checks the values of one entry (a row of a CSV) against a schema.
 *
 * `record` is an array of `record_len` strings, each UTF-8: the values, in
 * the order of the fields. Fails with `LINDERA_STATUS_VALIDATION` when the
 * record has fewer values than the schema has fields, or when a value of a
 * field of the schema is empty (blank, for the context IDs and the cost),
 * with the field in the message. Values after the fields of the schema are
 * not checked.
 *
 * # Safety
 *
 * `schema` is null or a schema that was not freed. `record` is null with a
 * `record_len` of 0, or points to `record_len` strings, each of which is
 * null with a length of 0 or points to that many readable bytes. `error`
 * is null or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_schema_validate_record(const struct LinderaSchema *schema,
                                             const struct LinderaStr *record,
                                             size_t record_len,
                                             struct LinderaError **error);

/**
 * Makes the definition of a field, and stores it in `out`.
 *
 * `name` is `name_len` bytes of UTF-8. `field_type` is one of the
 * `LINDERA_FIELD_TYPE_*` constants. `description` is `description_len`
 * bytes of UTF-8, or null for a definition without a description.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null, when
 * `name` or `description` is not UTF-8, or when `field_type` is none of the
 * constants.
 *
 * # Safety
 *
 * `name` is null with a `name_len` of 0, or points to `name_len` readable
 * bytes, and `description` likewise with `description_len`. `out` and
 * `error` are null or pointers the function may write a pointer through.
 */
LinderaStatus lindera_field_definition_new(size_t index,
                                           const uint8_t *name,
                                           size_t name_len,
                                           LinderaFieldType field_type,
                                           const uint8_t *description,
                                           size_t description_len,
                                           struct LinderaFieldDefinition **out,
                                           struct LinderaError **error);

/**
 * Frees the definition of a field. Null does nothing.
 *
 * # Safety
 *
 * `field_definition` is null or a definition a function of this library
 * gave, which was not freed before.
 */
void lindera_field_definition_free(struct LinderaFieldDefinition *field_definition);

/**
 * The index of a field in its schema, from 0. 0 for null.
 *
 * # Safety
 *
 * `field_definition` is null or a definition that was not freed.
 */
size_t lindera_field_definition_index(const struct LinderaFieldDefinition *field_definition);

/**
 * The name of a field. It is valid until the definition is freed. No
 * string for null.
 *
 * # Safety
 *
 * `field_definition` is null or a definition that was not freed.
 */
struct LinderaStr lindera_field_definition_name(const struct LinderaFieldDefinition *field_definition);

/**
 * What a field holds: one of the `LINDERA_FIELD_TYPE_*` constants.
 * `LINDERA_FIELD_TYPE_SURFACE`, which is 0, for null.
 *
 * # Safety
 *
 * `field_definition` is null or a definition that was not freed.
 */
LinderaFieldType lindera_field_definition_field_type(const struct LinderaFieldDefinition *field_definition);

/**
 * The description of a field. It is valid until the definition is freed.
 * No string for null and for a definition without a description, as those
 * a schema gives are.
 *
 * # Safety
 *
 * `field_definition` is null or a definition that was not freed.
 */
struct LinderaStr lindera_field_definition_description(const struct LinderaFieldDefinition *field_definition);

/**
 * The name of a field type, in lower case (`"surface"`,
 * `"left_context_id"`, `"right_context_id"`, `"cost"`, `"custom"`), or
 * `"unknown"` for a value that is no field type. The text ends with a NUL
 * and is static.
 */
const char *lindera_field_type_name(LinderaFieldType field_type);

/**
 * Makes a token filter, and stores it in `out`. `kind` (`kind_len` bytes of
 * UTF-8) is the name of the filter, for example `japanese_stop_tags`, and
 * `args_json` (`args_json_len` bytes) its arguments as a JSON object, for
 * example `{"tags":["助動詞"]}`; an empty text is no arguments.
 *
 * Fails when the name is not that of a token filter, when the filter cannot
 * work with the arguments, and when a file they name cannot be read. Some
 * mistakes, such as an argument that the filter does not know, are ignored
 * with a warning in v7, and will be errors in v8.0.0.
 *
 * # Safety
 *
 * `kind` and `args_json` are null with a length of 0, or point to that many
 * readable bytes. `out` and `error` are null or pointers the function may
 * write a pointer through.
 */
LinderaStatus lindera_token_filter_new(const uint8_t *kind,
                                       size_t kind_len,
                                       const uint8_t *args_json,
                                       size_t args_json_len,
                                       struct LinderaTokenFilter **out,
                                       struct LinderaError **error);

/**
 * Frees a token filter. Null does nothing. The results it gave and the
 * builders it was appended to do not need it.
 *
 * # Safety
 *
 * `filter` is null or a token filter a function of this library gave, which
 * was not freed before and which no other call is using.
 */
void lindera_token_filter_free(struct LinderaTokenFilter *filter);

/**
 * Applies a token filter to `tokens_len` tokens, in the order of the text:
 * those of a result, or tokens a program filled itself.
 *
 * The tokens and what they point to are read during the call and are not
 * changed. `dictionary` is the dictionary the tokens are from: the filters
 * read its name and its schema, which names the details. The details of the
 * tokens are taken as they are, and a word is never looked up again.
 *
 * On success it stores a result in `out_result` and fills `out_tokens` with
 * the filtered tokens, as `lindera_tokenizer_tokenize` does. The result has
 * copies of all it gives: the tokens passed in, and the result they are
 * from, can be freed before it. `out_result` must not be the variable that
 * holds that result, which could not be freed any more.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when a token cannot be one:
 * `byte_end` is less than `byte_start`, `position_length` is 0, a string is
 * not UTF-8, or `flags` or the role of the dependency has another value than
 * the constants of this header. On a failure, `*out_result` is null and
 * `out_tokens->len` is 0.
 *
 * # Safety
 *
 * `filter` is null or a token filter that was not freed. `tokens` is null
 * with a `tokens_len` of 0, or points to `tokens_len` readable tokens; the
 * strings of each, and its `details`, are null with a length of 0 or point
 * to that much readable memory, and its `dependency` is null or points to a
 * readable dependency. `dictionary` is null or a dictionary that was not
 * freed. `out_result`, `out_tokens` and `error` are null or pointers the
 * function may write through.
 */
LinderaStatus lindera_token_filter_apply(const struct LinderaTokenFilter *filter,
                                         const struct LinderaToken *tokens,
                                         size_t tokens_len,
                                         const struct LinderaDictionary *dictionary,
                                         struct LinderaResult **out_result,
                                         struct LinderaTokens *out_tokens,
                                         struct LinderaError **error);

/**
 * Applies a token filter as `lindera_token_filter_apply` does, for a program
 * whose strings count UTF-16, such as a binding for another language: each
 * token has its offsets in UTF-16 (`ranges`, `tokens_len` of them) next to
 * those in bytes, and keeps both.
 *
 * The filter gives what it gives with the offsets in bytes. A token the
 * program made may have none: its `byte_start` and `byte_end` are
 * `LINDERA_NO_OFFSET`. It is then its offsets in UTF-16 that say whether it
 * overlaps another token and whether its surface is as long as its range.
 * A filtered token that was made from such a token has none either. A token
 * that starts before the one before it in UTF-16, as the first of the next
 * text does, counts as one that overlaps it.
 *
 * Fails as `lindera_token_filter_apply` does, and with
 * `LINDERA_STATUS_INVALID_ARGUMENT` when the `end` of a range is less than
 * its `start`. On a failure, `*out_result` is null, `out_tokens->tokens.len`
 * is 0 and `out_tokens->ranges` is null.
 *
 * # Safety
 *
 * As `lindera_token_filter_apply`, and `ranges` is null with a `tokens_len`
 * of 0, or points to `tokens_len` readable ranges.
 */
LinderaStatus lindera_token_filter_apply_utf16(const struct LinderaTokenFilter *filter,
                                               const struct LinderaToken *tokens,
                                               const struct LinderaUtf16Range *ranges,
                                               size_t tokens_len,
                                               const struct LinderaDictionary *dictionary,
                                               struct LinderaResult **out_result,
                                               struct LinderaUtf16Tokens *out_tokens,
                                               struct LinderaError **error);

/**
 * Makes a builder with the default settings, or with those of the
 * configuration file that the environment variable `LINDERA_CONFIG_FILE`
 * names, and stores it in `out`. A library should use
 * `lindera_tokenizer_builder_from_config`, which does not read the
 * environment.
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
 * Makes a builder from a configuration, without reading the environment, and
 * stores it in `out`.
 *
 * `config_json` is `config_json_len` bytes of UTF-8: a JSON object with what
 * a configuration file holds, `segmenter`, `character_filters` and
 * `token_filters`, each of which can be left out. An empty text and `{}` are
 * a builder without settings.
 *
 * # Safety
 *
 * `config_json` is null with a `config_json_len` of 0, or points to
 * `config_json_len` readable bytes. `out` and `error` are null or pointers
 * the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_from_config(const uint8_t *config_json,
                                                    size_t config_json_len,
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
 * Sets a dictionary that is loaded, in place of the one set before, of
 * either kind. The builder and its tokenizers share the data of the
 * dictionary, which is not loaded again: the caller still frees
 * `dictionary`, before or after them.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `dictionary` is null or
 * a dictionary that was not freed. `error` is null or a pointer the function
 * may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_set_dictionary_instance(struct LinderaTokenizerBuilder *builder,
                                                                const struct LinderaDictionary *dictionary,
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
 * order they were appended. A name that is no filter, and arguments the filter
 * cannot work with, are reported when the tokenizer is built. Some mistakes,
 * such as an argument that the filter does not know, are ignored with a
 * warning in v7, and will be errors in v8.0.0.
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
 * Appends a character filter that `lindera_character_filter_new` made. It
 * runs where it was appended, before or after the filters appended by their
 * names. The builder does not need `filter` afterwards: the caller still
 * frees it, and can append it to other builders.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `filter` is null or a
 * character filter that was not freed. `error` is null or a pointer the
 * function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_append_character_filter_instance(struct LinderaTokenizerBuilder *builder,
                                                                         const struct LinderaCharacterFilter *filter,
                                                                         struct LinderaError **error);

/**
 * Appends a token filter. `kind` (`kind_len` bytes of UTF-8) is the name of
 * the filter, for example `lowercase`, and `args_json` (`args_json_len`
 * bytes) its arguments as a JSON object, for example `{"min":2}` for
 * `length`; an empty text is no arguments. The filters run in the order they
 * were appended. A name that is no filter, and arguments the filter cannot
 * work with, are reported when the tokenizer is built. Some mistakes, such as
 * an argument that the filter does not know, are ignored with a warning in v7,
 * and will be errors in v8.0.0.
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
 * Appends a token filter that `lindera_token_filter_new` made. It runs
 * where it was appended, before or after the filters appended by their
 * names. The builder does not need `filter` afterwards: the caller still
 * frees it, and can append it to other builders.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `filter` is null or a
 * token filter that was not freed. `error` is null or a pointer the
 * function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_append_token_filter_instance(struct LinderaTokenizerBuilder *builder,
                                                                     const struct LinderaTokenFilter *filter,
                                                                     struct LinderaError **error);

/**
 * Sets the mode, of which the builder takes a copy: the normal mode, or the
 * decompose mode with its penalty. The default is the normal mode.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `mode` is null or a
 * mode that was not freed. `error` is null or a pointer the function may
 * write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_set_mode(struct LinderaTokenizerBuilder *builder,
                                                 const struct LinderaMode *mode,
                                                 struct LinderaError **error);

/**
 * Sets the user dictionary: `uri` is `uri_len` bytes of UTF-8, the path of
 * a `.csv` file, which is built with the metadata of the dictionary, or of a
 * `.bin` file that was built before. It is loaded when the tokenizer is
 * built.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `uri` is null with a
 * `uri_len` of 0, or points to `uri_len` readable bytes. `error` is null or
 * a pointer the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_set_user_dictionary(struct LinderaTokenizerBuilder *builder,
                                                            const uint8_t *uri,
                                                            size_t uri_len,
                                                            struct LinderaError **error);

/**
 * Sets a user dictionary that is loaded, in place of the one set before, of
 * either kind. It is one that was loaded for the dictionary of the builder.
 * The builder takes a copy: the caller still frees `user_dictionary`, before
 * or after the builder and its tokenizers.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `user_dictionary` is
 * null or a user dictionary that was not freed. `error` is null or a pointer
 * the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_set_user_dictionary_instance(struct LinderaTokenizerBuilder *builder,
                                                                     const struct LinderaUserDictionary *user_dictionary,
                                                                     struct LinderaError **error);

/**
 * Sets the left-space penalty (Korean), from JSON text (`json_len` bytes of
 * UTF-8):
 *
 * - `null`, or an empty text: the default, which is the rules the
 *   dictionary ships, if any (ko-dic ships those of mecab-ko-dic);
 * - `false`: no penalty;
 * - `true`: the rules of the dictionary, which must ship some;
 * - an object such as `{"rules":[{"pos":["JKS"],"cost":6000}]}`: these
 *   rules.
 *
 * Another value is `LINDERA_STATUS_INVALID_ARGUMENT`.
 *
 * # Safety
 *
 * `builder` is null or a builder that was not freed. `json` is null with a
 * `json_len` of 0, or points to `json_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_builder_set_space_penalty(struct LinderaTokenizerBuilder *builder,
                                                          const uint8_t *json,
                                                          size_t json_len,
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
 * Makes a tokenizer from a dictionary that is loaded, and stores it in
 * `out`. The tokenizer takes what it needs of the three objects, which the
 * caller still frees.
 *
 * - `mode` is the mode; null is the normal mode.
 * - `user_dictionary` is a user dictionary; null is none. One whose words
 *   the dictionary cannot hold (a context ID outside its connection matrix)
 *   fails the call.
 * - `space_penalty_json` (`space_penalty_json_len` bytes of UTF-8) is the
 *   left-space penalty, in the forms
 *   `lindera_tokenizer_builder_set_space_penalty` takes; an empty text is
 *   the default of the dictionary.
 *
 * The tokenizer has no filters; a builder makes one with filters.
 *
 * # Safety
 *
 * `dictionary`, `mode` and `user_dictionary` are null or objects that were
 * not freed. `space_penalty_json` is null with a length of 0, or points to
 * that many readable bytes. `out` and `error` are null or pointers the
 * function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_new(const struct LinderaDictionary *dictionary,
                                    const struct LinderaMode *mode,
                                    const struct LinderaUserDictionary *user_dictionary,
                                    const uint8_t *space_penalty_json,
                                    size_t space_penalty_json_len,
                                    struct LinderaTokenizer **out,
                                    struct LinderaError **error);

/**
 * Makes a copy of a tokenizer, and stores it in `out`: a tokenizer with the
 * same dictionary, mode, filters and settings, which gives the same tokens.
 * The caller frees it with `lindera_tokenizer_free`.
 *
 * The calls on one tokenizer take turns, so threads that tokenize in
 * parallel each need a tokenizer of their own, and a copy is one that does
 * not load the dictionary again: it shares the dictionary of the tokenizer
 * it was made from, and has a copy of its user dictionary. Neither of the
 * two needs the other afterwards: they are freed in any order.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `tokenizer` or `out` is
 * null.
 *
 * # Safety
 *
 * `tokenizer` is null or a tokenizer that was not freed. `out` and `error`
 * are null or pointers the function may write a pointer through.
 */
LinderaStatus lindera_tokenizer_clone(const struct LinderaTokenizer *tokenizer,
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
 * Tokenizes `text` (`text_len` bytes of UTF-8) and gives the surfaces of
 * the tokens alone, without their details: the fast way for a caller that
 * needs the words and where they are, and no part of speech.
 *
 * On success it stores a result in `out_result` and fills `out_surfaces`:
 * `out_surfaces->surfaces[i]` for `i` below `out_surfaces->len`, which are
 * the surfaces `lindera_tokenizer_tokenize` gives. Everything
 * `out_surfaces` points to belongs to the result, which the caller frees
 * once with `lindera_result_free`.
 *
 * On a failure, `*out_result` is null and `out_surfaces->len` is 0.
 *
 * # Safety
 *
 * `tokenizer` is null or a tokenizer that was not freed. `text` is null
 * with a `text_len` of 0, or points to `text_len` readable bytes.
 * `out_result`, `out_surfaces` and `error` are null or pointers the
 * function may write through.
 */
LinderaStatus lindera_tokenizer_tokenize_surfaces(const struct LinderaTokenizer *tokenizer,
                                                  const uint8_t *text,
                                                  size_t text_len,
                                                  struct LinderaResult **out_result,
                                                  struct LinderaSurfaces *out_surfaces,
                                                  struct LinderaError **error);

/**
 * Tokenizes `text` (`text_len` bytes of UTF-8) and gives up to `n`
 * tokenizations, the best first, each with its cost.
 *
 * - `unique` leaves out a tokenization whose word boundaries are those of
 *   one before it.
 * - `cost_threshold` is null, or points to a number: tokenizations that
 *   cost more than the best one plus that number are left out.
 *
 * On success it stores a result in `out_result` and fills `out_nbest`:
 * `out_nbest->results[i]` for `i` below `out_nbest->len`, each with its
 * `tokens` and its `cost`. Everything `out_nbest` points to belongs to the
 * result, which the caller frees once with `lindera_result_free`.
 *
 * On a failure, `*out_result` is null and `out_nbest->len` is 0.
 *
 * # Safety
 *
 * `tokenizer` is null or a tokenizer that was not freed. `text` is null
 * with a `text_len` of 0, or points to `text_len` readable bytes.
 * `cost_threshold` is null or points to a readable number. `out_result`,
 * `out_nbest` and `error` are null or pointers the function may write
 * through.
 */
LinderaStatus lindera_tokenizer_tokenize_nbest(const struct LinderaTokenizer *tokenizer,
                                               const uint8_t *text,
                                               size_t text_len,
                                               size_t n,
                                               bool unique,
                                               const int64_t *cost_threshold,
                                               struct LinderaResult **out_result,
                                               struct LinderaNbest *out_nbest,
                                               struct LinderaError **error);

/**
 * Tokenizes each of `texts_len` texts as `lindera_tokenizer_tokenize` does,
 * on up to `max_threads` threads; 0 is the number of threads the system
 * reports. `texts[i]` is a pointer and a length, bytes of UTF-8.
 *
 * On success it stores a result in `out_result` and fills `out_batch`:
 * `out_batch->texts[i]` for `i` below `out_batch->len`, the tokens of each
 * text in the order of `texts`. Everything `out_batch` points to belongs to
 * the one result, which the caller frees once with `lindera_result_free`.
 *
 * On a failure (the first text that fails, in the order of `texts`),
 * `*out_result` is null and `out_batch->len` is 0.
 *
 * # Safety
 *
 * `tokenizer` is null or a tokenizer that was not freed. `texts` is null
 * with a `texts_len` of 0, or points to `texts_len` readable strings, each
 * null with a length of 0 or a pointer to that many readable bytes.
 * `out_result`, `out_batch` and `error` are null or pointers the function
 * may write through.
 */
LinderaStatus lindera_tokenizer_tokenize_batch(const struct LinderaTokenizer *tokenizer,
                                               const struct LinderaStr *texts,
                                               size_t texts_len,
                                               size_t max_threads,
                                               struct LinderaResult **out_result,
                                               struct LinderaTokensBatch *out_batch,
                                               struct LinderaError **error);

/**
 * Tokenizes each of `texts_len` texts as
 * `lindera_tokenizer_tokenize_surfaces` does, on up to `max_threads`
 * threads; 0 is the number of threads the system reports.
 *
 * On success it stores a result in `out_result` and fills `out_batch`:
 * `out_batch->texts[i]` for `i` below `out_batch->len`, the surfaces of
 * each text in the order of `texts`. The caller frees the one result once
 * with `lindera_result_free`.
 *
 * On a failure, `*out_result` is null and `out_batch->len` is 0.
 *
 * # Safety
 *
 * As `lindera_tokenizer_tokenize_batch`.
 */
LinderaStatus lindera_tokenizer_tokenize_surfaces_batch(const struct LinderaTokenizer *tokenizer,
                                                        const struct LinderaStr *texts,
                                                        size_t texts_len,
                                                        size_t max_threads,
                                                        struct LinderaResult **out_result,
                                                        struct LinderaSurfacesBatch *out_batch,
                                                        struct LinderaError **error);

/**
 * Tokenizes each of `texts_len` texts as `lindera_tokenizer_tokenize_nbest`
 * does, with the same `n`, `unique` and `cost_threshold` for every text, on
 * up to `max_threads` threads; 0 is the number of threads the system
 * reports.
 *
 * On success it stores a result in `out_result` and fills `out_batch`:
 * `out_batch->texts[i]` for `i` below `out_batch->len`, the tokenizations
 * of each text in the order of `texts`. The caller frees the one result
 * once with `lindera_result_free`.
 *
 * On a failure, `*out_result` is null and `out_batch->len` is 0.
 *
 * # Safety
 *
 * As `lindera_tokenizer_tokenize_batch`; `cost_threshold` is null or points
 * to a readable number.
 */
LinderaStatus lindera_tokenizer_tokenize_nbest_batch(const struct LinderaTokenizer *tokenizer,
                                                     const struct LinderaStr *texts,
                                                     size_t texts_len,
                                                     size_t n,
                                                     bool unique,
                                                     const int64_t *cost_threshold,
                                                     size_t max_threads,
                                                     struct LinderaResult **out_result,
                                                     struct LinderaNbestBatch *out_batch,
                                                     struct LinderaError **error);

/**
 * Makes the settings of a training, with the default values: a
 * regularization coefficient of 1.0, at most 100 iterations, as many
 * threads as the machine has CPUs, L2 regularization, an Elastic Net L1
 * ratio of 0.5 and a convergence tolerance of 5e-5. The files have no
 * default. Null when the library panics.
 */
struct LinderaTrainerConfig *lindera_trainer_config_new(void);

/**
 * Frees the settings of a training. Null does nothing.
 *
 * # Safety
 *
 * `config` is null or settings a function of this library gave, which were
 * not freed before.
 */
void lindera_trainer_config_free(struct LinderaTrainerConfig *config);

/**
 * Sets the seed lexicon: a CSV file of the words the dictionary starts
 * from. `path` is `path_len` bytes of UTF-8; the empty text takes the file
 * out of the settings.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_seed(struct LinderaTrainerConfig *config,
                                              const uint8_t *path,
                                              size_t path_len,
                                              struct LinderaError **error);

/**
 * Sets the training corpus: text annotated with the words and their
 * features. `path` is `path_len` bytes of UTF-8; the empty text takes the
 * file out of the settings.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_corpus(struct LinderaTrainerConfig *config,
                                                const uint8_t *path,
                                                size_t path_len,
                                                struct LinderaError **error);

/**
 * Sets the character definition (`char.def`). `path` is `path_len` bytes
 * of UTF-8; the empty text takes the file out of the settings.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_char_def(struct LinderaTrainerConfig *config,
                                                  const uint8_t *path,
                                                  size_t path_len,
                                                  struct LinderaError **error);

/**
 * Sets the unknown word definition (`unk.def`). `path` is `path_len` bytes
 * of UTF-8; the empty text takes the file out of the settings.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_unk_def(struct LinderaTrainerConfig *config,
                                                 const uint8_t *path,
                                                 size_t path_len,
                                                 struct LinderaError **error);

/**
 * Sets the feature definition (`feature.def`): the templates of the
 * features the model learns. `path` is `path_len` bytes of UTF-8; the empty
 * text takes the file out of the settings.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_feature_def(struct LinderaTrainerConfig *config,
                                                     const uint8_t *path,
                                                     size_t path_len,
                                                     struct LinderaError **error);

/**
 * Sets the rewrite rules (`rewrite.def`). `path` is `path_len` bytes of
 * UTF-8; the empty text takes the file out of the settings.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_rewrite_def(struct LinderaTrainerConfig *config,
                                                     const uint8_t *path,
                                                     size_t path_len,
                                                     struct LinderaError **error);

/**
 * Sets the model file the training writes. Its directory is made if it is
 * not there. `path` is `path_len` bytes of UTF-8; the empty text takes the
 * file out of the settings.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `path` is null with a
 * `path_len` of 0, or points to `path_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_output(struct LinderaTrainerConfig *config,
                                                const uint8_t *path,
                                                size_t path_len,
                                                struct LinderaError **error);

/**
 * Sets the regularization coefficient: a finite number, 0 or more. With L2,
 * MeCab's `-c C` is `1 / C`, so the default, 1.0, is MeCab's `-c 1.0`. Zero
 * disables regularization for every type.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
 * value outside the range.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_lambda(struct LinderaTrainerConfig *config,
                                                double lambda,
                                                struct LinderaError **error);

/**
 * Sets the maximum number of iterations: 1 or more.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for 0.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_max_iter(struct LinderaTrainerConfig *config,
                                                  uint64_t max_iter,
                                                  struct LinderaError **error);

/**
 * Sets the maximum number of threads. 0, the default, is as many as the
 * machine has CPUs.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_max_threads(struct LinderaTrainerConfig *config,
                                                     size_t max_threads,
                                                     struct LinderaError **error);

/**
 * Sets the regularization type by its name: `l1`, `l2` (the default) or
 * `elasticnet` (also spelled `elastic_net` and `elastic-net`), in any ASCII
 * case. `name` is `name_len` bytes of UTF-8.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for
 * any other name, and with `LINDERA_STATUS_RUNTIME` in a library that was
 * built without the feature `train`.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `name` is null with a
 * `name_len` of 0, or points to `name_len` readable bytes. `error` is null
 * or a pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_regularization(struct LinderaTrainerConfig *config,
                                                        const uint8_t *name,
                                                        size_t name_len,
                                                        struct LinderaError **error);

/**
 * Sets the L1 ratio of Elastic Net regularization: a number between 0 and
 * 1, which is used only with that type. Zero uses only L2; one uses only
 * L1.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
 * value outside the range.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_elastic_net_l1_ratio(struct LinderaTrainerConfig *config,
                                                              double ratio,
                                                              struct LinderaError **error);

/**
 * Sets the tolerance of the convergence test: a finite number, 0 or more.
 * Training stops before the maximum number of iterations once the relative
 * change of the objective stays below it for 3 iterations in a row. Zero
 * disables the test.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT`, and changes nothing, for a
 * value outside the range.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_config_set_eta(struct LinderaTrainerConfig *config,
                                             double eta,
                                             struct LinderaError **error);

/**
 * Trains a model from an annotated corpus and writes it to the output file
 * of the settings, as `lindera dictionary train` does. The call returns
 * when the training is over, and writes its progress to the standard
 * output.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `config` is null or
 * one of its seven files is not set, with `LINDERA_STATUS_IO` when an input
 * file does not exist or the model cannot be written, and with
 * `LINDERA_STATUS_RUNTIME` when the files cannot be loaded or the training
 * fails, and in a library that was built without the feature `train`.
 *
 * # Safety
 *
 * `config` is null or settings that were not freed. `error` is null or a
 * pointer the function may write a pointer through.
 */
LinderaStatus lindera_trainer_train(const struct LinderaTrainerConfig *config,
                                    struct LinderaError **error);

/**
 * Writes the source files of a dictionary from a trained model, as
 * `lindera dictionary export` does: `lex.csv`, `matrix.def`, `unk.def`,
 * `char.def`, `feature.def`, `rewrite.def`, `left-id.def` and
 * `right-id.def`. `lindera_dictionary_build` builds a dictionary from
 * them.
 *
 * `model` is the path of the model file `lindera_trainer_train` wrote, and
 * `output_dir` the directory to write the files to. `metadata` is the path
 * of a `metadata.json` to update with the values of the model and write
 * with the files, or the empty text (`NULL, 0`) for none. The paths are
 * UTF-8. The files that were written are listed on the standard output.
 *
 * Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when a path is not UTF-8,
 * with `LINDERA_STATUS_IO` when the model or the metadata does not exist,
 * and with `LINDERA_STATUS_RUNTIME` when the model cannot be loaded or the
 * files cannot be written, and in a library that was built without the
 * feature `train`.
 *
 * # Safety
 *
 * Each path is null with a length of 0, or points to that many readable
 * bytes. `error` is null or a pointer the function may write a pointer
 * through.
 */
LinderaStatus lindera_trainer_export(const uint8_t *model,
                                     size_t model_len,
                                     const uint8_t *output_dir,
                                     size_t output_dir_len,
                                     const uint8_t *metadata,
                                     size_t metadata_len,
                                     struct LinderaError **error);

/**
 * The version of Lindera, as text that ends with a NUL (for example
 * `"1.2.3"`). The text is static.
 */
const char *lindera_version(void);

/**
 * The version of Lindera as one number: `major * 10000 + minor * 100 +
 * patch` (10203 for 1.2.3), which is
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

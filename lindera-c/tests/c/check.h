/* What the C tests of lindera-c share. */

#ifndef LINDERA_TESTS_CHECK_H
#define LINDERA_TESTS_CHECK_H

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "lindera.h"

/* The function of the feature `test-hooks`, which is in no header: it panics
 * inside the guard every exported function runs in. */
LinderaStatus lindera_test_panic(LinderaError **error);

/* Fails the test, with the place and the condition, when the condition does
 * not hold. For `int main(void)` and for functions that return 0 on success. */
#define CHECK(condition)                                                    \
    do {                                                                    \
        if (!(condition)) {                                                 \
            fprintf(stderr, "%s:%d: CHECK(%s) failed\n", __FILE__, __LINE__, \
                    #condition);                                            \
            return 1;                                                       \
        }                                                                   \
    } while (0)

/* The helpers below are `static inline`, so that a test that does not use
 * one of them compiles without a warning. */

/* A string literal as the two arguments a function takes for text. (Not
 * `TEXT`, which <windows.h> defines.) */
#define UTF8(literal) (const uint8_t *)(literal), (sizeof(literal) - 1)

/* Tells whether a string of the library is the bytes of a C string. */
static inline int str_is(LinderaStr string, const char *expected) {
    size_t expected_len = strlen(expected);
    return string.ptr != NULL && string.len == expected_len &&
           memcmp(string.ptr, expected, expected_len) == 0;
}

/* Prints the error of a call that should have succeeded, and frees it. */
static inline void print_error(const char *what, LinderaStatus status, LinderaError *error) {
    LinderaStr message = lindera_error_message(error);
    fprintf(stderr, "%s: %s: %.*s\n", what, lindera_status_name(status), (int)message.len,
            message.ptr != NULL ? (const char *)message.ptr : "");
    lindera_error_free(error);
}

/* Makes a builder with the dictionary the tests are built with (IPADIC,
 * embedded). Returns NULL, after printing why, when it fails. */
static inline LinderaTokenizerBuilder *ipadic_builder(void) {
    LinderaTokenizerBuilder *builder = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    status = lindera_tokenizer_builder_new(&builder, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_tokenizer_builder_new", status, error);
        return NULL;
    }
    status = lindera_tokenizer_builder_set_dictionary(builder, UTF8("embedded://ipadic"), &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_tokenizer_builder_set_dictionary", status, error);
        lindera_tokenizer_builder_free(builder);
        return NULL;
    }
    return builder;
}

/* Builds the tokenizer of a builder and frees the builder. Returns NULL,
 * after printing why, when it fails. */
static inline LinderaTokenizer *build_and_free(LinderaTokenizerBuilder *builder) {
    LinderaTokenizer *tokenizer = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    if (builder == NULL) {
        return NULL;
    }
    status = lindera_tokenizer_builder_build(builder, &tokenizer, &error);
    lindera_tokenizer_builder_free(builder);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_tokenizer_builder_build", status, error);
        return NULL;
    }
    return tokenizer;
}

/* Tells whether the surfaces of a list of tokens are the strings given, in
 * their order. */
static inline int surfaces_are(LinderaTokens tokens, const char *const *expected, size_t expected_len) {
    size_t i;

    if (tokens.len != expected_len) {
        return 0;
    }
    for (i = 0; i < expected_len; i++) {
        if (!str_is(tokens.tokens[i].surface, expected[i])) {
            return 0;
        }
    }
    return 1;
}

/* Two lists of tokens have the same surfaces, positions and details:
 * 0 when they do, as CHECK has it. */
static inline int same_tokens(LinderaTokens given, LinderaTokens expected) {
    size_t i;
    size_t j;

    CHECK(given.len == expected.len);
    for (i = 0; i < given.len; i++) {
        const LinderaToken *a = &given.tokens[i];
        const LinderaToken *b = &expected.tokens[i];

        CHECK(a->surface.len == b->surface.len);
        CHECK(memcmp(a->surface.ptr, b->surface.ptr, a->surface.len) == 0);
        CHECK(a->byte_start == b->byte_start && a->byte_end == b->byte_end);
        CHECK(a->position == b->position && a->word_id == b->word_id && a->flags == b->flags);
        CHECK(a->details_len == b->details_len);
        for (j = 0; j < a->details_len; j++) {
            CHECK(a->details[j].len == b->details[j].len);
            CHECK(memcmp(a->details[j].ptr, b->details[j].ptr, a->details[j].len) == 0);
        }
    }
    return 0;
}

/* Reads a file into a buffer the caller frees; NULL when it cannot. */
static inline unsigned char *read_file(const char *path, size_t *len) {
    FILE *file = fopen(path, "rb");
    unsigned char *bytes = NULL;
    long size = 0;

    if (file == NULL) {
        return NULL;
    }
    if (fseek(file, 0, SEEK_END) == 0 && (size = ftell(file)) > 0 && fseek(file, 0, SEEK_SET) == 0 &&
        (bytes = malloc((size_t)size)) != NULL && fread(bytes, 1, (size_t)size, file) != (size_t)size) {
        free(bytes);
        bytes = NULL;
    }
    fclose(file);
    *len = bytes == NULL ? 0 : (size_t)size;
    return bytes;
}

/* Loads the dictionary the tests are built with (IPADIC, embedded). Returns
 * NULL, after printing why, when it fails. */
static inline LinderaDictionary *ipadic_dictionary(void) {
    LinderaDictionary *dictionary = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    status = lindera_dictionary_load(UTF8("embedded://ipadic"), &dictionary, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_dictionary_load", status, error);
        return NULL;
    }
    return dictionary;
}

#endif /* LINDERA_TESTS_CHECK_H */

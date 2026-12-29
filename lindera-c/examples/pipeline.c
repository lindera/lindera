/* Tokenizes a text through a pipeline: character filters change the text,
 * the tokenizer splits it, and token filters change or remove the tokens.
 *
 *     pipeline [<dictionary> [<text>]]
 *
 * <dictionary> is the path of a directory that holds a built dictionary, or
 * `embedded://<name>` for a dictionary the library was built with. The
 * default is `embedded://ipadic`. <text> is UTF-8. The filters are for a
 * dictionary with the parts of speech of IPADIC.
 */

#include <stdio.h>
#include <string.h>

#include "lindera.h"

/* A filter of the pipeline: its name, and its arguments as a JSON object,
 * or NULL when it takes none. */
typedef struct Filter {
    const char *kind;
    const char *args;
} Filter;

/* The character filters run on the text, in this order. */
static const Filter CHARACTER_FILTERS[] = {
    /* Full-width letters become half-width (NFKC). */
    {"unicode_normalize", "{\"kind\":\"nfkc\"}"},
    /* Iteration marks become the characters they repeat. */
    {"japanese_iteration_mark", "{\"normalize_kanji\":true,\"normalize_kana\":true}"},
};

/* The token filters run on the tokens, in this order. */
static const Filter TOKEN_FILTERS[] = {
    /* An inflected word becomes its base form. */
    {"japanese_base_form", NULL},
    /* Particles, auxiliary verbs and punctuation are removed. */
    {"japanese_stop_tags",
     "{\"tags\":[\"助詞,格助詞,一般\",\"助詞,係助詞\",\"助詞,連体化\",\"助動詞\",\"記号,句点\",\"記号,読点\"]}"},
    /* Letters become lower case. */
    {"lowercase", NULL},
};

/* Prints what failed with the message of the error, frees the error, and
 * returns the exit code of a failure. */
static int fail(const char *what, LinderaStatus status, LinderaError *error) {
    LinderaStr message = lindera_error_message(error);

    fprintf(stderr, "%s: %s: %.*s\n", what, lindera_status_name(status), (int)message.len,
            (const char *)message.ptr);
    lindera_error_free(error);
    return 1;
}

int main(int argc, char **argv) {
    const char *dictionary = argc > 1 ? argv[1] : "embedded://ipadic";
    const char *text = argc > 2 ? argv[2] : "Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。";
    LinderaTokenizerBuilder *builder = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;
    size_t i;
    size_t j;

    status = lindera_tokenizer_builder_new(&builder, &error);
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_tokenizer_builder_new", status, error);
    }
    status = lindera_tokenizer_builder_set_dictionary(builder, (const uint8_t *)dictionary,
                                                      strlen(dictionary), &error);

    /* A filter is appended by its name, with its arguments as the text of a
     * JSON object. The empty text (NULL, 0) is no arguments. */
    for (i = 0; status == LINDERA_STATUS_OK && i < sizeof(CHARACTER_FILTERS) / sizeof(CHARACTER_FILTERS[0]); i++) {
        const Filter *filter = &CHARACTER_FILTERS[i];

        status = lindera_tokenizer_builder_append_character_filter(
            builder, (const uint8_t *)filter->kind, strlen(filter->kind), (const uint8_t *)filter->args,
            filter->args != NULL ? strlen(filter->args) : 0, &error);
    }
    for (i = 0; status == LINDERA_STATUS_OK && i < sizeof(TOKEN_FILTERS) / sizeof(TOKEN_FILTERS[0]); i++) {
        const Filter *filter = &TOKEN_FILTERS[i];

        status = lindera_tokenizer_builder_append_token_filter(
            builder, (const uint8_t *)filter->kind, strlen(filter->kind), (const uint8_t *)filter->args,
            filter->args != NULL ? strlen(filter->args) : 0, &error);
    }
    /* A name that is no filter, or arguments a filter cannot work with, fail
     * here, when the tokenizer is built. */
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_build(builder, &tokenizer, &error);
    }
    lindera_tokenizer_builder_free(builder);
    if (status != LINDERA_STATUS_OK) {
        return fail("building the tokenizer", status, error);
    }

    status = lindera_tokenizer_tokenize(tokenizer, (const uint8_t *)text, strlen(text), &result,
                                        &tokens, &error);
    if (status != LINDERA_STATUS_OK) {
        lindera_tokenizer_free(tokenizer);
        return fail("lindera_tokenizer_tokenize", status, error);
    }
    for (i = 0; i < tokens.len; i++) {
        const LinderaToken *token = &tokens.tokens[i];

        printf("%.*s\t", (int)token->surface.len, (const char *)token->surface.ptr);
        for (j = 0; j < token->details_len; j++) {
            printf("%s%.*s", j == 0 ? "" : ",", (int)token->details[j].len,
                   (const char *)token->details[j].ptr);
        }
        printf("\n");
    }
    printf("EOS\n");

    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    return 0;
}

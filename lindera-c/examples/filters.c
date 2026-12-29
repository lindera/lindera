/* Makes filters as objects, applies them one after the other, and appends the
 * same objects to a builder, whose tokenizer gives the same tokens.
 *
 *     filters [<dictionary> [<text>]]
 *
 * <dictionary> is the path of a directory that holds a built dictionary, or
 * `embedded://<name>` for a dictionary the library was built with. The
 * default is `embedded://ipadic`. <text> is UTF-8. The filters are for a
 * dictionary with the parts of speech of IPADIC.
 */

#include <stdio.h>
#include <string.h>

#include "lindera.h"

/* The filters, and the dictionary of the tokens they are applied to. */
typedef struct Filters {
    LinderaDictionary *dictionary;
    LinderaCharacterFilter *normalize;
    LinderaTokenFilter *base_form;
    LinderaTokenFilter *stop_tags;
} Filters;

/* Loads the dictionary and makes the filters. */
static LinderaStatus make_filters(const char *dictionary, Filters *filters, LinderaError **error) {
    static const char nfkc[] = "{\"kind\":\"nfkc\"}";
    static const char tags[] = "{\"tags\":[\"助詞,連体化\",\"助詞,格助詞,一般\",\"助動詞\",\"記号,句点\"]}";
    LinderaStatus status;

    status = lindera_dictionary_load((const uint8_t *)dictionary, strlen(dictionary),
                                     &filters->dictionary, error);
    /* A name that is no filter, or arguments a filter cannot work with, fail
     * here. */
    if (status == LINDERA_STATUS_OK) {
        status = lindera_character_filter_new((const uint8_t *)"unicode_normalize", 17,
                                              (const uint8_t *)nfkc, strlen(nfkc),
                                              &filters->normalize, error);
    }
    /* The empty text (NULL, 0) is no arguments. */
    if (status == LINDERA_STATUS_OK) {
        status = lindera_token_filter_new((const uint8_t *)"japanese_base_form", 18, NULL, 0,
                                          &filters->base_form, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_token_filter_new((const uint8_t *)"japanese_stop_tags", 18,
                                          (const uint8_t *)tags, strlen(tags), &filters->stop_tags,
                                          error);
    }
    return status;
}

/* Prints a token, where it is in the text, and what the text has there. */
static void print_token(const LinderaToken *token, const char *text, size_t start, size_t end) {
    printf("%.*s\t%lu-%lu\t%.*s\n", (int)token->surface.len, (const char *)token->surface.ptr,
           (unsigned long)start, (unsigned long)end, (int)(end - start), text + start);
}

/* Applies the filters without a builder: the character filter to the text,
 * and the token filters to the tokens of a tokenizer without filters. */
static LinderaStatus apply_alone(const Filters *filters, const char *text, LinderaError **error) {
    LinderaFilteredText *filtered = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *words = NULL;
    LinderaResult *base_forms = NULL;
    LinderaResult *kept = NULL;
    LinderaTokens tokens = {NULL, 0, {NULL, 0}};
    LinderaStatus status;
    size_t i;

    status = lindera_character_filter_apply(filters->normalize, (const uint8_t *)text, strlen(text),
                                            &filtered, error);
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_new(filters->dictionary, NULL, NULL, NULL, 0, &tokenizer, error);
    }
    if (status == LINDERA_STATUS_OK) {
        LinderaStr input = lindera_filtered_text_text(filtered);

        status = lindera_tokenizer_tokenize(tokenizer, input.ptr, input.len, &words, &tokens, error);
    }
    /* Each call gives a result of its own, in a variable of its own. */
    if (status == LINDERA_STATUS_OK) {
        status = lindera_token_filter_apply(filters->base_form, tokens.tokens, tokens.len,
                                            filters->dictionary, &base_forms, &tokens, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_token_filter_apply(filters->stop_tags, tokens.tokens, tokens.len,
                                            filters->dictionary, &kept, &tokens, error);
    }

    /* The offsets of the tokens are those of the filtered text. After the
     * token filters they are corrected to those of the text. */
    for (i = 0; status == LINDERA_STATUS_OK && i < tokens.len; i++) {
        const LinderaToken *token = &tokens.tokens[i];

        print_token(token, text, lindera_filtered_text_correct_start_offset(filtered, token->byte_start),
                    lindera_filtered_text_correct_end_offset(filtered, token->byte_end));
    }

    lindera_result_free(kept);
    lindera_result_free(base_forms);
    lindera_result_free(words);
    lindera_tokenizer_free(tokenizer);
    lindera_filtered_text_free(filtered);
    return status;
}

/* Tokenizes with a tokenizer that has the filters, which run in the order
 * they were appended. It corrects the offsets itself. */
static LinderaStatus apply_in_a_tokenizer(const Filters *filters, const char *text, LinderaError **error) {
    LinderaTokenizerBuilder *builder = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens = {NULL, 0, {NULL, 0}};
    LinderaStatus status;
    size_t i;

    status = lindera_tokenizer_builder_new(&builder, error);
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_set_dictionary_instance(builder, filters->dictionary, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_append_character_filter_instance(builder, filters->normalize,
                                                                            error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_append_token_filter_instance(builder, filters->base_form, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_append_token_filter_instance(builder, filters->stop_tags, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_build(builder, &tokenizer, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_tokenize(tokenizer, (const uint8_t *)text, strlen(text), &result,
                                            &tokens, error);
    }

    for (i = 0; status == LINDERA_STATUS_OK && i < tokens.len; i++) {
        const LinderaToken *token = &tokens.tokens[i];

        print_token(token, text, token->byte_start, token->byte_end);
    }

    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    lindera_tokenizer_builder_free(builder);
    return status;
}

int main(int argc, char **argv) {
    const char *dictionary = argc > 1 ? argv[1] : "embedded://ipadic";
    const char *text = argc > 2 ? argv[2] : "㍿リンデラの本を読んだ。";
    Filters filters = {NULL, NULL, NULL, NULL};
    LinderaError *error = NULL;
    LinderaStatus status;

    status = make_filters(dictionary, &filters, &error);
    if (status == LINDERA_STATUS_OK) {
        printf("The filters alone:\n");
        status = apply_alone(&filters, text, &error);
    }
    if (status == LINDERA_STATUS_OK) {
        printf("The filters in a tokenizer:\n");
        status = apply_in_a_tokenizer(&filters, text, &error);
    }

    /* Freeing NULL does nothing, so what was not made needs no check. */
    lindera_token_filter_free(filters.stop_tags);
    lindera_token_filter_free(filters.base_form);
    lindera_character_filter_free(filters.normalize);
    lindera_dictionary_free(filters.dictionary);
    if (status != LINDERA_STATUS_OK) {
        LinderaStr message = lindera_error_message(error);

        fprintf(stderr, "%s: %.*s\n", lindera_status_name(status), (int)message.len,
                (const char *)message.ptr);
        lindera_error_free(error);
        return 1;
    }
    return 0;
}

/* Loading a dictionary, the builder and tokenizing, with the embedded IPADIC.
 *
 * The expected tokens are what the command line tool prints for the same
 * text and dictionary:
 *
 *     echo "関西国際空港限定トートバッグ" | lindera tokenize --dict embedded://ipadic
 */

#include "check.h"

/* The details of a token are the strings given, in their order. */
static int details_are(const LinderaToken *token, const char *const *expected, size_t expected_len) {
    size_t i;

    CHECK(token->details_len == expected_len);
    for (i = 0; i < expected_len; i++) {
        CHECK(str_is(token->details[i], expected[i]));
    }
    return 0;
}

static int test_dictionary(void) {
    LinderaDictionary *dictionary = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    CHECK(lindera_has_feature(UTF8("embed-ipadic")));

    status = lindera_dictionary_load(UTF8("embedded://ipadic"), &dictionary, &error);
    CHECK(status == LINDERA_STATUS_OK);
    CHECK(dictionary != NULL);
    CHECK(error == NULL);
    CHECK(str_is(lindera_dictionary_metadata_name(dictionary), "ipadic"));
    CHECK(str_is(lindera_dictionary_metadata_encoding(dictionary), "UTF-8"));
    lindera_dictionary_free(dictionary);

    /* A dictionary that does not exist: a status, a message with the URI,
     * and no dictionary. */
    dictionary = NULL;
    status = lindera_dictionary_load(UTF8("/no/such/dictionary"), &dictionary, &error);
    CHECK(status == LINDERA_STATUS_IO);
    CHECK(dictionary == NULL);
    CHECK(lindera_error_status(error) == status);
    CHECK(lindera_error_message(error).len > strlen("Failed to load dictionary from"));
    CHECK(memcmp(lindera_error_message(error).ptr, "Failed to load dictionary from '/no/such/dictionary': ",
                 strlen("Failed to load dictionary from '/no/such/dictionary': ")) == 0);
    lindera_error_free(error);

    /* An embedded dictionary the library was not built with. */
    error = NULL;
    status = lindera_dictionary_load(UTF8("embedded://no-such-dictionary"), &dictionary, &error);
    CHECK(status == LINDERA_STATUS_DICTIONARY);
    CHECK(dictionary == NULL);
    lindera_error_free(error);

    CHECK(lindera_dictionary_metadata_name(NULL).ptr == NULL);
    lindera_dictionary_free(NULL);
    return 0;
}

static int test_tokenize(void) {
    static const char *const kansai[] = {"名詞", "固有名詞", "組織", "*", "*", "*", "関西国際空港",
                                         "カンサイコクサイクウコウ", "カンサイコクサイクーコー"};
    static const char *const gentei[] = {"名詞", "サ変接続", "*", "*", "*", "*", "限定", "ゲンテイ", "ゲンテイ"};
    static const char *const tote[] = {"名詞", "一般", "*", "*", "*", "*", "*", "*", "*"};
    LinderaTokenizer *tokenizer = build_and_free(ipadic_builder());
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;
    size_t i;

    CHECK(tokenizer != NULL);

    status = lindera_tokenizer_tokenize(tokenizer, UTF8("関西国際空港限定トートバッグ"), &result, &tokens,
                                        &error);
    CHECK(status == LINDERA_STATUS_OK);
    CHECK(result != NULL);
    CHECK(error == NULL);
    CHECK(tokens.len == 3);

    CHECK(str_is(tokens.tokens[0].surface, "関西国際空港"));
    CHECK(tokens.tokens[0].byte_start == 0);
    CHECK(tokens.tokens[0].byte_end == 18);
    CHECK(tokens.tokens[0].position == 0);
    CHECK(tokens.tokens[0].flags == 0);
    CHECK(tokens.tokens[0].dependency == NULL);
    CHECK(details_are(&tokens.tokens[0], kansai, 9) == 0);

    CHECK(str_is(tokens.tokens[1].surface, "限定"));
    CHECK(tokens.tokens[1].byte_start == 18);
    CHECK(tokens.tokens[1].byte_end == 24);
    CHECK(tokens.tokens[1].position == 1);
    CHECK(tokens.tokens[1].flags == 0);
    CHECK(details_are(&tokens.tokens[1], gentei, 9) == 0);

    /* A word that is not in the dictionary. */
    CHECK(str_is(tokens.tokens[2].surface, "トートバッグ"));
    CHECK(tokens.tokens[2].byte_start == 24);
    CHECK(tokens.tokens[2].byte_end == 42);
    CHECK(tokens.tokens[2].position == 2);
    CHECK(tokens.tokens[2].flags == LINDERA_TOKEN_FLAG_UNKNOWN);
    CHECK(details_are(&tokens.tokens[2], tote, 9) == 0);

    /* Every string is inside the one block of the result. */
    CHECK(tokens.arena.ptr != NULL);
    for (i = 0; i < tokens.len; i++) {
        const LinderaToken *token = &tokens.tokens[i];
        size_t j;

        CHECK(token->surface.ptr >= tokens.arena.ptr);
        CHECK(token->surface.ptr + token->surface.len <= tokens.arena.ptr + tokens.arena.len);
        for (j = 0; j < token->details_len; j++) {
            CHECK(token->details[j].ptr >= tokens.arena.ptr);
            CHECK(token->details[j].ptr + token->details[j].len <= tokens.arena.ptr + tokens.arena.len);
        }
    }

    /* The result outlives the tokenizer. */
    lindera_tokenizer_free(tokenizer);
    CHECK(str_is(tokens.tokens[2].surface, "トートバッグ"));
    lindera_result_free(result);
    lindera_result_free(NULL);
    lindera_tokenizer_free(NULL);
    return 0;
}

static int test_empty_and_invalid_text(void) {
    LinderaTokenizer *tokenizer = build_and_free(ipadic_builder());
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;

    CHECK(tokenizer != NULL);

    /* No text: a result, with no token. */
    status = lindera_tokenizer_tokenize(tokenizer, NULL, 0, &result, &tokens, &error);
    CHECK(status == LINDERA_STATUS_OK);
    CHECK(result != NULL);
    CHECK(tokens.len == 0);
    CHECK(tokens.tokens == NULL);
    lindera_result_free(result);

    /* Bytes that are not UTF-8: no result, and the outputs are emptied. */
    result = NULL;
    tokens.len = 5;
    status = lindera_tokenizer_tokenize(tokenizer, UTF8("\xe6\x9d"), &result, &tokens, &error);
    CHECK(status == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(result == NULL);
    CHECK(tokens.len == 0);
    CHECK(tokens.tokens == NULL);
    CHECK(lindera_error_status(error) == LINDERA_STATUS_INVALID_ARGUMENT);
    lindera_error_free(error);

    /* A NUL inside the text is a character like another. */
    status = lindera_tokenizer_tokenize(tokenizer, UTF8("東京\0都"), &result, &tokens, &error);
    CHECK(status == LINDERA_STATUS_OK);
    CHECK(tokens.len >= 2);
    CHECK(tokens.tokens[tokens.len - 1].byte_end == 10);
    lindera_result_free(result);

    /* NULL arguments. */
    CHECK(lindera_tokenizer_tokenize(NULL, UTF8("x"), &result, &tokens, NULL) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(result == NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("x"), NULL, &tokens, NULL) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("x"), &result, NULL, NULL) ==
          LINDERA_STATUS_INVALID_ARGUMENT);

    lindera_tokenizer_free(tokenizer);
    return 0;
}

static int test_builder_settings(void) {
    LinderaTokenizerBuilder *builder;
    LinderaTokenizer *tokenizer;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;

    /* Kept whitespace is a token. */
    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(lindera_tokenizer_builder_set_keep_whitespace(builder, true, NULL) == LINDERA_STATUS_OK);
    tokenizer = build_and_free(builder);
    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("東京 都"), &result, &tokens, NULL) == LINDERA_STATUS_OK);
    CHECK(tokens.len == 3);
    CHECK(str_is(tokens.tokens[0].surface, "東京"));
    CHECK(str_is(tokens.tokens[1].surface, " "));
    CHECK(str_is(tokens.tokens[2].surface, "都"));
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);

    /* A character filter and a token filter, with and without arguments. */
    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(lindera_tokenizer_builder_append_character_filter(builder, UTF8("unicode_normalize"),
                                                            UTF8("{\"kind\":\"nfkc\"}"),
                                                            NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_builder_append_token_filter(builder, UTF8("lowercase"), NULL, 0, NULL) ==
          LINDERA_STATUS_OK);
    tokenizer = build_and_free(builder);
    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("ＬＩＮＤＥＲＡ"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.len == 1);
    CHECK(str_is(tokens.tokens[0].surface, "lindera"));
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);

    /* Break characters. 'レノン・ジョン' is not in IPADIC: with '・' as a break
     * character (the default) the unknown word stops at it, and with none the
     * katakana run is one word. A builder builds more than once. */
    builder = ipadic_builder();
    CHECK(builder != NULL);
    tokenizer = NULL;
    CHECK(lindera_tokenizer_builder_build(builder, &tokenizer, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("レノン・ジョン"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.len == 3);
    CHECK(str_is(tokens.tokens[1].surface, "・"));
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);

    CHECK(lindera_tokenizer_builder_set_break_characters(builder, NULL, 0, NULL) == LINDERA_STATUS_OK);
    tokenizer = NULL;
    CHECK(lindera_tokenizer_builder_build(builder, &tokenizer, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("レノン・ジョン"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.len == 1);
    CHECK(str_is(tokens.tokens[0].surface, "レノン・ジョン"));
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);

    CHECK(lindera_tokenizer_builder_reset_break_characters(builder, NULL) == LINDERA_STATUS_OK);
    tokenizer = build_and_free(builder);
    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("レノン・ジョン"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.len == 3);
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);

    /* Skipping whitespace. With whitespace skipped (the default for IPADIC)
     * 'が' reads as a particle (助詞), as in MeCab; with the whitespace in the
     * lattice it reads as a conjunction (接続詞). */
    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(lindera_tokenizer_builder_set_skip_whitespace(builder, false, NULL) == LINDERA_STATUS_OK);
    tokenizer = NULL;
    CHECK(lindera_tokenizer_builder_build(builder, &tokenizer, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("Google が 新しい"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.len == 3);
    CHECK(str_is(tokens.tokens[1].surface, "が"));
    CHECK(str_is(tokens.tokens[1].details[0], "接続詞"));
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);

    CHECK(lindera_tokenizer_builder_reset_skip_whitespace(builder, NULL) == LINDERA_STATUS_OK);
    tokenizer = build_and_free(builder);
    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("Google が 新しい"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.len == 3);
    CHECK(str_is(tokens.tokens[1].details[0], "助詞"));
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);

    /* Arguments that are no JSON object are refused at once. */
    builder = ipadic_builder();
    CHECK(builder != NULL);
    status = lindera_tokenizer_builder_append_token_filter(builder, UTF8("lowercase"), UTF8("[1]"), &error);
    CHECK(status == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "args_json must be a JSON object"));
    lindera_error_free(error);

    /* A filter that does not exist is reported when the tokenizer is built. */
    CHECK(lindera_tokenizer_builder_append_token_filter(builder, UTF8("no_such_filter"), NULL, 0, NULL) ==
          LINDERA_STATUS_OK);
    tokenizer = NULL;
    error = NULL;
    status = lindera_tokenizer_builder_build(builder, &tokenizer, &error);
    CHECK(status != LINDERA_STATUS_OK);
    CHECK(status != LINDERA_STATUS_PANIC);
    CHECK(tokenizer == NULL);
    CHECK(lindera_error_status(error) == status);
    lindera_error_free(error);
    lindera_tokenizer_builder_free(builder);

    /* A builder without a dictionary does not build. */
    builder = NULL;
    CHECK(lindera_tokenizer_builder_new(&builder, NULL) == LINDERA_STATUS_OK);
    status = lindera_tokenizer_builder_build(builder, &tokenizer, NULL);
    CHECK(status != LINDERA_STATUS_OK);
    CHECK(status != LINDERA_STATUS_PANIC);
    lindera_tokenizer_builder_free(builder);

    /* A configuration file that does not exist. */
    builder = NULL;
    status = lindera_tokenizer_builder_from_file(UTF8("/no/such/lindera.yml"), &builder, NULL);
    CHECK(status != LINDERA_STATUS_OK);
    CHECK(status != LINDERA_STATUS_PANIC);
    CHECK(builder == NULL);

    /* NULL is no builder. */
    CHECK(lindera_tokenizer_builder_set_dictionary(NULL, UTF8("x"), NULL) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(lindera_tokenizer_builder_build(NULL, &tokenizer, NULL) == LINDERA_STATUS_INVALID_ARGUMENT);
    return 0;
}

int main(void) {
    CHECK(test_dictionary() == 0);
    CHECK(test_tokenize() == 0);
    CHECK(test_empty_and_invalid_text() == 0);
    CHECK(test_builder_settings() == 0);
    printf("tokenize: ok\n");
    return 0;
}

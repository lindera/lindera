/* The other forms of tokenizing (the surfaces alone, the N best
 * tokenizations, several texts in one call), and user dictionaries. */

#include "check.h"

#define TEXTS_LEN 4

/* The texts of the batches; one of them is empty. */
static const char *const TEXTS[TEXTS_LEN] = {
    "関西国際空港限定トートバッグ",
    "",
    "すもももももももものうち",
    "東京都に住む",
};

/* The number of tokens of each text. */
static const size_t TOKENS[TEXTS_LEN] = {3, 0, 7, 4};

/* The texts as the strings a batch takes. */
static void texts_as_strings(LinderaStr *strings) {
    size_t i;

    for (i = 0; i < TEXTS_LEN; i++) {
        strings[i].ptr = (const uint8_t *)TEXTS[i];
        strings[i].len = strlen(TEXTS[i]);
    }
}

/* Two lists of tokens have the same surfaces, positions and details. */
static int same_tokens(LinderaTokens given, LinderaTokens expected) {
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

/* The surfaces alone are the surfaces and the positions of the tokens. */
static int test_surfaces(void) {
    LinderaTokenizer *tokenizer = build_and_free(ipadic_builder());
    LinderaResult *result = NULL;
    LinderaResult *tokens_result = NULL;
    LinderaSurfaces surfaces;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    size_t i;

    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize_surfaces(tokenizer, UTF8("関西国際空港限定トートバッグ"), &result, &surfaces,
                                              &error) == LINDERA_STATUS_OK);
    CHECK(result != NULL && error == NULL);
    CHECK(surfaces.len == 3);
    CHECK(str_is(surfaces.surfaces[0].surface, "関西国際空港"));
    CHECK(surfaces.surfaces[0].byte_start == 0 && surfaces.surfaces[0].byte_end == 18);
    CHECK(str_is(surfaces.surfaces[2].surface, "トートバッグ"));
    CHECK(surfaces.surfaces[2].byte_start == 24 && surfaces.surfaces[2].byte_end == 42);

    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("関西国際空港限定トートバッグ"), &tokens_result, &tokens,
                                     NULL) == LINDERA_STATUS_OK);
    CHECK(surfaces.len == tokens.len);
    for (i = 0; i < tokens.len; i++) {
        CHECK(surfaces.surfaces[i].surface.len == tokens.tokens[i].surface.len);
        CHECK(memcmp(surfaces.surfaces[i].surface.ptr, tokens.tokens[i].surface.ptr,
                     tokens.tokens[i].surface.len) == 0);
        CHECK(surfaces.surfaces[i].byte_start == tokens.tokens[i].byte_start);
        CHECK(surfaces.surfaces[i].byte_end == tokens.tokens[i].byte_end);
    }
    lindera_result_free(tokens_result);
    lindera_result_free(result);

    /* No text: a result, with no surface. */
    CHECK(lindera_tokenizer_tokenize_surfaces(tokenizer, NULL, 0, &result, &surfaces, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(result != NULL && surfaces.len == 0 && surfaces.surfaces == NULL);
    lindera_result_free(result);

    /* A failure empties the outputs. */
    surfaces.len = 5;
    CHECK(lindera_tokenizer_tokenize_surfaces(NULL, UTF8("x"), &result, &surfaces, NULL) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(result == NULL && surfaces.len == 0);

    lindera_tokenizer_free(tokenizer);
    return 0;
}

/* The N best tokenizations, the best first. */
static int test_nbest(void) {
    LinderaTokenizer *tokenizer = build_and_free(ipadic_builder());
    LinderaResult *result = NULL;
    LinderaResult *best_result = NULL;
    LinderaNbest nbest;
    LinderaTokens best;
    int64_t threshold = 0;
    int64_t best_cost;
    size_t i;

    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize_nbest(tokenizer, UTF8("すもももももももものうち"), 3, false, NULL, &result,
                                           &nbest, NULL) == LINDERA_STATUS_OK);
    CHECK(result != NULL);
    CHECK(nbest.len == 3);
    CHECK(nbest.results[0].cost <= nbest.results[1].cost);
    CHECK(nbest.results[1].cost <= nbest.results[2].cost);
    best_cost = nbest.results[0].cost;

    /* The first is what tokenize gives. */
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("すもももももももものうち"), &best_result, &best, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(same_tokens(nbest.results[0].tokens, best) == 0);
    lindera_result_free(best_result);
    /* The second is another tokenization of the same text. */
    CHECK(nbest.results[1].tokens.len > 0);
    CHECK(nbest.results[1].tokens.tokens[nbest.results[1].tokens.len - 1].byte_end == 36);
    lindera_result_free(result);

    /* With a threshold of 0, only the tokenizations as cheap as the best. */
    CHECK(lindera_tokenizer_tokenize_nbest(tokenizer, UTF8("すもももももももものうち"), 5, false, &threshold,
                                           &result, &nbest, NULL) == LINDERA_STATUS_OK);
    CHECK(nbest.len >= 1 && nbest.len < 5);
    for (i = 0; i < nbest.len; i++) {
        CHECK(nbest.results[i].cost == best_cost);
    }
    lindera_result_free(result);

    /* None asked for: a result, with no tokenization. */
    CHECK(lindera_tokenizer_tokenize_nbest(tokenizer, UTF8("すもももももももものうち"), 0, false, NULL, &result,
                                           &nbest, NULL) == LINDERA_STATUS_OK);
    CHECK(result != NULL && nbest.len == 0 && nbest.results == NULL);
    lindera_result_free(result);

    lindera_tokenizer_free(tokenizer);
    return 0;
}

/* A batch gives, for each text, what the text gives alone. */
static int test_batches(void) {
    LinderaTokenizer *tokenizer = build_and_free(ipadic_builder());
    LinderaStr texts[TEXTS_LEN];
    LinderaResult *result = NULL;
    LinderaTokensBatch batch;
    LinderaSurfacesBatch surfaces_batch;
    LinderaNbestBatch nbest_batch;
    LinderaError *error = NULL;
    size_t threads;
    size_t i;

    CHECK(tokenizer != NULL);
    texts_as_strings(texts);

    for (threads = 0; threads <= 2; threads++) {
        CHECK(lindera_tokenizer_tokenize_batch(tokenizer, texts, TEXTS_LEN, threads, &result, &batch,
                                               &error) == LINDERA_STATUS_OK);
        CHECK(result != NULL && error == NULL);
        CHECK(batch.len == TEXTS_LEN);
        for (i = 0; i < TEXTS_LEN; i++) {
            LinderaResult *one_result = NULL;
            LinderaTokens one;

            CHECK(batch.texts[i].len == TOKENS[i]);
            CHECK(lindera_tokenizer_tokenize(tokenizer, texts[i].ptr, texts[i].len, &one_result, &one,
                                             NULL) == LINDERA_STATUS_OK);
            CHECK(same_tokens(batch.texts[i], one) == 0);
            lindera_result_free(one_result);
        }
        lindera_result_free(result);
    }

    CHECK(lindera_tokenizer_tokenize_surfaces_batch(tokenizer, texts, TEXTS_LEN, 0, &result,
                                                    &surfaces_batch, NULL) == LINDERA_STATUS_OK);
    CHECK(surfaces_batch.len == TEXTS_LEN);
    for (i = 0; i < TEXTS_LEN; i++) {
        CHECK(surfaces_batch.texts[i].len == TOKENS[i]);
    }
    CHECK(str_is(surfaces_batch.texts[0].surfaces[1].surface, "限定"));
    CHECK(str_is(surfaces_batch.texts[3].surfaces[0].surface, "東京"));
    CHECK(surfaces_batch.texts[1].surfaces == NULL);
    lindera_result_free(result);

    CHECK(lindera_tokenizer_tokenize_nbest_batch(tokenizer, texts, TEXTS_LEN, 2, false, NULL, 0, &result,
                                                 &nbest_batch, NULL) == LINDERA_STATUS_OK);
    CHECK(nbest_batch.len == TEXTS_LEN);
    for (i = 0; i < TEXTS_LEN; i++) {
        /* The first of each text is its best tokenization. */
        CHECK(nbest_batch.texts[i].len >= 1 && nbest_batch.texts[i].len <= 2);
        CHECK(nbest_batch.texts[i].results[0].tokens.len == TOKENS[i]);
    }
    CHECK(str_is(nbest_batch.texts[2].results[0].tokens.tokens[0].surface, "すもも"));
    lindera_result_free(result);

    /* No text: a result, with no list. */
    CHECK(lindera_tokenizer_tokenize_batch(tokenizer, NULL, 0, 0, &result, &batch, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(result != NULL && batch.len == 0 && batch.texts == NULL);
    lindera_result_free(result);

    /* A text that is not UTF-8 fails the batch, with its index. */
    texts[2].ptr = (const uint8_t *)"\xe6\x9d";
    texts[2].len = 2;
    batch.len = 5;
    CHECK(lindera_tokenizer_tokenize_batch(tokenizer, texts, TEXTS_LEN, 0, &result, &batch, &error) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(result == NULL && batch.len == 0);
    CHECK(lindera_error_message(error).len > strlen("texts[2] is not valid UTF-8"));
    CHECK(memcmp(lindera_error_message(error).ptr, "texts[2] is not valid UTF-8",
                 strlen("texts[2] is not valid UTF-8")) == 0);
    lindera_error_free(error);

    lindera_tokenizer_free(tokenizer);
    return 0;
}

/* A user dictionary adds its words. The file is the one of the tests of the
 * other bindings, whose path CMake passes as LINDERA_TEST_USER_DICTIONARY. */
static int test_user_dictionary(void) {
    LinderaDictionary *dictionary = ipadic_dictionary();
    LinderaUserDictionary *user_dictionary = NULL;
    LinderaTokenizerBuilder *builder;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;

    CHECK(dictionary != NULL);

    /* Without the user dictionary, the word is several tokens. */
    CHECK(lindera_tokenizer_new(dictionary, NULL, NULL, NULL, 0, &tokenizer, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("東京スカイツリーの最寄り駅"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(!str_is(tokens.tokens[0].surface, "東京スカイツリー"));
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);

    status = lindera_user_dictionary_load_for((const uint8_t *)LINDERA_TEST_USER_DICTIONARY,
                                              strlen(LINDERA_TEST_USER_DICTIONARY), dictionary,
                                              &user_dictionary, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_user_dictionary_load_for", status, error);
    }
    CHECK(status == LINDERA_STATUS_OK);
    CHECK(user_dictionary != NULL);

    tokenizer = NULL;
    CHECK(lindera_tokenizer_new(dictionary, NULL, user_dictionary, NULL, 0, &tokenizer, NULL) ==
          LINDERA_STATUS_OK);
    /* The tokenizer has a copy of the user dictionary. */
    lindera_user_dictionary_free(user_dictionary);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("東京スカイツリーの最寄り駅"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(str_is(tokens.tokens[0].surface, "東京スカイツリー"));
    CHECK(str_is(tokens.tokens[0].details[0], "カスタム名詞"));
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);

    /* The builder takes the path of the file. */
    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(lindera_tokenizer_builder_set_user_dictionary(builder,
                                                        (const uint8_t *)LINDERA_TEST_USER_DICTIONARY,
                                                        strlen(LINDERA_TEST_USER_DICTIONARY),
                                                        NULL) == LINDERA_STATUS_OK);
    tokenizer = build_and_free(builder);
    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("東京スカイツリーの最寄り駅"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(str_is(tokens.tokens[0].surface, "東京スカイツリー"));
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);

    /* A file that does not exist: a status and a message, and no handle. */
    user_dictionary = NULL;
    status = lindera_user_dictionary_load_for(UTF8("/no/such/userdic.csv"), dictionary, &user_dictionary,
                                              &error);
    CHECK(status != LINDERA_STATUS_OK && status != LINDERA_STATUS_PANIC);
    CHECK(user_dictionary == NULL);
    CHECK(lindera_error_message(error).len > 0);
    lindera_error_free(error);

    /* No dictionary. */
    CHECK(lindera_user_dictionary_load_for(UTF8("userdic.csv"), NULL, &user_dictionary, NULL) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    lindera_user_dictionary_free(NULL);

    lindera_dictionary_free(dictionary);
    return 0;
}

/* The left-space penalty, with a dictionary that ships no rules (IPADIC):
 * `true`, which requires the rules of the dictionary, fails where the
 * setting is applied, and the other forms do not. */
static int test_space_penalty(void) {
    LinderaDictionary *dictionary = ipadic_dictionary();
    LinderaTokenizerBuilder *builder;
    LinderaTokenizer *tokenizer = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    CHECK(dictionary != NULL);
    CHECK(lindera_tokenizer_new(dictionary, NULL, NULL, UTF8("false"), &tokenizer, NULL) == LINDERA_STATUS_OK);
    lindera_tokenizer_free(tokenizer);
    tokenizer = NULL;
    CHECK(lindera_tokenizer_new(dictionary, NULL, NULL, UTF8("null"), &tokenizer, NULL) == LINDERA_STATUS_OK);
    lindera_tokenizer_free(tokenizer);

    tokenizer = NULL;
    status = lindera_tokenizer_new(dictionary, NULL, NULL, UTF8("true"), &tokenizer, &error);
    CHECK(status != LINDERA_STATUS_OK && status != LINDERA_STATUS_PANIC);
    CHECK(tokenizer == NULL);
    lindera_error_free(error);

    error = NULL;
    CHECK(lindera_tokenizer_new(dictionary, NULL, NULL, UTF8("[1]"), &tokenizer, &error) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    lindera_error_free(error);
    lindera_dictionary_free(dictionary);

    /* The builder reports `true` when the tokenizer is built. */
    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(lindera_tokenizer_builder_set_space_penalty(builder, UTF8("true"), NULL) == LINDERA_STATUS_OK);
    tokenizer = NULL;
    status = lindera_tokenizer_builder_build(builder, &tokenizer, NULL);
    CHECK(status != LINDERA_STATUS_OK && status != LINDERA_STATUS_PANIC);
    CHECK(tokenizer == NULL);
    CHECK(lindera_tokenizer_builder_set_space_penalty(builder, UTF8("false"), NULL) == LINDERA_STATUS_OK);
    tokenizer = build_and_free(builder);
    CHECK(tokenizer != NULL);
    lindera_tokenizer_free(tokenizer);

    builder = ipadic_builder();
    CHECK(builder != NULL);
    error = NULL;
    CHECK(lindera_tokenizer_builder_set_space_penalty(builder, UTF8("1"), &error) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    lindera_error_free(error);
    lindera_tokenizer_builder_free(builder);
    return 0;
}

int main(void) {
    CHECK(test_surfaces() == 0);
    CHECK(test_nbest() == 0);
    CHECK(test_batches() == 0);
    CHECK(test_user_dictionary() == 0);
    CHECK(test_space_penalty() == 0);
    printf("forms: ok\n");
    return 0;
}

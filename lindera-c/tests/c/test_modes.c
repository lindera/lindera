/* The penalty and the mode, and what a tokenizer does with them.
 *
 * The text and the tokens each mode gives are those of the tests of the
 * other bindings (lindera-ruby/test/test_decompose_penalty.rb). */

#include "check.h"

static const char *const NORMAL[] = {"関西国際空港", "限定", "トートバッグ"};
static const char *const DECOMPOSE[] = {"関西", "国際", "空港", "限定", "トートバッグ"};
/* With a threshold of 4 for the words that are not of kanji alone. */
static const char *const SHORT_KATAKANA[] = {"関西", "国際", "空港", "限定", "トー", "トバッグ"};

/* Tokenizes the text of the tests and tells whether the surfaces are the
 * strings given. The tokenizer is freed. */
static int gives(LinderaTokenizer *tokenizer, const char *const *expected, size_t expected_len) {
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    int same;

    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("関西国際空港限定トートバッグ"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    same = surfaces_are(tokens, expected, expected_len);
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    CHECK(same);
    return 0;
}

static int test_penalty(void) {
    LinderaPenalty *penalty = lindera_penalty_new();
    LinderaError *error = NULL;

    CHECK(penalty != NULL);
    CHECK(lindera_penalty_kanji_penalty_length_threshold(penalty) == 2);
    CHECK(lindera_penalty_kanji_penalty_length_penalty(penalty) == 3000);
    CHECK(lindera_penalty_other_penalty_length_threshold(penalty) == 7);
    CHECK(lindera_penalty_other_penalty_length_penalty(penalty) == 1700);

    CHECK(lindera_penalty_set_kanji_penalty_length_threshold(penalty, 11, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_penalty_set_kanji_penalty_length_penalty(penalty, -22, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_penalty_set_other_penalty_length_threshold(penalty, 33, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_penalty_set_other_penalty_length_penalty(penalty, 44, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_penalty_kanji_penalty_length_threshold(penalty) == 11);
    CHECK(lindera_penalty_kanji_penalty_length_penalty(penalty) == -22);
    CHECK(lindera_penalty_other_penalty_length_threshold(penalty) == 33);
    CHECK(lindera_penalty_other_penalty_length_penalty(penalty) == 44);
    lindera_penalty_free(penalty);

    /* NULL is no penalty. */
    CHECK(lindera_penalty_kanji_penalty_length_threshold(NULL) == 0);
    CHECK(lindera_penalty_other_penalty_length_penalty(NULL) == 0);
    CHECK(lindera_penalty_set_kanji_penalty_length_penalty(NULL, 1, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "penalty is null"));
    lindera_error_free(error);
    lindera_penalty_free(NULL);
    return 0;
}

static int test_mode(void) {
    LinderaMode *normal = lindera_mode_normal();
    LinderaMode *decompose = lindera_mode_decompose(NULL);
    LinderaMode *from_name = NULL;
    LinderaMode *custom;
    LinderaPenalty *penalty;
    LinderaError *error = NULL;

    CHECK(normal != NULL && decompose != NULL);
    CHECK(strcmp(lindera_mode_name(normal), "normal") == 0);
    CHECK(strcmp(lindera_mode_name(decompose), "decompose") == 0);
    CHECK(lindera_mode_is_normal(normal) && !lindera_mode_is_decompose(normal));
    CHECK(lindera_mode_is_decompose(decompose) && !lindera_mode_is_normal(decompose));

    /* The normal mode has no penalty; the decompose mode gives a copy of its
     * own, which the caller frees. */
    CHECK(lindera_mode_penalty(normal) == NULL);
    penalty = lindera_mode_penalty(decompose);
    CHECK(penalty != NULL);
    CHECK(lindera_penalty_kanji_penalty_length_penalty(penalty) == 3000);

    /* A mode takes a copy of the penalty it is made with. */
    CHECK(lindera_penalty_set_other_penalty_length_threshold(penalty, 4, NULL) == LINDERA_STATUS_OK);
    custom = lindera_mode_decompose(penalty);
    CHECK(lindera_penalty_set_other_penalty_length_threshold(penalty, 99, NULL) == LINDERA_STATUS_OK);
    lindera_penalty_free(penalty);
    penalty = lindera_mode_penalty(custom);
    CHECK(lindera_penalty_other_penalty_length_threshold(penalty) == 4);
    lindera_penalty_free(penalty);

    /* Two modes are the same when they are both normal, or both decompose
     * with the same penalty. */
    CHECK(lindera_mode_from_str(UTF8("decompose"), &from_name, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_mode_equals(decompose, from_name));
    CHECK(!lindera_mode_equals(decompose, custom));
    CHECK(!lindera_mode_equals(decompose, normal));
    CHECK(!lindera_mode_equals(normal, NULL));
    lindera_mode_free(from_name);

    from_name = NULL;
    CHECK(lindera_mode_from_str(UTF8("normal"), &from_name, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_mode_equals(normal, from_name));
    lindera_mode_free(from_name);

    /* A name that is no mode. */
    from_name = NULL;
    CHECK(lindera_mode_from_str(UTF8("search"), &from_name, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(from_name == NULL);
    CHECK(lindera_error_message(error).len > 0);
    lindera_error_free(error);

    /* NULL is no mode. */
    CHECK(lindera_mode_name(NULL) == NULL);
    CHECK(lindera_mode_penalty(NULL) == NULL);
    CHECK(!lindera_mode_is_normal(NULL) && !lindera_mode_is_decompose(NULL));
    lindera_mode_free(NULL);

    lindera_mode_free(normal);
    lindera_mode_free(decompose);
    lindera_mode_free(custom);
    return 0;
}

/* A tokenizer from a builder with a mode. */
static int test_builder_mode(void) {
    LinderaTokenizerBuilder *builder;
    LinderaMode *decompose = lindera_mode_decompose(NULL);
    LinderaError *error = NULL;

    /* The default is the normal mode. */
    CHECK(gives(build_and_free(ipadic_builder()), NORMAL, 3) == 0);

    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(lindera_tokenizer_builder_set_mode(builder, decompose, NULL) == LINDERA_STATUS_OK);
    /* The builder has a copy of the mode. */
    lindera_mode_free(decompose);
    CHECK(gives(build_and_free(builder), DECOMPOSE, 5) == 0);

    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(lindera_tokenizer_builder_set_mode(builder, NULL, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "mode is null"));
    lindera_error_free(error);
    lindera_tokenizer_builder_free(builder);
    return 0;
}

/* A tokenizer from a dictionary handle and a mode. */
static int test_tokenizer_from_handles(void) {
    LinderaDictionary *dictionary = ipadic_dictionary();
    LinderaPenalty *penalty = lindera_penalty_new();
    LinderaMode *normal = lindera_mode_normal();
    LinderaMode *decompose = lindera_mode_decompose(NULL);
    LinderaMode *short_katakana;
    LinderaMode *no_penalty;
    LinderaTokenizer *tokenizer = NULL;
    LinderaError *error = NULL;

    CHECK(dictionary != NULL && penalty != NULL);
    CHECK(lindera_penalty_set_other_penalty_length_threshold(penalty, 4, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_penalty_set_other_penalty_length_penalty(penalty, 3000, NULL) == LINDERA_STATUS_OK);
    short_katakana = lindera_mode_decompose(penalty);
    /* Without length penalties, decompose mode keeps the compound whole, as
     * normal mode does. */
    CHECK(lindera_penalty_set_kanji_penalty_length_penalty(penalty, 0, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_penalty_set_other_penalty_length_penalty(penalty, 0, NULL) == LINDERA_STATUS_OK);
    no_penalty = lindera_mode_decompose(penalty);
    lindera_penalty_free(penalty);

    /* NULL is the normal mode. */
    CHECK(lindera_tokenizer_new(dictionary, NULL, NULL, NULL, 0, &tokenizer, NULL) == LINDERA_STATUS_OK);
    CHECK(gives(tokenizer, NORMAL, 3) == 0);
    CHECK(lindera_tokenizer_new(dictionary, normal, NULL, NULL, 0, &tokenizer, NULL) == LINDERA_STATUS_OK);
    CHECK(gives(tokenizer, NORMAL, 3) == 0);
    CHECK(lindera_tokenizer_new(dictionary, decompose, NULL, NULL, 0, &tokenizer, NULL) == LINDERA_STATUS_OK);
    CHECK(gives(tokenizer, DECOMPOSE, 5) == 0);
    CHECK(lindera_tokenizer_new(dictionary, short_katakana, NULL, NULL, 0, &tokenizer, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(gives(tokenizer, SHORT_KATAKANA, 6) == 0);
    CHECK(lindera_tokenizer_new(dictionary, no_penalty, NULL, NULL, 0, &tokenizer, NULL) == LINDERA_STATUS_OK);
    CHECK(gives(tokenizer, NORMAL, 3) == 0);

    /* The tokenizer keeps what it needs of the dictionary and of the mode:
     * it works after both are freed. */
    CHECK(lindera_tokenizer_new(dictionary, decompose, NULL, NULL, 0, &tokenizer, NULL) == LINDERA_STATUS_OK);
    lindera_mode_free(normal);
    lindera_mode_free(decompose);
    lindera_mode_free(short_katakana);
    lindera_mode_free(no_penalty);
    lindera_dictionary_free(dictionary);
    CHECK(gives(tokenizer, DECOMPOSE, 5) == 0);

    /* No dictionary. */
    tokenizer = NULL;
    CHECK(lindera_tokenizer_new(NULL, NULL, NULL, NULL, 0, &tokenizer, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(tokenizer == NULL);
    CHECK(str_is(lindera_error_message(error), "dictionary is null"));
    lindera_error_free(error);
    return 0;
}

int main(void) {
    CHECK(test_penalty() == 0);
    CHECK(test_mode() == 0);
    CHECK(test_builder_mode() == 0);
    CHECK(test_tokenizer_from_handles() == 0);
    printf("modes: ok\n");
    return 0;
}

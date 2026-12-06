/* The token filter japanese_dependency: the dependency of a token.
 *
 * The model is the one of the tests of lindera-analysis
 * (resources/dependency/test_model_ipadic.bin): a chunker over the part of
 * speech and a parser that makes every bunsetsu depend on the next. CMake
 * passes its path as LINDERA_TEST_MODEL. The expected values are those of
 * the tests of the other bindings (lindera-ruby/test/test_dependency.rb).
 */

#include <stdlib.h>

#include "check.h"

/* What the dependency of one token is expected to be. */
typedef struct Expected {
    const char *surface;
    uint32_t bunsetsu;
    uint32_t head;
    LinderaBunsetsuRole role;
    double score;
} Expected;

/* A builder with the embedded IPADIC and the filter. */
static LinderaTokenizerBuilder *dependency_builder(const char *model) {
    LinderaTokenizerBuilder *builder = ipadic_builder();
    char args[2048];
    int args_len;

    if (builder == NULL) {
        return NULL;
    }
    args_len = snprintf(args, sizeof(args), "{\"model\":\"%s\"}", model);
    if (args_len < 0 || (size_t)args_len >= sizeof(args) ||
        lindera_tokenizer_builder_append_token_filter(builder, UTF8("japanese_dependency"),
                                                      (const uint8_t *)args, (size_t)args_len,
                                                      NULL) != LINDERA_STATUS_OK) {
        lindera_tokenizer_builder_free(builder);
        return NULL;
    }
    return builder;
}

static int test_dependency(void) {
    static const Expected expected[] = {
        {"彼", 0, 1, LINDERA_BUNSETSU_ROLE_HEAD, 1.0},
        {"は", 0, 1, LINDERA_BUNSETSU_ROLE_FUNCTION, 1.0},
        {"本", 1, 2, LINDERA_BUNSETSU_ROLE_HEAD, 0.0},
        {"を", 1, 2, LINDERA_BUNSETSU_ROLE_FUNCTION, 0.0},
        {"読ん", 2, LINDERA_NO_HEAD, LINDERA_BUNSETSU_ROLE_HEAD, 0.0},
        {"だ", 2, LINDERA_NO_HEAD, LINDERA_BUNSETSU_ROLE_FUNCTION, 0.0},
        {"。", 2, LINDERA_NO_HEAD, LINDERA_BUNSETSU_ROLE_OTHER, 0.0},
    };
    LinderaTokenizer *tokenizer;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    size_t i;

    CHECK(lindera_has_feature(UTF8("dependency")));
    tokenizer = build_and_free(dependency_builder(LINDERA_TEST_MODEL));
    CHECK(tokenizer != NULL);

    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("彼は本を読んだ。"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.len == sizeof(expected) / sizeof(expected[0]));
    for (i = 0; i < tokens.len; i++) {
        const LinderaTokenDependency *dependency = tokens.tokens[i].dependency;

        CHECK(str_is(tokens.tokens[i].surface, expected[i].surface));
        CHECK(dependency != NULL);
        CHECK(dependency->sentence == 0);
        CHECK(dependency->bunsetsu == expected[i].bunsetsu);
        CHECK(dependency->head == expected[i].head);
        CHECK(dependency->role == expected[i].role);
        CHECK(dependency->score == expected[i].score);
    }
    lindera_result_free(result);

    /* The sentences of a text are numbered, and the bunsetsu of each start
     * at 0. */
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("彼は本を読んだ。本を読んだ。"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.len == 12);
    CHECK(tokens.tokens[6].dependency->sentence == 0);
    CHECK(str_is(tokens.tokens[7].surface, "本"));
    CHECK(tokens.tokens[7].dependency->sentence == 1);
    CHECK(tokens.tokens[7].dependency->bunsetsu == 0);
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);

    CHECK(strcmp(lindera_bunsetsu_role_name(LINDERA_BUNSETSU_ROLE_HEAD), "head") == 0);
    CHECK(strcmp(lindera_bunsetsu_role_name(LINDERA_BUNSETSU_ROLE_FUNCTION), "function") == 0);
    CHECK(strcmp(lindera_bunsetsu_role_name(LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION), "head_function") == 0);
    CHECK(strcmp(lindera_bunsetsu_role_name(LINDERA_BUNSETSU_ROLE_OTHER), "other") == 0);
    CHECK(strcmp(lindera_bunsetsu_role_name(4), "unknown") == 0);
    return 0;
}

/* Whether two lists of tokens have the same surfaces and dependencies. */
static int same_dependencies(LinderaTokens given, LinderaTokens expected) {
    size_t i;

    CHECK(given.len == expected.len);
    for (i = 0; i < given.len; i++) {
        const LinderaTokenDependency *a = given.tokens[i].dependency;
        const LinderaTokenDependency *b = expected.tokens[i].dependency;

        CHECK(given.tokens[i].surface.len == expected.tokens[i].surface.len);
        CHECK(memcmp(given.tokens[i].surface.ptr, expected.tokens[i].surface.ptr,
                     given.tokens[i].surface.len) == 0);
        CHECK((a == NULL) == (b == NULL));
        if (a != NULL) {
            CHECK(a->sentence == b->sentence);
            CHECK(a->bunsetsu == b->bunsetsu);
            CHECK(a->head == b->head);
            CHECK(a->role == b->role);
            CHECK(a->score == b->score);
        }
    }
    return 0;
}

/* A batch gives every text the dependencies a call for it alone gives, on
 * threads too: the texts are enough for several threads (each takes 16 KiB),
 * and some of them are empty. */
static int test_dependency_in_a_batch(void) {
    enum { TEXTS = 2049 };
    static const size_t max_threads[] = {0, 1, 4};
    const char *sentences = "彼は本を読んだ。本を読んだ。";
    LinderaStr *texts = calloc(TEXTS, sizeof(LinderaStr));
    LinderaTokenizer *tokenizer;
    LinderaResult *alone = NULL;
    LinderaResult *empty_alone = NULL;
    LinderaTokens expected;
    LinderaTokens expected_empty;
    size_t i;
    size_t t;

    CHECK(texts != NULL);
    for (i = 0; i < TEXTS; i++) {
        /* One text in three is empty. */
        texts[i].ptr = (const uint8_t *)sentences;
        texts[i].len = i % 3 == 1 ? 0 : strlen(sentences);
    }
    tokenizer = build_and_free(dependency_builder(LINDERA_TEST_MODEL));
    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, texts[0].ptr, texts[0].len, &alone, &expected, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(expected.len == 12);
    CHECK(lindera_tokenizer_tokenize(tokenizer, texts[1].ptr, 0, &empty_alone, &expected_empty, NULL) ==
          LINDERA_STATUS_OK);

    for (t = 0; t < sizeof(max_threads) / sizeof(max_threads[0]); t++) {
        LinderaResult *result = NULL;
        LinderaTokensBatch batch;

        CHECK(lindera_tokenizer_tokenize_batch(tokenizer, texts, TEXTS, max_threads[t], &result, &batch, NULL) ==
              LINDERA_STATUS_OK);
        CHECK(batch.len == TEXTS);
        for (i = 0; i < TEXTS; i++) {
            CHECK(same_dependencies(batch.texts[i], i % 3 == 1 ? expected_empty : expected) == 0);
        }
        lindera_result_free(result);
    }
    lindera_result_free(alone);
    lindera_result_free(empty_alone);
    lindera_tokenizer_free(tokenizer);
    free(texts);
    return 0;
}

/* Without the filter, a token has no dependency. */
static int test_no_dependency_without_the_filter(void) {
    LinderaTokenizer *tokenizer = build_and_free(ipadic_builder());
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    size_t i;

    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("彼は本を読んだ。"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.len == 7);
    for (i = 0; i < tokens.len; i++) {
        CHECK(tokens.tokens[i].dependency == NULL);
    }
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    return 0;
}

/* A model that cannot be read is an error of the build, with a message. */
static int test_a_model_that_cannot_be_read(void) {
    LinderaTokenizerBuilder *builder = dependency_builder("no/such/model.bin");
    LinderaTokenizer *tokenizer = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    CHECK(builder != NULL);
    status = lindera_tokenizer_builder_build(builder, &tokenizer, &error);
    CHECK(status != LINDERA_STATUS_OK);
    CHECK(status != LINDERA_STATUS_PANIC);
    CHECK(tokenizer == NULL);
    CHECK(lindera_error_message(error).len > 0);
    lindera_error_free(error);
    lindera_tokenizer_builder_free(builder);
    return 0;
}

int main(void) {
    CHECK(test_dependency() == 0);
    CHECK(test_dependency_in_a_batch() == 0);
    CHECK(test_no_dependency_without_the_filter() == 0);
    CHECK(test_a_model_that_cannot_be_read() == 0);
    printf("dependency: ok\n");
    return 0;
}

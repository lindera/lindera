/* A builder from a configuration (lindera_tokenizer_builder_from_config), and
 * the configuration file that the environment names, which it does not read.
 */

#ifndef _WIN32
/* For setenv and unsetenv. */
#define _POSIX_C_SOURCE 200112L
#endif

#include <stdlib.h>

#include "check.h"

/* A text as the two arguments a function takes for it. */
#define TEXT_OF(string) (const uint8_t *)(string), strlen(string)

/* Sets a variable of the environment, or removes it when the value is NULL. */
static int set_variable(const char *name, const char *value) {
#ifdef _WIN32
    /* An empty value removes the variable. */
    return _putenv_s(name, value != NULL ? value : "");
#else
    return value != NULL ? setenv(name, value, 1) : unsetenv(name);
#endif
}

/* The tokenizer of a builder, which is freed, with the dictionary of the
 * tests gives this surface for "a". */
static int gives(LinderaTokenizerBuilder *builder, const char *expected) {
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens = {0};

    CHECK(builder != NULL);
    CHECK(lindera_tokenizer_builder_set_dictionary(builder, UTF8("embedded://ipadic"), NULL) == LINDERA_STATUS_OK);
    tokenizer = build_and_free(builder);
    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("a"), &result, &tokens, NULL) == LINDERA_STATUS_OK);
    CHECK(surfaces_are(tokens, &expected, 1));
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    return 0;
}

static LinderaTokenizerBuilder *new_builder(void) {
    LinderaTokenizerBuilder *builder = NULL;

    lindera_tokenizer_builder_new(&builder, NULL);
    return builder;
}

static LinderaTokenizerBuilder *from_config(const char *config) {
    LinderaTokenizerBuilder *builder = NULL;
    LinderaError *error = NULL;
    LinderaStatus status = lindera_tokenizer_builder_from_config(TEXT_OF(config), &builder, &error);

    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_tokenizer_builder_from_config", status, error);
    }
    return builder;
}

static int test_environment(void) {
    static const char *const names[] = {"LINDERA_CONFIG_FILE", "LINDERA_CONFIG_PATH"};
    size_t i;

    CHECK(set_variable(names[0], NULL) == 0);
    CHECK(set_variable(names[1], NULL) == 0);
    CHECK(gives(new_builder(), "a") == 0);
    CHECK(gives(from_config("{}"), "a") == 0);
    for (i = 0; i < 2; i++) {
        CHECK(set_variable(names[i], LINDERA_TEST_CONFIG) == 0);
        CHECK(gives(new_builder(), "A") == 0);
        CHECK(gives(from_config("{}"), "a") == 0);
        CHECK(gives(from_config(""), "a") == 0);
        CHECK(set_variable(names[i], NULL) == 0);
    }
    /* A file that does not exist. */
    CHECK(set_variable(names[0], "/no/such/lindera.yml") == 0);
    CHECK(new_builder() == NULL);
    CHECK(gives(from_config("{}"), "a") == 0);
    CHECK(set_variable(names[0], NULL) == 0);
    return 0;
}

static int test_settings(void) {
    LinderaTokenizerBuilder *builder = NULL;
    LinderaTokenizer *tokenizer = NULL;

    /* A null pointer is an empty text. */
    CHECK(lindera_tokenizer_builder_from_config(NULL, 0, &builder, NULL) == LINDERA_STATUS_OK);
    CHECK(gives(builder, "a") == 0);

    /* A filter appended to the builder runs after those of the configuration. */
    builder = from_config("{\"token_filters\": [{\"kind\": \"uppercase\"}]}");
    CHECK(lindera_tokenizer_builder_append_token_filter(builder, UTF8("mapping"),
                                                        UTF8("{\"mapping\": {\"A\": \"X\"}}"),
                                                        NULL) == LINDERA_STATUS_OK);
    CHECK(gives(builder, "X") == 0);

    /* A filter that does not exist is reported by the build. */
    builder = from_config(
        "{\"segmenter\": {\"dictionary\": \"embedded://ipadic\"}, \"token_filters\": [{\"kind\": \"no_such\"}]}");
    CHECK(builder != NULL);
    CHECK(lindera_tokenizer_builder_build(builder, &tokenizer, NULL) != LINDERA_STATUS_OK);
    CHECK(tokenizer == NULL);
    lindera_tokenizer_builder_free(builder);
    return 0;
}

static int test_errors(void) {
    static const char *const refused[][2] = {
        {"[]", "config_json must be a JSON object"},
        {"null", "config_json must be a JSON object"},
        {"\"lindera.yml\"", "config_json must be a JSON object"},
        {"{\"segmenter\": []}", "`segmenter` of the tokenizer configuration must be a mapping, got a list"},
        {"{\"segmenter\": \"normal\"}",
         "`segmenter` of the tokenizer configuration must be a mapping, got a string"},
    };
    LinderaTokenizerBuilder *builder = NULL;
    LinderaError *error = NULL;
    size_t i;

    for (i = 0; i < sizeof refused / sizeof refused[0]; i++) {
        CHECK(lindera_tokenizer_builder_from_config(TEXT_OF(refused[i][0]), &builder, &error) ==
              LINDERA_STATUS_INVALID_ARGUMENT);
        CHECK(builder == NULL);
        CHECK(str_is(lindera_error_message(error), refused[i][1]));
        lindera_error_free(error);
        error = NULL;
    }
    /* Not JSON, not UTF-8, and no place for the builder. */
    CHECK(lindera_tokenizer_builder_from_config(UTF8("{"), &builder, NULL) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(lindera_tokenizer_builder_from_config(UTF8("\xff"), &builder, NULL) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(lindera_tokenizer_builder_from_config(NULL, 1, &builder, NULL) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(lindera_tokenizer_builder_from_config(UTF8("{}"), NULL, NULL) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(builder == NULL);
    return 0;
}

int main(void) {
    CHECK(test_environment() == 0);
    CHECK(test_settings() == 0);
    CHECK(test_errors() == 0);
    printf("config: ok\n");
    return 0;
}

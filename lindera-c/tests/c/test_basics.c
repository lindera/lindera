/* The versions, the statuses, the error object and the guard against panics. */

#include "check.h"

/* The versions of the library are those of the header it is used with. */
static int test_versions(void) {
    char expected[32];

    CHECK(lindera_abi_version() == LINDERA_ABI_VERSION);
    CHECK(lindera_version_number() ==
          LINDERA_VERSION_MAJOR * 10000 + LINDERA_VERSION_MINOR * 100 + LINDERA_VERSION_PATCH);
    snprintf(expected, sizeof(expected), "%d.%d.%d", LINDERA_VERSION_MAJOR,
             LINDERA_VERSION_MINOR, LINDERA_VERSION_PATCH);
    CHECK(strcmp(lindera_version(), expected) == 0);
    return 0;
}

static int test_status_names(void) {
    CHECK(strcmp(lindera_status_name(LINDERA_STATUS_OK), "ok") == 0);
    CHECK(strcmp(lindera_status_name(LINDERA_STATUS_INVALID_ARGUMENT), "invalid_argument") == 0);
    CHECK(strcmp(lindera_status_name(LINDERA_STATUS_DICTIONARY), "dictionary") == 0);
    CHECK(strcmp(lindera_status_name(LINDERA_STATUS_BUILD), "build") == 0);
    CHECK(strcmp(lindera_status_name(LINDERA_STATUS_IO), "io") == 0);
    CHECK(strcmp(lindera_status_name(LINDERA_STATUS_PARSE), "parse") == 0);
    CHECK(strcmp(lindera_status_name(LINDERA_STATUS_VALIDATION), "validation") == 0);
    CHECK(strcmp(lindera_status_name(LINDERA_STATUS_RUNTIME), "runtime") == 0);
    CHECK(strcmp(lindera_status_name(LINDERA_STATUS_PANIC), "panic") == 0);
    CHECK(strcmp(lindera_status_name(9), "unknown") == 0);
    return 0;
}

static int test_features(void) {
    /* The tests are built with the feature of the test hooks. */
    CHECK(lindera_has_feature(UTF8("test-hooks")));
    CHECK(!lindera_has_feature(UTF8("no-such-feature")));
    CHECK(!lindera_has_feature(UTF8("")));
    CHECK(!lindera_has_feature(NULL, 0));
    /* Bytes that are not UTF-8 are no feature. */
    CHECK(!lindera_has_feature(UTF8("\xff\xfe")));
    return 0;
}

/* A failure gives a status and, when asked for, an error object. */
static int test_errors(void) {
    LinderaTokenizerBuilder *builder = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    status = lindera_tokenizer_builder_new(&builder, &error);
    CHECK(status == LINDERA_STATUS_OK);
    CHECK(builder != NULL);
    CHECK(error == NULL);
    lindera_tokenizer_builder_free(builder);

    status = lindera_tokenizer_builder_new(NULL, &error);
    CHECK(status == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(error != NULL);
    CHECK(lindera_error_status(error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "out is null"));
    lindera_error_free(error);

    /* A caller that wants no error object passes NULL. */
    CHECK(lindera_tokenizer_builder_new(NULL, NULL) == LINDERA_STATUS_INVALID_ARGUMENT);

    /* NULL is no object: freeing it does nothing, and reading it gives the
     * empty values. */
    lindera_tokenizer_builder_free(NULL);
    lindera_error_free(NULL);
    CHECK(lindera_error_status(NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_error_message(NULL).ptr == NULL);
    CHECK(lindera_error_message(NULL).len == 0);
    return 0;
}

/* A panic inside the library becomes a status, and the process goes on. */
static int test_panic(void) {
    LinderaError *error = NULL;
    LinderaStatus status;

    status = lindera_test_panic(&error);
    CHECK(status == LINDERA_STATUS_PANIC);
    CHECK(lindera_error_status(error) == LINDERA_STATUS_PANIC);
    CHECK(str_is(lindera_error_message(error), "a panic forced by a test"));
    lindera_error_free(error);

    CHECK(lindera_test_panic(NULL) == LINDERA_STATUS_PANIC);

    /* The library still works after a panic. */
    CHECK(lindera_abi_version() == LINDERA_ABI_VERSION);
    return 0;
}

int main(void) {
    CHECK(test_versions() == 0);
    CHECK(test_status_names() == 0);
    CHECK(test_features() == 0);
    CHECK(test_errors() == 0);
    CHECK(test_panic() == 0);
    printf("basics: ok\n");
    return 0;
}

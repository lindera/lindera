/* The training of a dependency model: the settings of the training of the
 * chunker and of the parser, and the two trainings.
 *
 * The training data is the one of the tests of the bindings
 * (resources/dependency/training/train.lattice), whose path CMake passes as
 * LINDERA_TEST_DEPENDENCY_TRAINING. The model files go under
 * LINDERA_TEST_OUTPUT, a directory of this test alone. */

#include <stdlib.h>

#include "check.h"

/* Tells whether the message of an error starts with a C string, and frees
 * the error. */
static int failed_with(LinderaError *error, const char *expected) {
    int same = 0;

    if (error != NULL) {
        LinderaStr message = lindera_error_message(error);
        size_t len = strlen(expected);

        same = message.len >= len && memcmp(message.ptr, expected, len) == 0;
    }
    lindera_error_free(error);
    return same;
}

/* Reads a file into a buffer the caller frees; NULL when it cannot. */
static unsigned char *read_file(const char *path, size_t *len) {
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

/* Tells whether two files have the same bytes. */
static int same_files(const char *a, const char *b) {
    size_t a_len, b_len;
    unsigned char *a_bytes = read_file(a, &a_len);
    unsigned char *b_bytes = read_file(b, &b_len);
    int same = a_bytes != NULL && b_bytes != NULL && a_len == b_len && memcmp(a_bytes, b_bytes, a_len) == 0;

    free(a_bytes);
    free(b_bytes);
    return same;
}

/* Trains a chunker on the training data into `output`, on one thread, and,
 * when `parser_output` is not NULL, a parser into it from that chunker,
 * with the seed `seed`. Returns the status of the first call that fails. */
static LinderaStatus train(const char *output, const char *parser_output, uint64_t seed) {
    LinderaChunkerTrainerConfig *chunker = lindera_chunker_trainer_config_new();
    LinderaParserTrainerConfig *parser = lindera_parser_trainer_config_new();
    LinderaStatus status;

    if ((status = lindera_chunker_trainer_config_set_input(chunker, UTF8(LINDERA_TEST_DEPENDENCY_TRAINING), NULL)) ==
            LINDERA_STATUS_OK &&
        (status = lindera_chunker_trainer_config_set_output(chunker, (const uint8_t *)output, strlen(output), NULL)) ==
            LINDERA_STATUS_OK &&
        (status = lindera_chunker_trainer_config_set_threads(chunker, 1, NULL)) == LINDERA_STATUS_OK &&
        (status = lindera_chunker_trainer_train(chunker, NULL)) == LINDERA_STATUS_OK && parser_output != NULL &&
        (status = lindera_parser_trainer_config_set_input(parser, UTF8(LINDERA_TEST_DEPENDENCY_TRAINING), NULL)) ==
            LINDERA_STATUS_OK &&
        (status = lindera_parser_trainer_config_set_output(parser, (const uint8_t *)parser_output,
                                                           strlen(parser_output), NULL)) == LINDERA_STATUS_OK &&
        (status = lindera_parser_trainer_config_set_chunker(parser, (const uint8_t *)output, strlen(output), NULL)) ==
            LINDERA_STATUS_OK &&
        (status = lindera_parser_trainer_config_set_seed(parser, seed, NULL)) == LINDERA_STATUS_OK) {
        status = lindera_parser_trainer_train(parser, NULL);
    }
    lindera_chunker_trainer_config_free(chunker);
    lindera_parser_trainer_config_free(parser);
    return status;
}

static int test_settings(void) {
    LinderaChunkerTrainerConfig *chunker = lindera_chunker_trainer_config_new();
    LinderaParserTrainerConfig *parser = lindera_parser_trainer_config_new();
    LinderaError *error = NULL;

    CHECK(chunker != NULL && parser != NULL);
    /* Every value in its range is taken, and the names in any ASCII case. */
    CHECK(lindera_chunker_trainer_config_set_dictionary(chunker, UTF8("unidic-cwj"), &error) == LINDERA_STATUS_OK);
    CHECK(lindera_chunker_trainer_config_set_regularization(chunker, UTF8("L2"), &error) == LINDERA_STATUS_OK);
    CHECK(lindera_chunker_trainer_config_set_columns(chunker, UTF8("surface,pos"), &error) == LINDERA_STATUS_OK);
    CHECK(lindera_chunker_trainer_config_set_columns(chunker, NULL, 0, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_chunker_trainer_config_set_lambda(chunker, 0.0, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_chunker_trainer_config_reset_lambda(chunker, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_chunker_trainer_config_set_max_iterations(chunker, 1, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_chunker_trainer_config_set_eta(chunker, 0.0, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_chunker_trainer_config_set_threads(chunker, 0, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_chunker_trainer_config_set_sentences_only(chunker, true, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_features(parser, UTF8("source,target,agree"), &error) ==
          LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_algorithm(parser, UTF8("PA"), &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_cost(parser, 0.5, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_reset_cost(parser, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_iterations(parser, 1, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_averaged(parser, true, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_pairs(parser, UTF8("exact"), &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_min_support(parser, 0, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_bits(parser, 30, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_min_count(parser, 3, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_pair_threshold(parser, 0.0, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_quantization(parser, UTF8("i16"), &error) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_seed(parser, UINT64_MAX, &error) == LINDERA_STATUS_OK);
    CHECK(error == NULL);

    /* A value outside its range is refused, with the setting in the
     * message. */
    CHECK(lindera_chunker_trainer_config_set_dictionary(chunker, UTF8("jumandic"), &error) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "there is no schema for the dictionary jumandic"));
    error = NULL;
    CHECK(lindera_chunker_trainer_config_set_columns(chunker, UTF8("surface,color"), &error) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    lindera_error_free(error);
    error = NULL;
    CHECK(lindera_chunker_trainer_config_set_max_iterations(chunker, 0, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "max_iterations must be an integer between 1 and 18446744073709551615, got 0"));
    error = NULL;
    CHECK(lindera_parser_trainer_config_set_features(parser, UTF8("color"), &error) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    lindera_error_free(error);
    error = NULL;
    CHECK(lindera_parser_trainer_config_set_bits(parser, 0, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "bits must be an integer from 1 to 30, got 0"));
    error = NULL;
    CHECK(lindera_parser_trainer_config_set_quantization(parser, UTF8("f16"), &error) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "quantization must be 'f32', 'i16' or 'i8', got 'f16'"));

    lindera_chunker_trainer_config_free(chunker);
    lindera_parser_trainer_config_free(parser);
    /* Null settings are refused, and freeing them does nothing. */
    lindera_chunker_trainer_config_free(NULL);
    lindera_parser_trainer_config_free(NULL);
    error = NULL;
    CHECK(lindera_chunker_trainer_train(NULL, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "config is null"));
    error = NULL;
    CHECK(lindera_parser_trainer_config_set_seed(NULL, 1, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "config is null"));
    return 0;
}

/* A chunker and a parser trained into one model file, which the token
 * filter japanese_dependency reads: every token gets a dependency. The same
 * settings give the same bytes, and another seed other bytes. */
static int test_train_and_tokenize(void) {
    static const char text[] = "彼は本を読んだ。";
    LinderaTokenizerBuilder *builder;
    LinderaTokenizer *tokenizer;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    char args[2048];
    int args_len;
    size_t i;

    CHECK(train(LINDERA_TEST_OUTPUT "/chunker.bin", LINDERA_TEST_OUTPUT "/model.bin", 1) == LINDERA_STATUS_OK);
    CHECK(train(LINDERA_TEST_OUTPUT "/chunker-again.bin", LINDERA_TEST_OUTPUT "/model-again.bin", 1) ==
          LINDERA_STATUS_OK);
    CHECK(train(LINDERA_TEST_OUTPUT "/chunker-seed.bin", LINDERA_TEST_OUTPUT "/model-seed.bin", 7) ==
          LINDERA_STATUS_OK);
    CHECK(same_files(LINDERA_TEST_OUTPUT "/model.bin", LINDERA_TEST_OUTPUT "/model-again.bin"));
    CHECK(!same_files(LINDERA_TEST_OUTPUT "/model.bin", LINDERA_TEST_OUTPUT "/model-seed.bin"));

    builder = ipadic_builder();
    CHECK(builder != NULL);
    args_len = snprintf(args, sizeof(args), "{\"model\":\"%s\"}", LINDERA_TEST_OUTPUT "/model.bin");
    CHECK(args_len > 0 && (size_t)args_len < sizeof(args));
    CHECK(lindera_tokenizer_builder_append_token_filter(builder, UTF8("japanese_dependency"), (const uint8_t *)args,
                                                        (size_t)args_len, NULL) == LINDERA_STATUS_OK);
    tokenizer = build_and_free(builder);
    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8(text), &result, &tokens, NULL) == LINDERA_STATUS_OK);
    CHECK(tokens.len > 0);
    for (i = 0; i < tokens.len; i++) {
        CHECK(tokens.tokens[i].dependency != NULL);
    }
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    return 0;
}

/* A training that cannot start or end says why, with the status of what
 * failed. */
static int test_failures(void) {
    LinderaChunkerTrainerConfig *chunker = lindera_chunker_trainer_config_new();
    LinderaParserTrainerConfig *parser = lindera_parser_trainer_config_new();
    LinderaError *error = NULL;

    CHECK(chunker != NULL && parser != NULL);
    /* No input. */
    CHECK(lindera_chunker_trainer_train(chunker, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "input is not set"));
    /* A missing input. */
    error = NULL;
    CHECK(lindera_chunker_trainer_config_set_input(chunker, UTF8(LINDERA_TEST_OUTPUT "/missing.lattice"), NULL) ==
          LINDERA_STATUS_OK);
    CHECK(lindera_chunker_trainer_config_set_output(chunker, UTF8(LINDERA_TEST_OUTPUT "/failed.bin"), NULL) ==
          LINDERA_STATUS_OK);
    CHECK(lindera_chunker_trainer_train(chunker, &error) == LINDERA_STATUS_IO);
    CHECK(failed_with(error, "cannot open " LINDERA_TEST_OUTPUT "/missing.lattice: "));
    /* The model file of a parser as the one of a chunker. */
    CHECK(train(LINDERA_TEST_OUTPUT "/chunker-only.bin", NULL, 1) == LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_input(parser, UTF8(LINDERA_TEST_DEPENDENCY_TRAINING), NULL) ==
          LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_output(parser, UTF8(LINDERA_TEST_OUTPUT "/parser-only.bin"), NULL) ==
          LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_train(parser, NULL) == LINDERA_STATUS_OK);
    error = NULL;
    CHECK(lindera_parser_trainer_config_set_output(parser, UTF8(LINDERA_TEST_OUTPUT "/failed.bin"), NULL) ==
          LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_config_set_chunker(parser, UTF8(LINDERA_TEST_OUTPUT "/parser-only.bin"), NULL) ==
          LINDERA_STATUS_OK);
    CHECK(lindera_parser_trainer_train(parser, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, LINDERA_TEST_OUTPUT "/parser-only.bin: the model has no chunker"));

    lindera_chunker_trainer_config_free(chunker);
    lindera_parser_trainer_config_free(parser);
    return 0;
}

int main(void) {
    if (!lindera_has_feature(UTF8("train"))) {
        /* A library without the training has the functions, which say so.
         * (The tests are built with it: scripts/test_lindera_c.sh.) */
        LinderaChunkerTrainerConfig *config = lindera_chunker_trainer_config_new();
        LinderaStatus status = lindera_chunker_trainer_train(config, NULL);

        lindera_chunker_trainer_config_free(config);
        CHECK(status == LINDERA_STATUS_RUNTIME);
        return 0;
    }
    CHECK(test_settings() == 0);
    CHECK(test_train_and_tokenize() == 0);
    CHECK(test_failures() == 0);
    return 0;
}

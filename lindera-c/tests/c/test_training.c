/* The settings of a training, training a model, and exporting the source
 * files of a dictionary from it.
 *
 * The training files are those of resources/training, and the text and the
 * tokens of the dictionary that is trained are those of the tests of the
 * command (lindera-cli/tests/cli.rs, with_trained_dictionary). The files go
 * under LINDERA_TEST_OUTPUT, a directory of this test alone. */

#include "check.h"

/* Tells whether the message of an error is a C string, and frees the
 * error. */
static int failed_with(LinderaError *error, const char *expected) {
    int same = error != NULL && str_is(lindera_error_message(error), expected);

    lindera_error_free(error);
    return same;
}

/* Makes settings with the six files of the repository, a model to write
 * and one thread. Returns NULL when a setter fails. */
static LinderaTrainerConfig *settings(const uint8_t *model, size_t model_len) {
    LinderaTrainerConfig *config = lindera_trainer_config_new();

    if (config == NULL ||
        lindera_trainer_config_set_seed(config, UTF8(LINDERA_TEST_TRAINING "/seed.csv"), NULL) != LINDERA_STATUS_OK ||
        lindera_trainer_config_set_corpus(config, UTF8(LINDERA_TEST_TRAINING "/corpus.txt"), NULL) !=
            LINDERA_STATUS_OK ||
        lindera_trainer_config_set_char_def(config, UTF8(LINDERA_TEST_TRAINING "/char.def"), NULL) !=
            LINDERA_STATUS_OK ||
        lindera_trainer_config_set_unk_def(config, UTF8(LINDERA_TEST_TRAINING "/unk.def"), NULL) != LINDERA_STATUS_OK ||
        lindera_trainer_config_set_feature_def(config, UTF8(LINDERA_TEST_TRAINING "/feature.def"), NULL) !=
            LINDERA_STATUS_OK ||
        lindera_trainer_config_set_rewrite_def(config, UTF8(LINDERA_TEST_TRAINING "/rewrite.def"), NULL) !=
            LINDERA_STATUS_OK ||
        lindera_trainer_config_set_output(config, model, model_len, NULL) != LINDERA_STATUS_OK ||
        lindera_trainer_config_set_max_threads(config, 1, NULL) != LINDERA_STATUS_OK) {
        lindera_trainer_config_free(config);
        return NULL;
    }
    return config;
}

static int test_settings(void) {
    LinderaTrainerConfig *config = lindera_trainer_config_new();
    LinderaError *error = NULL;

    CHECK(config != NULL);
    /* Every value in its range is taken. */
    CHECK(lindera_trainer_config_set_lambda(config, 0.25, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_trainer_config_set_max_iter(config, 7, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_trainer_config_set_max_threads(config, 0, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_trainer_config_set_elastic_net_l1_ratio(config, 1.0, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_trainer_config_set_eta(config, 0.0, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_trainer_config_set_regularization(config, UTF8("ElasticNet"), &error) == LINDERA_STATUS_OK);
    CHECK(error == NULL);

    /* A value outside its range is refused, with the range in the message. */
    CHECK(lindera_trainer_config_set_lambda(config, -0.5, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "lambda must be a finite number >= 0, got -0.5"));
    error = NULL;
    CHECK(lindera_trainer_config_set_max_iter(config, 0, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "max_iter must be an integer between 1 and 18446744073709551615, got 0"));
    error = NULL;
    CHECK(lindera_trainer_config_set_elastic_net_l1_ratio(config, 1.5, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "elastic_net_l1_ratio must be a number between 0 and 1, got 1.5"));
    error = NULL;
    CHECK(lindera_trainer_config_set_eta(config, -1.0, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "eta must be a finite number >= 0, got -1"));
    error = NULL;
    CHECK(lindera_trainer_config_set_regularization(config, UTF8("l3"), &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "regularization must be 'l1', 'l2' or 'elasticnet', got 'l3'"));
    error = NULL;
    lindera_trainer_config_free(config);

    /* NULL is no settings. */
    CHECK(lindera_trainer_config_set_lambda(NULL, 1.0, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "config is null"));
    error = NULL;
    CHECK(lindera_trainer_config_set_seed(NULL, UTF8("seed.csv"), &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "config is null"));
    error = NULL;
    CHECK(lindera_trainer_train(NULL, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "config is null"));
    lindera_trainer_config_free(NULL);
    return 0;
}

static int test_train_export_build(void) {
    static const char *const EXPECTED[] = {"これ", "は", "外国", "人", "参政", "権", "です", "。"};
    LinderaTrainerConfig *config;
    LinderaMetadata *metadata = NULL;
    LinderaDictionary *dictionary = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;

    /* The model goes into a directory that the training makes. */
    config = settings(UTF8(LINDERA_TEST_OUTPUT "/models/model.dat"));
    CHECK(config != NULL);
    status = lindera_trainer_train(config, &error);
    lindera_trainer_config_free(config);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_trainer_train", status, error);
        return 1;
    }

    /* The source files of a dictionary, with a metadata.json. */
    status = lindera_trainer_export(UTF8(LINDERA_TEST_OUTPUT "/models/model.dat"), UTF8(LINDERA_TEST_OUTPUT "/source"),
                                    UTF8(LINDERA_TEST_TRAINING "/metadata.json"), &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_trainer_export", status, error);
        return 1;
    }
    /* And without one. */
    status = lindera_trainer_export(UTF8(LINDERA_TEST_OUTPUT "/models/model.dat"),
                                    UTF8(LINDERA_TEST_OUTPUT "/source-without-metadata"), NULL, 0, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_trainer_export", status, error);
        return 1;
    }

    /* The files build into a dictionary, which tokenizes the corpus. */
    status = lindera_metadata_from_json_file(UTF8(LINDERA_TEST_OUTPUT "/source/metadata.json"), &metadata, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_metadata_from_json_file", status, error);
        return 1;
    }
    status = lindera_dictionary_build(UTF8(LINDERA_TEST_OUTPUT "/source"), UTF8(LINDERA_TEST_OUTPUT "/dictionary"),
                                      metadata, NULL, 0, &error);
    lindera_metadata_free(metadata);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_dictionary_build", status, error);
        return 1;
    }
    status = lindera_dictionary_load(UTF8(LINDERA_TEST_OUTPUT "/dictionary"), &dictionary, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_dictionary_load", status, error);
        return 1;
    }
    status = lindera_tokenizer_new(dictionary, NULL, NULL, NULL, 0, &tokenizer, &error);
    lindera_dictionary_free(dictionary);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_tokenizer_new", status, error);
        return 1;
    }
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("これは外国人参政権です。"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(surfaces_are(tokens, EXPECTED, 8));
    CHECK(str_is(tokens.tokens[2].details[0], "名詞"));
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    return 0;
}

static int test_failures(void) {
    LinderaTrainerConfig *config = lindera_trainer_config_new();
    LinderaError *error = NULL;

    /* No file is set. */
    CHECK(lindera_trainer_train(config, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "seed is not set"));
    error = NULL;
    lindera_trainer_config_free(config);

    /* A corpus that is not there. */
    config = settings(UTF8(LINDERA_TEST_OUTPUT "/not-trained.dat"));
    CHECK(config != NULL);
    CHECK(lindera_trainer_config_set_corpus(config, UTF8("/no/such/corpus.txt"), &error) == LINDERA_STATUS_OK);
    CHECK(lindera_trainer_train(config, &error) == LINDERA_STATUS_IO);
    CHECK(failed_with(error, "corpus file does not exist: /no/such/corpus.txt"));
    error = NULL;
    /* The empty text takes a file out of the settings. */
    CHECK(lindera_trainer_config_set_corpus(config, NULL, 0, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_trainer_train(config, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(failed_with(error, "corpus is not set"));
    error = NULL;
    lindera_trainer_config_free(config);

    /* A model that is not there, and a file that is no model. */
    CHECK(lindera_trainer_export(UTF8("/no/such/model.dat"), UTF8(LINDERA_TEST_OUTPUT "/not-exported"), NULL, 0,
                                 &error) == LINDERA_STATUS_IO);
    CHECK(failed_with(error, "Model file does not exist: /no/such/model.dat"));
    error = NULL;
    CHECK(lindera_trainer_export(UTF8(LINDERA_TEST_TRAINING "/seed.csv"), UTF8(LINDERA_TEST_OUTPUT "/not-exported"),
                                 NULL, 0, &error) == LINDERA_STATUS_RUNTIME);
    lindera_error_free(error);
    return 0;
}

int main(void) {
    if (!lindera_has_feature(UTF8("train"))) {
        /* A library without the training has the functions, which say so.
         * (The tests are built with it: scripts/test_lindera_c.sh.) */
        LinderaTrainerConfig *config = lindera_trainer_config_new();
        LinderaStatus status = lindera_trainer_train(config, NULL);

        lindera_trainer_config_free(config);
        CHECK(status == LINDERA_STATUS_RUNTIME);
        return 0;
    }
    CHECK(test_settings() == 0);
    CHECK(test_train_export_build() == 0);
    CHECK(test_failures() == 0);
    return 0;
}

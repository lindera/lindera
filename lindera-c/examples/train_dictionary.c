/* Trains a model from an annotated corpus, exports the source files of a
 * dictionary from it, builds the dictionary, and tokenizes a text with it:
 * what `lindera dictionary train`, `export` and `build` do.
 *
 *     train_dictionary <training directory> <output directory> [<text>]
 *
 * <training directory> holds seed.csv, corpus.txt, char.def, unk.def,
 * feature.def, rewrite.def and metadata.json. The model (model.dat), the
 * source files (source/) and the dictionary (dictionary/) are written under
 * <output directory>. <text> is UTF-8.
 */

#include <stdio.h>
#include <string.h>

#include "lindera.h"

/* The longest path this program builds. */
#define PATH_SIZE 4096

/* Prints what failed with the message of the error, frees the error, and
 * returns the exit code of a failure. */
static int fail(const char *what, LinderaStatus status, LinderaError *error) {
    LinderaStr message = lindera_error_message(error);

    fprintf(stderr, "%s: %s: %.*s\n", what, lindera_status_name(status), (int)message.len,
            (const char *)message.ptr);
    lindera_error_free(error);
    return 1;
}

/* Writes `<dir>/<name>` to `path`, which has PATH_SIZE bytes, and returns
 * its length. A path that does not fit is the empty text, which the library
 * refuses where it needs a file. */
static size_t join(char *path, const char *dir, const char *name) {
    int length = snprintf(path, PATH_SIZE, "%s/%s", dir, name);

    if (length < 0 || length >= PATH_SIZE) {
        path[0] = '\0';
        return 0;
    }
    return (size_t)length;
}

/* Trains a model from the files of `training` and writes it to `model`. */
static LinderaStatus train(const char *training, const char *model, LinderaError **error) {
    LinderaTrainerConfig *config = lindera_trainer_config_new();
    LinderaStatus status = LINDERA_STATUS_OK;
    char path[PATH_SIZE];
    size_t len;

    /* The six files a training reads, and the one it writes. */
    len = join(path, training, "seed.csv");
    status = lindera_trainer_config_set_seed(config, (const uint8_t *)path, len, error);
    if (status == LINDERA_STATUS_OK) {
        len = join(path, training, "corpus.txt");
        status = lindera_trainer_config_set_corpus(config, (const uint8_t *)path, len, error);
    }
    if (status == LINDERA_STATUS_OK) {
        len = join(path, training, "char.def");
        status = lindera_trainer_config_set_char_def(config, (const uint8_t *)path, len, error);
    }
    if (status == LINDERA_STATUS_OK) {
        len = join(path, training, "unk.def");
        status = lindera_trainer_config_set_unk_def(config, (const uint8_t *)path, len, error);
    }
    if (status == LINDERA_STATUS_OK) {
        len = join(path, training, "feature.def");
        status = lindera_trainer_config_set_feature_def(config, (const uint8_t *)path, len, error);
    }
    if (status == LINDERA_STATUS_OK) {
        len = join(path, training, "rewrite.def");
        status = lindera_trainer_config_set_rewrite_def(config, (const uint8_t *)path, len, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_trainer_config_set_output(config, (const uint8_t *)model, strlen(model), error);
    }
    /* The other settings have defaults: L2 regularization with a coefficient
     * of 1.0, and at most 100 iterations, which is set here to show how. */
    if (status == LINDERA_STATUS_OK) {
        status = lindera_trainer_config_set_max_iter(config, 100, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_trainer_train(config, error);
    }
    lindera_trainer_config_free(config);
    return status;
}

int main(int argc, char **argv) {
    const char *text = argc > 3 ? argv[3] : "これは外国人参政権です。";
    const char *training;
    const char *output;
    char model[PATH_SIZE];
    char source[PATH_SIZE];
    char built[PATH_SIZE];
    char path[PATH_SIZE];
    size_t len;
    LinderaMetadata *metadata = NULL;
    LinderaDictionary *dictionary = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;
    size_t i;
    size_t j;

    if (argc < 3) {
        fprintf(stderr, "usage: train_dictionary <training directory> <output directory> [<text>]\n");
        return 2;
    }
    training = argv[1];
    output = argv[2];
    /* A library can be built without the training. */
    if (!lindera_has_feature((const uint8_t *)"train", 5)) {
        fprintf(stderr, "this library was built without the feature train\n");
        return 1;
    }
    join(model, output, "model.dat");
    join(source, output, "source");
    join(built, output, "dictionary");

    /* 1. Train the model. */
    status = train(training, model, &error);
    if (status != LINDERA_STATUS_OK) {
        return fail("training", status, error);
    }

    /* 2. Export the source files of a dictionary from the model, with the
     *    metadata.json of the training updated for them. */
    len = join(path, training, "metadata.json");
    status = lindera_trainer_export((const uint8_t *)model, strlen(model), (const uint8_t *)source,
                                    strlen(source), (const uint8_t *)path, len, &error);
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_trainer_export", status, error);
    }

    /* 3. Build the dictionary from the source files, with the metadata that
     *    was exported with them. */
    len = join(path, source, "metadata.json");
    status = lindera_metadata_from_json_file((const uint8_t *)path, len, &metadata, &error);
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_metadata_from_json_file", status, error);
    }
    status = lindera_dictionary_build((const uint8_t *)source, strlen(source), (const uint8_t *)built,
                                      strlen(built), metadata, NULL, 0, &error);
    lindera_metadata_free(metadata);
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_dictionary_build", status, error);
    }

    /* 4. Tokenize with the dictionary. */
    status = lindera_dictionary_load((const uint8_t *)built, strlen(built), &dictionary, &error);
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_dictionary_load", status, error);
    }
    status = lindera_tokenizer_new(dictionary, NULL, NULL, NULL, 0, &tokenizer, &error);
    lindera_dictionary_free(dictionary);
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_tokenizer_new", status, error);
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

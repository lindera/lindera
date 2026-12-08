/* Trains the chunker and the parser of a dependency model on training data
 * in the lattice format, into one model file, and parses a text with it:
 * what `lindera dependency train-chunker` and `train-parser` do, and the
 * token filter japanese_dependency.
 *
 *     train_dependency <training data> <dictionary> <output directory> [<text>]
 *
 * <training data> is in the lattice format, with the features of IPADIC
 * (resources/dependency/training/train.lattice). <dictionary> is the IPADIC
 * the text is tokenized with: a directory, or embedded://ipadic. The model
 * of the chunker (chunker.bin) and the model with both (model.bin) are
 * written under <output directory>. <text> is UTF-8.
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

/* Trains a chunker on `training` and writes it to `chunker`. */
static LinderaStatus train_chunker(const char *training, const char *chunker, LinderaError **error) {
    LinderaChunkerTrainerConfig *config = lindera_chunker_trainer_config_new();
    LinderaStatus status;

    status = lindera_chunker_trainer_config_set_input(config, (const uint8_t *)training, strlen(training), error);
    if (status == LINDERA_STATUS_OK) {
        status = lindera_chunker_trainer_config_set_output(config, (const uint8_t *)chunker, strlen(chunker), error);
    }
    /* The other settings have the defaults of the command: those of the
     * dictionary IPADIC, and at most 1000 iterations, which is set here to
     * show how. */
    if (status == LINDERA_STATUS_OK) {
        status = lindera_chunker_trainer_config_set_max_iterations(config, 1000, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_chunker_trainer_train(config, error);
    }
    lindera_chunker_trainer_config_free(config);
    return status;
}

/* Trains a parser on `training` and writes it, with the chunker of the
 * model file `chunker`, to `model`. */
static LinderaStatus train_parser(const char *training, const char *chunker, const char *model,
                                  LinderaError **error) {
    LinderaParserTrainerConfig *config = lindera_parser_trainer_config_new();
    LinderaStatus status;

    status = lindera_parser_trainer_config_set_input(config, (const uint8_t *)training, strlen(training), error);
    if (status == LINDERA_STATUS_OK) {
        status = lindera_parser_trainer_config_set_chunker(config, (const uint8_t *)chunker, strlen(chunker), error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_parser_trainer_config_set_output(config, (const uint8_t *)model, strlen(model), error);
    }
    /* Dual coordinate descent, as CaboCha trains, is the default; the
     * algorithm is set here to show how. */
    if (status == LINDERA_STATUS_OK) {
        status = lindera_parser_trainer_config_set_algorithm(config, (const uint8_t *)"dcd", 3, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_parser_trainer_train(config, error);
    }
    lindera_parser_trainer_config_free(config);
    return status;
}

int main(int argc, char **argv) {
    const char *text = argc > 4 ? argv[4] : "彼は本を読んだ。";
    const char *training;
    const char *dictionary;
    const char *output;
    char chunker[PATH_SIZE];
    char model[PATH_SIZE];
    char args[PATH_SIZE + 16];
    int args_len;
    LinderaTokenizerBuilder *builder = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;
    size_t i;

    if (argc < 4) {
        fprintf(stderr, "usage: train_dependency <training data> <dictionary> <output directory> [<text>]\n");
        return 2;
    }
    training = argv[1];
    dictionary = argv[2];
    output = argv[3];
    /* A library can be built without the training. */
    if (!lindera_has_feature((const uint8_t *)"train", 5)) {
        fprintf(stderr, "this library was built without the feature train\n");
        return 1;
    }
    join(chunker, output, "chunker.bin");
    join(model, output, "model.bin");

    /* 1. Train the chunker, into a model file of its own. */
    status = train_chunker(training, chunker, &error);
    if (status != LINDERA_STATUS_OK) {
        return fail("training the chunker", status, error);
    }

    /* 2. Train the parser, into a model file with the chunker. */
    status = train_parser(training, chunker, model, &error);
    if (status != LINDERA_STATUS_OK) {
        return fail("training the parser", status, error);
    }

    /* 3. Tokenize with the token filter japanese_dependency and the model.
     *    (A path with a quote or a backslash would need escaping in JSON.) */
    args_len = snprintf(args, sizeof(args), "{\"model\":\"%s\"}", model);
    if (args_len < 0 || (size_t)args_len >= sizeof(args)) {
        fprintf(stderr, "the path of the model is too long\n");
        return 1;
    }
    status = lindera_tokenizer_builder_new(&builder, &error);
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_tokenizer_builder_new", status, error);
    }
    status = lindera_tokenizer_builder_set_dictionary(builder, (const uint8_t *)dictionary, strlen(dictionary),
                                                      &error);
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_append_token_filter(builder, (const uint8_t *)"japanese_dependency", 19,
                                                               (const uint8_t *)args, (size_t)args_len, &error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_build(builder, &tokenizer, &error);
    }
    lindera_tokenizer_builder_free(builder);
    if (status != LINDERA_STATUS_OK) {
        return fail("building the tokenizer", status, error);
    }
    status = lindera_tokenizer_tokenize(tokenizer, (const uint8_t *)text, strlen(text), &result, &tokens, &error);
    if (status != LINDERA_STATUS_OK) {
        lindera_tokenizer_free(tokenizer);
        return fail("lindera_tokenizer_tokenize", status, error);
    }
    /* Each token: its surface, the number of its bunsetsu, the number of
     * the bunsetsu that one depends on (- for the last), and its role. */
    for (i = 0; i < tokens.len; i++) {
        const LinderaToken *token = &tokens.tokens[i];
        const LinderaTokenDependency *dependency = token->dependency;

        printf("%.*s", (int)token->surface.len, (const char *)token->surface.ptr);
        if (dependency == NULL) {
            printf("\n");
        } else if (dependency->head == LINDERA_NO_HEAD) {
            printf("\t%u\t-\t%s\n", (unsigned)dependency->bunsetsu, lindera_bunsetsu_role_name(dependency->role));
        } else {
            printf("\t%u\t%u\t%s\n", (unsigned)dependency->bunsetsu, (unsigned)dependency->head,
                   lindera_bunsetsu_role_name(dependency->role));
        }
    }
    printf("EOS\n");

    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    return 0;
}

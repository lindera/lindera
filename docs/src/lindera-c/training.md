# Training

The functions of `lindera.h` that train a dictionary from an annotated corpus, as `lindera dictionary train` and `lindera dictionary export` do. A training goes in three steps:

1. `lindera_trainer_train` trains a model (a CRF) from a seed lexicon and a corpus, and writes it to a file.
2. `lindera_trainer_export` writes the source files of a dictionary from the model.
3. [`lindera_dictionary_build`](./dictionary_management.md#building-a-dictionary) builds the dictionary from the source files.

The rules the functions share (who frees an object, how an error is returned, how text is passed) are in [Lindera C](../lindera-c.md#the-rules-of-the-api). In the prototypes below, text is a pair of arguments, `const uint8_t *ptr, size_t len`: `len` bytes of UTF-8, with no NUL needed at the end. A path is text.

## The feature train

The training needs the feature `train`, which is in the default build of the library (see [Feature Flags](./installation.md#feature-flags)). A library that was built without it has the same functions: `lindera_trainer_train`, `lindera_trainer_export` and `lindera_trainer_config_set_regularization` fail with `LINDERA_STATUS_RUNTIME`, and `lindera_has_feature` tells a program which library it has (`"train"`).

## LinderaTrainerConfig

The settings of a training: the files it reads and writes, and how it regularizes and stops.

```c
LinderaTrainerConfig *lindera_trainer_config_new(void);
void lindera_trainer_config_free(LinderaTrainerConfig *config);
```

`lindera_trainer_config_new` makes settings with the default values, and no file. The caller frees them with `lindera_trainer_config_free`.

A training reads six files and writes one. Each has a function that sets its path, `lindera_trainer_config_set_<file>`, with the arguments of this one:

```c
LinderaStatus lindera_trainer_config_set_seed(LinderaTrainerConfig *config, const uint8_t *path,
                                              size_t path_len, LinderaError **error);
```

| File | What it is |
| --- | --- |
| `seed` | The seed lexicon: the words the dictionary starts from, as CSV |
| `corpus` | The training corpus: text annotated with its words and their features |
| `char_def` | The character definition (`char.def`) |
| `unk_def` | The unknown word definition (`unk.def`) |
| `feature_def` | The feature definition (`feature.def`): the templates of the features the model learns |
| `rewrite_def` | The rewrite rules (`rewrite.def`) |
| `output` | The model file the training writes. Its directory is made if it is not there |

The empty text (`NULL, 0`) takes a file out of the settings.

The other settings have defaults:

```c
LinderaStatus lindera_trainer_config_set_lambda(LinderaTrainerConfig *config, double lambda,
                                                LinderaError **error);
LinderaStatus lindera_trainer_config_set_max_iter(LinderaTrainerConfig *config, uint64_t max_iter,
                                                  LinderaError **error);
LinderaStatus lindera_trainer_config_set_max_threads(LinderaTrainerConfig *config,
                                                     size_t max_threads, LinderaError **error);
LinderaStatus lindera_trainer_config_set_regularization(LinderaTrainerConfig *config,
                                                        const uint8_t *name, size_t name_len,
                                                        LinderaError **error);
LinderaStatus lindera_trainer_config_set_elastic_net_l1_ratio(LinderaTrainerConfig *config,
                                                              double ratio, LinderaError **error);
LinderaStatus lindera_trainer_config_set_eta(LinderaTrainerConfig *config, double eta,
                                             LinderaError **error);
```

| Setting | Default | What it is |
| --- | --- | --- |
| `lambda` | 1.0 | The regularization coefficient: finite and 0 or more. 0 disables regularization for every type. With L2, MeCab's `-c C` is `1 / C`, so 1.0 is MeCab's `-c 1.0` |
| `max_iter` | 100 | The maximum number of iterations: 1 or more. Training stops earlier once the objective converges (see `eta`) |
| `max_threads` | 0 | The maximum number of threads. 0 is as many as the machine has CPUs |
| `regularization` | `l2` | The regularization type, by its name: `l1`, `l2` or `elasticnet`, in any case (`elastic_net` and `elastic-net` are Elastic Net too), as `lindera dictionary train --regularization` takes it |
| `elastic_net_l1_ratio` | 0.5 | The L1 ratio of Elastic Net regularization: between 0 and 1. 0 uses only L2, 1 uses only L1. Used only with `elasticnet` |
| `eta` | 5e-5 | The tolerance of the convergence test: finite and 0 or more. Training stops before `max_iter` once the relative change of the objective stays below it for 3 iterations in a row. 0 disables the test |

A value outside its range, and a name that is no regularization, fail with `LINDERA_STATUS_INVALID_ARGUMENT` when they are set, and change nothing. The message has the range (`lambda must be a finite number >= 0, got -0.5`).

To train with the default settings of Lindera 6 (L1 with a coefficient of 0.01, and no convergence test):

```c
lindera_trainer_config_set_regularization(config, (const uint8_t *)"l1", 2, &error);
lindera_trainer_config_set_lambda(config, 0.01, &error);
lindera_trainer_config_set_eta(config, 0.0, &error);
```

## Training a model

```c
LinderaStatus lindera_trainer_train(const LinderaTrainerConfig *config, LinderaError **error);
```

`lindera_trainer_train` trains a model from the files of the settings and writes it to their output file. The call returns when the training is over.

| What fails | Status |
| --- | --- |
| `config` is `NULL`, or one of the seven files is not set (`seed is not set`) | `LINDERA_STATUS_INVALID_ARGUMENT` |
| An input file does not exist (`corpus file does not exist: /path/to/corpus.txt`), or the model cannot be written | `LINDERA_STATUS_IO` |
| The files cannot be loaded, or the training fails | `LINDERA_STATUS_RUNTIME` |

The files are checked before the training starts, so a file that is missing fails at once.

The training writes its progress to the standard output (`Training with 3 examples...`, `Model saved to /tmp/model.dat`) and a line for each iteration to the standard error, as the training functions of the other bindings do.

## Exporting the source files of a dictionary

```c
LinderaStatus lindera_trainer_export(const uint8_t *model, size_t model_len,
                                     const uint8_t *output_dir, size_t output_dir_len,
                                     const uint8_t *metadata, size_t metadata_len,
                                     LinderaError **error);
```

`lindera_trainer_export` writes the source files of a dictionary from a model, into the directory `output_dir`: `lex.csv`, `matrix.def`, `unk.def`, `char.def`, `feature.def`, `rewrite.def`, `left-id.def` and `right-id.def`. `model` is the file `lindera_trainer_train` wrote.

`metadata` is the path of a `metadata.json`, or the empty text (`NULL, 0`) for none. With one, the function updates it with the values of the model (`default_word_cost`, and a section `model_info` that records what the model was trained with) and writes it with the other files, so that the directory builds into a dictionary as it is.

The call fails with `LINDERA_STATUS_IO` when the model or the metadata does not exist (`Model file does not exist: /path/to/model.dat`), and with `LINDERA_STATUS_RUNTIME` when the file is no model or the files cannot be written. It lists the files it wrote on the standard output.

## From a corpus to a tokenizer

The program below is `lindera-c/examples/train_dictionary.c`. It trains a model, exports the source files of a dictionary, builds the dictionary, and tokenizes a text with it:

```c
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
```

Compile it against an installed library (see [Installation](./installation.md)) and run it with the directory of the training files and a directory to write to. The repository has the files of a small training, for its tests:

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o train_dictionary lindera-c/examples/train_dictionary.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./train_dictionary resources/training /tmp/lindera-example-training
```

The training writes its progress first, in lines that vary with the machine. The output ends with the files that were written and the tokens:

```text
Model saved to /tmp/lindera-example-training/model.dat
Updated metadata.json with trained model values
Dictionary files exported to: /tmp/lindera-example-training/source
Files created:
  - /tmp/lindera-example-training/source/lex.csv
  - /tmp/lindera-example-training/source/matrix.def
  - /tmp/lindera-example-training/source/unk.def
  - /tmp/lindera-example-training/source/char.def
  - /tmp/lindera-example-training/source/feature.def
  - /tmp/lindera-example-training/source/rewrite.def
  - /tmp/lindera-example-training/source/left-id.def
  - /tmp/lindera-example-training/source/right-id.def
  - /tmp/lindera-example-training/source/metadata.json
これ    名詞,代名詞,一般,*,*,*,これ,コレ,コレ
は    助詞,係助詞,*,*,*,*,は,ハ,ワ
外国    名詞,一般,*,*,*,*,外国,ガイコク,ガイコク
人    名詞,接尾,一般,*,*,*,人,ジン,ジン
参政    名詞,サ変接続,*,*,*,*,参政,サンセイ,サンセイ
権    名詞,接尾,一般,*,*,*,権,ケン,ケン
です    助動詞,*,*,*,特殊・デス,基本形,です,デス,デス
。    記号,句点,*,*,*,*,。,。,。
EOS
```

## Training a dependency model

The functions that train the chunker and the parser of a [dependency model](../lindera-dependency/model_file.md), as `lindera dependency train-chunker` and `train-parser` do. They call the same steps as the command, so the same training data and settings give the same model file. The training data is a file in the lattice format, which [`lindera dependency convert`](../lindera-dependency/training_data.md) makes from a corpus. A training goes in two steps:

1. `lindera_chunker_trainer_train` trains a chunker and writes a model file with the chunker alone.
2. `lindera_parser_trainer_train` trains a parser and adds it to the model file of the chunker, or writes a model file with the parser alone when no chunker is set.

The token filter `japanese_dependency` needs both. The trainings need the feature `train`: in a library without it, the two trainings and the setters of the columns and of the feature groups fail with `LINDERA_STATUS_RUNTIME`.

### LinderaChunkerTrainerConfig

The settings of the training of a chunker. `lindera_chunker_trainer_config_new` makes them with the defaults of `train-chunker`, and the caller frees them with `lindera_chunker_trainer_config_free`.

```c
LinderaChunkerTrainerConfig *lindera_chunker_trainer_config_new(void);
void lindera_chunker_trainer_config_free(LinderaChunkerTrainerConfig *config);

LinderaStatus lindera_chunker_trainer_config_set_input(LinderaChunkerTrainerConfig *config,
                                                       const uint8_t *path, size_t path_len,
                                                       LinderaError **error);
LinderaStatus lindera_chunker_trainer_config_set_output(LinderaChunkerTrainerConfig *config,
                                                        const uint8_t *path, size_t path_len,
                                                        LinderaError **error);
LinderaStatus lindera_chunker_trainer_config_set_template(LinderaChunkerTrainerConfig *config,
                                                          const uint8_t *path, size_t path_len,
                                                          LinderaError **error);
LinderaStatus lindera_chunker_trainer_config_set_dictionary(LinderaChunkerTrainerConfig *config,
                                                            const uint8_t *name, size_t name_len,
                                                            LinderaError **error);
LinderaStatus lindera_chunker_trainer_config_set_columns(LinderaChunkerTrainerConfig *config,
                                                         const uint8_t *columns,
                                                         size_t columns_len, LinderaError **error);
LinderaStatus lindera_chunker_trainer_config_set_regularization(LinderaChunkerTrainerConfig *config,
                                                                const uint8_t *name,
                                                                size_t name_len,
                                                                LinderaError **error);
LinderaStatus lindera_chunker_trainer_config_set_lambda(LinderaChunkerTrainerConfig *config,
                                                        double lambda, LinderaError **error);
LinderaStatus lindera_chunker_trainer_config_reset_lambda(LinderaChunkerTrainerConfig *config,
                                                          LinderaError **error);
LinderaStatus lindera_chunker_trainer_config_set_max_iterations(LinderaChunkerTrainerConfig *config,
                                                                uint64_t max_iterations,
                                                                LinderaError **error);
LinderaStatus lindera_chunker_trainer_config_set_eta(LinderaChunkerTrainerConfig *config, double eta,
                                                     LinderaError **error);
LinderaStatus lindera_chunker_trainer_config_set_threads(LinderaChunkerTrainerConfig *config,
                                                         size_t threads, LinderaError **error);
LinderaStatus lindera_chunker_trainer_config_set_sentences_only(LinderaChunkerTrainerConfig *config,
                                                                bool sentences_only,
                                                                LinderaError **error);
```

| Setting | Default | What it is |
| --- | --- | --- |
| `input` | None | The training data, in the lattice format, with the bunsetsu of every sentence |
| `output` | None | The model file the training writes |
| `template` | The one of the dictionary | A file with the template of the features, in the format of CRF++ |
| `dictionary` | `ipadic` | `ipadic`, `unidic`, `unidic-cwj` or `unidic-csj`, in lower case: the dictionary the model is for, whose schema and defaults the training takes |
| `columns` | Those of the dictionary | The columns the template reads, as `surface,pos,cform` |
| `regularization` | `l1` | `l1` or `l2`, in any case |
| `lambda` | 0.5, and 0.25 with the three UniDic dictionaries | The regularization coefficient: finite and 0 or more |
| `max_iterations` | 1000 | The largest number of iterations: 1 or more |
| `eta` | 0.00005 | The tolerance of the convergence test: finite and 0 or more. 0 turns the test off |
| `threads` | 0 | The number of threads. 0 is as many as the machine has CPUs. The model does not depend on it |
| `sentences_only` | `false` | Train on the sentences alone, without the texts made from them |

### LinderaParserTrainerConfig

The settings of the training of a parser. `lindera_parser_trainer_config_new` makes them with the defaults of `train-parser`, and the caller frees them with `lindera_parser_trainer_config_free`.

```c
LinderaParserTrainerConfig *lindera_parser_trainer_config_new(void);
void lindera_parser_trainer_config_free(LinderaParserTrainerConfig *config);

LinderaStatus lindera_parser_trainer_config_set_input(LinderaParserTrainerConfig *config,
                                                      const uint8_t *path, size_t path_len,
                                                      LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_output(LinderaParserTrainerConfig *config,
                                                       const uint8_t *path, size_t path_len,
                                                       LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_chunker(LinderaParserTrainerConfig *config,
                                                        const uint8_t *path, size_t path_len,
                                                        LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_dictionary(LinderaParserTrainerConfig *config,
                                                           const uint8_t *name, size_t name_len,
                                                           LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_features(LinderaParserTrainerConfig *config,
                                                         const uint8_t *features,
                                                         size_t features_len, LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_algorithm(LinderaParserTrainerConfig *config,
                                                          const uint8_t *name, size_t name_len,
                                                          LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_cost(LinderaParserTrainerConfig *config, double cost,
                                                     LinderaError **error);
LinderaStatus lindera_parser_trainer_config_reset_cost(LinderaParserTrainerConfig *config,
                                                       LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_iterations(LinderaParserTrainerConfig *config,
                                                           uint32_t iterations, LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_averaged(LinderaParserTrainerConfig *config,
                                                         bool averaged, LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_pairs(LinderaParserTrainerConfig *config,
                                                      const uint8_t *name, size_t name_len,
                                                      LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_min_support(LinderaParserTrainerConfig *config,
                                                            uint32_t min_support, LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_bits(LinderaParserTrainerConfig *config, uint32_t bits,
                                                     LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_min_count(LinderaParserTrainerConfig *config,
                                                          uint32_t min_count, LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_pair_threshold(LinderaParserTrainerConfig *config,
                                                               double pair_threshold,
                                                               LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_quantization(LinderaParserTrainerConfig *config,
                                                             const uint8_t *name, size_t name_len,
                                                             LinderaError **error);
LinderaStatus lindera_parser_trainer_config_set_seed(LinderaParserTrainerConfig *config, uint64_t seed,
                                                     LinderaError **error);
```

| Setting | Default | What it is |
| --- | --- | --- |
| `input` | None | The training data, in the lattice format, with the head of every bunsetsu |
| `output` | None | The model file the training writes |
| `chunker` | None | The model file of a chunker for the same dictionary, which the model file written starts from |
| `dictionary` | `ipadic` | The dictionary the model is for, as for the chunker |
| `features` | Every group but `agree` | The groups of features, separated by commas: `distance`, `source`, `target`, `left`, `right`, `children`, `gap`, `after` and `agree` |
| `algorithm` | `dcd` | `dcd` (dual coordinate descent, as CaboCha trains) or `pa` (passive-aggressive, as J.DepP trains), in any case |
| `cost` | 0.0015 for `dcd`, 0.001 for `pa` | The most one training decision adds to the weights: finite and above 0 |
| `iterations` | 10 | For `pa`: the passes over the training decisions, 1 or more |
| `averaged` | `false` | For `pa`: average the weights after every decision |
| `pairs` | `hashed` | `hashed` (a table of a fixed size the pairs share) or `exact` (a weight for every pair), in any case |
| `min_support` | 1 | For `exact`: the training decisions a pair has to be in to get a weight |
| `bits` | 22 | For `hashed`: the table has 2^bits weights, 1 to 30 |
| `min_count` | 1 | The training decisions a feature has to be in to be used |
| `pair_threshold` | 0 | For `exact`: a pair whose weight is closer to 0 is left out; finite and 0 or more |
| `quantization` | `i8` | The weights in the file: `f32` as they are, `i16` or `i8` as whole numbers times a scale, in any case |
| `seed` | 1 | For `dcd`: the seed of the order of the decisions |

Each setting means what the option of the same name of the command means: see [Chunking](../lindera-dependency/chunking.md#training-a-model) and [Parsing](../lindera-dependency/parsing.md#training-a-model).

The empty text (`NULL, 0`) takes a file out of the settings, and gives back the default columns and feature groups. `lindera_chunker_trainer_config_reset_lambda` and `lindera_parser_trainer_config_reset_cost` give back the defaults that depend on the dictionary and on the algorithm. A value outside its range, and a name that is not taken, fail with `LINDERA_STATUS_INVALID_ARGUMENT` when they are set, and change nothing. The message names the setting (`bits must be an integer from 1 to 30, got 31`).

### The trainings

```c
LinderaStatus lindera_chunker_trainer_train(const LinderaChunkerTrainerConfig *config,
                                            LinderaError **error);
LinderaStatus lindera_parser_trainer_train(const LinderaParserTrainerConfig *config,
                                           LinderaError **error);
```

Each trains on the training data of its settings and writes their output file. The call returns when the training is over.

| What fails | Status |
| --- | --- |
| `config` is `NULL`, its input or output is not set (`output is not set`), the template cannot be parsed, or the model file of the chunker is for another dictionary or has no chunker | `LINDERA_STATUS_INVALID_ARGUMENT` |
| A file cannot be opened, read or written (`cannot open /path/to/train.lattice: No such file or directory (os error 2)`) | `LINDERA_STATUS_IO` |
| The training data cannot be trained on, and in a library without the feature `train` | `LINDERA_STATUS_RUNTIME` |

The trainings write the summary the command prints to the standard error, and the training of the chunker a line for each iteration of its optimizer too.

### From training data to the dependencies of a text

The program below is `lindera-c/examples/train_dependency.c`. It trains the chunker and the parser into one model file, and tokenizes a text with the token filter `japanese_dependency` and the model:

```c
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
```

On the training data of the tests of the bindings, `resources/dependency/training/train.lattice`, with `embedded://ipadic`, it prints the bunsetsu of each token, its head (`-` for the last bunsetsu) and its role:

```text
彼	0	2	head
は	0	2	function
本	1	2	head
を	1	2	function
読ん	2	-	head
だ	2	-	function
。	2	-	other
EOS
```

### What stays with the command line tool

Making training data from a corpus (`convert`), measuring a model (`evaluate`), the folds of a cross-validation (`split`), the training instances of the parser (`instances`) and the conversion of a model of CaboCha (`convert-cabocha`) are in the [command line tool](../lindera-dependency/command_line.md) only.

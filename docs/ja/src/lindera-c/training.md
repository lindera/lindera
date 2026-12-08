# 学習

`lindera.h` の、アノテーション付きコーパスから辞書を学習する関数です。`lindera dictionary train` と `lindera dictionary export` にあたります。学習は 3 つの手順で進みます。

1. `lindera_trainer_train` が、シード辞書とコーパスからモデル（CRF）を学習し、ファイルに書き出します。
2. `lindera_trainer_export` が、モデルから辞書のソースファイルを書き出します。
3. [`lindera_dictionary_build`](./dictionary_management.md#辞書のビルド) が、ソースファイルから辞書をビルドします。

関数に共通する規則（オブジェクトを誰が解放するか、エラーをどう返すか、テキストをどう渡すか）は、[Lindera C](../lindera-c.md#api-の規則) にあります。以下のプロトタイプでは、テキストは `const uint8_t *ptr, size_t len` の 2 つの引数で渡します。`len` バイトの UTF-8 で、末尾の NUL は要りません。パスもテキストです。

## feature の train

学習には feature の `train` が要ります。この feature は、ライブラリのデフォルトのビルドに入っています（[Feature フラグ](./installation.md#feature-フラグ)を参照）。この feature なしでビルドしたライブラリも、同じ関数を持ちます。その場合、`lindera_trainer_train`、`lindera_trainer_export`、`lindera_trainer_config_set_regularization` は `LINDERA_STATUS_RUNTIME` で失敗します。プログラムは、`lindera_has_feature` でどちらのライブラリかを調べられます（`"train"`）。

## LinderaTrainerConfig

学習の設定です。読み書きするファイルと、正則化と停止の条件を持ちます。

```c
LinderaTrainerConfig *lindera_trainer_config_new(void);
void lindera_trainer_config_free(LinderaTrainerConfig *config);
```

`lindera_trainer_config_new` は、デフォルトの値で、ファイルを持たない設定を作ります。設定は、呼び出し側が `lindera_trainer_config_free` で解放します。

学習は 6 つのファイルを読み、1 つのファイルを書きます。それぞれに、パスを設定する関数 `lindera_trainer_config_set_<file>` があります。引数は、次の関数と同じです：

```c
LinderaStatus lindera_trainer_config_set_seed(LinderaTrainerConfig *config, const uint8_t *path,
                                              size_t path_len, LinderaError **error);
```

| ファイル | 内容 |
| --- | --- |
| `seed` | シード辞書。辞書の出発点になる語の CSV |
| `corpus` | 学習コーパス。語とその素性をアノテーションしたテキスト |
| `char_def` | 文字定義（`char.def`） |
| `unk_def` | 未知語定義（`unk.def`） |
| `feature_def` | 素性定義（`feature.def`）。モデルが学習する素性のテンプレート |
| `rewrite_def` | 書き換え規則（`rewrite.def`） |
| `output` | 学習が書き出すモデルファイル。ディレクトリは、無ければ作られる |

空のテキスト（`NULL, 0`）を渡すと、そのファイルが設定から外れます。

そのほかの設定には、デフォルトがあります：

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

| 設定 | デフォルト | 内容 |
| --- | --- | --- |
| `lambda` | 1.0 | 正則化係数。有限で 0 以上。0 は、どの種類でも正則化なし。L2 では MeCab の `-c C` が `1 / C` にあたるので、1.0 は MeCab の `-c 1.0` |
| `max_iter` | 100 | 最大の反復回数。1 以上。目的関数が収束すれば、それより前に止まる（`eta` を参照） |
| `max_threads` | 0 | 最大のスレッド数。0 は、マシンの CPU の数 |
| `regularization` | `l2` | 正則化の種類の名前。`l1`、`l2`、`elasticnet` のどれかで、大文字と小文字は区別しない（`elastic_net` と `elastic-net` も Elastic Net）。`lindera dictionary train --regularization` と同じ |
| `elastic_net_l1_ratio` | 0.5 | Elastic Net の正則化の L1 の比。0 から 1。0 は L2 だけ、1 は L1 だけ。`elasticnet` のときだけ使う |
| `eta` | 5e-5 | 収束判定の許容誤差。有限で 0 以上。目的関数の相対的な変化が 3 回続けてこれを下回ると、`max_iter` より前に止まる。0 は判定なし |

範囲の外の値と、正則化の種類でない名前は、設定するときに `LINDERA_STATUS_INVALID_ARGUMENT` で失敗し、設定は変わりません。メッセージに範囲が入ります（`lambda must be a finite number >= 0, got -0.5`）。

Lindera 6 のデフォルトの設定（係数 0.01 の L1、収束判定なし）で学習するには、次のようにします：

```c
lindera_trainer_config_set_regularization(config, (const uint8_t *)"l1", 2, &error);
lindera_trainer_config_set_lambda(config, 0.01, &error);
lindera_trainer_config_set_eta(config, 0.0, &error);
```

## モデルの学習

```c
LinderaStatus lindera_trainer_train(const LinderaTrainerConfig *config, LinderaError **error);
```

`lindera_trainer_train` は、設定のファイルからモデルを学習し、設定の出力ファイルに書き出します。呼び出しは、学習が終わると戻ります。

| 失敗する場合 | ステータス |
| --- | --- |
| `config` が `NULL`、または 7 つのファイルのどれかが設定されていない（`seed is not set`） | `LINDERA_STATUS_INVALID_ARGUMENT` |
| 入力ファイルが存在しない（`corpus file does not exist: /path/to/corpus.txt`）、またはモデルを書き出せない | `LINDERA_STATUS_IO` |
| ファイルを読み込めない、または学習が失敗する | `LINDERA_STATUS_RUNTIME` |

ファイルは学習を始める前に確かめるので、ファイルが無いときはすぐに失敗します。

学習は、ほかのバインディングの学習の関数と同じく、進み具合を標準出力に書き（`Training with 3 examples...`、`Model saved to /tmp/model.dat`）、反復ごとの 1 行を標準エラー出力に書きます。

## 辞書のソースファイルの書き出し

```c
LinderaStatus lindera_trainer_export(const uint8_t *model, size_t model_len,
                                     const uint8_t *output_dir, size_t output_dir_len,
                                     const uint8_t *metadata, size_t metadata_len,
                                     LinderaError **error);
```

`lindera_trainer_export` は、モデルから辞書のソースファイルを、ディレクトリ `output_dir` に書き出します。書き出すのは `lex.csv`、`matrix.def`、`unk.def`、`char.def`、`feature.def`、`rewrite.def`、`left-id.def`、`right-id.def` です。`model` は、`lindera_trainer_train` が書き出したファイルです。

`metadata` は `metadata.json` のパスです。空のテキスト（`NULL, 0`）は、メタデータなしです。メタデータを渡すと、関数はそれをモデルの値（`default_word_cost` と、モデルの学習の条件を記録する `model_info` の節）で更新し、ほかのファイルと一緒に書き出します。書き出したディレクトリは、そのまま辞書にビルドできます。

呼び出しは、モデルかメタデータが存在しないとき `LINDERA_STATUS_IO` で（`Model file does not exist: /path/to/model.dat`）、ファイルがモデルでないときと、ファイルを書き出せないとき `LINDERA_STATUS_RUNTIME` で失敗します。書き出したファイルの一覧は、標準出力に書かれます。

## コーパスからトークナイザーまで

次のプログラムは `lindera-c/examples/train_dictionary.c` です。モデルを学習し、辞書のソースファイルを書き出し、辞書をビルドして、その辞書でテキストをトークナイズします：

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

インストールしたライブラリ（[インストール](./installation.md)を参照）を使ってコンパイルし、学習用のファイルのディレクトリと、書き出す先のディレクトリを指定して実行します。リポジトリには、テスト用の小さな学習のファイルがあります：

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o train_dictionary lindera-c/examples/train_dictionary.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./train_dictionary resources/training /tmp/lindera-example-training
```

学習は、まず進み具合を書きます。その行は、マシンによって変わります。出力の最後は、書き出したファイルとトークンです：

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

## 係り受けのモデルの学習

[係り受けのモデル](../lindera-dependency/model_file.md)の区切りと解析器を、`lindera dependency train-chunker` と `train-parser` と同じように学習する関数です。コマンドと同じ手順を呼ぶので、同じ学習データと設定なら同じモデルファイルになります。学習データはラティス形式のファイルで、[`lindera dependency convert`](../lindera-dependency/training_data.md) がコーパスから作ります。学習は 2 段で進みます。

1. `lindera_chunker_trainer_train` が区切りを学習し、区切りだけのモデルファイルを書きます。
2. `lindera_parser_trainer_train` が解析器を学習し、区切りのモデルファイルに足します。区切りを設定しなければ、解析器だけのモデルファイルを書きます。

トークンフィルター `japanese_dependency` には両方が要ります。学習には feature の `train` が要ります。これの無いライブラリでは、2 つの学習と、列と素性の組の setter が `LINDERA_STATUS_RUNTIME` で失敗します。

### LinderaChunkerTrainerConfig

区切りの学習の設定です。`lindera_chunker_trainer_config_new` が `train-chunker` の既定の値で作り、呼び出し側が `lindera_chunker_trainer_config_free` で解放します。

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

| 設定 | 既定 | 意味 |
| --- | --- | --- |
| `input` | なし | 学習データ。ラティス形式で、各文の文節を持つ |
| `output` | なし | 学習が書くモデルファイル |
| `template` | 辞書のもの | 素性のテンプレートのファイル。CRF++ の形式 |
| `dictionary` | `ipadic` | `ipadic`・`unidic`・`unidic-cwj`・`unidic-csj` のどれかで、小文字。モデルが対象とする辞書で、学習はそのスキーマと既定の値を使う |
| `columns` | 辞書のもの | テンプレートが読む列。`surface,pos,cform` の形 |
| `regularization` | `l1` | `l1` か `l2`。大文字・小文字を問わない |
| `lambda` | 0.5、UniDic の 3 つは 0.25 | 正則化の係数。0 以上の有限の数 |
| `max_iterations` | 1000 | 反復の上限。1 以上 |
| `eta` | 0.00005 | 収束判定の許容値。0 以上の有限の数。0 で判定を止める |
| `threads` | 0 | スレッドの数。0 はマシンの CPU の数。モデルはこれに依らない |
| `sentences_only` | `false` | 文だけで学習し、文から作るテキストを足さない |

### LinderaParserTrainerConfig

解析器の学習の設定です。`lindera_parser_trainer_config_new` が `train-parser` の既定の値で作り、呼び出し側が `lindera_parser_trainer_config_free` で解放します。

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

| 設定 | 既定 | 意味 |
| --- | --- | --- |
| `input` | なし | 学習データ。ラティス形式で、各文節の係り先を持つ |
| `output` | なし | 学習が書くモデルファイル |
| `chunker` | なし | 同じ辞書の区切りのモデルファイル。書き出すモデルファイルはこれを元にする |
| `dictionary` | `ipadic` | モデルが対象とする辞書。区切りと同じ |
| `features` | `agree` を除くすべての組 | 素性の組。`distance`・`source`・`target`・`left`・`right`・`children`・`gap`・`after`・`agree` をコンマで区切る |
| `algorithm` | `dcd` | `dcd`（双対座標降下法。CaboCha の学習）か `pa`（passive-aggressive。J.DepP の学習）。大文字・小文字を問わない |
| `cost` | `dcd` は 0.0015、`pa` は 0.001 | 1 つの学習の判定が重みに足す量の上限。0 より大きい有限の数 |
| `iterations` | 10 | `pa` のとき、学習の判定を回る回数。1 以上 |
| `averaged` | `false` | `pa` のとき、判定ごとの重みを平均する |
| `pairs` | `hashed` | `hashed`（ペアが共有する決まった大きさの表）か `exact`（ペアごとに重み）。大文字・小文字を問わない |
| `min_support` | 1 | `exact` のとき、ペアが重みを持つのに現れるべき学習の判定の数 |
| `bits` | 22 | `hashed` のとき、表は 2^bits 個の重みを持つ。1〜30 |
| `min_count` | 1 | 素性を使うのに要る、その素性を含む学習の判定の数 |
| `pair_threshold` | 0 | `exact` のとき、重みがこれより 0 に近いペアを外す。0 以上の有限の数 |
| `quantization` | `i8` | ファイルの中の重み。`f32` はそのまま、`i16` と `i8` は整数と倍率。大文字・小文字を問わない |
| `seed` | 1 | `dcd` のとき、判定を回る順の種 |

各設定の意味は、コマンドの同じ名前のオプションと同じです。[区切り](../lindera-dependency/chunking.md#モデルを学習する)と[係り受けの解析](../lindera-dependency/parsing.md#モデルを学習する)を見てください。

空のテキスト（`NULL, 0`）は、ファイルを設定から外し、列と素性の組を既定に戻します。`lindera_chunker_trainer_config_reset_lambda` と `lindera_parser_trainer_config_reset_cost` は、辞書とアルゴリズムで決まる既定に戻します。範囲の外の値と受け付けない名前は、設定した時点で `LINDERA_STATUS_INVALID_ARGUMENT` で失敗し、何も変えません。メッセージは設定の名前を含みます（`bits must be an integer from 1 to 30, got 31`）。

### 区切りと解析器の学習

```c
LinderaStatus lindera_chunker_trainer_train(const LinderaChunkerTrainerConfig *config,
                                            LinderaError **error);
LinderaStatus lindera_parser_trainer_train(const LinderaParserTrainerConfig *config,
                                           LinderaError **error);
```

どちらも、設定の学習データで学習し、設定の出力のファイルを書きます。呼び出しは学習が終わってから戻ります。

| 失敗の原因 | 状態 |
| --- | --- |
| `config` が `NULL`、入力か出力が設定されていない（`output is not set`）、テンプレートを解析できない、区切りのモデルファイルが別の辞書のもの・区切りを持たない | `LINDERA_STATUS_INVALID_ARGUMENT` |
| ファイルを開けない・読めない・書けない（`cannot open /path/to/train.lattice: No such file or directory (os error 2)`） | `LINDERA_STATUS_IO` |
| 学習データで学習できない。feature の `train` の無いライブラリ | `LINDERA_STATUS_RUNTIME` |

学習は、コマンドが表示する要約を標準エラーに書きます。区切りの学習は、最適化の反復ごとの行も書きます。

### 学習データからテキストの係り受けまで

次のプログラムは `lindera-c/examples/train_dependency.c` です。区切りと解析器を 1 つのモデルファイルに学習し、トークンフィルター `japanese_dependency` とそのモデルでテキストをトークンに分けます。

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

バインディングのテストの学習データ `resources/dependency/training/train.lattice` と `embedded://ipadic` では、各トークンの文節、係り先（最後の文節は `-`）、役割を表示します。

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

### コマンドラインツールに残るもの

コーパスから学習データを作る `convert`、モデルを測る `evaluate`、交差検証のために分ける `split`、解析器の学習事例を書き出す `instances`、CaboCha のモデルを変換する `convert-cabocha` は、[コマンドラインツール](../lindera-dependency/command_line.md)だけにあります。

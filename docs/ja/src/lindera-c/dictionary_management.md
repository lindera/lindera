# 辞書管理

`lindera.h` の、辞書そのものを扱う関数と型です。辞書とユーザー辞書のビルド、メモリからの読み込み、辞書のメタデータ、スキーマを扱います。パスからの辞書の読み込みは、[トークナイザー API](./tokenizer_api.md#linderadictionary) にあります。関数に共通する規則（オブジェクトを誰が解放するか、エラーをどう返すか、テキストをどう渡すか）は、[Lindera C](../lindera-c.md#api-の規則) にあります。

以下のプロトタイプでは、テキストは `const uint8_t *ptr, size_t len` の 2 つの引数で渡します。`len` バイトの UTF-8 で、末尾の NUL は要りません。パスもテキストです。

## 辞書のビルド

```c
LinderaStatus lindera_dictionary_build(const uint8_t *input_dir, size_t input_dir_len,
                                       const uint8_t *output_dir, size_t output_dir_len,
                                       const LinderaMetadata *metadata,
                                       const uint8_t *context_id_freq, size_t context_id_freq_len,
                                       LinderaError **error);
```

`lindera_dictionary_build` は、`lindera dictionary build` と同じように、ソースファイルから辞書をビルドします。`input_dir` はソースファイル（CSV のレキシコン、`matrix.def`、`char.def`、`unk.def`）のディレクトリで、`output_dir` は辞書を書き出すディレクトリです。このディレクトリは、無ければ作られます。`metadata` は、ソースファイルの読み方を決めます。ふつうは、辞書の `metadata.json` から `lindera_metadata_from_json_file` で読み込みます。

`context_id_freq` は、文脈 ID の頻度表（辞書クレートの `context_id_freq.txt` など）のパスです。空のテキスト（`NULL, 0`）は、頻度表なしです。頻度表は、メタデータが `connection_id_mapping` を有効にしているときだけ読まれます。ko-dic と UniDic の `metadata.json` が、これを有効にしています。このときビルドは、連接コスト行列の文脈 ID を、参照される頻度の順に付け替えます。頻度には頻度表の件数を使い、頻度表が無ければエントリの件数を使います。付け替えで変わるのはトークナイズの速さで、結果は変わりません。

呼び出しは、`metadata` が `NULL` のとき `LINDERA_STATUS_INVALID_ARGUMENT` で、ソースのディレクトリか頻度表を読めないとき `LINDERA_STATUS_IO` で失敗します。メッセージは `Failed to build dictionary:` で始まります。

次のプログラムは `lindera-c/examples/build_dictionary.c` です。メタデータを読み、辞書をビルドして読み込み、その辞書でテキストをトークナイズします：

```c
/* Builds a dictionary from its source files, as `lindera dictionary build`
 * does, loads it, and tokenizes a text with it.
 *
 *     build_dictionary <source directory> <metadata.json> <output directory> [<text>]
 *
 * <source directory> holds the lexicons (CSV), matrix.def, char.def and
 * unk.def. <metadata.json> describes them. The dictionary is written to
 * <output directory>. <text> is UTF-8.
 */

#include <stdio.h>
#include <string.h>

#include "lindera.h"

/* Prints what failed with the message of the error, frees the error, and
 * returns the exit code of a failure. */
static int fail(const char *what, LinderaStatus status, LinderaError *error) {
    LinderaStr message = lindera_error_message(error);

    fprintf(stderr, "%s: %s: %.*s\n", what, lindera_status_name(status), (int)message.len,
            (const char *)message.ptr);
    lindera_error_free(error);
    return 1;
}

int main(int argc, char **argv) {
    const char *text = argc > 4 ? argv[4] : "東京都";
    const char *source;
    const char *output;
    LinderaMetadata *metadata = NULL;
    LinderaSchema *schema;
    LinderaDictionary *dictionary = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaStrs fields;
    LinderaStr name;
    LinderaError *error = NULL;
    LinderaStatus status;
    size_t i;
    size_t j;

    if (argc < 4) {
        fprintf(stderr, "usage: build_dictionary <source directory> <metadata.json> <output directory> [<text>]\n");
        return 2;
    }
    source = argv[1];
    output = argv[3];

    /* The metadata says how the source files are read: their encoding and
     * the fields of their rows. */
    status = lindera_metadata_from_json_file((const uint8_t *)argv[2], strlen(argv[2]), &metadata, &error);
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_metadata_from_json_file", status, error);
    }
    name = lindera_metadata_name(metadata);
    /* The schema is a copy, which this program frees. */
    schema = lindera_metadata_dictionary_schema(metadata);
    fields = lindera_schema_fields(schema);
    printf("%.*s:", (int)name.len, (const char *)name.ptr);
    for (i = 0; i < fields.len; i++) {
        printf(" %.*s", (int)fields.ptr[i].len, (const char *)fields.ptr[i].ptr);
    }
    printf("\n");
    lindera_schema_free(schema);

    /* No histogram of the context IDs: the last two arguments before the
     * error are an empty text. */
    status = lindera_dictionary_build((const uint8_t *)source, strlen(source), (const uint8_t *)output,
                                      strlen(output), metadata, NULL, 0, &error);
    lindera_metadata_free(metadata);
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_dictionary_build", status, error);
    }

    /* The directory that was written is a dictionary like any other. */
    status = lindera_dictionary_load((const uint8_t *)output, strlen(output), &dictionary, &error);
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

インストールしたライブラリ（[インストール](./installation.md)を参照）を使ってコンパイルし、辞書のソースを指定して実行します。リポジトリには、テスト用の小さな辞書のソースがあります。エントリは `東京` の 1 つです：

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o build_dictionary lindera-c/examples/build_dictionary.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./build_dictionary resources/connection_id_mapping/source \
    resources/connection_id_mapping/metadata.json /tmp/lindera-example-dictionary
```

期待される出力：

```text
connection_id_mapping: surface left_context_id right_context_id cost part_of_speech part_of_speech_subcategory_1 part_of_speech_subcategory_2 part_of_speech_subcategory_3 conjugation_type conjugation_form base_form reading pronunciation
東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
都	名詞,一般,*,*,*,*,*,*,*
EOS
```

## ユーザー辞書のビルド

```c
LinderaStatus lindera_user_dictionary_build(const uint8_t *input_file, size_t input_file_len,
                                            const uint8_t *output_file, size_t output_file_len,
                                            const LinderaMetadata *metadata, LinderaError **error);
LinderaStatus lindera_user_dictionary_build_for(const uint8_t *input_file, size_t input_file_len,
                                                const uint8_t *output_file, size_t output_file_len,
                                                const LinderaDictionary *dictionary,
                                                LinderaError **error);
LinderaStatus lindera_user_dictionary_load(const uint8_t *uri, size_t uri_len,
                                           const LinderaMetadata *metadata,
                                           LinderaUserDictionary **out, LinderaError **error);
```

`lindera_user_dictionary_build` と `lindera_user_dictionary_build_for` は、CSV ファイル `input_file` からユーザー辞書をビルドし、`output_file` に書き出します。ユーザー辞書を読み込む関数は、ファイルの読み方を拡張子で決めるので、`output_file` は `.bin` で終わる名前にします。書き出す先のディレクトリは、無ければ作られます。

| 関数 | ビルドに使うもの | 行の文脈 ID |
| --- | --- | --- |
| `lindera_user_dictionary_build_for` | `dictionary` のメタデータ | CSV をビルドするときに、辞書の連接コスト行列と照合する。行列の外の行があると、呼び出しは `LINDERA_STATUS_PARSE` で失敗し、メッセージに行と表層形が入り（`line 2 (surface: '東京スカイツリー')`）、ファイルは書かれない |
| `lindera_user_dictionary_build` | `metadata`。`NULL` はデフォルトのメタデータ | ここでは照合しない。トークナイザーが、そのユーザー辞書で作られるときに照合し、行列の外のエントリを単語 ID で示す |

どちらも、CSV を読めないとき `LINDERA_STATUS_IO` で失敗します。メッセージは `Failed to build user dictionary:` で始まります。

`lindera_user_dictionary_load` は、ユーザー辞書（`.csv` か `.bin` のファイル）をメタデータで読み込みます。[`lindera_user_dictionary_load_for`](./tokenizer_api.md#linderauserdictionary) が辞書に対して読み込むのと対になる関数です。`lindera_user_dictionary_build` と同じく、CSV の文脈 ID は照合しません。読み込んだ辞書があるときは、名前が `_for` で終わる 2 つの関数を使います：

```c
LinderaDictionary *dictionary = NULL;
LinderaUserDictionary *user_dictionary = NULL;

lindera_dictionary_load(uri, uri_len, &dictionary, &error);
if (lindera_user_dictionary_build_for(csv, csv_len, bin, bin_len, dictionary, &error) ==
    LINDERA_STATUS_OK) {
    lindera_user_dictionary_load_for(bin, bin_len, dictionary, &user_dictionary, &error);
}
```

## メモリ上の辞書

この節の関数を使うには、7.5.0 より後のリリースが必要です。

```c
typedef struct LinderaFile {
    LinderaStr name;
    const uint8_t *content;
    size_t content_len;
} LinderaFile;

LinderaStatus lindera_dictionary_load_from_bytes(const LinderaFile *files, size_t files_len,
                                                 LinderaDictionary **out, LinderaError **error);
LinderaStatus lindera_user_dictionary_load_from_bytes(const uint8_t *csv, size_t csv_len,
                                                      const LinderaMetadata *metadata,
                                                      LinderaUserDictionary **out,
                                                      LinderaError **error);
LinderaStatus lindera_user_dictionary_load_from_bytes_for(const uint8_t *csv, size_t csv_len,
                                                          const LinderaDictionary *dictionary,
                                                          LinderaUserDictionary **out,
                                                          LinderaError **error);
LinderaStatus lindera_user_dictionary_load_bin_from_bytes(const uint8_t *bytes, size_t bytes_len,
                                                          LinderaUserDictionary **out,
                                                          LinderaError **error);
```

プログラムのバイナリ、アーカイブ、オブジェクトストレージの中など、辞書のファイルはあってもディレクトリがない場合があります。`lindera_dictionary_load_from_bytes` は、ファイルの中身をファイル名と組にして、`LinderaFile` の配列で受け取ります。

| フィールド | 内容 |
| --- | --- |
| `name` | ビルド済みの辞書のディレクトリにあるファイル名。ディレクトリの部分は付けない。`metadata.json`、`char_def.bin`、`matrix.mtx`、`dict.trie`、`dict.valsidx`、`dict.vals`、`dict.wordsidx`、`dict.words`、`unk.bin` のどれか。UTF-8 のテキスト |
| `content`、`content_len` | ファイルの中身。UTF-8 に限らず、どんなバイト列でもよい |

9 個のファイルの順番は問いません。`NOTICE.txt` などのほかのファイルは無視するので、ディレクトリのファイルをすべて渡しても構いません。

ライブラリは中身をコピーするので、プログラムは呼び出しが返ったらすぐに中身を解放できます。次のプログラムは `lindera-c/examples/load_from_bytes.c` です。辞書のファイルをメモリに読み、そこから辞書を読み込み、ファイルの中身を解放してから、テキストをトークナイズします：

```c
/* Loads a dictionary from the contents of its files, and tokenizes a text
 * with it.
 *
 *     load_from_bytes <dictionary directory> [<text>]
 *
 * The program reads the files of <dictionary directory>, a built dictionary,
 * into memory. A program that has them somewhere else, such as in its own
 * binary or in an archive, fills the same array. <text> is UTF-8.
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "lindera.h"

#define FILES_LEN 9

/* The files a dictionary is loaded from. */
static const char *const NAMES[FILES_LEN] = {
    "metadata.json", "char_def.bin",  "matrix.mtx", "dict.trie", "dict.valsidx",
    "dict.vals",     "dict.wordsidx", "dict.words", "unk.bin",
};

/* Prints what failed with the message of the error, frees the error, and
 * returns the exit code of a failure. */
static int fail(const char *what, LinderaStatus status, LinderaError *error) {
    LinderaStr message = lindera_error_message(error);

    fprintf(stderr, "%s: %s: %.*s\n", what, lindera_status_name(status), (int)message.len,
            (const char *)message.ptr);
    lindera_error_free(error);
    return 1;
}

/* Reads a file into a buffer the caller frees; NULL when it cannot. */
static uint8_t *read_file(const char *directory, const char *name, size_t *len) {
    char path[4096];
    FILE *file = NULL;
    uint8_t *content = NULL;
    long size = 0;

    if (snprintf(path, sizeof(path), "%s/%s", directory, name) >= (int)sizeof(path)) {
        return NULL;
    }
    file = fopen(path, "rb");
    if (file == NULL) {
        return NULL;
    }
    if (fseek(file, 0, SEEK_END) == 0 && (size = ftell(file)) > 0 && fseek(file, 0, SEEK_SET) == 0) {
        content = malloc((size_t)size);
    }
    if (content != NULL && fread(content, 1, (size_t)size, file) != (size_t)size) {
        free(content);
        content = NULL;
    }
    fclose(file);
    *len = (size_t)size;
    return content;
}

int main(int argc, char **argv) {
    const char *text = argc > 2 ? argv[2] : "東京都";
    uint8_t *contents[FILES_LEN] = {NULL};
    LinderaFile files[FILES_LEN];
    LinderaDictionary *dictionary = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;
    size_t i;
    size_t j;

    if (argc < 2) {
        fprintf(stderr, "usage: load_from_bytes <dictionary directory> [<text>]\n");
        return 2;
    }

    /* Each file is its name, without the directory, and its content. */
    for (i = 0; i < FILES_LEN; i++) {
        size_t len = 0;

        contents[i] = read_file(argv[1], NAMES[i], &len);
        if (contents[i] == NULL) {
            fprintf(stderr, "cannot read %s of %s\n", NAMES[i], argv[1]);
            return 1;
        }
        files[i].name.ptr = (const uint8_t *)NAMES[i];
        files[i].name.len = strlen(NAMES[i]);
        files[i].content = contents[i];
        files[i].content_len = len;
    }

    status = lindera_dictionary_load_from_bytes(files, FILES_LEN, &dictionary, &error);
    /* The library has a copy of the contents. */
    for (i = 0; i < FILES_LEN; i++) {
        free(contents[i]);
    }
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_dictionary_load_from_bytes", status, error);
    }

    /* The dictionary is one like any other. */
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

[辞書のビルド](#辞書のビルド) のプログラムが書き出した辞書を指定して実行します：

```bash
cc -o load_from_bytes lindera-c/examples/load_from_bytes.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./load_from_bytes /tmp/lindera-example-dictionary
```

期待される出力：

```text
東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
都	名詞,一般,*,*,*,*,*,*,*
EOS
```

ディレクトリがある場合は [`lindera_dictionary_load`](./tokenizer_api.md#linderadictionary) を使ってください。大きなファイルをメモリマップするので、使う部分だけが読み込まれます。バイト列から読み込んだ辞書は、全体がメモリに載ります。v7.5.0 の IPADIC の辞書では 47.5 MB です。呼び出しの間は、プログラムの分とライブラリの分の 2 つがメモリにあります。

ユーザー辞書は 1 つのファイルで、形式ごとに関数があります：

| 関数 | 読み込むもの | 行の文脈 ID |
| --- | --- | --- |
| `lindera_user_dictionary_load_from_bytes_for` | CSV ファイルの中身。`dictionary` のメタデータでビルドする | 辞書の連接コスト行列と照合する。エラーのメッセージに、行と表層形が入る |
| `lindera_user_dictionary_load_from_bytes` | CSV ファイルの中身。`metadata` でビルドする。`metadata` は `NULL` にできない | ここでは照合しない。トークナイザーが、そのユーザー辞書で作られるときに照合する |
| `lindera_user_dictionary_load_bin_from_bytes` | `lindera_user_dictionary_build` か `lindera_user_dictionary_build_for` が書き出した `.bin` ファイルの中身 | ここでは照合しない。トークナイザーが、そのユーザー辞書で作られるときに照合する |

ライブラリは、これらの中身も、必要な分をコピーします。

| 状態 | どんなとき |
| --- | --- |
| `LINDERA_STATUS_INVALID_ARGUMENT` | `out`、`metadata`、`dictionary` のどれかが `NULL` か、ファイルの名前が UTF-8 でない |
| `LINDERA_STATUS_DICTIONARY` | 辞書のファイルが足りない。メッセージに、その名前が入る |
| `LINDERA_STATUS_PARSE` | 辞書の[フォーマットバージョン](../lindera-dictionary/architecture.md#辞書フォーマットバージョン)が、ライブラリの読めるものと違う。または、中身を読めない（辞書のファイルが途中で切れている、ユーザー辞書の CSV でない、など）。辞書のファイルのときは、メッセージにその名前が入る |
| `LINDERA_STATUS_BUILD` | ユーザー辞書の CSV に、同じ表層形の行が 255 行を超えてある |

後の 3 つのメッセージは、`Failed to load dictionary from bytes:` か `Failed to load user dictionary from bytes:` で始まります。

## LinderaMetadata

辞書のメタデータです。辞書の `metadata.json` の内容にあたります。

```c
LinderaMetadata *lindera_metadata_new(void);
LinderaStatus lindera_metadata_from_json_file(const uint8_t *path, size_t path_len,
                                              LinderaMetadata **out, LinderaError **error);
LinderaMetadata *lindera_dictionary_metadata(const LinderaDictionary *dictionary);
void lindera_metadata_free(LinderaMetadata *metadata);
```

`lindera_metadata_new` は、デフォルトの値のメタデータを作ります。`lindera_metadata_from_json_file` は、辞書の `metadata.json` のような JSON ファイルからメタデータを読み込みます。ファイルを読めないときは `LINDERA_STATUS_IO` で、中身がメタデータの JSON でないときは `LINDERA_STATUS_PARSE` で失敗します。`lindera_dictionary_metadata` は、読み込んだ辞書のメタデータのコピーを返します（`NULL` には `NULL`）。どれも、呼び出し側が `lindera_metadata_free` で解放します。

それぞれの値に、読み出す関数 `lindera_metadata_<value>` と、設定する関数 `lindera_metadata_set_<value>` があります。設定する関数は `LinderaStatus` を返します。テキストの値は `LinderaStr` として読み出し、ポインターと長さで設定します。読み出した文字列は、その値を設定し直すか、メタデータを解放するまで有効です。

| 値 | 型 | デフォルト | 内容 |
| --- | --- | --- | --- |
| `name` | テキスト | `default` | 辞書の名前 |
| `encoding` | テキスト | `UTF-8` | ソースファイルの文字エンコーディング |
| `default_word_cost` | `int16_t` | -10000 | コストを持たない、ユーザー辞書の簡易形式のエントリのコスト |
| `default_left_context_id` | `uint16_t` | 1288 | ユーザー辞書の簡易形式のエントリの左文脈 ID |
| `default_right_context_id` | `uint16_t` | 1288 | ユーザー辞書の簡易形式のエントリの右文脈 ID |
| `default_field_value` | テキスト | `*` | ユーザー辞書の簡易形式のエントリに無いフィールドの値 |
| `flexible_csv` | `bool` | `false` | CSV ファイルの行ごとに列の数が違ってもよいか |
| `skip_invalid_cost_or_id` | `bool` | `false` | コストか文脈 ID が不正な行を、ビルドが失敗せずに読み飛ばすか |

```c
LinderaMetadata *metadata = lindera_metadata_new();
LinderaStr name;

lindera_metadata_set_name(metadata, (const uint8_t *)"my-dictionary", 13, &error);
lindera_metadata_set_default_word_cost(metadata, -5000, &error);
name = lindera_metadata_name(metadata); /* "my-dictionary", until it is set again */
lindera_metadata_free(metadata);
```

メタデータの 2 つのスキーマと、メタデータが同梱する左側空白ペナルティのルールは、次の関数で扱います：

```c
LinderaSchema *lindera_metadata_dictionary_schema(const LinderaMetadata *metadata);
LinderaStatus lindera_metadata_set_dictionary_schema(LinderaMetadata *metadata,
                                                     const LinderaSchema *schema,
                                                     LinderaError **error);
LinderaSchema *lindera_metadata_user_dictionary_schema(const LinderaMetadata *metadata);
LinderaStatus lindera_metadata_set_user_dictionary_schema(LinderaMetadata *metadata,
                                                          const LinderaSchema *schema,
                                                          LinderaError **error);
LinderaStr lindera_metadata_space_penalty_json(const LinderaMetadata *metadata);
```

`lindera_metadata_dictionary_schema` は、辞書のスキーマ（レキシコンの行のフィールド）のコピーを返します。`lindera_metadata_user_dictionary_schema` は、ユーザー辞書のスキーマ（簡易形式のエントリのフィールド。デフォルトは `surface`、`reading`、`pronunciation`）のコピーを返します。コピーは、呼び出し側が `lindera_schema_free` で解放します。スキーマを設定する 2 つの関数は、スキーマをコピーするので、呼び出し側は自分のスキーマを引き続き解放します。

`lindera_metadata_space_penalty_json` は、メタデータが同梱する左側空白ペナルティのルールを、JSON のテキスト（`{"rules":[{"pos":["JKS"],"cost":6000}]}`）で返します。[`lindera_tokenizer_builder_set_space_penalty`](./tokenizer_api.md#設定) に渡せる形です。メタデータを解放するまで有効です。ko-dic 以外のメタデータのように、ルールの無いメタデータには、文字列を返しません（`ptr` が `NULL`）。

ファイルから読み込んだメタデータは、ここでは設定できない設定も保持します。左側空白ペナルティのルール、`skip_whitespace`、`connection_id_mapping`、`skip_invalid_encoding`、ソースファイルの形式です。そのメタデータでビルドした辞書は、`lindera dictionary build` がビルドするのと同じ辞書になります。

## LinderaSchema

辞書のスキーマです。エントリのフィールドの名前を、CSV の列の順に持ちます。スキーマは、作った後は変わりません。

```c
LinderaStatus lindera_schema_new(const LinderaStr *fields, size_t fields_len, LinderaSchema **out,
                                 LinderaError **error);
LinderaSchema *lindera_schema_default(void);
void lindera_schema_free(LinderaSchema *schema);
```

`lindera_schema_new` は、`fields_len` 個の名前の配列からスキーマを作り、名前をコピーします。`fields[i]` は `LinderaStr`（ポインターと長さ）です。`lindera_schema_default` は、13 個のフィールドを持つデフォルトのスキーマを作ります。フィールドは `surface`、`left_context_id`、`right_context_id`、`cost`、`major_pos`、`pos_detail_1`、`pos_detail_2`、`pos_detail_3`、`conjugation_type`、`conjugation_form`、`base_form`、`reading`、`pronunciation` です。

スキーマの最初の 4 つのフィールドは、名前が何であっても、表層形、左文脈 ID、右文脈 ID、コストです。その後のフィールドは、辞書ごとのカスタムフィールドで、トークンが詳細情報として返すものです。

| 関数 | 戻り値 |
| --- | --- |
| `lindera_schema_field_count` | フィールドの数 |
| `lindera_schema_fields` | フィールドの名前。`LinderaStrs` で返る |
| `lindera_schema_custom_fields` | 最初の 4 つより後のフィールドの名前。`LinderaStrs` で返る |
| `lindera_schema_field_name` | 指定した位置のフィールドの名前。スキーマに無い位置には、文字列を返さない |
| `lindera_schema_field_index` | その名前のフィールドがあれば `true`。フィールドの位置を `*out_index` に書く |
| `lindera_schema_field_by_name` | その名前のフィールドの定義か、`NULL` |

`LinderaStrs` は、`ptr`（`const LinderaStr *`。`len` が 0 のときは `NULL`）と `len` を持ちます。文字列は、スキーマを解放するまで有効です。

```c
static const char *const NAMES[] = {"surface", "left_context_id", "right_context_id", "cost",
                                    "pos", "reading"};
LinderaStr fields[6];
LinderaSchema *schema = NULL;
LinderaStrs custom;
size_t index;
size_t i;

for (i = 0; i < 6; i++) {
    fields[i].ptr = (const uint8_t *)NAMES[i];
    fields[i].len = strlen(NAMES[i]);
}
if (lindera_schema_new(fields, 6, &schema, &error) == LINDERA_STATUS_OK) {
    custom = lindera_schema_custom_fields(schema); /* "pos", "reading" */
    if (lindera_schema_field_index(schema, (const uint8_t *)"reading", 7, &index)) {
        /* index is 5 */
    }
    lindera_schema_free(schema);
}
```

```c
LinderaStatus lindera_schema_validate_record(const LinderaSchema *schema, const LinderaStr *record,
                                             size_t record_len, LinderaError **error);
```

`lindera_schema_validate_record` は、1 つのエントリ（CSV の 1 行）の値を、スキーマと照合します。値の数がスキーマのフィールドの数より少ないとき（`CSV row has 2 fields but schema requires 5 fields`）と、スキーマのフィールドの値が空のとき（`Field reading is missing or empty`）に、`LINDERA_STATUS_VALIDATION` で失敗します。文脈 ID とコストは、空白だけの値も認めません。

## LinderaFieldDefinition と LinderaFieldType

スキーマの 1 つのフィールドの定義です。位置、名前、フィールドの種類、説明を持ちます。

```c
LinderaFieldDefinition *lindera_schema_field_by_name(const LinderaSchema *schema,
                                                     const uint8_t *name, size_t name_len);
LinderaStatus lindera_field_definition_new(size_t index, const uint8_t *name, size_t name_len,
                                           LinderaFieldType field_type,
                                           const uint8_t *description, size_t description_len,
                                           LinderaFieldDefinition **out, LinderaError **error);
void lindera_field_definition_free(LinderaFieldDefinition *field_definition);
```

`lindera_schema_field_by_name` は、スキーマのフィールドの定義を、説明なしで返します。`lindera_field_definition_new` は、値から定義を作ります。`description` が `NULL` なら説明の無い定義になり、定数のどれでもない `field_type` は `LINDERA_STATUS_INVALID_ARGUMENT` で失敗します。定義は、呼び出し側が `lindera_field_definition_free` で解放します。

| 関数 | 戻り値 |
| --- | --- |
| `lindera_field_definition_index` | スキーマの中でのフィールドの位置。0 から数える |
| `lindera_field_definition_name` | フィールドの名前 |
| `lindera_field_definition_field_type` | フィールドの種類。`LinderaFieldType` で返る |
| `lindera_field_definition_description` | 説明。無ければ文字列を返さない |
| `lindera_field_type_name` | `LinderaFieldType` の名前。静的なテキスト |

`LinderaFieldType` は `uint32_t` で、次のどれかの値を取ります。

| 定数 | 値 | 名前 | フィールド |
| --- | --- | --- | --- |
| `LINDERA_FIELD_TYPE_SURFACE` | 0 | `surface` | 1 番目。語の表層形 |
| `LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID` | 1 | `left_context_id` | 2 番目。左文脈 ID |
| `LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID` | 2 | `right_context_id` | 3 番目。右文脈 ID |
| `LINDERA_FIELD_TYPE_COST` | 3 | `cost` | 4 番目。語のコスト |
| `LINDERA_FIELD_TYPE_CUSTOM` | 4 | `custom` | 4 番目より後のすべてのフィールド |

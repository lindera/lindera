# テキスト処理パイプライン

トークナイザーは、トークナイズの前にテキストを、後にトークンを変えられます。文字フィルタはテキストに、トークンフィルタはトークンに働きます。C の API では、フィルタを `LinderaTokenizerBuilder` に追加します。フィルタは、追加した順に実行されます。

```text
Input Text
  --> Character Filters (preprocessing)
  --> Tokenization
  --> Token Filters (postprocessing)
  --> Output Tokens
```

> [!NOTE]
> このページではよく使われる一部のフィルタのみを例として紹介しています。**これが全リストではありません。**
> `lindera-analysis` が提供する全フィルタ（パラメータ・使用例を含む）の正式なカタログについては[フィルタ](../lindera-analysis/filters.md)を参照してください。

## フィルタの追加

```c
LinderaStatus lindera_tokenizer_builder_append_character_filter(LinderaTokenizerBuilder *builder,
                                                                const uint8_t *kind, size_t kind_len,
                                                                const uint8_t *args_json,
                                                                size_t args_json_len,
                                                                LinderaError **error);
LinderaStatus lindera_tokenizer_builder_append_token_filter(LinderaTokenizerBuilder *builder,
                                                            const uint8_t *kind, size_t kind_len,
                                                            const uint8_t *args_json,
                                                            size_t args_json_len,
                                                            LinderaError **error);
```

`kind` はフィルタの名前で、`args_json` はその引数を表す JSON のオブジェクトのテキストです。空のテキスト（`NULL, 0`）は、引数なしを表します。テキストは、API のほかの場所と同じく、ポインターと長さで渡します（[Lindera C](../lindera-c.md#api-の規則) を参照）。

```c
const char *kind = "unicode_normalize";
const char *args = "{\"kind\":\"nfkc\"}";

lindera_tokenizer_builder_append_character_filter(builder, (const uint8_t *)kind, strlen(kind),
                                                  (const uint8_t *)args, strlen(args), &error);
lindera_tokenizer_builder_append_token_filter(builder, (const uint8_t *)"lowercase", 9, NULL, 0,
                                              &error);
```

JSON のオブジェクトでない引数は、その場で `LINDERA_STATUS_INVALID_ARGUMENT` で失敗します。フィルタでない名前と、フィルタが処理できない引数は、`lindera_tokenizer_builder_build` がトークナイザーを作るときに失敗します。

[`lindera_tokenizer_new`](./tokenizer_api.md#辞書からのトークナイザー) で作ったトークナイザーにはフィルタがありません。フィルタ付きのトークナイザーは、ビルダーで作ります。

## フィルタをオブジェクトで渡す

フィルタのオブジェクト（`LinderaCharacterFilter` と `LinderaTokenFilter`）を先に作り、ビルダーに渡すこともできます。オブジェクトを渡す関数は、名前が別で、`_instance` で終わります：

```c
const char *nfkc = "{\"kind\":\"nfkc\"}";
const char *tags = "{\"tags\":[\"助詞,連体化\"]}";
LinderaCharacterFilter *normalize = NULL;
LinderaTokenFilter *stop_tags = NULL;

lindera_character_filter_new((const uint8_t *)"unicode_normalize", 17,
                             (const uint8_t *)nfkc, strlen(nfkc), &normalize, &error);
lindera_token_filter_new((const uint8_t *)"japanese_stop_tags", 18,
                         (const uint8_t *)tags, strlen(tags), &stop_tags, &error);

lindera_tokenizer_builder_append_character_filter_instance(builder, normalize, &error);
lindera_tokenizer_builder_append_token_filter_instance(builder, stop_tags, &error);

lindera_token_filter_free(stop_tags);
lindera_character_filter_free(normalize);
```

このフィルタがあるトークナイザーは、`㍿の本` を `株式会社` と `本` に分けます。ビルダーは、追加した後のオブジェクトを必要としないので、先に解放してもかまいません。

トークナイザーは、名前で指定したフィルタも、オブジェクトで渡したフィルタも、追加した順に適用します。1 つのビルダーで両方を使えます。1 つのオブジェクトを、複数のビルダーに渡すこともできます。

フィルタでない名前と、フィルタが処理できない引数（`unicode_normalize` に無い `kind` など）は、オブジェクトを作るときに失敗します。名前で指定したフィルタでは、`lindera_tokenizer_builder_build` がトークナイザーを作るときに失敗します。フィルタが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

オブジェクトは、トークナイザーなしで適用することもできます。[フィルタを単独で使う](#フィルタを単独で使う)に、両方を行い、呼び出しごとに状態を確かめるプログラムがあります。

## 文字フィルタ

文字フィルタはトークナイズ前に入力テキストを変換します。最後の列は、IPADIC で、フィルタがテキストをどう変えるかの例です。

| フィルタ | 引数 | 内容 | 例 |
| --- | --- | --- | --- |
| `unicode_normalize` | `{"kind":"nfkc"}` | Unicode の正規化形式（`nfc`、`nfkc`、`nfd`、`nfkd` のどれか）を適用する | `Ｌｉｎｄｅｒａ` が `Lindera` になる |
| `mapping` | `{"mapping":{"リンデラ":"Lindera"}}` | テーブルのキーにあたる文字列を、その値に置き換える | `リンデラは` が `Lindera` / `は` になる |
| `japanese_iteration_mark` | `{"normalize_kanji":true,"normalize_kana":true}` | 日本語の踊り字（繰り返し記号）を、繰り返す文字に置き換える | `時々` が `時時` になる |

## トークンフィルタ

トークンフィルタはトークナイズ後にトークンを変換または除去します。最後の列は、IPADIC で、フィルタがテキストのトークンをどう変えるかの例です。

| フィルタ | 引数 | 内容 | 例 |
| --- | --- | --- | --- |
| `lowercase` | なし | トークンの表層形を小文字に変換する | `Lindera` が `lindera` になる |
| `japanese_base_form` | なし | 辞書の詳細情報を使って、活用形を基本形（辞書形）に置き換える | `食べ` / `た` が `食べる` / `た` になる |
| `japanese_stop_tags` | `{"tags":["助詞,格助詞,一般","助詞,係助詞","助詞,連体化","助動詞"]}` | 品詞がタグのどれかに一致するトークンを除去する | `東京` / `は` / `晴れ` / `です` が `東京` / `晴れ` になる |
| `japanese_keep_tags` | `{"tags":["名詞,一般"]}` | 品詞がタグのどれかに一致するトークンだけを残す | `形態素` / `解析` / `を` / `行う` が `形態素` になる |
| `japanese_katakana_stem` | `{"min":3}` | `min` 文字より長いカタカナのトークンから、末尾の長音記号を除去する | `ライブラリー` が `ライブラリ` になる |

> [!NOTE]
> タグは 4 階層のカンマ区切りに正規化され（不足分は `*` で補完）、各トークンの品詞詳細 4 つ（辞書スキーマで `part_of_speech` という名前のフィールドから始まる 4 つ。スキーマにそのフィールドが無い場合は先頭の詳細から）と完全一致で比較されます。
> IPADIC の助詞トークンは必ず `助詞,係助詞` のようにサブカテゴリを持つため、`助詞` 単独では一致しません。
> 一方、助動詞はサブカテゴリを持たないため（`助動詞,*,*,*`）、`助動詞` 単独で一致します。

## パイプラインの完全な例

次のプログラムは、リポジトリの `lindera-c/examples/pipeline.c` です。2 つの文字フィルタと 3 つのトークンフィルタを、1 つのパイプラインに組み合わせています。`pipeline.c` という名前で保存します：

```c
/* Tokenizes a text through a pipeline: character filters change the text,
 * the tokenizer splits it, and token filters change or remove the tokens.
 *
 *     pipeline [<dictionary> [<text>]]
 *
 * <dictionary> is the path of a directory that holds a built dictionary, or
 * `embedded://<name>` for a dictionary the library was built with. The
 * default is `embedded://ipadic`. <text> is UTF-8. The filters are for a
 * dictionary with the parts of speech of IPADIC.
 */

#include <stdio.h>
#include <string.h>

#include "lindera.h"

/* A filter of the pipeline: its name, and its arguments as a JSON object,
 * or NULL when it takes none. */
typedef struct Filter {
    const char *kind;
    const char *args;
} Filter;

/* The character filters run on the text, in this order. */
static const Filter CHARACTER_FILTERS[] = {
    /* Full-width letters become half-width (NFKC). */
    {"unicode_normalize", "{\"kind\":\"nfkc\"}"},
    /* Iteration marks become the characters they repeat. */
    {"japanese_iteration_mark", "{\"normalize_kanji\":true,\"normalize_kana\":true}"},
};

/* The token filters run on the tokens, in this order. */
static const Filter TOKEN_FILTERS[] = {
    /* An inflected word becomes its base form. */
    {"japanese_base_form", NULL},
    /* Particles, auxiliary verbs and punctuation are removed. */
    {"japanese_stop_tags",
     "{\"tags\":[\"助詞,格助詞,一般\",\"助詞,係助詞\",\"助詞,連体化\",\"助動詞\",\"記号,句点\",\"記号,読点\"]}"},
    /* Letters become lower case. */
    {"lowercase", NULL},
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

int main(int argc, char **argv) {
    const char *dictionary = argc > 1 ? argv[1] : "embedded://ipadic";
    const char *text = argc > 2 ? argv[2] : "Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。";
    LinderaTokenizerBuilder *builder = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;
    size_t i;
    size_t j;

    status = lindera_tokenizer_builder_new(&builder, &error);
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_tokenizer_builder_new", status, error);
    }
    status = lindera_tokenizer_builder_set_dictionary(builder, (const uint8_t *)dictionary,
                                                      strlen(dictionary), &error);

    /* A filter is appended by its name, with its arguments as the text of a
     * JSON object. The empty text (NULL, 0) is no arguments. */
    for (i = 0; status == LINDERA_STATUS_OK && i < sizeof(CHARACTER_FILTERS) / sizeof(CHARACTER_FILTERS[0]); i++) {
        const Filter *filter = &CHARACTER_FILTERS[i];

        status = lindera_tokenizer_builder_append_character_filter(
            builder, (const uint8_t *)filter->kind, strlen(filter->kind), (const uint8_t *)filter->args,
            filter->args != NULL ? strlen(filter->args) : 0, &error);
    }
    for (i = 0; status == LINDERA_STATUS_OK && i < sizeof(TOKEN_FILTERS) / sizeof(TOKEN_FILTERS[0]); i++) {
        const Filter *filter = &TOKEN_FILTERS[i];

        status = lindera_tokenizer_builder_append_token_filter(
            builder, (const uint8_t *)filter->kind, strlen(filter->kind), (const uint8_t *)filter->args,
            filter->args != NULL ? strlen(filter->args) : 0, &error);
    }
    /* A name that is no filter, or arguments a filter cannot work with, fail
     * here, when the tokenizer is built. */
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_build(builder, &tokenizer, &error);
    }
    lindera_tokenizer_builder_free(builder);
    if (status != LINDERA_STATUS_OK) {
        return fail("building the tokenizer", status, error);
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

インストールしたライブラリ（[インストール](./installation.md)を参照）を使ってコンパイルし、辞書のパスを指定して実行します：

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o pipeline pipeline.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./pipeline /path/to/lindera-ipadic
```

期待される出力：

```text
lindera	名詞,固有名詞,組織,*,*,*,*,*,*
形態素	名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ
解析	名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ
行う	動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
ライブラリ	名詞,一般,*,*,*,*,ライブラリ,ライブラリ,ライブラリ
EOS
```

このパイプラインでは：

1. `unicode_normalize` が全角文字を半角に変換（NFKC 正規化）
2. `japanese_iteration_mark` が踊り字を展開
3. `japanese_base_form` が活用形のトークンを基本形に変換
4. `japanese_stop_tags` が助詞（格助詞・係助詞・連体化）・助動詞・句読点を除去
5. `lowercase` がアルファベットを小文字に正規化

## フィルタを単独で使う

フィルタは、[`LinderaCharacterFilter`](./tokenizer_api.md#linderacharacterfilter) と [`LinderaTokenFilter`](./tokenizer_api.md#linderatokenfilter) のオブジェクトとしても作れます。名前と引数はビルダーの関数と同じで、ビルダーを使わずに適用できます。次のプログラムは、リポジトリの `lindera-c/examples/filters.c` です。3 つのフィルタを順に適用し、続けて、同じ 3 つを持つトークナイザーでトークナイズします。`filters.c` という名前で保存します：

```c
/* Makes filters as objects, applies them one after the other, and appends the
 * same objects to a builder, whose tokenizer gives the same tokens.
 *
 *     filters [<dictionary> [<text>]]
 *
 * <dictionary> is the path of a directory that holds a built dictionary, or
 * `embedded://<name>` for a dictionary the library was built with. The
 * default is `embedded://ipadic`. <text> is UTF-8. The filters are for a
 * dictionary with the parts of speech of IPADIC.
 */

#include <stdio.h>
#include <string.h>

#include "lindera.h"

/* The filters, and the dictionary of the tokens they are applied to. */
typedef struct Filters {
    LinderaDictionary *dictionary;
    LinderaCharacterFilter *normalize;
    LinderaTokenFilter *base_form;
    LinderaTokenFilter *stop_tags;
} Filters;

/* Loads the dictionary and makes the filters. */
static LinderaStatus make_filters(const char *dictionary, Filters *filters, LinderaError **error) {
    static const char nfkc[] = "{\"kind\":\"nfkc\"}";
    static const char tags[] = "{\"tags\":[\"助詞,連体化\",\"助詞,格助詞,一般\",\"助動詞\",\"記号,句点\"]}";
    LinderaStatus status;

    status = lindera_dictionary_load((const uint8_t *)dictionary, strlen(dictionary),
                                     &filters->dictionary, error);
    /* A name that is no filter, or arguments a filter cannot work with, fail
     * here. */
    if (status == LINDERA_STATUS_OK) {
        status = lindera_character_filter_new((const uint8_t *)"unicode_normalize", 17,
                                              (const uint8_t *)nfkc, strlen(nfkc),
                                              &filters->normalize, error);
    }
    /* The empty text (NULL, 0) is no arguments. */
    if (status == LINDERA_STATUS_OK) {
        status = lindera_token_filter_new((const uint8_t *)"japanese_base_form", 18, NULL, 0,
                                          &filters->base_form, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_token_filter_new((const uint8_t *)"japanese_stop_tags", 18,
                                          (const uint8_t *)tags, strlen(tags), &filters->stop_tags,
                                          error);
    }
    return status;
}

/* Prints a token, where it is in the text, and what the text has there. */
static void print_token(const LinderaToken *token, const char *text, size_t start, size_t end) {
    printf("%.*s\t%lu-%lu\t%.*s\n", (int)token->surface.len, (const char *)token->surface.ptr,
           (unsigned long)start, (unsigned long)end, (int)(end - start), text + start);
}

/* Applies the filters without a builder: the character filter to the text,
 * and the token filters to the tokens of a tokenizer without filters. */
static LinderaStatus apply_alone(const Filters *filters, const char *text, LinderaError **error) {
    LinderaFilteredText *filtered = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *words = NULL;
    LinderaResult *base_forms = NULL;
    LinderaResult *kept = NULL;
    LinderaTokens tokens = {NULL, 0, {NULL, 0}};
    LinderaStatus status;
    size_t i;

    status = lindera_character_filter_apply(filters->normalize, (const uint8_t *)text, strlen(text),
                                            &filtered, error);
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_new(filters->dictionary, NULL, NULL, NULL, 0, &tokenizer, error);
    }
    if (status == LINDERA_STATUS_OK) {
        LinderaStr input = lindera_filtered_text_text(filtered);

        status = lindera_tokenizer_tokenize(tokenizer, input.ptr, input.len, &words, &tokens, error);
    }
    /* Each call gives a result of its own, in a variable of its own. */
    if (status == LINDERA_STATUS_OK) {
        status = lindera_token_filter_apply(filters->base_form, tokens.tokens, tokens.len,
                                            filters->dictionary, &base_forms, &tokens, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_token_filter_apply(filters->stop_tags, tokens.tokens, tokens.len,
                                            filters->dictionary, &kept, &tokens, error);
    }

    /* The offsets of the tokens are those of the filtered text. After the
     * token filters they are corrected to those of the text. */
    for (i = 0; status == LINDERA_STATUS_OK && i < tokens.len; i++) {
        const LinderaToken *token = &tokens.tokens[i];

        print_token(token, text, lindera_filtered_text_correct_start_offset(filtered, token->byte_start),
                    lindera_filtered_text_correct_end_offset(filtered, token->byte_end));
    }

    lindera_result_free(kept);
    lindera_result_free(base_forms);
    lindera_result_free(words);
    lindera_tokenizer_free(tokenizer);
    lindera_filtered_text_free(filtered);
    return status;
}

/* Tokenizes with a tokenizer that has the filters, which run in the order
 * they were appended. It corrects the offsets itself. */
static LinderaStatus apply_in_a_tokenizer(const Filters *filters, const char *text, LinderaError **error) {
    LinderaTokenizerBuilder *builder = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens = {NULL, 0, {NULL, 0}};
    LinderaStatus status;
    size_t i;

    status = lindera_tokenizer_builder_new(&builder, error);
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_set_dictionary_instance(builder, filters->dictionary, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_append_character_filter_instance(builder, filters->normalize,
                                                                            error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_append_token_filter_instance(builder, filters->base_form, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_append_token_filter_instance(builder, filters->stop_tags, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_build(builder, &tokenizer, error);
    }
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_tokenize(tokenizer, (const uint8_t *)text, strlen(text), &result,
                                            &tokens, error);
    }

    for (i = 0; status == LINDERA_STATUS_OK && i < tokens.len; i++) {
        const LinderaToken *token = &tokens.tokens[i];

        print_token(token, text, token->byte_start, token->byte_end);
    }

    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    lindera_tokenizer_builder_free(builder);
    return status;
}

int main(int argc, char **argv) {
    const char *dictionary = argc > 1 ? argv[1] : "embedded://ipadic";
    const char *text = argc > 2 ? argv[2] : "㍿リンデラの本を読んだ。";
    Filters filters = {NULL, NULL, NULL, NULL};
    LinderaError *error = NULL;
    LinderaStatus status;

    status = make_filters(dictionary, &filters, &error);
    if (status == LINDERA_STATUS_OK) {
        printf("The filters alone:\n");
        status = apply_alone(&filters, text, &error);
    }
    if (status == LINDERA_STATUS_OK) {
        printf("The filters in a tokenizer:\n");
        status = apply_in_a_tokenizer(&filters, text, &error);
    }

    /* Freeing NULL does nothing, so what was not made needs no check. */
    lindera_token_filter_free(filters.stop_tags);
    lindera_token_filter_free(filters.base_form);
    lindera_character_filter_free(filters.normalize);
    lindera_dictionary_free(filters.dictionary);
    if (status != LINDERA_STATUS_OK) {
        LinderaStr message = lindera_error_message(error);

        fprintf(stderr, "%s: %.*s\n", lindera_status_name(status), (int)message.len,
                (const char *)message.ptr);
        lindera_error_free(error);
        return 1;
    }
    return 0;
}
```

コンパイルし、辞書のパスを指定して実行します：

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o filters filters.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./filters /path/to/lindera-ipadic
```

期待される出力：

```text
The filters alone:
株式会社	0-3	㍿
リンデラ	3-15	リンデラ
本	18-21	本
読む	24-30	読ん
The filters in a tokenizer:
株式会社	0-3	㍿
リンデラ	3-15	リンデラ
本	18-21	本
読む	24-30	読ん
```

トークンの位置は、フィルタを適用したテキストでの位置です。`㍿` が `株式会社` に変わっているので、`lindera_filtered_text_correct_start_offset` と `lindera_filtered_text_correct_end_offset` で、フィルタを適用する前のテキストでの位置に直します。位置は、トークンフィルタを適用した後に直してください。文字フィルタが複数あるときは、最後に適用したものから順に直します。

`lindera_tokenizer_builder_append_character_filter_instance` と `lindera_tokenizer_builder_append_token_filter_instance` は、オブジェクトを、名前で指定するフィルタと並べてビルダーに追加します。トークナイザーは追加した順にフィルタを適用し、位置も直すので、同じトークンが得られます。

`lindera_token_filter_apply` は、呼び出すたびに新しい結果を作ります。結果は、持っているものをすべてコピーとして持つので、1 つ前の結果は、すぐに解放しても、このプログラムのように最後に解放してもかまいません。結果を受け取る変数は、呼び出しごとに分けてください。1 つ前の結果の変数に書き込むと、その結果を解放できなくなります。

1 つのフィルタは、何度でも、同時に複数のスレッドからも、複数のビルダーでも使えます。ビルダーとトークナイザーは、渡されたフィルタや辞書をその後は必要としないので、プログラムはいつでも解放できます。

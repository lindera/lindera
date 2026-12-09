# クイックスタート

このガイドでは、Lindera C を使用して C のプログラムからテキストをトークナイズする方法を紹介します。

## 基本的なトークナイズ

次のプログラムは、リポジトリの `lindera-c/examples/tokenize.c` です。ビルダーでトークナイザーを作り、テキストをトークナイズして、各トークンを詳細情報と一緒に表示します。`tokenize.c` という名前で保存します：

```c
/* Tokenizes a text and prints each token with its details, one per line, as
 * `lindera tokenize` does.
 *
 *     tokenize [<dictionary> [<text>]]
 *
 * <dictionary> is the path of a directory that holds a built dictionary, or
 * `embedded://<name>` for a dictionary the library was built with. The
 * default is `embedded://ipadic`. <text> is UTF-8.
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
    const char *dictionary = argc > 1 ? argv[1] : "embedded://ipadic";
    const char *text = argc > 2 ? argv[2] : "関西国際空港限定トートバッグ";
    LinderaTokenizerBuilder *builder = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;
    size_t i;
    size_t j;

    /* The header this program was compiled with and the library it runs
     * with must be of the same interface. */
    if (lindera_abi_version() != LINDERA_ABI_VERSION) {
        fprintf(stderr, "lindera.h is of the interface %u, and the library of %u\n",
                (unsigned)LINDERA_ABI_VERSION, (unsigned)lindera_abi_version());
        return 1;
    }

    /* A builder collects the settings; the tokenizer is built from them. */
    status = lindera_tokenizer_builder_new(&builder, &error);
    if (status != LINDERA_STATUS_OK) {
        return fail("lindera_tokenizer_builder_new", status, error);
    }
    status = lindera_tokenizer_builder_set_dictionary(builder, (const uint8_t *)dictionary,
                                                      strlen(dictionary), &error);
    if (status == LINDERA_STATUS_OK) {
        status = lindera_tokenizer_builder_build(builder, &tokenizer, &error);
    }
    lindera_tokenizer_builder_free(builder);
    if (status != LINDERA_STATUS_OK) {
        return fail("building the tokenizer", status, error);
    }

    /* The tokens are arrays that belong to the result: they are read
     * without another call, and freed with the result. */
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

インストールしたライブラリ（[インストール](./installation.md)を参照）に対してコンパイルし、辞書のパスを渡して実行します：

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o tokenize tokenize.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./tokenize /path/to/lindera-ipadic
```

> **注意:** ビルド済み辞書を [GitHub Releases](https://github.com/lindera/lindera/releases) からダウンロードし、展開したディレクトリのパスを指定してください。`--features embed-ipadic` でビルドしたライブラリなら辞書は要りません。そのとき、プログラムはデフォルトの `embedded://ipadic` を使います。

期待される出力：

```text
関西国際空港    名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定    名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ    名詞,一般,*,*,*,*,*,*,*
EOS
```

2 つ目の引数はテキストです：

```bash
LD_LIBRARY_PATH="$PWD/dist/lib" ./tokenize /path/to/lindera-ipadic 東京都に住む
```

```text
東京    名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー
都      名詞,接尾,地域,*,*,*,都,ト,ト
に      助詞,格助詞,一般,*,*,*,に,ニ,ニ
住む    動詞,自立,*,*,五段・マ行,基本形,住む,スム,スム
EOS
```

## プログラムがしていること

1. **インターフェースを確かめる。** `lindera_abi_version()` は、プログラムをコンパイルしたヘッダーの `LINDERA_ABI_VERSION` を返さなければなりません。
2. **トークナイザーを作る。** ビルダーが設定（ここでは辞書だけ）を集め、`lindera_tokenizer_builder_build` がトークナイザーを作ります。ビルダーはその後に解放します。トークナイザーはビルダーを必要としません。
3. **トークナイズする。** `lindera_tokenizer_tokenize` は結果を返し、`LinderaTokens` にトークンの配列を書き込みます。プログラムは、`tokens.len` 未満の `i` について `tokens.tokens[i]` を、ライブラリを呼び直さずに読みます。
4. **作ったものを解放する。** `lindera_result_free` がトークンと、トークンが指すすべての文字列を解放し、`lindera_tokenizer_free` がトークナイザーを解放します。

失敗しうる呼び出しは、どれも状態を返します。失敗したとき、プログラムはエラーのオブジェクトのメッセージを表示して、エラーを解放します。

## トークンのプロパティへのアクセス

トークンは構造体です。文字列は `LinderaStr`（ポインターと長さ。末尾に NUL は無い）なので、`%.*s` で表示します：

```c
const LinderaToken *token = &tokens.tokens[i];

printf("Surface: %.*s\n", (int)token->surface.len, (const char *)token->surface.ptr);
printf("Byte range: %zu..%zu\n", token->byte_start, token->byte_end);
printf("Position: %zu\n", token->position);
printf("Word ID: %u\n", (unsigned)token->word_id);
printf("Unknown: %s\n", (token->flags & LINDERA_TOKEN_FLAG_UNKNOWN) != 0 ? "yes" : "no");
printf("Details: %zu\n", token->details_len);
```

トークンとその文字列は、`lindera_result_free` まで有効です。文字列をそれより長く使うプログラムは、コピーします。

## フィルタ

文字フィルタとトークンフィルタは、ビルダーに追加します。引数は JSON のオブジェクトで渡します：

```c
static const char normalize[] = "unicode_normalize";
static const char nfkc[] = "{\"kind\":\"nfkc\"}";
static const char lowercase[] = "lowercase";

lindera_tokenizer_builder_append_character_filter(builder, (const uint8_t *)normalize,
                                                  strlen(normalize), (const uint8_t *)nfkc,
                                                  strlen(nfkc), &error);
lindera_tokenizer_builder_append_token_filter(builder, (const uint8_t *)lowercase,
                                              strlen(lowercase), NULL, 0, &error);
```

この 2 つを追加すると、`ＬＩＮＤＥＲＡ` は 1 つのトークン `lindera` になります。ビルダーの関数は[トークナイザー API](./tokenizer_api.md)を参照してください。

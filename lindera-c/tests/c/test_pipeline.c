/* The character filters and the token filters of the page of the
 * documentation on the text processing pipeline, one at a time and together,
 * with the texts and the tokens the page gives (IPADIC). */

#include "check.h"

/* Appends a character filter (`character` is not 0) or a token filter to a
 * builder, with its arguments as JSON, or NULL for none. Returns 0 when the
 * filter is taken. */
static int append(LinderaTokenizerBuilder *builder, int character, const char *kind, const char *args) {
    LinderaError *error = NULL;
    LinderaStatus status;
    size_t args_len = args != NULL ? strlen(args) : 0;

    if (character) {
        status = lindera_tokenizer_builder_append_character_filter(builder, (const uint8_t *)kind, strlen(kind),
                                                                   (const uint8_t *)args, args_len, &error);
    } else {
        status = lindera_tokenizer_builder_append_token_filter(builder, (const uint8_t *)kind, strlen(kind),
                                                               (const uint8_t *)args, args_len, &error);
    }
    if (status != LINDERA_STATUS_OK) {
        print_error(kind, status, error);
        return 1;
    }
    return 0;
}

/* Builds the tokenizer of a builder, which is freed, tokenizes a text, and
 * tells whether the surfaces of the tokens, joined with `/`, are the string
 * given. The surfaces are printed, so that a failure shows them. */
static int gives(LinderaTokenizerBuilder *builder, const char *text, const char *expected) {
    LinderaTokenizer *tokenizer = build_and_free(builder);
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    char joined[1024];
    size_t used = 0;
    size_t i;

    if (tokenizer == NULL) {
        return 0;
    }
    if (lindera_tokenizer_tokenize(tokenizer, (const uint8_t *)text, strlen(text), &result, &tokens, NULL) !=
        LINDERA_STATUS_OK) {
        lindera_tokenizer_free(tokenizer);
        return 0;
    }
    joined[0] = '\0';
    for (i = 0; i < tokens.len; i++) {
        LinderaStr surface = tokens.tokens[i].surface;

        if (used + surface.len + 2 > sizeof(joined)) {
            break;
        }
        if (i > 0) {
            joined[used++] = '/';
        }
        memcpy(joined + used, surface.ptr, surface.len);
        used += surface.len;
        joined[used] = '\0';
    }
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    printf("%s -> %s\n", text, joined);
    return strcmp(joined, expected) == 0;
}

static int test_character_filters(void) {
    LinderaTokenizerBuilder *builder;

    /* Without a filter, the full-width letters are a word of their own. */
    CHECK(gives(ipadic_builder(), "Ｌｉｎｄｅｒａ", "Ｌｉｎｄｅｒａ"));

    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(append(builder, 1, "unicode_normalize", "{\"kind\":\"nfkc\"}") == 0);
    CHECK(gives(builder, "Ｌｉｎｄｅｒａ", "Lindera"));

    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(append(builder, 1, "mapping", "{\"mapping\":{\"リンデラ\":\"Lindera\"}}") == 0);
    CHECK(gives(builder, "リンデラは", "Lindera/は"));

    CHECK(gives(ipadic_builder(), "時々", "時々"));
    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(append(builder, 1, "japanese_iteration_mark", "{\"normalize_kanji\":true,\"normalize_kana\":true}") == 0);
    CHECK(gives(builder, "時々", "時時"));
    return 0;
}

static int test_token_filters(void) {
    LinderaTokenizerBuilder *builder;

    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(append(builder, 0, "lowercase", NULL) == 0);
    CHECK(gives(builder, "Lindera", "lindera"));

    CHECK(gives(ipadic_builder(), "食べた", "食べ/た"));
    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(append(builder, 0, "japanese_base_form", NULL) == 0);
    CHECK(gives(builder, "食べた", "食べる/た"));

    CHECK(gives(ipadic_builder(), "東京は晴れです", "東京/は/晴れ/です"));
    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(append(builder, 0, "japanese_stop_tags",
                 "{\"tags\":[\"助詞,格助詞,一般\",\"助詞,係助詞\",\"助詞,連体化\",\"助動詞\"]}") == 0);
    CHECK(gives(builder, "東京は晴れです", "東京/晴れ"));

    CHECK(gives(ipadic_builder(), "形態素解析を行う", "形態素/解析/を/行う"));
    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(append(builder, 0, "japanese_keep_tags", "{\"tags\":[\"名詞,一般\"]}") == 0);
    CHECK(gives(builder, "形態素解析を行う", "形態素"));

    CHECK(gives(ipadic_builder(), "ライブラリー", "ライブラリー"));
    builder = ipadic_builder();
    CHECK(builder != NULL);
    CHECK(append(builder, 0, "japanese_katakana_stem", "{\"min\":3}") == 0);
    CHECK(gives(builder, "ライブラリー", "ライブラリ"));
    return 0;
}

/* The filters run in the order they were appended: the character filters on
 * the text, then the token filters on the tokens. */
static int test_whole_pipeline(void) {
    LinderaTokenizerBuilder *builder = ipadic_builder();

    CHECK(builder != NULL);
    CHECK(append(builder, 1, "unicode_normalize", "{\"kind\":\"nfkc\"}") == 0);
    CHECK(append(builder, 1, "japanese_iteration_mark", "{\"normalize_kanji\":true,\"normalize_kana\":true}") == 0);
    CHECK(append(builder, 0, "japanese_base_form", NULL) == 0);
    CHECK(append(builder, 0, "japanese_stop_tags",
                 "{\"tags\":[\"助詞,格助詞,一般\",\"助詞,係助詞\",\"助詞,連体化\",\"助動詞\",\"記号,句点\",\"記号,読点\"]}") ==
          0);
    CHECK(append(builder, 0, "lowercase", NULL) == 0);
    CHECK(gives(builder, "Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。", "lindera/形態素/解析/行う/ライブラリ"));
    return 0;
}

int main(void) {
    CHECK(test_character_filters() == 0);
    CHECK(test_token_filters() == 0);
    CHECK(test_whole_pipeline() == 0);
    return 0;
}

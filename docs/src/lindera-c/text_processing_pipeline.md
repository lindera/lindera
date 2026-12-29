# Text Processing Pipeline

A tokenizer can change the text before it tokenizes it, and the tokens after: character filters run on the text, and token filters on the tokens. In the C API a filter is appended to a `LinderaTokenizerBuilder`, and the filters run in the order they were appended.

```text
Input Text
  --> Character Filters (preprocessing)
  --> Tokenization
  --> Token Filters (postprocessing)
  --> Output Tokens
```

> [!NOTE]
> This page shows a few commonly used filters as examples -- it is **not** the complete list.
> See [Filters](../lindera-analysis/filters.md) for the full, authoritative catalogue of every
> character and token filter that `lindera-analysis` ships, including parameters and examples.

## Appending a filter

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

`kind` is the name of the filter, and `args_json` its arguments as the text of a JSON object. The empty text (`NULL, 0`) is no arguments. Text is a pointer and a length, as everywhere in the API (see [Lindera C](../lindera-c.md#the-rules-of-the-api)).

```c
const char *kind = "unicode_normalize";
const char *args = "{\"kind\":\"nfkc\"}";

lindera_tokenizer_builder_append_character_filter(builder, (const uint8_t *)kind, strlen(kind),
                                                  (const uint8_t *)args, strlen(args), &error);
lindera_tokenizer_builder_append_token_filter(builder, (const uint8_t *)"lowercase", 9, NULL, 0,
                                              &error);
```

Arguments that are no JSON object fail at once, with `LINDERA_STATUS_INVALID_ARGUMENT`. A name that is no filter, and arguments a filter cannot work with, fail when `lindera_tokenizer_builder_build` builds the tokenizer.

A tokenizer made with [`lindera_tokenizer_new`](./tokenizer_api.md#a-tokenizer-from-a-dictionary) has no filters; a builder makes one with filters.

## Filters as Objects

A filter can also be made first, as a `LinderaCharacterFilter` or a `LinderaTokenFilter`, and given to the builder. The functions for objects have names of their own, which end in `_instance`:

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

A tokenizer with these filters splits `㍿の本` into `株式会社` and `本`. The builder does not need the objects after they were appended, so they can be freed before it.

The tokenizer applies the filters in the order they were appended, whether they were given by name or as objects, and one builder takes both. One object can go into several builders.

A name that is no filter fails when the object is made, and so do arguments that the filter cannot work with, such as a `kind` that `unicode_normalize` does not have. For a filter given by name, they fail when `lindera_tokenizer_builder_build` builds the tokenizer. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0: see [Mistakes in a Configuration](../lindera-analysis/configuration.md#mistakes-in-a-configuration).

An object can also be applied without a tokenizer. [Filters on Their Own](#filters-on-their-own) has a program that does both, and checks the status of each call.

## Character Filters

Character filters transform the input text before tokenization. The last column is what the filter does to a text, with IPADIC.

| Filter | Arguments | What it does | Example |
| --- | --- | --- | --- |
| `unicode_normalize` | `{"kind":"nfkc"}` | Applies a Unicode normalization form: `nfc`, `nfkc`, `nfd` or `nfkd` | `Ｌｉｎｄｅｒａ` becomes `Lindera` |
| `mapping` | `{"mapping":{"リンデラ":"Lindera"}}` | Replaces the strings that are the keys of a table with their values | `リンデラは` becomes `Lindera` / `は` |
| `japanese_iteration_mark` | `{"normalize_kanji":true,"normalize_kana":true}` | Replaces the Japanese iteration marks (odoriji) with the characters they repeat | `時々` becomes `時時` |

## Token Filters

Token filters transform or remove tokens after tokenization. The last column is what the filter does to the tokens of a text, with IPADIC.

| Filter | Arguments | What it does | Example |
| --- | --- | --- | --- |
| `lowercase` | none | Converts the surfaces of the tokens to lower case | `Lindera` becomes `lindera` |
| `japanese_base_form` | none | Replaces an inflected form with its base (dictionary) form, from the details of the dictionary | `食べ` / `た` becomes `食べる` / `た` |
| `japanese_stop_tags` | `{"tags":["助詞,格助詞,一般","助詞,係助詞","助詞,連体化","助動詞"]}` | Removes the tokens whose part of speech is one of the tags | `東京` / `は` / `晴れ` / `です` becomes `東京` / `晴れ` |
| `japanese_keep_tags` | `{"tags":["名詞,一般"]}` | Keeps only the tokens whose part of speech is one of the tags | `形態素` / `解析` / `を` / `行う` becomes `形態素` |
| `japanese_katakana_stem` | `{"min":3}` | Removes a trailing prolonged sound mark from the katakana tokens longer than `min` characters | `ライブラリー` becomes `ライブラリ` |

> [!NOTE]
> Tags are normalized to exactly four comma-separated levels (missing levels are padded with `*`)
> and compared for exact equality against the four part-of-speech details of each token, starting
> at the field named `part_of_speech` in the dictionary schema (or at the first detail when the
> schema has no such field). A bare `助詞` therefore never matches IPADIC particle tokens — they
> always carry a subcategory such as `助詞,係助詞` — while a bare `助動詞` does match, because
> auxiliary verbs have no subcategory (`助動詞,*,*,*`).

## Complete Pipeline Example

The program below is `lindera-c/examples/pipeline.c` in the repository. It combines two character filters and three token filters into a single pipeline. Save it as `pipeline.c`:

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

Compile it against an installed library (see [Installation](./installation.md)) and run it with the path of a dictionary:

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o pipeline pipeline.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./pipeline /path/to/lindera-ipadic
```

Expected output:

```text
lindera	名詞,固有名詞,組織,*,*,*,*,*,*
形態素	名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ
解析	名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ
行う	動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
ライブラリ	名詞,一般,*,*,*,*,ライブラリ,ライブラリ,ライブラリ
EOS
```

In this pipeline:

1. `unicode_normalize` converts full-width characters to half-width (NFKC normalization)
2. `japanese_iteration_mark` resolves iteration marks
3. `japanese_base_form` converts inflected tokens to base form
4. `japanese_stop_tags` removes particles, auxiliary verbs, and punctuation
5. `lowercase` normalizes alphabetic characters to lowercase

## Filters on Their Own

A filter is also an object: a [`LinderaCharacterFilter`](./tokenizer_api.md#linderacharacterfilter) or a [`LinderaTokenFilter`](./tokenizer_api.md#linderatokenfilter). It takes the same name and arguments as the functions of the builder, and can be applied without a builder. The program below is `lindera-c/examples/filters.c` in the repository. It applies three filters one after the other, and then tokenizes with a tokenizer that has the same three. Save it as `filters.c`:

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

Compile it and run it with the path of a dictionary:

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o filters filters.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./filters /path/to/lindera-ipadic
```

Expected output:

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

The offsets of the tokens are those of the filtered text, where `㍿` has become `株式会社`. `lindera_filtered_text_correct_start_offset` and `lindera_filtered_text_correct_end_offset` give the offsets in the text before the filter. Correct the offsets after the token filters, and, with several character filters, by the text of the last one first.

`lindera_tokenizer_builder_append_character_filter_instance` and `lindera_tokenizer_builder_append_token_filter_instance` append the objects to a builder, next to filters given by their names. The tokenizer applies all of them in the order they were appended and corrects the offsets, so it gives the same tokens.

Each call of `lindera_token_filter_apply` gives a result of its own, with copies of all it holds. The result of the call before can be freed at once, or at the end, as in the program. Give each result a variable of its own: a call that stores its result in the variable of the one before leaves nothing to free that one with.

One filter can be used any number of times, by several threads at the same time, and in several builders. The builder and its tokenizers do not need the filters and the dictionary the program gave them, which the program frees when it likes.

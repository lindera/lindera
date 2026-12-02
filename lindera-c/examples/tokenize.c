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

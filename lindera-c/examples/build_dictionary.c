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

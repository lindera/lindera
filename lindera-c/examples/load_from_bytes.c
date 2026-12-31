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

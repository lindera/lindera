/* Building a dictionary and a user dictionary, and loading what was built,
 * from its path and from the contents of its files.
 *
 * The dictionary is built from resources/connection_id_mapping, the source
 * of a dictionary with one entry (東京). The files go under
 * LINDERA_TEST_OUTPUT, a directory of this test alone. */

#include "check.h"

/* Tokenizes a text and tells whether the surfaces are the strings given. */
static int tokenizes(const LinderaTokenizer *tokenizer, const uint8_t *text, size_t text_len,
                     const char *const *expected, size_t expected_len) {
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    int same;

    if (lindera_tokenizer_tokenize(tokenizer, text, text_len, &result, &tokens, NULL) != LINDERA_STATUS_OK) {
        return 0;
    }
    same = surfaces_are(tokens, expected, expected_len);
    lindera_result_free(result);
    return same;
}

/* Reads the metadata of the fixture. Returns NULL, after printing why, when
 * it fails. */
static LinderaMetadata *fixture_metadata(void) {
    LinderaMetadata *metadata = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    status = lindera_metadata_from_json_file(UTF8(LINDERA_TEST_FIXTURE "/metadata.json"), &metadata, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_metadata_from_json_file", status, error);
        return NULL;
    }
    return metadata;
}

static int test_build_dictionary(void) {
    static const char *const TOKYO[] = {"東京"};
    static const char *const TOKYO_TO[] = {"東京", "都"};
    LinderaMetadata *metadata = fixture_metadata();
    LinderaMetadata *loaded;
    LinderaDictionary *dictionary = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaSchema *schema;
    LinderaError *error = NULL;
    LinderaStatus status;

    CHECK(metadata != NULL);
    /* With the histogram of the fixture, and into a directory that the
     * build makes. */
    status = lindera_dictionary_build(UTF8(LINDERA_TEST_FIXTURE "/source"), UTF8(LINDERA_TEST_OUTPUT "/dictionary"),
                                      metadata, UTF8(LINDERA_TEST_FIXTURE "/context_id_freq.txt"), &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_dictionary_build", status, error);
        return 1;
    }
    /* Without a histogram. */
    status = lindera_dictionary_build(UTF8(LINDERA_TEST_FIXTURE "/source"),
                                      UTF8(LINDERA_TEST_OUTPUT "/dictionary-without-histogram"), metadata, NULL, 0,
                                      &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_dictionary_build", status, error);
        return 1;
    }

    status = lindera_dictionary_load(UTF8(LINDERA_TEST_OUTPUT "/dictionary"), &dictionary, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_dictionary_load", status, error);
        return 1;
    }
    CHECK(str_is(lindera_dictionary_metadata_name(dictionary), "connection_id_mapping"));

    /* The metadata of the dictionary is a copy, which outlives it. */
    loaded = lindera_dictionary_metadata(dictionary);
    CHECK(loaded != NULL);
    status = lindera_tokenizer_new(dictionary, NULL, NULL, NULL, 0, &tokenizer, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_tokenizer_new", status, error);
        return 1;
    }
    lindera_dictionary_free(dictionary);
    CHECK(str_is(lindera_metadata_name(loaded), "connection_id_mapping"));
    CHECK(str_is(lindera_metadata_encoding(loaded), "UTF-8"));
    schema = lindera_metadata_dictionary_schema(loaded);
    CHECK(lindera_schema_field_count(schema) == 13);
    CHECK(str_is(lindera_schema_field_name(schema, 4), "part_of_speech"));
    lindera_schema_free(schema);
    lindera_metadata_free(loaded);

    /* The entry of the dictionary, and a word that is not in it. */
    CHECK(tokenizes(tokenizer, UTF8("東京"), TOKYO, 1));
    CHECK(tokenizes(tokenizer, UTF8("東京都"), TOKYO_TO, 2));
    lindera_tokenizer_free(tokenizer);

    /* A build needs a metadata, and a source that is there. */
    CHECK(lindera_dictionary_build(UTF8(LINDERA_TEST_FIXTURE "/source"), UTF8(LINDERA_TEST_OUTPUT "/no-metadata"),
                                   NULL, NULL, 0, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "metadata is null"));
    lindera_error_free(error);
    error = NULL;
    CHECK(lindera_dictionary_build(UTF8(LINDERA_TEST_FIXTURE "/no-such-source"),
                                   UTF8(LINDERA_TEST_OUTPUT "/no-source"), metadata, NULL, 0,
                                   &error) == LINDERA_STATUS_IO);
    CHECK(lindera_error_message(error).len > 28);
    CHECK(memcmp(lindera_error_message(error).ptr, "Failed to build dictionary: ", 28) == 0);
    lindera_error_free(error);
    error = NULL;
    CHECK(lindera_dictionary_build(UTF8(LINDERA_TEST_FIXTURE "/source"), UTF8(LINDERA_TEST_OUTPUT "/no-histogram"),
                                   metadata, UTF8(LINDERA_TEST_OUTPUT "/no-such-histogram.txt"),
                                   &error) == LINDERA_STATUS_IO);
    lindera_error_free(error);

    CHECK(lindera_dictionary_metadata(NULL) == NULL);
    lindera_metadata_free(metadata);
    return 0;
}

static int test_user_dictionary_with_a_metadata(void) {
    LinderaMetadata *metadata = lindera_metadata_new();
    LinderaUserDictionary *user_dictionary = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    /* Null is the default metadata. */
    status = lindera_user_dictionary_build(UTF8(LINDERA_TEST_USER_DICTIONARY),
                                           UTF8(LINDERA_TEST_OUTPUT "/with-metadata/userdic.bin"), NULL, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_user_dictionary_build", status, error);
        return 1;
    }
    status = lindera_user_dictionary_load(UTF8(LINDERA_TEST_OUTPUT "/with-metadata/userdic.bin"), metadata,
                                          &user_dictionary, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_user_dictionary_load", status, error);
        return 1;
    }
    CHECK(user_dictionary != NULL);
    lindera_user_dictionary_free(user_dictionary);

    /* A user dictionary is loaded with a metadata, from a file that is
     * there. */
    user_dictionary = NULL;
    CHECK(lindera_user_dictionary_load(UTF8(LINDERA_TEST_USER_DICTIONARY), NULL, &user_dictionary, &error) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(user_dictionary == NULL);
    CHECK(str_is(lindera_error_message(error), "metadata is null"));
    lindera_error_free(error);
    error = NULL;
    CHECK(lindera_user_dictionary_load(UTF8("/no/such/userdic.csv"), metadata, &user_dictionary, &error) ==
          LINDERA_STATUS_IO);
    CHECK(user_dictionary == NULL);
    lindera_error_free(error);
    error = NULL;
    CHECK(lindera_user_dictionary_build(UTF8("/no/such/userdic.csv"), UTF8(LINDERA_TEST_OUTPUT "/no-csv.bin"),
                                        metadata, &error) == LINDERA_STATUS_IO);
    lindera_error_free(error);

    lindera_metadata_free(metadata);
    return 0;
}

/* The word a user dictionary adds to IPADIC, as the tests of the other
 * bindings have it (lindera-ruby/test/test_user_dictionary.rb). */
static int adds_its_word(const LinderaDictionary *dictionary, const LinderaUserDictionary *user_dictionary) {
    static const char *const WORD[] = {"東京スカイツリー"};
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens;
    LinderaError *error = NULL;
    LinderaStatus status;
    int added;

    status = lindera_tokenizer_new(dictionary, NULL, user_dictionary, NULL, 0, &tokenizer, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_tokenizer_new", status, error);
        return 0;
    }
    if (lindera_tokenizer_tokenize(tokenizer, UTF8("東京スカイツリー"), &result, &tokens, NULL) !=
        LINDERA_STATUS_OK) {
        lindera_tokenizer_free(tokenizer);
        return 0;
    }
    added = surfaces_are(tokens, WORD, 1) && str_is(tokens.tokens[0].details[0], "カスタム名詞");
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    return added;
}

static int test_user_dictionary_for_ipadic(void) {
    LinderaDictionary *dictionary = ipadic_dictionary();
    LinderaMetadata *metadata;
    LinderaUserDictionary *user_dictionary = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    CHECK(dictionary != NULL);
    /* Without a user dictionary the word is several tokens. */
    CHECK(!adds_its_word(dictionary, NULL));

    /* Built for the dictionary, and loaded for it. */
    status = lindera_user_dictionary_build_for(UTF8(LINDERA_TEST_USER_DICTIONARY),
                                               UTF8(LINDERA_TEST_OUTPUT "/for-ipadic/userdic.bin"), dictionary, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_user_dictionary_build_for", status, error);
        return 1;
    }
    status = lindera_user_dictionary_load_for(UTF8(LINDERA_TEST_OUTPUT "/for-ipadic/userdic.bin"), dictionary,
                                              &user_dictionary, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_user_dictionary_load_for", status, error);
        return 1;
    }
    CHECK(adds_its_word(dictionary, user_dictionary));
    lindera_user_dictionary_free(user_dictionary);

    /* The CSV, loaded with the metadata of the dictionary. */
    metadata = lindera_dictionary_metadata(dictionary);
    CHECK(metadata != NULL);
    CHECK(str_is(lindera_metadata_name(metadata), "ipadic"));
    user_dictionary = NULL;
    status = lindera_user_dictionary_load(UTF8(LINDERA_TEST_USER_DICTIONARY), metadata, &user_dictionary, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_user_dictionary_load", status, error);
        return 1;
    }
    lindera_metadata_free(metadata);
    CHECK(adds_its_word(dictionary, user_dictionary));
    lindera_user_dictionary_free(user_dictionary);

    CHECK(lindera_user_dictionary_build_for(UTF8(LINDERA_TEST_USER_DICTIONARY),
                                            UTF8(LINDERA_TEST_OUTPUT "/no-dictionary.bin"), NULL,
                                            &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "dictionary is null"));
    lindera_error_free(error);

    lindera_dictionary_free(dictionary);
    return 0;
}

/* Overwrites the content of a file and frees it, as a program may do right
 * after the call that took it. (Through a volatile pointer: a compiler
 * leaves out a write to memory that is freed next.) */
static void wipe(unsigned char *content, size_t len) {
    volatile unsigned char *bytes = content;
    size_t i;

    for (i = 0; i < len; i++) {
        bytes[i] = 0;
    }
    free(content);
}

#define FILES_LEN 10

/* The files of the dictionary that test_build_dictionary built, loaded from
 * their contents. */
static int test_dictionary_from_bytes(void) {
    /* The first is no file of a dictionary, and is ignored. */
    static const char *const NAMES[FILES_LEN] = {
        "NOTICE.txt",   "metadata.json", "char_def.bin",  "matrix.mtx", "dict.trie",
        "dict.valsidx", "dict.vals",     "dict.wordsidx", "dict.words", "unk.bin",
    };
    unsigned char *contents[FILES_LEN] = {NULL};
    LinderaFile files[FILES_LEN];
    LinderaDictionary *dictionary = NULL;
    LinderaDictionary *from_directory = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaResult *expected_result = NULL;
    LinderaTokens tokens;
    LinderaTokens expected;
    LinderaError *error = NULL;
    LinderaStatus status;
    size_t i;

    for (i = 0; i < FILES_LEN; i++) {
        size_t len = 0;

        if (i == 0) {
            contents[i] = calloc(6, 1);
            len = 6;
        } else {
            char path[4096];

            CHECK(snprintf(path, sizeof(path), "%s/%s", LINDERA_TEST_OUTPUT "/dictionary", NAMES[i]) <
                  (int)sizeof(path));
            contents[i] = read_file(path, &len);
        }
        CHECK(contents[i] != NULL);
        files[i].name.ptr = (const uint8_t *)NAMES[i];
        files[i].name.len = strlen(NAMES[i]);
        files[i].content = contents[i];
        files[i].content_len = len;
    }

    /* Without its last file, and without any file. */
    CHECK(lindera_dictionary_load_from_bytes(files, FILES_LEN - 1, &dictionary, &error) ==
          LINDERA_STATUS_DICTIONARY);
    CHECK(dictionary == NULL);
    CHECK(str_is(lindera_error_message(error),
                 "Failed to load dictionary from bytes: LinderaError(kind=NotFound, source=The files of the "
                 "dictionary have no unk.bin)"));
    lindera_error_free(error);
    error = NULL;
    CHECK(lindera_dictionary_load_from_bytes(NULL, 0, &dictionary, &error) == LINDERA_STATUS_DICTIONARY);
    CHECK(dictionary == NULL);
    lindera_error_free(error);
    error = NULL;
    CHECK(lindera_dictionary_load_from_bytes(files, FILES_LEN, NULL, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "out is null"));
    lindera_error_free(error);
    error = NULL;

    status = lindera_dictionary_load_from_bytes(files, FILES_LEN, &dictionary, &error);
    for (i = 0; i < FILES_LEN; i++) {
        wipe(contents[i], files[i].content_len);
    }
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_dictionary_load_from_bytes", status, error);
        return 1;
    }
    CHECK(str_is(lindera_dictionary_metadata_name(dictionary), "connection_id_mapping"));

    /* The tokens are those of the dictionary loaded from its directory. */
    CHECK(lindera_dictionary_load(UTF8(LINDERA_TEST_OUTPUT "/dictionary"), &from_directory, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_new(from_directory, NULL, NULL, NULL, 0, &tokenizer, NULL) == LINDERA_STATUS_OK);
    lindera_dictionary_free(from_directory);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("東京都"), &expected_result, &expected, NULL) ==
          LINDERA_STATUS_OK);
    lindera_tokenizer_free(tokenizer);
    CHECK(expected.len == 2);
    tokenizer = NULL;
    CHECK(lindera_tokenizer_new(dictionary, NULL, NULL, NULL, 0, &tokenizer, NULL) == LINDERA_STATUS_OK);
    lindera_dictionary_free(dictionary);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("東京都"), &result, &tokens, NULL) == LINDERA_STATUS_OK);
    lindera_tokenizer_free(tokenizer);
    CHECK(same_tokens(tokens, expected) == 0);
    lindera_result_free(expected_result);
    lindera_result_free(result);
    return 0;
}

/* A user dictionary for IPADIC, from the content of its CSV and from that of
 * the .bin that test_user_dictionary_for_ipadic built. */
static int test_user_dictionary_from_bytes(void) {
    LinderaDictionary *dictionary = ipadic_dictionary();
    LinderaMetadata *metadata = lindera_dictionary_metadata(dictionary);
    LinderaUserDictionary *user_dictionary = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;
    unsigned char *content = NULL;
    size_t len = 0;

    CHECK(dictionary != NULL && metadata != NULL);

    content = read_file(LINDERA_TEST_USER_DICTIONARY, &len);
    CHECK(content != NULL);
    status = lindera_user_dictionary_load_from_bytes(content, len, metadata, &user_dictionary, &error);
    wipe(content, len);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_user_dictionary_load_from_bytes", status, error);
        return 1;
    }
    CHECK(adds_its_word(dictionary, user_dictionary));
    lindera_user_dictionary_free(user_dictionary);

    user_dictionary = NULL;
    content = read_file(LINDERA_TEST_USER_DICTIONARY, &len);
    CHECK(content != NULL);
    status = lindera_user_dictionary_load_from_bytes_for(content, len, dictionary, &user_dictionary, &error);
    wipe(content, len);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_user_dictionary_load_from_bytes_for", status, error);
        return 1;
    }
    CHECK(adds_its_word(dictionary, user_dictionary));
    lindera_user_dictionary_free(user_dictionary);

    user_dictionary = NULL;
    content = read_file(LINDERA_TEST_OUTPUT "/for-ipadic/userdic.bin", &len);
    CHECK(content != NULL);
    status = lindera_user_dictionary_load_bin_from_bytes(content, len, &user_dictionary, &error);
    wipe(content, len);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_user_dictionary_load_bin_from_bytes", status, error);
        return 1;
    }
    CHECK(adds_its_word(dictionary, user_dictionary));
    lindera_user_dictionary_free(user_dictionary);

    /* A row outside the connection matrix of IPADIC, with its line. */
    user_dictionary = NULL;
    CHECK(lindera_user_dictionary_load_from_bytes_for(UTF8("東京都,60000,0,0,名詞,*,*,*,*,*,*,*,*\n"), dictionary,
                                                      &user_dictionary, &error) == LINDERA_STATUS_PARSE);
    CHECK(user_dictionary == NULL);
    CHECK(lindera_error_message(error).len > 0);
    lindera_error_free(error);
    error = NULL;
    /* Bytes that are not those of a .bin. */
    CHECK(lindera_user_dictionary_load_bin_from_bytes(UTF8("userdic"), &user_dictionary, &error) ==
          LINDERA_STATUS_PARSE);
    CHECK(user_dictionary == NULL);
    lindera_error_free(error);

    lindera_metadata_free(metadata);
    lindera_dictionary_free(dictionary);
    return 0;
}

int main(void) {
    CHECK(test_build_dictionary() == 0);
    CHECK(test_user_dictionary_with_a_metadata() == 0);
    CHECK(test_user_dictionary_for_ipadic() == 0);
    CHECK(test_dictionary_from_bytes() == 0);
    CHECK(test_user_dictionary_from_bytes() == 0);
    return 0;
}

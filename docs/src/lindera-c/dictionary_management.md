# Dictionary Management

The functions and the types of `lindera.h` for the dictionaries themselves: building a dictionary and a user dictionary, loading them from memory, the metadata of a dictionary, and its schema. Loading a dictionary from its path is in [Tokenizer API](./tokenizer_api.md#linderadictionary). The rules the functions share (who frees an object, how an error is returned, how text is passed) are in [Lindera C](../lindera-c.md#the-rules-of-the-api).

In the prototypes below, text is a pair of arguments, `const uint8_t *ptr, size_t len`: `len` bytes of UTF-8, with no NUL needed at the end. A path is text.

## Building a dictionary

```c
LinderaStatus lindera_dictionary_build(const uint8_t *input_dir, size_t input_dir_len,
                                       const uint8_t *output_dir, size_t output_dir_len,
                                       const LinderaMetadata *metadata,
                                       const uint8_t *context_id_freq, size_t context_id_freq_len,
                                       LinderaError **error);
```

`lindera_dictionary_build` builds a dictionary from its source files, as `lindera dictionary build` does. `input_dir` is the directory of the source files (the lexicons as CSV, `matrix.def`, `char.def`, `unk.def`), and `output_dir` the directory the dictionary is written to, which is made if it is not there. `metadata` says how the source files are read. It is normally read from the `metadata.json` of the dictionary, with `lindera_metadata_from_json_file`.

`context_id_freq` is the path of a histogram of the context IDs, such as the `context_id_freq.txt` of a dictionary crate, or the empty text (`NULL, 0`) for none. It is read only when the metadata turns `connection_id_mapping` on, as the `metadata.json` of ko-dic and of UniDic does. The build then relabels the context IDs of the connection matrix by how often they are read: by the counts of the histogram or, without one, by the count of the entries. The relabelling changes the speed of tokenizing, never its result.

The call fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `metadata` is `NULL`, and with `LINDERA_STATUS_IO` when the source directory or the histogram cannot be read. The message starts with `Failed to build dictionary:`.

The program below is `lindera-c/examples/build_dictionary.c`. It reads a metadata, builds a dictionary, loads it, and tokenizes a text with it:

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

Compile it against an installed library (see [Installation](./installation.md)) and run it with the source of a dictionary. The repository has the source of a small one, with one entry (`東京`), for its tests:

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o build_dictionary lindera-c/examples/build_dictionary.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./build_dictionary resources/connection_id_mapping/source \
    resources/connection_id_mapping/metadata.json /tmp/lindera-example-dictionary
```

Expected output:

```text
connection_id_mapping: surface left_context_id right_context_id cost part_of_speech part_of_speech_subcategory_1 part_of_speech_subcategory_2 part_of_speech_subcategory_3 conjugation_type conjugation_form base_form reading pronunciation
東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
都	名詞,一般,*,*,*,*,*,*,*
EOS
```

## Building a user dictionary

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

`lindera_user_dictionary_build` and `lindera_user_dictionary_build_for` build a user dictionary from the CSV file `input_file` and write it to `output_file`. The functions that load a user dictionary choose how to read a file by its extension, so `output_file` should end with `.bin`. Its directory is made if it is not there.

| Function | Builds with | The context IDs of a row |
| --- | --- | --- |
| `lindera_user_dictionary_build_for` | The metadata of `dictionary` | Checked against the connection matrix of the dictionary as the CSV is built. A row outside the matrix fails the call with `LINDERA_STATUS_PARSE`, the message names its line and its surface (`line 2 (surface: '東京スカイツリー')`), and no file is written |
| `lindera_user_dictionary_build` | `metadata`; `NULL` is the default metadata | Not checked here. A tokenizer checks them when it is made with the user dictionary, and names an entry outside the matrix by its word ID |

Both fail with `LINDERA_STATUS_IO` when the CSV cannot be read. The message starts with `Failed to build user dictionary:`.

`lindera_user_dictionary_load` loads a user dictionary (a `.csv` or a `.bin` file) with a metadata, as [`lindera_user_dictionary_load_for`](./tokenizer_api.md#linderauserdictionary) loads one for a dictionary. As `lindera_user_dictionary_build`, it does not check the context IDs of a CSV. With a dictionary that is loaded, the two functions that end in `_for` are the ones to use:

```c
LinderaDictionary *dictionary = NULL;
LinderaUserDictionary *user_dictionary = NULL;

lindera_dictionary_load(uri, uri_len, &dictionary, &error);
if (lindera_user_dictionary_build_for(csv, csv_len, bin, bin_len, dictionary, &error) ==
    LINDERA_STATUS_OK) {
    lindera_user_dictionary_load_for(bin, bin_len, dictionary, &user_dictionary, &error);
}
```

## Dictionaries in memory

The functions of this section need a release after 7.5.0.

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

A program can have the files of a dictionary but no directory with them: in its own binary, in an archive, or in an object storage. `lindera_dictionary_load_from_bytes` takes the contents of the files by their names, as an array of `LinderaFile`.

| Field | What it is |
| --- | --- |
| `name` | The name of the file in the directory of a built dictionary, without the directory: `metadata.json`, `char_def.bin`, `matrix.mtx`, `dict.trie`, `dict.valsidx`, `dict.vals`, `dict.wordsidx`, `dict.words` or `unk.bin`. It is text, in UTF-8 |
| `content`, `content_len` | The content of the file: any bytes, not only UTF-8 |

The nine files can be in any order. Other files, such as `NOTICE.txt`, are ignored, so all the files of the directory can be given.

The library copies the contents, so the program can free them as soon as the call returns. The program below is `lindera-c/examples/load_from_bytes.c`. It reads the files of a dictionary into memory, loads the dictionary from them, frees them, and tokenizes a text:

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

Run with the dictionary that the program of [Building a dictionary](#building-a-dictionary) wrote:

```bash
cc -o load_from_bytes lindera-c/examples/load_from_bytes.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./load_from_bytes /tmp/lindera-example-dictionary
```

Expected output:

```text
東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
都	名詞,一般,*,*,*,*,*,*,*
EOS
```

Where there is a directory, prefer [`lindera_dictionary_load`](./tokenizer_api.md#linderadictionary). It maps the large files into memory, so that only the parts that are used are read. A dictionary loaded from bytes stays in memory as a whole: 47.5 MB for the IPADIC dictionary of v7.5.0. During the call there are two copies, that of the program and that of the library.

A user dictionary is one file, and has a function for each form of it:

| Function | Loads | The context IDs of a row |
| --- | --- | --- |
| `lindera_user_dictionary_load_from_bytes_for` | The content of a CSV file, built with the metadata of `dictionary` | Checked against the connection matrix of the dictionary. The message of the error names the line and the surface |
| `lindera_user_dictionary_load_from_bytes` | The content of a CSV file, built with `metadata`, which cannot be `NULL` | Not checked here, but when a tokenizer is made with the user dictionary |
| `lindera_user_dictionary_load_bin_from_bytes` | The content of a `.bin` file that `lindera_user_dictionary_build` or `lindera_user_dictionary_build_for` wrote | Not checked here, but when a tokenizer is made with the user dictionary |

The library copies what it keeps of these contents too.

| Status | When |
| --- | --- |
| `LINDERA_STATUS_INVALID_ARGUMENT` | `out`, `metadata` or `dictionary` is `NULL`, or the name of a file is not UTF-8 |
| `LINDERA_STATUS_DICTIONARY` | A file of the dictionary is missing. The message names it |
| `LINDERA_STATUS_PARSE` | The dictionary has another [format version](../lindera-dictionary/architecture.md#dictionary-format-version) than the library reads, or a content cannot be read: a file of the dictionary that is cut, which the message names, or a CSV that is not one of a user dictionary, for example |
| `LINDERA_STATUS_BUILD` | More than 255 rows of the CSV of a user dictionary have the same surface |

The message of the last three starts with `Failed to load dictionary from bytes:` or `Failed to load user dictionary from bytes:`.

## LinderaMetadata

The metadata of a dictionary: what its `metadata.json` holds.

```c
LinderaMetadata *lindera_metadata_new(void);
LinderaStatus lindera_metadata_from_json_file(const uint8_t *path, size_t path_len,
                                              LinderaMetadata **out, LinderaError **error);
LinderaMetadata *lindera_dictionary_metadata(const LinderaDictionary *dictionary);
void lindera_metadata_free(LinderaMetadata *metadata);
```

`lindera_metadata_new` makes a metadata with the default values. `lindera_metadata_from_json_file` reads one from a JSON file, such as the `metadata.json` of a dictionary: it fails with `LINDERA_STATUS_IO` when the file cannot be read, and with `LINDERA_STATUS_PARSE` when it is not the JSON of a metadata. `lindera_dictionary_metadata` gives a copy of the metadata of a dictionary that is loaded (`NULL` for `NULL`). The caller frees each of them with `lindera_metadata_free`.

Each value has a function that reads it, `lindera_metadata_<value>`, and one that sets it, `lindera_metadata_set_<value>`, which returns a `LinderaStatus`. A value that is text is read as a `LinderaStr`, which is valid until the value is set again or the metadata is freed, and set as a pointer and a length.

| Value | Type | Default | What it is |
| --- | --- | --- | --- |
| `name` | text | `default` | The name of the dictionary |
| `encoding` | text | `UTF-8` | The character encoding of the source files |
| `default_word_cost` | `int16_t` | -10000 | The cost of a simple entry of a user dictionary, which gives none |
| `default_left_context_id` | `uint16_t` | 1288 | The left context ID of a simple entry of a user dictionary |
| `default_right_context_id` | `uint16_t` | 1288 | The right context ID of a simple entry of a user dictionary |
| `default_field_value` | text | `*` | The value of the fields a simple entry of a user dictionary lacks |
| `flexible_csv` | `bool` | `false` | Whether the rows of the CSV files may have a varying number of columns |
| `skip_invalid_cost_or_id` | `bool` | `false` | Whether a build skips the rows with an invalid cost or context ID, instead of failing |

```c
LinderaMetadata *metadata = lindera_metadata_new();
LinderaStr name;

lindera_metadata_set_name(metadata, (const uint8_t *)"my-dictionary", 13, &error);
lindera_metadata_set_default_word_cost(metadata, -5000, &error);
name = lindera_metadata_name(metadata); /* "my-dictionary", until it is set again */
lindera_metadata_free(metadata);
```

The two schemas of a metadata, and the left-space penalty rules it ships:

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

`lindera_metadata_dictionary_schema` gives a copy of the schema of the dictionary (the fields of the rows of its lexicons), and `lindera_metadata_user_dictionary_schema` a copy of the schema of the user dictionaries (the fields of a simple entry: `surface`, `reading` and `pronunciation` by default). The caller frees a copy with `lindera_schema_free`. The two functions that set a schema copy it, so the caller still frees its own.

`lindera_metadata_space_penalty_json` returns the left-space penalty rules the metadata ships, as JSON text (`{"rules":[{"pos":["JKS"],"cost":6000}]}`): what [`lindera_tokenizer_builder_set_space_penalty`](./tokenizer_api.md#settings) takes. It is valid until the metadata is freed. A metadata without rules, as all but that of ko-dic are, gives no string (`ptr` is `NULL`).

A metadata that is read from a file also keeps the settings of the file that cannot be set here: the left-space penalty rules, `skip_whitespace`, `connection_id_mapping`, `skip_invalid_encoding`, and the formats of the source files. A dictionary built with it is built as `lindera dictionary build` builds it.

## LinderaSchema

The schema of a dictionary: the names of the fields of its entries, in the order of the columns of its CSV. A schema does not change once it is made.

```c
LinderaStatus lindera_schema_new(const LinderaStr *fields, size_t fields_len, LinderaSchema **out,
                                 LinderaError **error);
LinderaSchema *lindera_schema_default(void);
void lindera_schema_free(LinderaSchema *schema);
```

`lindera_schema_new` makes a schema from an array of `fields_len` names, which it copies. `fields[i]` is a `LinderaStr`: a pointer and a length. `lindera_schema_default` makes the default schema, of 13 fields: `surface`, `left_context_id`, `right_context_id`, `cost`, `major_pos`, `pos_detail_1`, `pos_detail_2`, `pos_detail_3`, `conjugation_type`, `conjugation_form`, `base_form`, `reading` and `pronunciation`.

The first four fields of a schema are the surface, the left context ID, the right context ID and the cost, whatever their names. The fields after them are the dictionary's own, the custom fields: they are what a token gives as its details.

| Function | Returns |
| --- | --- |
| `lindera_schema_field_count` | The number of fields |
| `lindera_schema_fields` | The names of the fields, as a `LinderaStrs` |
| `lindera_schema_custom_fields` | The names of the fields after the first four, as a `LinderaStrs` |
| `lindera_schema_field_name` | The name of the field at an index, or no string for an index the schema does not have |
| `lindera_schema_field_index` | `true`, with the index of a field in `*out_index`, when the schema has a field of that name |
| `lindera_schema_field_by_name` | The definition of the field of a name, or `NULL` |

A `LinderaStrs` is `ptr` (`const LinderaStr *`, `NULL` when `len` is 0) and `len`. The strings are valid until the schema is freed.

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

`lindera_schema_validate_record` checks the values of one entry (a row of a CSV) against the schema. It fails with `LINDERA_STATUS_VALIDATION` when the record has fewer values than the schema has fields (`CSV row has 2 fields but schema requires 5 fields`), or when a value of a field of the schema is empty (`Field reading is missing or empty`). The context IDs and the cost may not be blank either.

## LinderaFieldDefinition and LinderaFieldType

The definition of one field of a schema: its index, its name, what it holds, and a description.

```c
LinderaFieldDefinition *lindera_schema_field_by_name(const LinderaSchema *schema,
                                                     const uint8_t *name, size_t name_len);
LinderaStatus lindera_field_definition_new(size_t index, const uint8_t *name, size_t name_len,
                                           LinderaFieldType field_type,
                                           const uint8_t *description, size_t description_len,
                                           LinderaFieldDefinition **out, LinderaError **error);
void lindera_field_definition_free(LinderaFieldDefinition *field_definition);
```

`lindera_schema_field_by_name` gives the definition of a field of a schema, without a description. `lindera_field_definition_new` makes one from its values: `description` is `NULL` for a definition without a description, and a `field_type` that is none of the constants fails with `LINDERA_STATUS_INVALID_ARGUMENT`. The caller frees a definition with `lindera_field_definition_free`.

| Function | Returns |
| --- | --- |
| `lindera_field_definition_index` | The index of the field in its schema, from 0 |
| `lindera_field_definition_name` | The name of the field |
| `lindera_field_definition_field_type` | What the field holds: a `LinderaFieldType` |
| `lindera_field_definition_description` | The description, or no string when there is none |
| `lindera_field_type_name` | The name of a `LinderaFieldType`, as static text |

A `LinderaFieldType` is a `uint32_t` with one of these values:

| Constant | Value | Name | The field |
| --- | --- | --- | --- |
| `LINDERA_FIELD_TYPE_SURFACE` | 0 | `surface` | The first: the surface of the word |
| `LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID` | 1 | `left_context_id` | The second: the left context ID |
| `LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID` | 2 | `right_context_id` | The third: the right context ID |
| `LINDERA_FIELD_TYPE_COST` | 3 | `cost` | The fourth: the cost of the word |
| `LINDERA_FIELD_TYPE_CUSTOM` | 4 | `custom` | Every field after the fourth |

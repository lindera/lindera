/* The schema, the definition of a field and the metadata. They need no
 * dictionary. */

#include "check.h"

/* Tells whether the strings of the library are the C strings given, in
 * their order. */
static int strs_are(LinderaStrs strs, const char *const *expected, size_t expected_len) {
    size_t i;

    if (strs.len != expected_len) {
        return 0;
    }
    for (i = 0; i < expected_len; i++) {
        if (!str_is(strs.ptr[i], expected[i])) {
            return 0;
        }
    }
    return 1;
}

/* A C string as a string a caller passes. */
static LinderaStr lend(const char *text) {
    LinderaStr string;

    string.ptr = (const uint8_t *)text;
    string.len = strlen(text);
    return string;
}

static int test_default_schema(void) {
    static const char *const FIELDS[] = {"surface",          "left_context_id",  "right_context_id", "cost",   "major_pos",
                                         "pos_detail_1",     "pos_detail_2",     "pos_detail_3",     "conjugation_type",
                                         "conjugation_form", "base_form",        "reading",          "pronunciation"};
    LinderaSchema *schema = lindera_schema_default();
    LinderaStrs fields;
    LinderaStrs custom;

    CHECK(schema != NULL);
    CHECK(lindera_schema_field_count(schema) == 13);
    fields = lindera_schema_fields(schema);
    CHECK(strs_are(fields, FIELDS, 13));
    custom = lindera_schema_custom_fields(schema);
    CHECK(strs_are(custom, FIELDS + 4, 9));
    /* The custom fields are the end of the fields. */
    CHECK(custom.ptr == fields.ptr + 4);
    lindera_schema_free(schema);

    /* NULL is no schema. */
    CHECK(lindera_schema_field_count(NULL) == 0);
    CHECK(lindera_schema_fields(NULL).ptr == NULL && lindera_schema_fields(NULL).len == 0);
    CHECK(lindera_schema_custom_fields(NULL).ptr == NULL);
    CHECK(lindera_schema_field_name(NULL, 0).ptr == NULL);
    CHECK(!lindera_schema_field_index(NULL, UTF8("surface"), NULL));
    CHECK(lindera_schema_field_by_name(NULL, UTF8("surface")) == NULL);
    lindera_schema_free(NULL);
    return 0;
}

static int test_schema(void) {
    static const char *const NAMES[] = {"surface", "left_context_id", "right_context_id", "cost", "pos", "読み"};
    LinderaStr fields[6];
    LinderaSchema *schema = NULL;
    LinderaFieldDefinition *definition;
    LinderaError *error = NULL;
    size_t index = 99;
    size_t i;

    for (i = 0; i < 6; i++) {
        fields[i] = lend(NAMES[i]);
    }
    CHECK(lindera_schema_new(fields, 6, &schema, &error) == LINDERA_STATUS_OK);
    CHECK(schema != NULL && error == NULL);
    /* The schema has a copy of the names. */
    memset(fields, 0, sizeof(fields));
    CHECK(lindera_schema_field_count(schema) == 6);
    CHECK(strs_are(lindera_schema_fields(schema), NAMES, 6));
    CHECK(strs_are(lindera_schema_custom_fields(schema), NAMES + 4, 2));

    CHECK(str_is(lindera_schema_field_name(schema, 5), "読み"));
    CHECK(lindera_schema_field_name(schema, 6).ptr == NULL);
    CHECK(lindera_schema_field_index(schema, UTF8("読み"), &index) && index == 5);
    index = 99;
    CHECK(!lindera_schema_field_index(schema, UTF8("reading"), &index) && index == 99);
    /* A caller that only asks whether the field is there. */
    CHECK(lindera_schema_field_index(schema, UTF8("pos"), NULL));

    /* The first four fields are the surface, the context IDs and the cost;
     * the others are custom. */
    definition = lindera_schema_field_by_name(schema, UTF8("right_context_id"));
    CHECK(definition != NULL);
    CHECK(lindera_field_definition_index(definition) == 2);
    CHECK(str_is(lindera_field_definition_name(definition), "right_context_id"));
    CHECK(lindera_field_definition_field_type(definition) == LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID);
    CHECK(lindera_field_definition_description(definition).ptr == NULL);
    lindera_field_definition_free(definition);
    definition = lindera_schema_field_by_name(schema, UTF8("読み"));
    CHECK(definition != NULL);
    CHECK(lindera_field_definition_index(definition) == 5);
    CHECK(lindera_field_definition_field_type(definition) == LINDERA_FIELD_TYPE_CUSTOM);
    lindera_field_definition_free(definition);
    CHECK(lindera_schema_field_by_name(schema, UTF8("reading")) == NULL);

    lindera_schema_free(schema);

    /* A schema needs a place to go, and names that are UTF-8. */
    fields[0] = lend("surface");
    CHECK(lindera_schema_new(fields, 1, NULL, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "out is null"));
    lindera_error_free(error);
    error = NULL;
    schema = NULL;
    fields[1] = lend("\xe8\xaa");
    CHECK(lindera_schema_new(fields, 2, &schema, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(schema == NULL && error != NULL);
    lindera_error_free(error);
    return 0;
}

static int test_validate_record(void) {
    static const char *const NAMES[] = {"surface", "left_context_id", "right_context_id", "cost", "reading"};
    LinderaStr fields[5];
    LinderaStr record[5];
    LinderaSchema *schema = NULL;
    LinderaError *error = NULL;
    size_t i;

    for (i = 0; i < 5; i++) {
        fields[i] = lend(NAMES[i]);
    }
    CHECK(lindera_schema_new(fields, 5, &schema, NULL) == LINDERA_STATUS_OK);

    record[0] = lend("東京");
    record[1] = lend("1");
    record[2] = lend("2");
    record[3] = lend("3");
    record[4] = lend("トウキョウ");
    CHECK(lindera_schema_validate_record(schema, record, 5, &error) == LINDERA_STATUS_OK);
    CHECK(error == NULL);

    /* Fewer values than the schema has fields. */
    CHECK(lindera_schema_validate_record(schema, record, 2, &error) == LINDERA_STATUS_VALIDATION);
    CHECK(lindera_error_status(error) == LINDERA_STATUS_VALIDATION);
    CHECK(str_is(lindera_error_message(error), "CSV row has 2 fields but schema requires 5 fields"));
    lindera_error_free(error);
    error = NULL;

    /* A value that is empty. */
    record[4] = lend("");
    CHECK(lindera_schema_validate_record(schema, record, 5, &error) == LINDERA_STATUS_VALIDATION);
    CHECK(str_is(lindera_error_message(error), "Field reading is missing or empty"));
    lindera_error_free(error);
    error = NULL;

    CHECK(lindera_schema_validate_record(NULL, record, 5, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "schema is null"));
    lindera_error_free(error);
    lindera_schema_free(schema);
    return 0;
}

static int test_field_definition(void) {
    LinderaFieldDefinition *definition = NULL;
    LinderaError *error = NULL;

    CHECK(lindera_field_definition_new(7, UTF8("品詞"), LINDERA_FIELD_TYPE_CUSTOM, UTF8("the part of speech"),
                                       &definition, &error) == LINDERA_STATUS_OK);
    CHECK(definition != NULL && error == NULL);
    CHECK(lindera_field_definition_index(definition) == 7);
    CHECK(str_is(lindera_field_definition_name(definition), "品詞"));
    CHECK(lindera_field_definition_field_type(definition) == LINDERA_FIELD_TYPE_CUSTOM);
    CHECK(str_is(lindera_field_definition_description(definition), "the part of speech"));
    lindera_field_definition_free(definition);

    /* A null description is no description. */
    definition = NULL;
    CHECK(lindera_field_definition_new(3, UTF8("cost"), LINDERA_FIELD_TYPE_COST, NULL, 0, &definition, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(lindera_field_definition_field_type(definition) == LINDERA_FIELD_TYPE_COST);
    CHECK(lindera_field_definition_description(definition).ptr == NULL);
    lindera_field_definition_free(definition);

    /* A value that is no field type. */
    definition = NULL;
    CHECK(lindera_field_definition_new(0, UTF8("pos"), 5, NULL, 0, &definition, &error) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(definition == NULL);
    CHECK(str_is(lindera_error_message(error), "field_type is no field type: 5"));
    lindera_error_free(error);

    CHECK(strcmp(lindera_field_type_name(LINDERA_FIELD_TYPE_SURFACE), "surface") == 0);
    CHECK(strcmp(lindera_field_type_name(LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID), "left_context_id") == 0);
    CHECK(strcmp(lindera_field_type_name(LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID), "right_context_id") == 0);
    CHECK(strcmp(lindera_field_type_name(LINDERA_FIELD_TYPE_COST), "cost") == 0);
    CHECK(strcmp(lindera_field_type_name(LINDERA_FIELD_TYPE_CUSTOM), "custom") == 0);
    CHECK(strcmp(lindera_field_type_name(5), "unknown") == 0);

    /* NULL is no definition. */
    CHECK(lindera_field_definition_index(NULL) == 0);
    CHECK(lindera_field_definition_name(NULL).ptr == NULL);
    CHECK(lindera_field_definition_description(NULL).ptr == NULL);
    lindera_field_definition_free(NULL);
    return 0;
}

static int test_metadata_values(void) {
    LinderaMetadata *metadata = lindera_metadata_new();
    LinderaError *error = NULL;

    CHECK(metadata != NULL);
    CHECK(str_is(lindera_metadata_name(metadata), "default"));
    CHECK(str_is(lindera_metadata_encoding(metadata), "UTF-8"));
    CHECK(lindera_metadata_default_word_cost(metadata) == -10000);
    CHECK(lindera_metadata_default_left_context_id(metadata) == 1288);
    CHECK(lindera_metadata_default_right_context_id(metadata) == 1288);
    CHECK(str_is(lindera_metadata_default_field_value(metadata), "*"));
    CHECK(!lindera_metadata_flexible_csv(metadata));
    CHECK(!lindera_metadata_skip_invalid_cost_or_id(metadata));
    CHECK(lindera_metadata_space_penalty_json(metadata).ptr == NULL);

    CHECK(lindera_metadata_set_name(metadata, UTF8("辞書"), &error) == LINDERA_STATUS_OK);
    CHECK(lindera_metadata_set_encoding(metadata, UTF8("EUC-JP"), &error) == LINDERA_STATUS_OK);
    CHECK(lindera_metadata_set_default_word_cost(metadata, -5000, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_metadata_set_default_left_context_id(metadata, 100, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_metadata_set_default_right_context_id(metadata, 200, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_metadata_set_default_field_value(metadata, UTF8("N/A"), &error) == LINDERA_STATUS_OK);
    CHECK(lindera_metadata_set_flexible_csv(metadata, true, &error) == LINDERA_STATUS_OK);
    CHECK(error == NULL);
    CHECK(str_is(lindera_metadata_name(metadata), "辞書"));
    CHECK(str_is(lindera_metadata_encoding(metadata), "EUC-JP"));
    CHECK(lindera_metadata_default_word_cost(metadata) == -5000);
    CHECK(lindera_metadata_default_left_context_id(metadata) == 100);
    CHECK(lindera_metadata_default_right_context_id(metadata) == 200);
    CHECK(str_is(lindera_metadata_default_field_value(metadata), "N/A"));
    CHECK(lindera_metadata_flexible_csv(metadata));
    CHECK(!lindera_metadata_skip_invalid_cost_or_id(metadata));
    CHECK(lindera_metadata_set_skip_invalid_cost_or_id(metadata, true, &error) == LINDERA_STATUS_OK);
    CHECK(lindera_metadata_skip_invalid_cost_or_id(metadata));
    lindera_metadata_free(metadata);

    /* NULL is no metadata. */
    CHECK(lindera_metadata_name(NULL).ptr == NULL);
    CHECK(lindera_metadata_default_word_cost(NULL) == 0);
    CHECK(!lindera_metadata_flexible_csv(NULL));
    CHECK(lindera_metadata_dictionary_schema(NULL) == NULL);
    CHECK(lindera_metadata_set_name(NULL, UTF8("x"), &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "metadata is null"));
    lindera_error_free(error);
    lindera_metadata_free(NULL);
    return 0;
}

static int test_metadata_schemas(void) {
    static const char *const USER_DEFAULT[] = {"surface", "reading", "pronunciation"};
    static const char *const NAMES[] = {"surface", "left_context_id", "right_context_id", "cost", "pos"};
    LinderaMetadata *metadata = lindera_metadata_new();
    LinderaSchema *before;
    LinderaSchema *schema = NULL;
    LinderaSchema *read;
    LinderaStr fields[5];
    LinderaError *error = NULL;
    size_t i;

    /* The schemas are read as copies, which the caller frees. */
    before = lindera_metadata_dictionary_schema(metadata);
    CHECK(before != NULL && lindera_schema_field_count(before) == 13);
    read = lindera_metadata_user_dictionary_schema(metadata);
    CHECK(strs_are(lindera_schema_fields(read), USER_DEFAULT, 3));
    lindera_schema_free(read);

    for (i = 0; i < 5; i++) {
        fields[i] = lend(NAMES[i]);
    }
    CHECK(lindera_schema_new(fields, 5, &schema, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_metadata_set_dictionary_schema(metadata, schema, &error) == LINDERA_STATUS_OK);
    /* The metadata has a copy of the schema. */
    lindera_schema_free(schema);
    read = lindera_metadata_dictionary_schema(metadata);
    CHECK(strs_are(lindera_schema_fields(read), NAMES, 5));
    lindera_schema_free(read);
    /* The copy that was read before is as it was, and so is the other
     * schema. */
    CHECK(lindera_schema_field_count(before) == 13);
    lindera_schema_free(before);
    read = lindera_metadata_user_dictionary_schema(metadata);
    CHECK(strs_are(lindera_schema_fields(read), USER_DEFAULT, 3));
    lindera_schema_free(read);

    schema = NULL;
    CHECK(lindera_schema_new(fields, 2, &schema, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_metadata_set_user_dictionary_schema(metadata, schema, &error) == LINDERA_STATUS_OK);
    lindera_schema_free(schema);
    read = lindera_metadata_user_dictionary_schema(metadata);
    CHECK(strs_are(lindera_schema_fields(read), NAMES, 2));
    lindera_schema_free(read);

    CHECK(lindera_metadata_set_dictionary_schema(metadata, NULL, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "schema is null"));
    lindera_error_free(error);
    lindera_metadata_free(metadata);
    return 0;
}

static int test_metadata_from_json_file(void) {
    static const char *const USER_FIELDS[] = {"surface", "part_of_speech", "reading"};
    LinderaMetadata *metadata = NULL;
    LinderaSchema *schema;
    LinderaError *error = NULL;
    LinderaStatus status;
    LinderaStr json;

    status = lindera_metadata_from_json_file(UTF8(LINDERA_TEST_FIXTURE "/metadata.json"), &metadata, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_metadata_from_json_file", status, error);
        return 1;
    }
    CHECK(str_is(lindera_metadata_name(metadata), "connection_id_mapping"));
    CHECK(lindera_metadata_default_left_context_id(metadata) == 0);
    schema = lindera_metadata_dictionary_schema(metadata);
    CHECK(str_is(lindera_schema_field_name(schema, 4), "part_of_speech"));
    lindera_schema_free(schema);
    schema = lindera_metadata_user_dictionary_schema(metadata);
    CHECK(strs_are(lindera_schema_fields(schema), USER_FIELDS, 3));
    lindera_schema_free(schema);
    CHECK(lindera_metadata_space_penalty_json(metadata).ptr == NULL);
    lindera_metadata_free(metadata);

    /* The metadata of ko-dic ships left-space penalty rules. */
    metadata = NULL;
    status = lindera_metadata_from_json_file(UTF8(LINDERA_TEST_KO_DIC_METADATA), &metadata, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error("lindera_metadata_from_json_file", status, error);
        return 1;
    }
    json = lindera_metadata_space_penalty_json(metadata);
    CHECK(json.ptr != NULL && json.len > 10);
    CHECK(memcmp(json.ptr, "{\"rules\":[", 10) == 0);
    lindera_metadata_free(metadata);

    /* A file that is not there, and one that is no metadata. */
    metadata = NULL;
    CHECK(lindera_metadata_from_json_file(UTF8("/no/such/metadata.json"), &metadata, &error) == LINDERA_STATUS_IO);
    CHECK(metadata == NULL && lindera_error_status(error) == LINDERA_STATUS_IO);
    lindera_error_free(error);
    error = NULL;
    CHECK(lindera_metadata_from_json_file(UTF8(LINDERA_TEST_FIXTURE "/context_id_freq.txt"), &metadata, &error) ==
          LINDERA_STATUS_PARSE);
    CHECK(metadata == NULL && error != NULL);
    lindera_error_free(error);
    return 0;
}

int main(void) {
    CHECK(test_default_schema() == 0);
    CHECK(test_schema() == 0);
    CHECK(test_validate_record() == 0);
    CHECK(test_field_definition() == 0);
    CHECK(test_metadata_values() == 0);
    CHECK(test_metadata_schemas() == 0);
    CHECK(test_metadata_from_json_file() == 0);
    return 0;
}

/* The filters as objects: a character filter and a token filter applied on
 * their own, tokens a program fills itself, and what is freed before what.
 * That the filters give what a tokenizer with them gives is tested with the
 * cases every binding runs (lindera-c/src/token_filter.rs). */

#include "check.h"

/* Makes a character filter. Returns NULL, after printing why, when it
 * fails. */
static LinderaCharacterFilter *character_filter(const char *kind, const char *args) {
    LinderaCharacterFilter *filter = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    status = lindera_character_filter_new((const uint8_t *)kind, strlen(kind), (const uint8_t *)args,
                                          strlen(args), &filter, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error(kind, status, error);
        return NULL;
    }
    return filter;
}

/* Makes a token filter, with its arguments as JSON, or NULL for none.
 * Returns NULL, after printing why, when it fails. */
static LinderaTokenFilter *token_filter(const char *kind, const char *args) {
    LinderaTokenFilter *filter = NULL;
    LinderaError *error = NULL;
    LinderaStatus status;

    status = lindera_token_filter_new((const uint8_t *)kind, strlen(kind), (const uint8_t *)args,
                                      args != NULL ? strlen(args) : 0, &filter, &error);
    if (status != LINDERA_STATUS_OK) {
        print_error(kind, status, error);
        return NULL;
    }
    return filter;
}

/* A string of a token, from a string literal. */
static LinderaStr str(const char *string) {
    LinderaStr value;

    value.ptr = (const uint8_t *)string;
    value.len = strlen(string);
    return value;
}

/* The filtered text needs neither the filter nor the text it was made from. */
static int test_filtered_text(void) {
    LinderaCharacterFilter *filter = character_filter("mapping", "{\"mapping\":{\"㍿\":\"株式会社\"}}");
    LinderaFilteredText *filtered = NULL;
    LinderaOffsetCorrections table = {NULL, 0};
    char text[] = "㍿の本";
    const char original[] = "㍿の本";
    size_t offset;
    size_t i = 0;

    CHECK(filter != NULL);
    CHECK(lindera_character_filter_apply(filter, (const uint8_t *)text, strlen(text), &filtered, NULL) ==
          LINDERA_STATUS_OK);
    memset(text, 'x', sizeof(text) - 1);
    lindera_character_filter_free(filter);

    CHECK(str_is(lindera_filtered_text_text(filtered), "株式会社の本"));
    CHECK(lindera_filtered_text_correct_start_offset(filtered, 0) == 0);
    CHECK(lindera_filtered_text_correct_start_offset(filtered, 12) == 3);
    CHECK(lindera_filtered_text_correct_end_offset(filtered, 12) == 3);
    CHECK(lindera_filtered_text_correct_end_offset(filtered, 18) == 9);
    /* One past the end is the end. */
    CHECK(lindera_filtered_text_correct_start_offset(filtered, 100) == 9);
    CHECK(lindera_filtered_text_correct_end_offset(filtered, 100) == 9);

    /* The table corrects every offset the same way. */
    table = lindera_filtered_text_corrections(filtered);
    CHECK(table.len > 1);
    CHECK(table.corrections[0].offset == 0);
    for (offset = 0; offset <= 18; offset++) {
        if (i + 1 < table.len && table.corrections[i + 1].offset == offset) {
            i++;
        }
        CHECK(table.corrections[i].start + (offset - table.corrections[i].offset) ==
              lindera_filtered_text_correct_start_offset(filtered, offset));
        CHECK(table.corrections[i].end == table.corrections[i].start);
    }
    CHECK(i + 1 == table.len);

    /* In UTF-16, 株式会社 is four units and ㍿ is one: a start inside it is
     * moved to the start of ㍿, and an end to its end. */
    CHECK(lindera_filtered_text_corrections_utf16(filtered, UTF8(original), &table, NULL) == LINDERA_STATUS_OK);
    for (offset = 0, i = 0; offset <= 6; offset++) {
        if (i + 1 < table.len && table.corrections[i + 1].offset == offset) {
            i++;
        }
        CHECK(table.corrections[i].start + (offset - table.corrections[i].offset) ==
              (offset < 4 ? 0 : offset - 3));
        CHECK(table.corrections[i].end + (offset - table.corrections[i].offset) ==
              (offset == 0 ? 0 : (offset < 4 ? 1 : offset - 3)));
    }
    lindera_filtered_text_free(filtered);
    return 0;
}

/* What a filter deleted is before the start of a token, and after its end. */
static int test_deleted_text(void) {
    LinderaCharacterFilter *filter = character_filter("regex", "{\"pattern\":\"</?b>\",\"replacement\":\"\"}");
    LinderaFilteredText *filtered = NULL;
    LinderaOffsetCorrections table = {NULL, 0};
    const char original[] = "<b>東京</b>都";
    size_t offset;
    size_t i = 0;

    CHECK(filter != NULL);
    CHECK(lindera_character_filter_apply(filter, UTF8(original), &filtered, NULL) == LINDERA_STATUS_OK);
    lindera_character_filter_free(filter);
    CHECK(str_is(lindera_filtered_text_text(filtered), "東京都"));
    CHECK(lindera_filtered_text_correct_start_offset(filtered, 0) == 3);
    CHECK(lindera_filtered_text_correct_end_offset(filtered, 0) == 0);
    /* The end of 東京, and the start of 都. */
    CHECK(lindera_filtered_text_correct_end_offset(filtered, 6) == 9);
    CHECK(lindera_filtered_text_correct_start_offset(filtered, 6) == 13);
    CHECK(lindera_filtered_text_correct_start_offset(filtered, 9) == 16);
    CHECK(lindera_filtered_text_correct_end_offset(filtered, 9) == 16);

    /* The table corrects every offset the same way. */
    table = lindera_filtered_text_corrections(filtered);
    for (offset = 0; offset <= 9; offset++) {
        if (i + 1 < table.len && table.corrections[i + 1].offset == offset) {
            i++;
        }
        CHECK(table.corrections[i].start + (offset - table.corrections[i].offset) ==
              lindera_filtered_text_correct_start_offset(filtered, offset));
        CHECK(table.corrections[i].end + (offset - table.corrections[i].offset) ==
              lindera_filtered_text_correct_end_offset(filtered, offset));
    }
    CHECK(i + 1 == table.len);

    /* In UTF-16, 東京 ends at 5 and 都 starts at 9. */
    CHECK(lindera_filtered_text_corrections_utf16(filtered, UTF8(original), &table, NULL) == LINDERA_STATUS_OK);
    for (i = 0; i + 1 < table.len && table.corrections[i + 1].offset <= 2; i++) {
    }
    CHECK(table.corrections[i].end + (2 - table.corrections[i].offset) == 5);
    CHECK(table.corrections[i].start + (2 - table.corrections[i].offset) == 9);
    lindera_filtered_text_free(filtered);
    return 0;
}

/* Each result has copies of all it gives: the result a filter was applied to
 * is freed before the one it gave is read. */
static int test_tokens_of_a_result(void) {
    static const char *const expected[] = {"食べる", "た"};
    LinderaDictionary *dictionary = ipadic_dictionary();
    LinderaTokenizer *tokenizer = NULL;
    LinderaTokenFilter *filter = token_filter("japanese_base_form", NULL);
    LinderaResult *words = NULL;
    LinderaResult *filtered = NULL;
    LinderaTokens tokens = {NULL, 0, {NULL, 0}};
    LinderaTokens base_forms = {NULL, 0, {NULL, 0}};

    CHECK(dictionary != NULL && filter != NULL);
    CHECK(lindera_tokenizer_new(dictionary, NULL, NULL, NULL, 0, &tokenizer, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("食べた"), &words, &tokens, NULL) == LINDERA_STATUS_OK);
    CHECK(tokens.len == 2);
    CHECK(tokens.tokens[0].position_length == 1);
    CHECK(lindera_token_filter_apply(filter, tokens.tokens, tokens.len, dictionary, &filtered, &base_forms,
                                     NULL) == LINDERA_STATUS_OK);
    /* The tokens that were passed in are not changed. */
    CHECK(str_is(tokens.tokens[0].surface, "食べ"));
    lindera_result_free(words);
    lindera_tokenizer_free(tokenizer);
    lindera_token_filter_free(filter);
    lindera_dictionary_free(dictionary);

    CHECK(surfaces_are(base_forms, expected, 2));
    CHECK(base_forms.tokens[0].details_len == 9);
    CHECK(str_is(base_forms.tokens[0].details[0], "動詞"));
    lindera_result_free(filtered);
    return 0;
}

/* A program fills the tokens itself, from what another program gave it. Two
 * numbers become one token, which spans two positions. */
static int test_tokens_of_a_program(void) {
    LinderaDictionary *dictionary = ipadic_dictionary();
    LinderaTokenFilter *filter =
        token_filter("japanese_compound_word", "{\"tags\":[\"名詞,数\"],\"new_tag\":\"複合語\"}");
    LinderaResult *result = NULL;
    LinderaTokens tokens = {NULL, 0, {NULL, 0}};
    LinderaError *error = NULL;
    LinderaStr details[4];
    LinderaToken input[2];
    size_t i;

    CHECK(dictionary != NULL && filter != NULL);
    details[0] = str("名詞");
    details[1] = str("数");
    details[2] = str("*");
    details[3] = str("*");
    memset(input, 0, sizeof(input));
    for (i = 0; i < 2; i++) {
        input[i].surface = str(i == 0 ? "一" : "〇");
        input[i].byte_start = 3 * i;
        input[i].byte_end = 3 * i + 3;
        input[i].position = i;
        input[i].position_length = 1;
        input[i].details = details;
        input[i].details_len = 4;
    }
    input[1].flags = LINDERA_TOKEN_FLAG_UNKNOWN;

    CHECK(lindera_token_filter_apply(filter, input, 2, dictionary, &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.len == 1);
    CHECK(str_is(tokens.tokens[0].surface, "一〇"));
    CHECK(tokens.tokens[0].byte_start == 0 && tokens.tokens[0].byte_end == 6);
    CHECK(tokens.tokens[0].position == 0 && tokens.tokens[0].position_length == 2);
    CHECK(str_is(tokens.tokens[0].details[0], "複合語"));
    lindera_result_free(result);

    /* No token is a list like any other. */
    CHECK(lindera_token_filter_apply(filter, NULL, 0, dictionary, &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(result != NULL && tokens.len == 0);
    lindera_result_free(result);

    /* A token that cannot be one is refused, with its index. */
    input[1].position_length = 0;
    CHECK(lindera_token_filter_apply(filter, input, 2, dictionary, &result, &tokens, &error) ==
          LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(str_is(lindera_error_message(error), "token 1 (\"〇\") has the position length 0"));
    lindera_error_free(error);
    CHECK(result == NULL && tokens.len == 0);

    lindera_token_filter_free(filter);
    lindera_dictionary_free(dictionary);
    return 0;
}

/* A program whose strings count UTF-16 passes these offsets next to those in
 * bytes, which it may not have. */
static int test_tokens_in_utf16(void) {
    LinderaDictionary *dictionary = ipadic_dictionary();
    LinderaTokenFilter *filter = token_filter("japanese_compound_word", "{\"tags\":[\"名詞,数\"]}");
    LinderaResult *result = NULL;
    LinderaUtf16Tokens tokens = {{NULL, 0, {NULL, 0}}, NULL};
    LinderaUtf16Range ranges[2] = {{1, 2}, {2, 3}};
    LinderaStr details[4];
    LinderaToken input[2];
    size_t i;

    CHECK(dictionary != NULL && filter != NULL);
    details[0] = str("名詞");
    details[1] = str("数");
    details[2] = str("*");
    details[3] = str("*");
    memset(input, 0, sizeof(input));
    for (i = 0; i < 2; i++) {
        input[i].surface = str(i == 0 ? "一" : "〇");
        input[i].byte_start = 3 * i + 3;
        input[i].byte_end = 3 * i + 6;
        input[i].position = i;
        input[i].position_length = 1;
        input[i].details = details;
        input[i].details_len = 4;
    }
    CHECK(lindera_token_filter_apply_utf16(filter, input, ranges, 2, dictionary, &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.tokens.len == 1);
    CHECK(str_is(tokens.tokens.tokens[0].surface, "一〇"));
    CHECK(tokens.tokens.tokens[0].byte_start == 3 && tokens.tokens.tokens[0].byte_end == 9);
    CHECK(tokens.ranges[0].start == 1 && tokens.ranges[0].end == 3);
    lindera_result_free(result);

    input[0].byte_start = LINDERA_NO_OFFSET;
    input[0].byte_end = LINDERA_NO_OFFSET;
    CHECK(lindera_token_filter_apply_utf16(filter, input, ranges, 2, dictionary, &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(tokens.tokens.len == 1);
    CHECK(tokens.tokens.tokens[0].byte_start == LINDERA_NO_OFFSET);
    CHECK(tokens.tokens.tokens[0].byte_end == LINDERA_NO_OFFSET);
    CHECK(tokens.ranges[0].start == 1 && tokens.ranges[0].end == 3);
    lindera_result_free(result);

    lindera_token_filter_free(filter);
    lindera_dictionary_free(dictionary);
    return 0;
}

/* A builder takes what it needs of the objects, which are freed before the
 * tokenizer is built. */
static int test_objects_of_a_builder(void) {
    static const char *const expected[] = {"東京スカイツリー"};
    LinderaDictionary *dictionary = ipadic_dictionary();
    LinderaUserDictionary *user_dictionary = NULL;
    LinderaCharacterFilter *normalize = character_filter("unicode_normalize", "{\"kind\":\"nfkc\"}");
    LinderaTokenFilter *keep = token_filter("japanese_keep_tags", "{\"tags\":[\"カスタム名詞\"]}");
    LinderaTokenizerBuilder *builder = NULL;
    LinderaTokenizer *tokenizer = NULL;
    LinderaResult *result = NULL;
    LinderaTokens tokens = {NULL, 0, {NULL, 0}};

    CHECK(dictionary != NULL && normalize != NULL && keep != NULL);
    CHECK(lindera_user_dictionary_load_for((const uint8_t *)LINDERA_TEST_USER_DICTIONARY,
                                           strlen(LINDERA_TEST_USER_DICTIONARY), dictionary, &user_dictionary,
                                           NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_builder_new(&builder, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_builder_set_dictionary_instance(builder, dictionary, NULL) == LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_builder_set_user_dictionary_instance(builder, user_dictionary, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_builder_append_character_filter_instance(builder, normalize, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(lindera_tokenizer_builder_append_token_filter_instance(builder, keep, NULL) == LINDERA_STATUS_OK);
    lindera_token_filter_free(keep);
    lindera_character_filter_free(normalize);
    lindera_user_dictionary_free(user_dictionary);
    lindera_dictionary_free(dictionary);

    tokenizer = build_and_free(builder);
    CHECK(tokenizer != NULL);
    CHECK(lindera_tokenizer_tokenize(tokenizer, UTF8("東京ｽｶｲﾂﾘｰの最寄り駅"), &result, &tokens, NULL) ==
          LINDERA_STATUS_OK);
    CHECK(surfaces_are(tokens, expected, 1));
    CHECK(tokens.tokens[0].byte_start == 0 && tokens.tokens[0].byte_end == 24);
    lindera_result_free(result);
    lindera_tokenizer_free(tokenizer);
    return 0;
}

/* What makes no filter fails when it is made, and stores nothing. */
static int test_no_filter(void) {
    LinderaCharacterFilter *character = NULL;
    LinderaTokenFilter *token = NULL;
    LinderaError *error = NULL;

    CHECK(lindera_character_filter_new(UTF8("no_such_filter"), NULL, 0, &character, &error) !=
          LINDERA_STATUS_OK);
    CHECK(character == NULL && error != NULL);
    lindera_error_free(error);
    error = NULL;
    CHECK(lindera_token_filter_new(UTF8("no_such_filter"), NULL, 0, &token, &error) != LINDERA_STATUS_OK);
    CHECK(token == NULL && error != NULL);
    lindera_error_free(error);

    lindera_character_filter_free(NULL);
    lindera_filtered_text_free(NULL);
    lindera_token_filter_free(NULL);
    CHECK(lindera_filtered_text_text(NULL).ptr == NULL);
    CHECK(lindera_filtered_text_correct_start_offset(NULL, 3) == 0);
    CHECK(lindera_filtered_text_correct_end_offset(NULL, 3) == 0);
    CHECK(lindera_filtered_text_corrections(NULL).len == 0);
    return 0;
}

int main(void) {
    CHECK(test_filtered_text() == 0);
    CHECK(test_deleted_text() == 0);
    CHECK(test_tokens_of_a_result() == 0);
    CHECK(test_tokens_of_a_program() == 0);
    CHECK(test_tokens_in_utf16() == 0);
    CHECK(test_objects_of_a_builder() == 0);
    CHECK(test_no_filter() == 0);
    return 0;
}

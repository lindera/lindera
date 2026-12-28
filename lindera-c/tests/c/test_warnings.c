/* A mistake in a configuration is a warning on the standard error (#1728).
 * CTest compares what this program writes there; see CMakeLists.txt.
 */

#include "check.h"

int main(void) {
    LinderaTokenizerBuilder *builder = NULL;
    LinderaTokenFilter *filter = NULL;

    CHECK(lindera_tokenizer_builder_from_config(UTF8("{\"token_filter\": []}"), &builder, NULL) ==
          LINDERA_STATUS_OK);
    lindera_tokenizer_builder_free(builder);
    CHECK(lindera_token_filter_new(UTF8("length"), UTF8("{\"minimum\": 2}"), &filter, NULL) == LINDERA_STATUS_OK);
    lindera_token_filter_free(filter);
    return 0;
}

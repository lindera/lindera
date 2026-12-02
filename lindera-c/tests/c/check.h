/* What the C tests of lindera-c share. */

#ifndef LINDERA_TESTS_CHECK_H
#define LINDERA_TESTS_CHECK_H

#include <stdio.h>
#include <string.h>

#include "lindera.h"

/* The function of the feature `test-hooks`, which is in no header: it panics
 * inside the guard every exported function runs in. */
LinderaStatus lindera_test_panic(LinderaError **error);

/* Fails the test, with the place and the condition, when the condition does
 * not hold. For `int main(void)` and for functions that return 0 on success. */
#define CHECK(condition)                                                    \
    do {                                                                    \
        if (!(condition)) {                                                 \
            fprintf(stderr, "%s:%d: CHECK(%s) failed\n", __FILE__, __LINE__, \
                    #condition);                                            \
            return 1;                                                       \
        }                                                                   \
    } while (0)

/* A string literal as the two arguments a function takes for text. */
#define TEXT(literal) (const uint8_t *)(literal), (sizeof(literal) - 1)

/* Tells whether a string of the library is the bytes of a C string. */
static int str_is(LinderaStr string, const char *expected) {
    size_t expected_len = strlen(expected);
    return string.ptr != NULL && string.len == expected_len &&
           memcmp(string.ptr, expected, expected_len) == 0;
}

#endif /* LINDERA_TESTS_CHECK_H */

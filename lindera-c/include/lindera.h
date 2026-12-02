/*
 * lindera.h: the C API of Lindera, a morphological analysis library.
 *
 * The rules every function follows:
 *
 * - An object is an opaque struct behind a pointer. The functions that end in
 *   _new, _load, _from_* or _build make one, and lindera_<type>_free frees it.
 *   Freeing NULL does nothing. No other function takes the ownership of an
 *   argument.
 * - A function that can fail returns a LinderaStatus (LINDERA_STATUS_OK is 0)
 *   and takes `LinderaError **error` as its last argument. When it fails and
 *   `error` is not NULL, it stores an error object there, which the caller
 *   frees with lindera_error_free. Nothing is kept per thread.
 * - Text goes in as a pointer and a length: UTF-8, with no NUL needed at the
 *   end. Text that is not UTF-8 is LINDERA_STATUS_INVALID_ARGUMENT.
 * - Text comes out as a LinderaStr, which borrows from the object it was read
 *   from: it is valid until that object is freed, and does not end with a
 *   NUL. Only static text (a version, the name of a status) is a
 *   `const char *`.
 * - Any thread may use or free any object. Functions that take a `const`
 *   pointer may run at the same time on the same object; the others need the
 *   caller to keep them apart.
 * - A panic inside the library does not leave it: the function returns
 *   LINDERA_STATUS_PANIC, or the value its comment gives.
 *
 * The interface is experimental: it can change in a minor version of
 * Lindera, and LINDERA_ABI_VERSION changes with it. Compare
 * lindera_abi_version() with LINDERA_ABI_VERSION when the program starts.
 */

#ifndef LINDERA_H
#define LINDERA_H

/* Made by cbindgen from the sources of lindera-c (make header-lindera-c). Do not edit. */

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

/**
 * The major version of Lindera this header belongs to.
 */
#define LINDERA_VERSION_MAJOR 7

/**
 * The minor version of Lindera this header belongs to.
 */
#define LINDERA_VERSION_MINOR 3

/**
 * The patch version of Lindera this header belongs to.
 */
#define LINDERA_VERSION_PATCH 0

/**
 * The version of the binary interface this header describes. A library
 * agrees with the header when `lindera_abi_version` returns this value. It
 * changes when a function is removed or changes its arguments, or when a
 * struct or a constant of the header changes.
 */
#define LINDERA_ABI_VERSION 1

/**
 * An error: the status of the failed call and a message. A function gives
 * one through its `error` argument, and `lindera_error_free` frees it.
 */
typedef struct LinderaError LinderaError;

/**
 * A builder of a tokenizer: it collects the settings, and a tokenizer is
 * built from them. `lindera_tokenizer_builder_new` makes one and
 * `lindera_tokenizer_builder_free` frees it.
 */
typedef struct LinderaTokenizerBuilder LinderaTokenizerBuilder;

/**
 * What a function that can fail returns: `LINDERA_STATUS_OK`, or the kind
 * of the failure (one of the `LINDERA_STATUS_*` constants).
 */
typedef uint32_t LinderaStatus;

/**
 * A string the library lends: `len` bytes of UTF-8 at `ptr`, with no NUL at
 * the end. It is valid until the object it was read from is freed. `ptr` is
 * null, and `len` is 0, when there is no string.
 */
typedef struct LinderaStr {
    /**
     * The first byte, or null when there is no string.
     */
    const uint8_t *ptr;
    /**
     * The number of bytes.
     */
    size_t len;
} LinderaStr;

/**
 * The call succeeded.
 */
#define LINDERA_STATUS_OK 0

/**
 * An argument is not valid.
 */
#define LINDERA_STATUS_INVALID_ARGUMENT 1

/**
 * A dictionary could not be found, loaded or resolved.
 */
#define LINDERA_STATUS_DICTIONARY 2

/**
 * A tokenizer or another component could not be built.
 */
#define LINDERA_STATUS_BUILD 3

/**
 * An input or output operation failed.
 */
#define LINDERA_STATUS_IO 4

/**
 * Data could not be parsed or decoded.
 */
#define LINDERA_STATUS_PARSE 5

/**
 * A schema or a record is not valid.
 */
#define LINDERA_STATUS_VALIDATION 6

/**
 * A failure of no other kind.
 */
#define LINDERA_STATUS_RUNTIME 7

/**
 * The library panicked, which is a bug of the library. What the call did
 * before the panic is not undone; the objects it was given can still be
 * freed.
 */
#define LINDERA_STATUS_PANIC 8

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

/**
 * Frees an error. Null does nothing.
 *
 * # Safety
 *
 * `error` is null or an error a function of this library gave, which was
 * not freed before.
 */
void lindera_error_free(struct LinderaError *error);

/**
 * The status of an error: the one the failed call returned.
 * `LINDERA_STATUS_OK` for null.
 *
 * # Safety
 *
 * `error` is null or an error that was not freed.
 */
LinderaStatus lindera_error_status(const struct LinderaError *error);

/**
 * The message of an error. It is valid until the error is freed. No string
 * for null.
 *
 * # Safety
 *
 * `error` is null or an error that was not freed.
 */
struct LinderaStr lindera_error_message(const struct LinderaError *error);

/**
 * The name of a status, in lower case (`"ok"`, `"invalid_argument"`,
 * `"dictionary"`, `"build"`, `"io"`, `"parse"`, `"validation"`,
 * `"runtime"`, `"panic"`), or `"unknown"` for a value that is no status. The
 * text ends with a NUL and is static.
 */
const char *lindera_status_name(LinderaStatus status);

/**
 * Makes a builder with the default settings, and stores it in `out`.
 *
 * # Safety
 *
 * `out` is null or a pointer the function may write a pointer through;
 * `error` too.
 */
LinderaStatus lindera_tokenizer_builder_new(struct LinderaTokenizerBuilder **out,
                                            struct LinderaError **error);

/**
 * Frees a builder. Null does nothing.
 *
 * # Safety
 *
 * `builder` is null or a builder a function of this library gave, which was
 * not freed before.
 */
void lindera_tokenizer_builder_free(struct LinderaTokenizerBuilder *builder);

/**
 * The version of Lindera, as text that ends with a NUL (for example
 * `"7.3.0"`). The text is static.
 */
const char *lindera_version(void);

/**
 * The version of Lindera as one number: `major * 10000 + minor * 100 +
 * patch` (70300 for 7.3.0), which is
 * `LINDERA_VERSION_MAJOR * 10000 + LINDERA_VERSION_MINOR * 100 +
 * LINDERA_VERSION_PATCH` of the header the library was built with.
 */
uint32_t lindera_version_number(void);

/**
 * The version of the binary interface of the library. A program compares it
 * with `LINDERA_ABI_VERSION` of the header it was compiled with, and does
 * not use a library that returns another value.
 */
uint32_t lindera_abi_version(void);

/**
 * Tells whether the library was built with a feature: `"train"`,
 * `"dependency"`, `"embed-<dictionary>"` (for example `"embed-ipadic"`) or
 * `"embed-dependency-<dictionary>"`.
 * The library has the same functions in every build; one that needs a
 * feature the build lacks returns `LINDERA_STATUS_RUNTIME`.
 *
 * `name` is `name_len` bytes of UTF-8. `false` for a name that is no
 * feature.
 *
 * # Safety
 *
 * `name` is null with a `name_len` of 0, or points to `name_len` readable
 * bytes.
 */
bool lindera_has_feature(const uint8_t *name, size_t name_len);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* LINDERA_H */

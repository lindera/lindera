//go:build lindera_test_library

package lindera

/*
#include <stdlib.h>
#include <string.h>
#include "lindera.h"

// The function of the feature `test-hooks` of lindera-c, which is in no
// header: it panics inside the guard every exported function runs in.
LinderaStatus lindera_test_panic(LinderaError **error);
*/
import "C"

// libraryPanic makes the library panic, and returns the error of the call.
// It is for the tests of the package, and is here because a test file cannot
// use cgo. The build tag lindera_test_library is for a library built with the
// feature `test-hooks`, as the tests of the repository build it: without the
// tag the file is no part of the package.
func libraryPanic() error {
	var cerr *C.LinderaError
	status := C.lindera_test_panic(&cerr)
	return takeError(status, cerr)
}

// batchThatPanics runs a call on several texts that panics before it
// reaches the library, as a check of cgo does. It is for the tests, and is
// here because a test file cannot name the types of C.
func batchThatPanics(t *Tokenizer, texts []string) error {
	return t.batch(texts, func(handle, *C.LinderaStr, C.size_t, **C.LinderaError) C.LinderaStatus {
		panic("a panic in a call on several texts")
	})
}

// spoilMemory leaves bytes that are not 0 in C memory of a size and frees
// it, so that the next allocation of that size is likely to get them. It is
// for the tests, and is here because a test file cannot use cgo.
func spoilMemory(size int) {
	memory := C.malloc(C.size_t(size))
	C.memset(memory, 0xff, C.size_t(size))
	C.free(memory)
}

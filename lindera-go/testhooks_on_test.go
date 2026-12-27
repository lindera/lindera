//go:build lindera_test_library

package lindera

import "testing"

// testLibrary says that the library is the one the tests of the repository
// build: from the sources the module is in, with the embedded IPADIC and the
// feature `test-hooks`.
const testLibrary = true

// testPanic makes the library panic, and returns the error of the call.
func testPanic(testing.TB) error {
	return libraryPanic()
}

// testBatchThatPanics runs a call on several texts that panics, and takes
// the panic.
func testBatchThatPanics(t testing.TB, tokenizer *Tokenizer, texts []string) {
	t.Helper()
	defer func() {
		if recover() == nil {
			t.Errorf("the call on several texts did not panic")
		}
	}()
	_ = batchThatPanics(tokenizer, texts)
}

// testSpoiledMemory leaves bytes that are not 0 in C memory of a size, which
// is free after the call.
func testSpoiledMemory(_ testing.TB, size int) {
	spoilMemory(size)
}

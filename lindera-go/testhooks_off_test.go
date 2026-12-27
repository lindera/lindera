//go:build !lindera_test_library

package lindera

import "testing"

// testLibrary says that the library is not known to be the one the tests of
// the repository build.
const testLibrary = false

// testPanic skips the test: the library has the function that panics only
// with the feature `test-hooks`, and the build tag lindera_test_library says
// that it has.
func testPanic(t testing.TB) error {
	t.Skip("the build tag lindera_test_library is not set")
	return nil
}

// testBatchThatPanics skips the test: the function that panics in a call on
// several texts is in a file of the build tag lindera_test_library.
func testBatchThatPanics(t testing.TB, _ *Tokenizer, _ []string) {
	t.Skip("the build tag lindera_test_library is not set")
}

// testSpoiledMemory skips the test: the function that leaves bytes in C
// memory is in a file of the build tag lindera_test_library.
func testSpoiledMemory(t testing.TB, _ int) {
	t.Skip("the build tag lindera_test_library is not set")
}

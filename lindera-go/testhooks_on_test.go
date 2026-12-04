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

//go:build linux

package lindera

import (
	"os"
	"runtime"
	"runtime/debug"
	"strconv"
	"strings"
	"testing"
)

// The memory of the library is not seen by the garbage collector of Go: an
// object the package forgets to free stays for good. These tests call what
// makes such objects many times, and fail when the memory of the process
// has grown by what the objects would take if none were freed. They read the
// resident memory from /proc, so they are for Linux.

// residentMemory is the resident memory of the process, in bytes.
func residentMemory(t *testing.T) int64 {
	t.Helper()
	data, err := os.ReadFile("/proc/self/statm")
	if err != nil {
		t.Fatal(err)
	}
	fields := strings.Fields(string(data))
	if len(fields) < 2 {
		t.Fatalf("/proc/self/statm has %q", data)
	}
	pages, err := strconv.ParseInt(fields[1], 10, 64)
	if err != nil {
		t.Fatal(err)
	}
	return pages * int64(os.Getpagesize())
}

// growth is how much the resident memory grows over the calls. A tenth as
// many calls run first, which make what is made once (the copies of a
// tokenizer, the buffers of the library).
func growth(t *testing.T, calls int, call func()) int64 {
	t.Helper()
	for range calls / 10 {
		call()
	}
	runtime.GC()
	debug.FreeOSMemory()
	before := residentMemory(t)
	for range calls {
		call()
	}
	runtime.GC()
	debug.FreeOSMemory()
	return residentMemory(t) - before
}

const mebibyte = 1 << 20

// The result of each call of Tokenize is freed.
func TestTokenizeFreesItsResults(t *testing.T) {
	tokenizer := testTokenizer(t)
	text := strings.Repeat("東京都に住んでいます。すもももももももものうち。", 6)
	grown := growth(t, 20000, func() {
		if _, err := tokenizer.Tokenize(text); err != nil {
			t.Fatal(err)
		}
	})
	t.Logf("the memory grew by %.1f MiB over 20000 calls", float64(grown)/mebibyte)
	if grown > 32*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over 20000 calls of Tokenize: the results are not freed", float64(grown)/mebibyte)
	}
}

// The error object of each failure is freed.
func TestAFailureFreesItsError(t *testing.T) {
	grown := growth(t, 200000, func() {
		if _, err := LoadDictionary("/no/such/dictionary"); err == nil {
			t.Fatal("a dictionary was loaded from a path that is not there")
		}
	})
	t.Logf("the memory grew by %.1f MiB over 200000 failures", float64(grown)/mebibyte)
	if grown > 16*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over 200000 failures: the errors are not freed", float64(grown)/mebibyte)
	}
}

// Close frees a tokenizer, with its copies, and a builder.
func TestCloseFreesTheTokenizerAndTheBuilder(t *testing.T) {
	dictionary := testDictionary(t)
	grown := growth(t, 200, func() {
		builder := NewTokenizerBuilder().SetDictionary(dictionary)
		tokenizer, err := builder.Build()
		if err != nil {
			t.Fatal(err)
		}
		if _, err := tokenizer.Tokenize("東京都"); err != nil {
			t.Fatal(err)
		}
		tokenizer.Close()
		builder.Close()
	})
	t.Logf("the memory grew by %.1f MiB over 200 tokenizers", float64(grown)/mebibyte)
	if grown > 32*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over 200 tokenizers: Close does not free them", float64(grown)/mebibyte)
	}
}

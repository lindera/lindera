package lindera

import (
	"strings"
	"testing"
)

// A paragraph of 432 bytes.
var benchmarkText = strings.Repeat("東京都に住んでいます。すもももももももものうち。", 6)

// One goroutine: the two calls of C, the copy of the tokens, and the lending
// of the handle.
func BenchmarkTokenize(b *testing.B) {
	tokenizer := testTokenizer(b)
	b.SetBytes(int64(len(benchmarkText)))
	b.ReportAllocs()
	for b.Loop() {
		if _, err := tokenizer.Tokenize(benchmarkText); err != nil {
			b.Fatal(err)
		}
	}
}

// Goroutines with one tokenizer: GOMAXPROCS of them (`-cpu` sets it). The
// time of an operation falls with the number of CPUs when the calls run in
// parallel.
func BenchmarkTokenizeParallel(b *testing.B) {
	tokenizer := testTokenizer(b)
	b.SetBytes(int64(len(benchmarkText)))
	b.ReportAllocs()
	b.RunParallel(func(pb *testing.PB) {
		for pb.Next() {
			if _, err := tokenizer.Tokenize(benchmarkText); err != nil {
				b.Error(err)
				return
			}
		}
	})
}

// Goroutines with one handle: what the calls cost when they take turns, as
// they do on one tokenizer of the library.
func BenchmarkTokenizeParallelOneHandle(b *testing.B) {
	tokenizer := testTokenizer(b)
	tokenizer.handles.limit = 1
	b.SetBytes(int64(len(benchmarkText)))
	b.ReportAllocs()
	b.RunParallel(func(pb *testing.PB) {
		for pb.Next() {
			if _, err := tokenizer.Tokenize(benchmarkText); err != nil {
				b.Error(err)
				return
			}
		}
	})
}

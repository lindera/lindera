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

// The surfaces alone: what the details cost is the difference from
// BenchmarkTokenize.
func BenchmarkTokenizeSurfaces(b *testing.B) {
	tokenizer := testTokenizer(b)
	b.SetBytes(int64(len(benchmarkText)))
	b.ReportAllocs()
	for b.Loop() {
		if _, err := tokenizer.TokenizeSurfaces(benchmarkText); err != nil {
			b.Fatal(err)
		}
	}
}

// Several texts in one call, on the threads of the library: 1024 paragraphs,
// 442 kB. The library runs a batch on one thread for each 16 KiB of its
// texts, up to the number of threads the system reports; `-cpu` does not
// change that number.
func BenchmarkTokenizeBatch(b *testing.B) {
	tokenizer := testTokenizer(b)
	texts := make([]string, 1024)
	for i := range texts {
		texts[i] = benchmarkText
	}
	b.SetBytes(int64(len(texts) * len(benchmarkText)))
	b.ReportAllocs()
	for b.Loop() {
		if _, err := tokenizer.TokenizeBatch(texts); err != nil {
			b.Fatal(err)
		}
	}
}

// The same texts on one thread: what a text costs in a batch, to compare
// with BenchmarkTokenize.
func BenchmarkTokenizeBatchOneThread(b *testing.B) {
	tokenizer := testTokenizer(b)
	texts := make([]string, 1024)
	for i := range texts {
		texts[i] = benchmarkText
	}
	b.SetBytes(int64(len(texts) * len(benchmarkText)))
	b.ReportAllocs()
	for b.Loop() {
		if _, err := tokenizer.TokenizeBatch(texts, WithMaxThreads(1)); err != nil {
			b.Fatal(err)
		}
	}
}

// shortTexts are n sentences of 21 bytes, each a string of its own on the
// heap, as the texts of a program are.
func shortTexts(n int) []string {
	texts := make([]string, n)
	for i := range texts {
		texts[i] = strings.Clone("東京都に住む。")
	}
	return texts
}

// Many short texts in one call: 4096 sentences. What it costs to pass the
// texts to the library weighs most here.
func BenchmarkTokenizeBatchShortTexts(b *testing.B) {
	tokenizer := testTokenizer(b)
	texts := shortTexts(4096)
	b.SetBytes(int64(len(texts) * len(texts[0])))
	b.ReportAllocs()
	for b.Loop() {
		if _, err := tokenizer.TokenizeBatch(texts); err != nil {
			b.Fatal(err)
		}
	}
}

// What it costs to pass those texts to the library, without the call: the
// block of C memory with the array of the strings and the copy of their
// bytes is made and freed.
func BenchmarkBatchTextsArgument(b *testing.B) {
	texts := shortTexts(4096)
	b.ReportAllocs()
	for b.Loop() {
		array, free := textsArg(texts)
		if len(array) != len(texts) {
			b.Fatal("the array has not a string for each text")
		}
		free()
	}
}

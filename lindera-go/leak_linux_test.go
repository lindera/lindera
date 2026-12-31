//go:build linux

package lindera

import (
	"errors"
	"fmt"
	"os"
	"runtime"
	"runtime/debug"
	"slices"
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

// The results of the other forms of tokenizing are freed.
func TestTheOtherFormsFreeTheirResults(t *testing.T) {
	tokenizer := testTokenizer(t)
	text := strings.Repeat("東京都に住んでいます。すもももももももものうち。", 6)
	texts := []string{text, text, text, text}
	for _, c := range []struct {
		name  string
		calls int
		call  func() error
	}{
		{"TokenizeSurfaces", 12000, func() error { _, err := tokenizer.TokenizeSurfaces(text); return err }},
		{"TokenizeNBest", 1000, func() error { _, err := tokenizer.TokenizeNBest(text, 3); return err }},
		{"TokenizeBatch", 600, func() error { _, err := tokenizer.TokenizeBatch(texts); return err }},
		{"TokenizeSurfacesBatch", 3500, func() error { _, err := tokenizer.TokenizeSurfacesBatch(texts); return err }},
		{"TokenizeNBestBatch", 200, func() error { _, err := tokenizer.TokenizeNBestBatch(texts, 3); return err }},
	} {
		grown := growth(t, c.calls, func() {
			if err := c.call(); err != nil {
				t.Fatal(err)
			}
		})
		t.Logf("%s: the memory grew by %.1f MiB over %d calls", c.name, float64(grown)/mebibyte, c.calls)
		if grown > 16*mebibyte {
			t.Errorf("the memory grew by %.1f MiB over %d calls of %s: the results are not freed", float64(grown)/mebibyte, c.calls, c.name)
		}
	}
}

// The copy of the texts of a batch, which is C memory, is freed after the
// call.
func TestTheCopyOfTheTextsOfABatchIsFreed(t *testing.T) {
	text := strings.Repeat("東京都に住んでいます。すもももももももものうち。", 6)
	texts := []string{text, text, text, text}
	const calls = 100000
	grown := growth(t, calls, func() {
		array, free := textsArg(texts)
		if len(array) != len(texts) {
			t.Fatal("the array has not a string for each text")
		}
		free()
	})
	t.Logf("the memory grew by %.1f MiB over %d copies", float64(grown)/mebibyte, calls)
	if grown > 16*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over %d copies of the texts of a batch: they are not freed", float64(grown)/mebibyte, calls)
	}
}

// The modes and the penalties of the library, which a Mode makes for a call,
// are freed after it.
func TestModesFreeWhatTheyMake(t *testing.T) {
	builder := ipadicBuilder(t)
	defer builder.Close()
	custom := DecomposeModeWithPenalty(Penalty{KanjiPenaltyLengthThreshold: 3, OtherPenaltyLengthThreshold: 5})
	const calls = 600000
	grown := growth(t, calls, func() {
		if _, err := DefaultPenalty(); err != nil {
			t.Fatal(err)
		}
		if _, err := ParseMode("decompose"); err != nil {
			t.Fatal(err)
		}
		if _, err := ParseMode("search"); err == nil {
			t.Fatal("search is a mode")
		}
		if DecomposeMode().String() != "decompose" {
			t.Fatal("the decompose mode has another name")
		}
		if _, ok := DecomposeMode().Penalty(); !ok {
			t.Fatal("the decompose mode has no penalty")
		}
		if custom.Equal(DecomposeMode()) {
			t.Fatal("two modes with other penalties are equal")
		}
		if err := builder.SetMode(custom).Err(); err != nil {
			t.Fatal(err)
		}
	})
	t.Logf("the memory grew by %.1f MiB over %d rounds", float64(grown)/mebibyte, calls)
	if grown > 8*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over %d rounds: the modes or the penalties are not freed", float64(grown)/mebibyte, calls)
	}
}

// What the filters give is freed, and so is the copy of the tokens a token
// filter is given, after a success and after a failure.
func TestFiltersFreeTheirResults(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	normalize := newCharacterFilter(t, "unicode_normalize", map[string]any{"kind": "nfkc"})
	lowercase := newTokenFilter(t, "lowercase", nil)
	text := strings.Repeat("㍿に住んでいます。すもももももももものうち。", 6)
	tokens := tokenize(t, testTokenizer(t), text)
	notTokens := append(slices.Clone(tokens), Token{ByteStart: 2, ByteEnd: 1})
	for _, c := range []struct {
		name  string
		calls int
		call  func() error
	}{
		{"CharacterFilter.Apply", 60000, func() error { _, err := normalize.Apply(text); return err }},
		{"TokenFilter.Apply", 6000, func() error { _, err := lowercase.Apply(tokens, dictionary); return err }},
		{"TokenFilter.Apply of tokens that cannot be", 6000, func() error {
			if _, err := lowercase.Apply(notTokens, dictionary); !errors.Is(err, ErrInvalidArgument) {
				return fmt.Errorf("err = %v, want an invalid argument", err)
			}
			return nil
		}},
	} {
		grown := growth(t, c.calls, func() {
			if err := c.call(); err != nil {
				t.Fatal(err)
			}
		})
		t.Logf("%s: the memory grew by %.1f MiB over %d calls", c.name, float64(grown)/mebibyte, c.calls)
		if grown > 16*mebibyte {
			t.Errorf("the memory grew by %.1f MiB over %d calls of %s: the results or the tokens are not freed", float64(grown)/mebibyte, c.calls, c.name)
		}
	}
}

// Close frees a filter.
func TestCloseFreesTheFilters(t *testing.T) {
	for _, c := range []struct {
		name string
		call func() (interface{ Close() error }, error)
	}{
		{"character filters", func() (interface{ Close() error }, error) { return largeCharacterFilter() }},
		{"token filters", func() (interface{ Close() error }, error) { return largeTokenFilter() }},
	} {
		const calls = 2000
		grown := growth(t, calls, func() {
			filter, err := c.call()
			if err != nil {
				t.Fatal(err)
			}
			filter.Close()
		})
		t.Logf("the memory grew by %.1f MiB over %d %s", float64(grown)/mebibyte, calls, c.name)
		if grown > 16*mebibyte {
			t.Errorf("the memory grew by %.1f MiB over %d %s: Close does not free them", float64(grown)/mebibyte, calls, c.name)
		}
	}
}

// largeText is an argument of a filter that takes some memory: a filter has
// a copy of it.
var largeText = strings.Repeat("x", 20000)

// largeCharacterFilter makes a character filter of about 20 KiB, which the
// caller closes, or leaves to the garbage collector.
func largeCharacterFilter() (*CharacterFilter, error) {
	return NewCharacterFilter("regex", map[string]any{"pattern": "a+", "replacement": largeText})
}

// largeTokenFilter makes a token filter of about 20 KiB, as
// largeCharacterFilter does.
func largeTokenFilter() (*TokenFilter, error) {
	return NewTokenFilter("stop_words", map[string]any{"words": []string{largeText}})
}

// Close frees a user dictionary.
func TestCloseFreesTheUserDictionary(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	file := userDictionaryFile(t)
	const calls = 700
	grown := growth(t, calls, func() {
		userDictionary, err := LoadUserDictionaryFor(file, dictionary)
		if err != nil {
			t.Fatal(err)
		}
		userDictionary.Close()
	})
	t.Logf("the memory grew by %.1f MiB over %d user dictionaries", float64(grown)/mebibyte, calls)
	if grown > 16*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over %d user dictionaries: Close does not free them", float64(grown)/mebibyte, calls)
	}
}

// Close frees a dictionary, of which the library has a copy when it is
// loaded from the contents of its files.
func TestCloseFreesADictionaryFromBytes(t *testing.T) {
	files := contentsOf(t, builtDictionary(t))
	const calls = 300
	grown := growth(t, calls, func() {
		dictionary, err := LoadDictionaryFromBytes(files)
		if err != nil {
			t.Fatal(err)
		}
		dictionary.Close()
	})
	t.Logf("the memory grew by %.1f MiB over %d dictionaries", float64(grown)/mebibyte, calls)
	if grown > 16*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over %d dictionaries: Close does not free them", float64(grown)/mebibyte, calls)
	}
}

// Close frees a tokenizer that was made from a dictionary, with a mode and a
// user dictionary.
func TestCloseFreesTheTokenizerOfADictionary(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	userDictionary, err := LoadUserDictionaryFor(userDictionaryFile(t), dictionary)
	if err != nil {
		t.Fatal(err)
	}
	defer userDictionary.Close()
	const calls = 2000
	grown := growth(t, calls, func() {
		tokenizer, err := NewTokenizer(dictionary, WithMode(DecomposeMode()), WithUserDictionary(userDictionary))
		if err != nil {
			t.Fatal(err)
		}
		if _, err := tokenizer.Tokenize("東京スカイツリー"); err != nil {
			t.Fatal(err)
		}
		tokenizer.Close()
	})
	t.Logf("the memory grew by %.1f MiB over %d tokenizers", float64(grown)/mebibyte, calls)
	if grown > 32*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over %d tokenizers: Close does not free them", float64(grown)/mebibyte, calls)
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

// The definition of a field, which the library makes for a call of Field,
// is freed after it.
func TestSchemaFieldFreesItsDefinition(t *testing.T) {
	schema, err := DefaultSchema()
	if err != nil {
		t.Fatal(err)
	}
	const calls = 500000
	grown := growth(t, calls, func() {
		if _, ok := schema.Field("conjugation_type"); !ok {
			t.Fatal("the default schema has no field conjugation_type")
		}
	})
	t.Logf("the memory grew by %.1f MiB over %d calls", float64(grown)/mebibyte, calls)
	if grown > 8*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over %d calls of Field: the definitions are not freed", float64(grown)/mebibyte, calls)
	}
}

// The settings of a training, which Train makes for a call, are freed after
// it, and so is the error of the call.
func TestTrainFreesItsSettings(t *testing.T) {
	if !HasFeature("train") {
		t.Skip("the library has no feature train")
	}
	const calls = 300000
	grown := growth(t, calls, func() {
		// No seed: the training fails after the settings are made and
		// set, before it reads a file.
		err := Train(TrainFiles{Corpus: "corpus.txt"}, WithLambda(0.5), WithMaxIter(3), WithMaxThreads(1),
			WithRegularization(RegularizationElasticNet), WithElasticNetL1Ratio(0.25), WithEta(0))
		if err == nil {
			t.Fatal("a training without its files did not fail")
		}
	})
	t.Logf("the memory grew by %.1f MiB over %d calls", float64(grown)/mebibyte, calls)
	if grown > 16*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over %d calls of Train: the settings are not freed", float64(grown)/mebibyte, calls)
	}
}

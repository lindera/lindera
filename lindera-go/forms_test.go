package lindera

import (
	"errors"
	"reflect"
	"runtime"
	"strings"
	"testing"
)

// The other forms of tokenizing: the surfaces alone, the N best
// tokenizations, and several texts in one call. The texts and what they
// give are those of the C tests (lindera-c/tests/c/test_forms.c).

// batchTexts are the texts of the batches; one of them is empty.
var batchTexts = []string{
	"関西国際空港限定トートバッグ",
	"",
	"すもももももももものうち",
	"東京都に住む",
}

// batchTokens is the number of tokens of each of them.
var batchTokens = []int{3, 0, 7, 4}

// surfacesOfNBest are the surface forms of each tokenization, joined.
func surfacesOfNBest(results []NBestResult) []string {
	out := make([]string, len(results))
	for i, result := range results {
		out[i] = strings.Join(surfaces(result.Tokens), "/")
	}
	return out
}

func TestTokenizeSurfaces(t *testing.T) {
	tokenizer := testTokenizer(t)
	text := "関西国際空港限定トートバッグ"
	got, err := tokenizer.TokenizeSurfaces(text)
	if err != nil {
		t.Fatal(err)
	}
	want := []SurfaceToken{
		{Surface: "関西国際空港", ByteStart: 0, ByteEnd: 18},
		{Surface: "限定", ByteStart: 18, ByteEnd: 24},
		{Surface: "トートバッグ", ByteStart: 24, ByteEnd: 42},
	}
	if !reflect.DeepEqual(got, want) {
		t.Fatalf("surfaces = %+v, want %+v", got, want)
	}
	// They are the surfaces of the tokens.
	for i, token := range tokenize(t, tokenizer, text) {
		if got[i].Surface != token.Surface || got[i].ByteStart != token.ByteStart || got[i].ByteEnd != token.ByteEnd {
			t.Errorf("surface %d = %+v, and the token is %+v", i, got[i], token)
		}
	}

	for _, text := range []string{"", " "} {
		got, err := tokenizer.TokenizeSurfaces(text)
		if err != nil || len(got) != 0 {
			t.Errorf("TokenizeSurfaces(%q) = %v, %v", text, got, err)
		}
	}
	if _, err := tokenizer.TokenizeSurfaces("\xe6\x9d"); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("err = %v, want an invalid argument", err)
	}
}

func TestTokenizeNBest(t *testing.T) {
	tokenizer := testTokenizer(t)
	text := "すもももももももものうち"
	results, err := tokenizer.TokenizeNBest(text, 3)
	if err != nil {
		t.Fatal(err)
	}
	if len(results) != 3 {
		t.Fatalf("%d tokenizations, want 3: %q", len(results), surfacesOfNBest(results))
	}
	// The best first, each with its cost.
	if results[0].Cost <= 0 || results[0].Cost >= results[1].Cost || results[1].Cost > results[2].Cost {
		t.Errorf("costs = %d, %d, %d", results[0].Cost, results[1].Cost, results[2].Cost)
	}
	// The first is what Tokenize gives.
	if best := tokenize(t, tokenizer, text); !reflect.DeepEqual(results[0].Tokens, best) {
		t.Errorf("the first tokenization is %q, and Tokenize gives %q", surfaces(results[0].Tokens), surfaces(best))
	}
	// The second is another tokenization of the same text.
	second := results[1].Tokens
	if reflect.DeepEqual(surfaces(second), surfaces(results[0].Tokens)) {
		t.Errorf("the second tokenization is the first: %q", surfaces(second))
	}
	if strings.Join(surfaces(second), "") != text || second[len(second)-1].ByteEnd != len(text) {
		t.Errorf("the second tokenization is not of the text: %q", surfaces(second))
	}
	if len(second[0].Details) != 9 || second[0].Details[0] != "名詞" {
		t.Errorf("the details of a token of the second tokenization = %q", second[0].Details)
	}
}

func TestTokenizeNBestOptions(t *testing.T) {
	tokenizer := testTokenizer(t)

	// With a threshold of 0, only the tokenizations as cheap as the best.
	text := "すもももももももものうち"
	all, err := tokenizer.TokenizeNBest(text, 5)
	if err != nil || len(all) != 5 {
		t.Fatalf("TokenizeNBest = %d tokenizations, %v", len(all), err)
	}
	cheap, err := tokenizer.TokenizeNBest(text, 5, WithCostThreshold(0))
	if err != nil {
		t.Fatal(err)
	}
	if len(cheap) < 1 || len(cheap) >= 5 {
		t.Fatalf("%d tokenizations with a threshold of 0", len(cheap))
	}
	for i, result := range cheap {
		if result.Cost != all[0].Cost {
			t.Errorf("tokenization %d costs %d, and the best %d", i, result.Cost, all[0].Cost)
		}
	}
	// A threshold that lets the second in.
	wide, err := tokenizer.TokenizeNBest(text, 5, WithCostThreshold(all[1].Cost-all[0].Cost))
	if err != nil || len(wide) <= len(cheap) {
		t.Errorf("%d tokenizations with a threshold that the second meets, %d with 0, %v", len(wide), len(cheap), err)
	}

	// Unique: no two tokenizations with the same word boundaries.
	text = "東京都に住む"
	plain, err := tokenizer.TokenizeNBest(text, 5)
	if err != nil {
		t.Fatal(err)
	}
	unique, err := tokenizer.TokenizeNBest(text, 5, WithUnique())
	if err != nil {
		t.Fatal(err)
	}
	distinct := func(results []NBestResult) int {
		seen := map[string]bool{}
		for _, joined := range surfacesOfNBest(results) {
			seen[joined] = true
		}
		return len(seen)
	}
	if distinct(plain) == len(plain) {
		t.Fatalf("the test needs tokenizations with the same boundaries: %q", surfacesOfNBest(plain))
	}
	// Without the option, the third has the words of the first, with
	// other details (what the documentation says of this text).
	details := func(tokens []Token) [][]string {
		out := make([][]string, len(tokens))
		for i, token := range tokens {
			out[i] = token.Details
		}
		return out
	}
	if !reflect.DeepEqual(surfaces(plain[2].Tokens), surfaces(plain[0].Tokens)) || reflect.DeepEqual(details(plain[2].Tokens), details(plain[0].Tokens)) {
		t.Errorf("the third tokenization is %q with the details %q, and the first has the details %q", surfaces(plain[2].Tokens), details(plain[2].Tokens), details(plain[0].Tokens))
	}
	if len(unique) != 5 || distinct(unique) != len(unique) {
		t.Errorf("with WithUnique: %q", surfacesOfNBest(unique))
	}

	// The two options together, and an option that is nil.
	both, err := tokenizer.TokenizeNBest(text, 5, WithUnique(), nil, WithCostThreshold(0))
	if err != nil || len(both) != 1 {
		t.Errorf("with both options: %q, %v", surfacesOfNBest(both), err)
	}
}

func TestTokenizeNBestNumbersAndTexts(t *testing.T) {
	tokenizer := testTokenizer(t)
	// None asked for: no tokenization.
	if results, err := tokenizer.TokenizeNBest("東京都", 0); err != nil || len(results) != 0 {
		t.Errorf("TokenizeNBest(0) = %q, %v", surfacesOfNBest(results), err)
	}
	if _, err := tokenizer.TokenizeNBest("東京都", -1); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("TokenizeNBest(-1): err = %v, want an invalid argument", err)
	}
	// A text without a token has one tokenization, of no token.
	results, err := tokenizer.TokenizeNBest("", 3)
	if err != nil || len(results) != 1 || len(results[0].Tokens) != 0 {
		t.Errorf("TokenizeNBest of no text = %+v, %v", results, err)
	}
	if _, err := tokenizer.TokenizeNBest("\xe6\x9d", 3); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("err = %v, want an invalid argument", err)
	}
}

// A batch gives, for each text, what the text gives alone.
func TestTokenizeBatch(t *testing.T) {
	tokenizer := testTokenizer(t)
	for threads := 0; threads <= 2; threads++ {
		batch, err := tokenizer.TokenizeBatch(batchTexts, WithMaxThreads(threads))
		if err != nil {
			t.Fatal(err)
		}
		if len(batch) != len(batchTexts) {
			t.Fatalf("%d lists for %d texts", len(batch), len(batchTexts))
		}
		for i, text := range batchTexts {
			if len(batch[i]) != batchTokens[i] {
				t.Errorf("threads %d: text %d has %d tokens, want %d", threads, i, len(batch[i]), batchTokens[i])
			}
			if alone := tokenize(t, tokenizer, text); !reflect.DeepEqual(batch[i], alone) {
				t.Errorf("threads %d: text %d gives %q in the batch and %q alone", threads, i, surfaces(batch[i]), surfaces(alone))
			}
		}
	}
	// Without an option, and with one that is nil.
	batch, err := tokenizer.TokenizeBatch(batchTexts)
	if err != nil || len(batch) != 4 || len(batch[2]) != 7 {
		t.Errorf("TokenizeBatch = %d lists, %v", len(batch), err)
	}
	batch, err = tokenizer.TokenizeBatch(batchTexts, nil)
	if err != nil || len(batch) != 4 || len(batch[2]) != 7 {
		t.Errorf("TokenizeBatch with an option that is nil = %d lists, %v", len(batch), err)
	}
}

func TestTokenizeSurfacesBatch(t *testing.T) {
	tokenizer := testTokenizer(t)
	batch, err := tokenizer.TokenizeSurfacesBatch(batchTexts, nil, WithMaxThreads(2))
	if err != nil {
		t.Fatal(err)
	}
	if len(batch) != len(batchTexts) {
		t.Fatalf("%d lists for %d texts", len(batch), len(batchTexts))
	}
	for i, text := range batchTexts {
		alone, err := tokenizer.TokenizeSurfaces(text)
		if err != nil {
			t.Fatal(err)
		}
		if len(batch[i]) != batchTokens[i] || !reflect.DeepEqual(batch[i], alone) {
			t.Errorf("text %d gives %+v in the batch and %+v alone", i, batch[i], alone)
		}
	}
	if batch[0][1].Surface != "限定" || batch[3][0].Surface != "東京" {
		t.Errorf("surfaces = %+v", batch)
	}
}

func TestTokenizeNBestBatch(t *testing.T) {
	tokenizer := testTokenizer(t)
	batch, err := tokenizer.TokenizeNBestBatch(batchTexts, 2)
	if err != nil {
		t.Fatal(err)
	}
	if len(batch) != len(batchTexts) {
		t.Fatalf("%d lists for %d texts", len(batch), len(batchTexts))
	}
	for i, text := range batchTexts {
		alone, err := tokenizer.TokenizeNBest(text, 2)
		if err != nil {
			t.Fatal(err)
		}
		// The first of each text is its best tokenization.
		if len(batch[i]) < 1 || len(batch[i]) > 2 || len(batch[i][0].Tokens) != batchTokens[i] {
			t.Errorf("text %d: %q", i, surfacesOfNBest(batch[i]))
		}
		if !reflect.DeepEqual(batch[i], alone) {
			t.Errorf("text %d gives %q in the batch and %q alone", i, surfacesOfNBest(batch[i]), surfacesOfNBest(alone))
		}
	}

	// The options of an N-best tokenization and of a batch, together.
	batch, err = tokenizer.TokenizeNBestBatch(batchTexts, 5, WithUnique(), WithMaxThreads(2), nil, WithCostThreshold(0))
	if err != nil {
		t.Fatal(err)
	}
	for i, text := range batchTexts {
		alone, err := tokenizer.TokenizeNBest(text, 5, WithUnique(), WithCostThreshold(0))
		if err != nil {
			t.Fatal(err)
		}
		if len(batch[i]) != 1 || !reflect.DeepEqual(batch[i], alone) {
			t.Errorf("with the options, text %d gives %q in the batch and %q alone", i, surfacesOfNBest(batch[i]), surfacesOfNBest(alone))
		}
	}
	if _, err := tokenizer.TokenizeNBestBatch(batchTexts, -1); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("TokenizeNBestBatch(-1): err = %v, want an invalid argument", err)
	}
}

func TestBatchesWithoutATextAndWithATextThatIsNotUTF8(t *testing.T) {
	tokenizer := testTokenizer(t)
	// No text: no list.
	for _, texts := range [][]string{nil, {}} {
		if batch, err := tokenizer.TokenizeBatch(texts); err != nil || len(batch) != 0 {
			t.Errorf("TokenizeBatch(%v) = %v, %v", texts, batch, err)
		}
		if batch, err := tokenizer.TokenizeSurfacesBatch(texts); err != nil || len(batch) != 0 {
			t.Errorf("TokenizeSurfacesBatch(%v) = %v, %v", texts, batch, err)
		}
		if batch, err := tokenizer.TokenizeNBestBatch(texts, 2); err != nil || len(batch) != 0 {
			t.Errorf("TokenizeNBestBatch(%v) = %v, %v", texts, batch, err)
		}
	}

	// A text that is not UTF-8 fails the batch, with its index.
	texts := []string{"東京都", "", "\xe6\x9d", "京都"}
	calls := map[string]func() error{
		"TokenizeBatch":         func() error { _, err := tokenizer.TokenizeBatch(texts); return err },
		"TokenizeSurfacesBatch": func() error { _, err := tokenizer.TokenizeSurfacesBatch(texts); return err },
		"TokenizeNBestBatch":    func() error { _, err := tokenizer.TokenizeNBestBatch(texts, 2); return err },
	}
	for name, call := range calls {
		err := call()
		var e *Error
		if !errors.As(err, &e) || e.Kind != KindInvalidArgument || !strings.HasPrefix(e.Message, "texts[2] is not valid UTF-8") {
			t.Errorf("%s: err = %v, want an invalid argument that names texts[2]", name, err)
		}
	}
	// The tokenizer works after a failure.
	if batch, err := tokenizer.TokenizeBatch(batchTexts); err != nil || len(batch) != 4 {
		t.Errorf("TokenizeBatch after a failure = %d lists, %v", len(batch), err)
	}

	// A negative number of threads.
	if _, err := tokenizer.TokenizeBatch(batchTexts, WithMaxThreads(-1)); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("TokenizeBatch: err = %v, want an invalid argument", err)
	}
	if _, err := tokenizer.TokenizeSurfacesBatch(batchTexts, WithMaxThreads(-1)); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("TokenizeSurfacesBatch: err = %v, want an invalid argument", err)
	}
	if _, err := tokenizer.TokenizeNBestBatch(batchTexts, 2, WithMaxThreads(-1)); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("TokenizeNBestBatch: err = %v, want an invalid argument", err)
	}
}

// The texts of a batch can be parts of one string, strings on the heap and
// strings that are not: each is passed with its own bytes.
func TestBatchTextsThatArePartsOfOneString(t *testing.T) {
	tokenizer := testTokenizer(t)
	whole := strings.Repeat("東京都に住む。", 3)
	sentence := len("東京都に住む。")
	texts := []string{whole[:sentence], whole[sentence : 2*sentence], "", whole[2*sentence:], "東京都に住む。", ""}
	batch, err := tokenizer.TokenizeBatch(texts)
	if err != nil {
		t.Fatal(err)
	}
	for i, tokens := range batch {
		want := []string{"東京", "都", "に", "住む", "。"}
		if texts[i] == "" {
			want = []string{}
		}
		if got := surfaces(tokens); !reflect.DeepEqual(got, want) {
			t.Errorf("text %d: surfaces = %q, want %q", i, got, want)
		}
	}
}

// The strings of the tokens of a text of a batch are parts of a copy of the
// bytes of that text alone: a string that is kept does not keep the bytes of
// the whole batch alive. The test tokenizes many texts and fails when the
// call allocated what a copy of the whole batch for each text would take.
func TestBatchCopiesTheBytesOfEachTextAlone(t *testing.T) {
	tokenizer := testTokenizer(t)
	texts := make([]string, 400)
	for i := range texts {
		texts[i] = "東京都に住んでいます。すもももももももものうち。"
	}
	// The first call makes what the library makes once.
	if _, err := tokenizer.TokenizeBatch(texts, WithMaxThreads(1)); err != nil {
		t.Fatal(err)
	}
	var before, after runtime.MemStats
	runtime.ReadMemStats(&before)
	batch, err := tokenizer.TokenizeBatch(texts, WithMaxThreads(1))
	runtime.ReadMemStats(&after)
	if err != nil || len(batch) != len(texts) {
		t.Fatalf("TokenizeBatch = %d lists, %v", len(batch), err)
	}
	allocated := after.TotalAlloc - before.TotalAlloc
	t.Logf("a batch of %d texts allocated %.1f MiB", len(texts), float64(allocated)/(1<<20))
	if allocated > 8<<20 {
		t.Errorf("a batch of %d texts allocated %.1f MiB: each text has a copy of more than its own bytes", len(texts), float64(allocated)/(1<<20))
	}
}

func TestTheOtherFormsAfterClose(t *testing.T) {
	tokenizer := testTokenizer(t)
	if err := tokenizer.Close(); err != nil {
		t.Fatal(err)
	}
	calls := map[string]func() error{
		"TokenizeSurfaces":      func() error { _, err := tokenizer.TokenizeSurfaces("東京都"); return err },
		"TokenizeNBest":         func() error { _, err := tokenizer.TokenizeNBest("東京都", 2); return err },
		"TokenizeBatch":         func() error { _, err := tokenizer.TokenizeBatch(batchTexts); return err },
		"TokenizeSurfacesBatch": func() error { _, err := tokenizer.TokenizeSurfacesBatch(batchTexts); return err },
		"TokenizeNBestBatch":    func() error { _, err := tokenizer.TokenizeNBestBatch(batchTexts, 2); return err },
	}
	for name, call := range calls {
		if err := call(); !errors.Is(err, ErrClosed) {
			t.Errorf("%s after Close: err = %v, want ErrClosed", name, err)
		}
	}
}

package lindera

import (
	"errors"
	"os"
	"reflect"
	"strings"
	"sync"
	"testing"
)

// testDictionary is the dictionary the tests tokenize with: the one
// LINDERA_TEST_DICTIONARY names, or the IPADIC the library of the tests is
// built with. A test that needs it is skipped with a library that has
// neither.
func testDictionary(t testing.TB) string {
	t.Helper()
	if uri := os.Getenv("LINDERA_TEST_DICTIONARY"); uri != "" {
		return uri
	}
	if !HasFeature("embed-ipadic") {
		t.Skip("the library has no embedded IPADIC, and LINDERA_TEST_DICTIONARY is not set")
	}
	return "embedded://ipadic"
}

// testTokenizer builds a tokenizer of the dictionary of the tests, which the
// test closes.
func testTokenizer(t testing.TB) *Tokenizer {
	t.Helper()
	tokenizer, err := NewTokenizerBuilder().SetDictionary(testDictionary(t)).Build()
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { tokenizer.Close() })
	return tokenizer
}

// surfaces are the surface forms of tokens.
func surfaces(tokens []Token) []string {
	out := make([]string, len(tokens))
	for i, token := range tokens {
		out[i] = token.Surface
	}
	return out
}

func TestTokenize(t *testing.T) {
	tokenizer := testTokenizer(t)
	tokens, err := tokenizer.Tokenize("関西国際空港限定トートバッグ")
	if err != nil {
		t.Fatal(err)
	}
	if got, want := surfaces(tokens), []string{"関西国際空港", "限定", "トートバッグ"}; !reflect.DeepEqual(got, want) {
		t.Fatalf("surfaces = %q, want %q", got, want)
	}
	first := tokens[0]
	if got := strings.Join(first.Details, ","); got != "名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー" {
		t.Errorf("details of the first token = %q", got)
	}
	if first.ByteStart != 0 || first.ByteEnd != 18 || first.Position != 0 || first.Unknown {
		t.Errorf("first token = %+v", first)
	}
	second := tokens[1]
	if second.ByteStart != 18 || second.ByteEnd != 24 || second.Position != 1 {
		t.Errorf("second token = %+v", second)
	}
	third := tokens[2]
	if !third.Unknown || third.ByteEnd != len("関西国際空港限定トートバッグ") {
		t.Errorf("third token = %+v", third)
	}
	if first.WordID == second.WordID {
		t.Errorf("the word IDs of two words are the same: %d", first.WordID)
	}
	for i, token := range tokens {
		if token.Dependency != nil {
			t.Errorf("token %d has a dependency without the filter", i)
		}
	}
}

func TestTokenizeDetailsOfATokenAreItsOwn(t *testing.T) {
	tokenizer := testTokenizer(t)
	tokens, err := tokenizer.Tokenize("すもももももももものうち")
	if err != nil {
		t.Fatal(err)
	}
	if len(tokens) != 7 || tokens[0].Surface != "すもも" || tokens[6].Surface != "うち" {
		t.Fatalf("surfaces = %q", surfaces(tokens))
	}
	// An append to the details of a token does not write into those of the
	// next one.
	next := tokens[1].Details[0]
	_ = append(tokens[0].Details, "x")
	if tokens[1].Details[0] != next {
		t.Errorf("the details of the second token changed to %q", tokens[1].Details)
	}
}

func TestTokenizeTextsWithoutATokenAndTextThatIsNotUTF8(t *testing.T) {
	tokenizer := testTokenizer(t)
	for _, text := range []string{"", " "} {
		tokens, err := tokenizer.Tokenize(text)
		if err != nil || len(tokens) != 0 {
			t.Errorf("Tokenize(%q) = %v, %v", text, tokens, err)
		}
	}
	_, err := tokenizer.Tokenize("\xe6\x9d")
	if !errors.Is(err, ErrInvalidArgument) {
		t.Fatalf("err = %v, want an invalid argument", err)
	}
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindInvalidArgument || !strings.HasPrefix(e.Message, "text is not valid UTF-8") {
		t.Errorf("err = %#v", err)
	}
	// The tokenizer works after a failure.
	if tokens, err := tokenizer.Tokenize("東京都"); err != nil || len(tokens) == 0 {
		t.Errorf("Tokenize after a failure = %v, %v", tokens, err)
	}
}

func TestTokenizeAfterClose(t *testing.T) {
	tokenizer := testTokenizer(t)
	if err := tokenizer.Close(); err != nil {
		t.Fatal(err)
	}
	if err := tokenizer.Close(); err != nil {
		t.Fatalf("a second Close: %v", err)
	}
	if _, err := tokenizer.Tokenize("東京都"); !errors.Is(err, ErrClosed) {
		t.Fatalf("err = %v, want ErrClosed", err)
	}
}

func TestGoroutinesTokenizeWithOneTokenizer(t *testing.T) {
	tokenizer := testTokenizer(t)
	text := strings.Repeat("東京都に住んでいます。すもももももももものうち。", 6)
	want, err := tokenizer.Tokenize(text)
	if err != nil {
		t.Fatal(err)
	}
	var group sync.WaitGroup
	for range 16 {
		group.Go(func() {
			for range 100 {
				got, err := tokenizer.Tokenize(text)
				if err != nil {
					t.Errorf("Tokenize: %v", err)
					return
				}
				if !reflect.DeepEqual(got, want) {
					t.Errorf("the tokens of a goroutine differ")
					return
				}
			}
		})
	}
	group.Wait()
	handles := tokenizer.handles
	handles.mu.Lock()
	defer handles.mu.Unlock()
	if len(handles.all) > handles.limit || handles.lent != 0 || len(handles.idle) != len(handles.all) {
		t.Errorf("handles: %d of at most %d, %d idle, %d lent", len(handles.all), handles.limit, len(handles.idle), handles.lent)
	}
}

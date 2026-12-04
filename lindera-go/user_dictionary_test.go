package lindera

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// User dictionaries and the left-space penalty. The file and what it gives
// are those of the C tests (lindera-c/tests/c/test_forms.c).

const userDictionaryText = "東京スカイツリーの最寄り駅"

// userDictionaryFile is the user dictionary of the tests of the other
// bindings: a CSV whose first word is 東京スカイツリー.
func userDictionaryFile(t testing.TB) string {
	t.Helper()
	return repoFile(t, "resources/user_dict/ipadic_simple_userdic.csv")
}

// firstToken is the first token of the text of the user dictionary.
func firstToken(t *testing.T, tokenizer *Tokenizer) Token {
	t.Helper()
	tokens := tokenize(t, tokenizer, userDictionaryText)
	if len(tokens) == 0 {
		t.Fatalf("no token")
	}
	return tokens[0]
}

func TestUserDictionary(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	file := userDictionaryFile(t)

	// Without the user dictionary, the word is several tokens.
	if first := firstToken(t, newTestTokenizer(t, dictionary)); first.Surface == "東京スカイツリー" {
		t.Fatalf("the word is a token without the user dictionary")
	}
	if first := firstToken(t, newTestTokenizer(t, dictionary, WithUserDictionary(nil))); first.Surface == "東京スカイツリー" {
		t.Fatalf("the word is a token with no user dictionary (nil)")
	}

	userDictionary, err := LoadUserDictionaryFor(file, dictionary)
	if err != nil {
		t.Fatal(err)
	}
	tokenizer := newTestTokenizer(t, dictionary, WithUserDictionary(userDictionary))
	// The tokenizer has a copy of the user dictionary.
	if err := userDictionary.Close(); err != nil {
		t.Fatal(err)
	}
	if err := userDictionary.Close(); err != nil {
		t.Fatalf("a second Close: %v", err)
	}
	first := firstToken(t, tokenizer)
	if first.Surface != "東京スカイツリー" || first.Details[0] != "カスタム名詞" {
		t.Errorf("the first token = %q %q, want the word of the user dictionary", first.Surface, first.Details)
	}

	// A user dictionary that is closed.
	if tokenizer, err := NewTokenizer(dictionary, WithUserDictionary(userDictionary)); !errors.Is(err, ErrClosed) || tokenizer != nil {
		t.Errorf("NewTokenizer with a user dictionary that is closed = %v, %v, want ErrClosed", tokenizer, err)
	}

	// With a mode, too.
	userDictionary, err = LoadUserDictionaryFor(file, dictionary)
	if err != nil {
		t.Fatal(err)
	}
	defer userDictionary.Close()
	tokenizer = newTestTokenizer(t, dictionary, WithMode(DecomposeMode()), WithUserDictionary(userDictionary))
	if first := firstToken(t, tokenizer); first.Surface != "東京スカイツリー" {
		t.Errorf("with a mode: the first token = %q", first.Surface)
	}
}

// The builder takes the path of the file.
func TestBuilderSetsTheUserDictionary(t *testing.T) {
	tokenizer := build(t, ipadicBuilder(t).SetUserDictionary(userDictionaryFile(t)))
	first := firstToken(t, tokenizer)
	if first.Surface != "東京スカイツリー" || first.Details[0] != "カスタム名詞" {
		t.Errorf("the first token = %q %q, want the word of the user dictionary", first.Surface, first.Details)
	}

	// A file that does not exist is reported when the tokenizer is built.
	builder := ipadicBuilder(t).SetUserDictionary("/no/such/userdic.csv")
	defer builder.Close()
	if err := builder.Err(); err != nil {
		t.Fatalf("Err() = %v", err)
	}
	if tokenizer, err := builder.Build(); err == nil || errors.Is(err, ErrPanic) || tokenizer != nil {
		t.Errorf("Build() with a user dictionary that does not exist = %v, %v", tokenizer, err)
	}
}

func TestLoadUserDictionaryForFailures(t *testing.T) {
	dictionary := testLoadedDictionary(t)

	// A file that does not exist.
	userDictionary, err := LoadUserDictionaryFor("/no/such/userdic.csv", dictionary)
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindIO || e.Message == "" || userDictionary != nil {
		t.Errorf("a file that does not exist: %v, %v, want an error of the kind io", userDictionary, err)
	}

	// A line the dictionary cannot hold: the message names the line and
	// the surface.
	file := filepath.Join(t.TempDir(), "userdic.csv")
	lines := "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n" +
		"東武スカイツリーライン,5000,5000,1000,カスタム名詞,*,*,*,*,*,東武スカイツリーライン,トウブスカイツリーライン,トウブスカイツリーライン\n"
	if err := os.WriteFile(file, []byte(lines), 0o600); err != nil {
		t.Fatal(err)
	}
	userDictionary, err = LoadUserDictionaryFor(file, dictionary)
	if !errors.As(err, &e) || e.Kind == KindPanic || userDictionary != nil {
		t.Fatalf("a line the dictionary cannot hold: %v, %v", userDictionary, err)
	}
	t.Logf("a line the dictionary cannot hold: %v", err)
	if !strings.Contains(e.Message, "line 2 (surface: '東武スカイツリーライン')") {
		t.Errorf("the message does not name the line and the surface: %s", e.Message)
	}

	// No dictionary, and a dictionary that is closed.
	if _, err := LoadUserDictionaryFor(userDictionaryFile(t), nil); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("no dictionary: err = %v, want an invalid argument", err)
	}
	if err := dictionary.Close(); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadUserDictionaryFor(userDictionaryFile(t), dictionary); !errors.Is(err, ErrClosed) {
		t.Errorf("a dictionary that is closed: err = %v, want ErrClosed", err)
	}
}

// The left-space penalty, with a dictionary that ships no rules (IPADIC):
// "true", which requires the rules of the dictionary, fails where the
// setting is applied, and the other forms do not.
func TestSpacePenalty(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	for _, text := range []string{"", "null", "false", `{"rules":[{"pos":["JKS"],"cost":6000}]}`} {
		tokenizer, err := NewTokenizer(dictionary, WithSpacePenaltyJSON(text))
		if err != nil {
			t.Errorf("NewTokenizer with the space penalty %q: %v", text, err)
			continue
		}
		tokenizer.Close()
		build(t, ipadicBuilder(t).SetSpacePenaltyJSON(text))
	}

	if tokenizer, err := NewTokenizer(dictionary, WithSpacePenaltyJSON("true")); !errors.Is(err, ErrDictionary) || tokenizer != nil {
		t.Errorf("NewTokenizer with the rules of a dictionary that ships none = %v, %v, want an error of the kind dictionary", tokenizer, err)
	}
	if tokenizer, err := NewTokenizer(dictionary, WithSpacePenaltyJSON("[1]")); !errors.Is(err, ErrInvalidArgument) || tokenizer != nil {
		t.Errorf("NewTokenizer with a space penalty that is no form = %v, %v, want an invalid argument", tokenizer, err)
	}

	// The builder reports "true" when the tokenizer is built.
	builder := ipadicBuilder(t).SetSpacePenaltyJSON("true")
	defer builder.Close()
	if err := builder.Err(); err != nil {
		t.Fatalf("Err() = %v", err)
	}
	if tokenizer, err := builder.Build(); err == nil || errors.Is(err, ErrPanic) || tokenizer != nil {
		t.Errorf("Build() with the rules of a dictionary that ships none = %v, %v", tokenizer, err)
	}
	// The builder can be changed, and builds.
	build(t, builder.SetSpacePenaltyJSON("false"))

	// A value that is no form is the error of the builder at once.
	invalid := ipadicBuilder(t).SetSpacePenaltyJSON("1")
	defer invalid.Close()
	if err := invalid.Err(); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("Err() = %v, want an invalid argument", err)
	}
}

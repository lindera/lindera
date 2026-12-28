package lindera

import (
	"encoding/json"
	"errors"
	"os"
	"os/exec"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
)

// repoFile is the path of a file of the repository of Lindera, which the
// module is a directory of. LINDERA_TEST_ROOT names the repository when the
// package is tested from elsewhere. A test that needs the file is skipped
// when the module is alone, as in the module cache.
func repoFile(t testing.TB, path string) string {
	t.Helper()
	root := os.Getenv("LINDERA_TEST_ROOT")
	if root == "" {
		root = ".."
	}
	full, err := filepath.Abs(filepath.Join(root, filepath.FromSlash(path)))
	if err != nil {
		t.Fatal(err)
	}
	if _, err := os.Stat(full); err != nil {
		t.Skipf("%s is not there: the test needs the repository of Lindera", path)
	}
	return full
}

// build builds the tokenizer of a builder, which the test closes.
func build(t testing.TB, builder *TokenizerBuilder) *Tokenizer {
	t.Helper()
	tokenizer, err := builder.Build()
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { tokenizer.Close() })
	return tokenizer
}

// tokenize tokenizes a text, and fails the test on an error.
func tokenize(t testing.TB, tokenizer *Tokenizer, text string) []Token {
	t.Helper()
	tokens, err := tokenizer.Tokenize(text)
	if err != nil {
		t.Fatal(err)
	}
	return tokens
}

// ipadicBuilder is a builder with the dictionary of the tests.
func ipadicBuilder(t testing.TB) *TokenizerBuilder {
	t.Helper()
	return NewTokenizerBuilder().SetDictionary(testDictionary(t))
}

func TestBuilderKeepsWhitespace(t *testing.T) {
	tokenizer := build(t, ipadicBuilder(t).SetKeepWhitespace(true))
	if got, want := surfaces(tokenize(t, tokenizer, "東京 都")), []string{"東京", " ", "都"}; !reflect.DeepEqual(got, want) {
		t.Errorf("surfaces = %q, want %q", got, want)
	}
	tokenizer = build(t, ipadicBuilder(t).SetKeepWhitespace(false))
	if got, want := surfaces(tokenize(t, tokenizer, "東京 都")), []string{"東京", "都"}; !reflect.DeepEqual(got, want) {
		t.Errorf("surfaces without whitespace = %q, want %q", got, want)
	}
}

// The arguments of a filter: a map, JSON text, a struct, and none.
func TestBuilderAppendsFilters(t *testing.T) {
	type normalize struct {
		Kind string `json:"kind"`
	}
	for name, args := range map[string]any{
		"map":    map[string]any{"kind": "nfkc"},
		"raw":    json.RawMessage(`{"kind":"nfkc"}`),
		"struct": normalize{Kind: "nfkc"},
	} {
		tokenizer := build(t, ipadicBuilder(t).
			AppendCharacterFilter("unicode_normalize", args).
			AppendTokenFilter("lowercase", nil))
		if got, want := surfaces(tokenize(t, tokenizer, "ＬＩＮＤＥＲＡ")), []string{"lindera"}; !reflect.DeepEqual(got, want) {
			t.Errorf("%s: surfaces = %q, want %q", name, got, want)
		}
	}
	// Without the filters the text is as it was.
	tokenizer := build(t, ipadicBuilder(t))
	if got := surfaces(tokenize(t, tokenizer, "ＬＩＮＤＥＲＡ")); reflect.DeepEqual(got, []string{"lindera"}) {
		t.Errorf("surfaces without the filters = %q", got)
	}
}

// 'レノン・ジョン' is not in IPADIC: with '・' as a break character (the
// default) the unknown word stops at it, and with none the katakana run is
// one word. A builder builds more than once.
func TestBuilderSetsAndResetsTheBreakCharacters(t *testing.T) {
	builder := ipadicBuilder(t)
	text := "レノン・ジョン"
	if got := surfaces(tokenize(t, build(t, builder), text)); len(got) != 3 || got[1] != "・" {
		t.Errorf("by default: %q", got)
	}
	if got, want := surfaces(tokenize(t, build(t, builder.SetBreakCharacters("")), text)), []string{text}; !reflect.DeepEqual(got, want) {
		t.Errorf("without break characters: %q, want %q", got, want)
	}
	if got := surfaces(tokenize(t, build(t, builder.ResetBreakCharacters()), text)); len(got) != 3 {
		t.Errorf("after the reset: %q", got)
	}
}

// With whitespace skipped (the default for IPADIC) 'が' reads as a particle
// (助詞), as in MeCab; with the whitespace in the lattice it reads as a
// conjunction (接続詞).
func TestBuilderSetsAndResetsSkippingWhitespace(t *testing.T) {
	builder := ipadicBuilder(t).SetSkipWhitespace(false)
	text := "Google が 新しい"
	tokens := tokenize(t, build(t, builder), text)
	if len(tokens) != 3 || tokens[1].Surface != "が" || tokens[1].Details[0] != "接続詞" {
		t.Errorf("with the whitespace in the lattice: %+v", tokens)
	}
	tokens = tokenize(t, build(t, builder.ResetSkipWhitespace()), text)
	if len(tokens) != 3 || tokens[1].Details[0] != "助詞" {
		t.Errorf("after the reset: %+v", tokens)
	}
	tokens = tokenize(t, build(t, ipadicBuilder(t).SetSkipWhitespace(true)), text)
	if len(tokens) != 3 || tokens[1].Details[0] != "助詞" {
		t.Errorf("with whitespace skipped: %+v", tokens)
	}
}

// The first error of a method is kept: the methods after it do nothing, and
// Build and Err return it.
func TestBuilderKeepsItsFirstError(t *testing.T) {
	// Arguments that are no JSON object are refused at once by the library.
	builder := ipadicBuilder(t).AppendTokenFilter("lowercase", []int{1})
	err := builder.Err()
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindInvalidArgument || e.Message != "args_json must be a JSON object" {
		t.Fatalf("Err() = %#v", err)
	}
	// A string is a JSON string, and no object.
	if err := ipadicBuilder(t).AppendCharacterFilter("unicode_normalize", "nfkc").Err(); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("a string as arguments: %v", err)
	}

	// A later method that would fail in another way does not replace it.
	builder.SetDictionary("/no/such/dictionary").AppendTokenFilter("no_such_filter", nil)
	if got := builder.Err(); got != err {
		t.Errorf("Err() changed to %v", got)
	}
	tokenizer, got := builder.Build()
	if tokenizer != nil || got != err {
		t.Errorf("Build() = %v, %v", tokenizer, got)
	}
}

// Arguments that cannot be encoded as JSON are an invalid argument of the
// package, with the error of encoding/json behind it.
func TestBuilderRefusesArgumentsThatAreNoJSON(t *testing.T) {
	err := ipadicBuilder(t).AppendTokenFilter("lowercase", map[string]any{"x": make(chan int)}).Err()
	if !errors.Is(err, ErrInvalidArgument) {
		t.Fatalf("err = %v, want an invalid argument", err)
	}
	var unsupported *json.UnsupportedTypeError
	if !errors.As(err, &unsupported) {
		t.Errorf("the error of encoding/json is not behind %v", err)
	}
	if !strings.Contains(err.Error(), "cannot be encoded as JSON") {
		t.Errorf("message = %q", err.Error())
	}
}

func TestBuildFails(t *testing.T) {
	// A filter that does not exist is reported when the tokenizer is built.
	tokenizer, err := ipadicBuilder(t).AppendTokenFilter("no_such_filter", nil).Build()
	var e *Error
	if tokenizer != nil || !errors.As(err, &e) || e.Kind == KindPanic || e.Message == "" {
		t.Errorf("a filter that does not exist: %v, %#v", tokenizer, err)
	}
	// A builder without a dictionary does not build.
	tokenizer, err = NewTokenizerBuilder().Build()
	if tokenizer != nil || !errors.As(err, &e) || e.Kind == KindPanic || e.Message == "" {
		t.Errorf("no dictionary: %v, %#v", tokenizer, err)
	}
	// A dictionary that is not there.
	tokenizer, err = NewTokenizerBuilder().SetDictionary("/no/such/dictionary").Build()
	if tokenizer != nil || err == nil {
		t.Errorf("a dictionary that is not there: %v, %v", tokenizer, err)
	}
}

func TestBuilderFromFile(t *testing.T) {
	// The file of the repository sets the embedded IPADIC and filters, of
	// which unicode_normalize (NFKC) and lowercase show in this text.
	if !HasFeature("embed-ipadic") {
		t.Skip("the configuration file names the embedded IPADIC")
	}
	builder, err := NewTokenizerBuilderFromFile(repoFile(t, "resources/config/lindera.yml"))
	if err != nil {
		t.Fatal(err)
	}
	tokenizer := build(t, builder)
	got := surfaces(tokenize(t, tokenizer, "ＬＩＮＤＥＲＡ"))
	if len(got) != 1 || !strings.EqualFold(got[0], "lindera") || got[0] == "ＬＩＮＤＥＲＡ" {
		t.Errorf("surfaces = %q", got)
	}

	builder, err = NewTokenizerBuilderFromFile("/no/such/lindera.yml")
	if builder != nil || !errors.Is(err, ErrIO) {
		t.Errorf("a file that is not there: %v, %v", builder, err)
	}
	builder, err = NewTokenizerBuilderFromFile(repoFile(t, "resources/config/invalid.yml"))
	if builder != nil || !errors.Is(err, ErrParse) {
		t.Errorf("a file that is no configuration: %v, %v", builder, err)
	}
}

// fromConfig is a builder from a configuration, which must be one.
func fromConfig(t *testing.T, config any) *TokenizerBuilder {
	t.Helper()
	builder, err := NewTokenizerBuilderFromConfig(config)
	if err != nil {
		t.Fatalf("NewTokenizerBuilderFromConfig(%v): %v", config, err)
	}
	t.Cleanup(func() { builder.Close() })
	return builder
}

// wantSurface fails the test unless the tokenizer of a builder, with the
// dictionary of the tests, gives the surface that is wanted for "a", which a
// filter changes.
func wantSurface(t *testing.T, what string, builder *TokenizerBuilder, want string) {
	t.Helper()
	tokenizer := build(t, builder.SetDictionary(testDictionary(t)))
	if got := surfaces(tokenize(t, tokenizer, "a")); !reflect.DeepEqual(got, []string{want}) {
		t.Errorf("%s: surfaces = %q, want %q", what, got, want)
	}
}

// A builder from a configuration does not read the file that the environment
// names (#1721), which NewTokenizerBuilder reads.
func TestBuilderFromConfigDoesNotReadTheEnvironment(t *testing.T) {
	withAFilter := repoFile(t, "lindera-analysis/tests/fixtures/uppercase-config.yaml")
	names := []string{"LINDERA_CONFIG_FILE", "LINDERA_CONFIG_PATH"}
	for _, name := range names {
		// Setenv restores the variable after the test.
		t.Setenv(name, "")
		os.Unsetenv(name)
	}
	wantSurface(t, "without the variables", NewTokenizerBuilder(), "a")
	for _, name := range names {
		os.Setenv(name, withAFilter)
		wantSurface(t, "NewTokenizerBuilder with "+name, NewTokenizerBuilder(), "A")
		wantSurface(t, "a configuration with "+name, fromConfig(t, nil), "a")
		os.Unsetenv(name)
	}
	os.Setenv("LINDERA_CONFIG_FILE", "/no/such/lindera.yml")
	if err := NewTokenizerBuilder().Err(); !errors.Is(err, ErrIO) {
		t.Errorf("NewTokenizerBuilder with a file that is not there: %v", err)
	}
	wantSurface(t, "a configuration with a file that is not there", fromConfig(t, map[string]any{}), "a")
}

func TestBuilderFromConfig(t *testing.T) {
	type filter struct {
		Kind string `json:"kind"`
	}
	type settings struct {
		TokenFilters []filter `json:"token_filters"`
	}
	for _, config := range []any{
		map[string]any{"token_filters": []any{map[string]any{"kind": "uppercase"}}},
		settings{TokenFilters: []filter{{Kind: "uppercase"}}},
		json.RawMessage(`{"token_filters": [{"kind": "uppercase"}]}`),
	} {
		// A filter appended to the builder runs after those of the
		// configuration.
		builder := fromConfig(t, config).AppendTokenFilter("mapping", map[string]any{"mapping": map[string]string{"A": "X"}})
		wantSurface(t, "a configuration", builder, "X")
	}

	const segmenter = "`segmenter` of the tokenizer configuration must be a mapping, got "
	for _, c := range []struct {
		config  any
		message string
	}{
		{[]string{}, "config_json must be a JSON object"},
		{"lindera.yml", "config_json must be a JSON object"},
		{map[string]any(nil), "config_json must be a JSON object"},
		{map[string]any{"segmenter": []string{}}, segmenter + "a list"},
		{map[string]any{"segmenter": "normal"}, segmenter + "a string"},
		{make(chan int), "the configuration cannot be encoded as JSON: json: unsupported type: chan int"},
	} {
		builder, err := NewTokenizerBuilderFromConfig(c.config)
		if builder != nil || !errors.Is(err, ErrInvalidArgument) || !strings.HasSuffix(err.Error(), c.message) {
			t.Errorf("NewTokenizerBuilderFromConfig(%v) = %v, %v, want %q", c.config, builder, err, c.message)
		}
	}

	// A filter that does not exist is reported when the tokenizer is built.
	builder := fromConfig(t, map[string]any{"token_filters": []filter{{Kind: "no_such"}}})
	if tokenizer, err := builder.SetDictionary(testDictionary(t)).Build(); tokenizer != nil || err == nil {
		t.Errorf("a filter that does not exist: %v, %v", tokenizer, err)
	}
}

func TestBuilderAfterClose(t *testing.T) {
	builder := ipadicBuilder(t)
	tokenizer := build(t, builder)
	if err := builder.Close(); err != nil {
		t.Fatal(err)
	}
	if err := builder.Close(); err != nil {
		t.Fatalf("a second Close: %v", err)
	}
	// The tokenizer does not need the builder.
	if got := surfaces(tokenize(t, tokenizer, "東京都")); len(got) == 0 {
		t.Errorf("no token after the builder is closed")
	}
	if _, err := builder.Build(); !errors.Is(err, ErrClosed) {
		t.Errorf("Build after Close: %v", err)
	}
	if err := builder.SetKeepWhitespace(true).Err(); !errors.Is(err, ErrClosed) {
		t.Errorf("a setter after Close: %v", err)
	}
}

// A mistake in a configuration is on the standard error (#1728), once per
// process, so the test runs itself in a process of its own.
func TestAMistakeInAConfigurationIsOnStderr(t *testing.T) {
	const child = "LINDERA_GO_TEST_MISTAKES"
	if os.Getenv(child) != "" {
		for range 2 {
			fromConfig(t, map[string]any{"token_filter": []any{}}).Close()
			filter, err := NewTokenFilter("length", map[string]any{"minimum": 2})
			if err != nil {
				t.Fatal(err)
			}
			filter.Close()
		}
		return
	}
	program, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	command := exec.Command(program, "-test.run=^"+t.Name()+"$")
	command.Env = append(os.Environ(), child+"=1")
	var stderr strings.Builder
	command.Stderr = &stderr
	if output, err := command.Output(); err != nil {
		t.Fatalf("%v\n%s%s", err, output, stderr.String())
	}
	want := "Warning: unknown key `token_filter` in the tokenizer configuration, which takes " +
		"`segmenter`, `character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0\n" +
		"Warning: unknown argument `minimum` of the token filter `length`, which takes " +
		"`min` and `max`; it is ignored, and will be an error in v8.0.0\n"
	if got := stderr.String(); got != want {
		t.Errorf("stderr is\n%swant\n%s", got, want)
	}
}

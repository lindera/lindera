package lindera

import (
	"encoding/json"
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"runtime"
	"slices"
	"strings"
	"sync"
	"testing"
	"unsafe"
)

// The filters as objects of their own (#1706). The shared cases are those
// every binding runs, written from the results of the tokenizer of Rust
// (lindera-binding/tests/filter_cases.json).

// sharedFilter is a filter of a shared case.
type sharedFilter struct {
	Kind string         `json:"kind"`
	Args map[string]any `json:"args"`
}

// sharedToken is a token of a shared case. The file has its offsets in
// UTF-16 too, which Go has no use for.
type sharedToken struct {
	Surface        string   `json:"surface"`
	ByteStart      int      `json:"byte_start"`
	ByteEnd        int      `json:"byte_end"`
	Position       int      `json:"position"`
	PositionLength int      `json:"position_length"`
	WordID         uint32   `json:"word_id"`
	Unknown        bool     `json:"is_unknown"`
	Details        []string `json:"details"`
	Dependency     *struct {
		Sentence int     `json:"sentence"`
		Bunsetsu int     `json:"bunsetsu"`
		Head     *int    `json:"head"`
		Role     string  `json:"role"`
		Score    float64 `json:"score"`
	} `json:"dependency"`
}

// sharedCase is a text, filters, and the tokens they give.
type sharedCase struct {
	Name             string         `json:"name"`
	Dictionary       string         `json:"dictionary"`
	UserDictionary   *string        `json:"user_dictionary"`
	Mode             string         `json:"mode"`
	Text             string         `json:"text"`
	CharacterFilters []sharedFilter `json:"character_filters"`
	FilteredText     string         `json:"filtered_text"`
	TokenFilters     []sharedFilter `json:"token_filters"`
	Tokens           []sharedToken  `json:"tokens"`
}

// refusedFilter is a filter that cannot be made, and the message.
type refusedFilter struct {
	Filter  string         `json:"filter"`
	Kind    string         `json:"kind"`
	Args    map[string]any `json:"args"`
	Message string         `json:"message"`
}

// sharedFilterCases reads the shared cases.
func sharedFilterCases(t *testing.T) (cases []sharedCase, refused []refusedFilter) {
	t.Helper()
	file := repoFile(t, "lindera-binding/tests/filter_cases.json")
	text, err := os.ReadFile(file)
	if err != nil {
		t.Fatal(err)
	}
	root := filepath.ToSlash(filepath.Join(filepath.Dir(file), "..", ".."))
	var shared struct {
		Cases   []sharedCase    `json:"cases"`
		Refused []refusedFilter `json:"refused"`
	}
	if err := json.Unmarshal([]byte(strings.ReplaceAll(string(text), "$ROOT", root)), &shared); err != nil {
		t.Fatal(err)
	}
	return shared.Cases, shared.Refused
}

// want are the tokens of the case as the package gives them.
func (c *sharedCase) want() []Token {
	var tokens []Token
	for _, s := range c.Tokens {
		token := Token{
			Surface: s.Surface, ByteStart: s.ByteStart, ByteEnd: s.ByteEnd,
			Position: s.Position, PositionLength: s.PositionLength,
			Details: s.Details, WordID: s.WordID, Unknown: s.Unknown,
		}
		if s.Dependency != nil {
			head := NoHead
			if s.Dependency.Head != nil {
				head = *s.Dependency.Head
			}
			roles := map[string]BunsetsuRole{
				"head": RoleHead, "function": RoleFunction, "head_function": RoleHeadFunction, "other": RoleOther,
			}
			token.Dependency = &Dependency{
				Score: s.Dependency.Score, Sentence: s.Dependency.Sentence, Bunsetsu: s.Dependency.Bunsetsu,
				Head: head, Role: roles[s.Dependency.Role],
			}
		}
		tokens = append(tokens, token)
	}
	return tokens
}

// cloned are copies of tokens that share nothing with them.
func cloned(tokens []Token) []Token {
	copies := slices.Clone(tokens)
	for i := range copies {
		copies[i].Surface = strings.Clone(copies[i].Surface)
		copies[i].Details = slices.Clone(copies[i].Details)
		if copies[i].Dependency != nil {
			dependency := *copies[i].Dependency
			copies[i].Dependency = &dependency
		}
	}
	return copies
}

// described are tokens as text, with their dependencies and not the
// addresses of these, for the message of a test.
func described(tokens []Token) string {
	var lines []string
	for _, token := range tokens {
		dependency := "no dependency"
		if token.Dependency != nil {
			dependency = fmt.Sprintf("%+v", *token.Dependency)
			token.Dependency = nil
		}
		lines = append(lines, fmt.Sprintf("%+v %s", token, dependency))
	}
	return strings.Join(lines, "\n")
}

// wantTokens fails the test unless the tokens are the ones that are wanted.
func wantTokens(t *testing.T, what string, got, want []Token) {
	t.Helper()
	if !reflect.DeepEqual(got, want) {
		t.Errorf("%s gives\n%s\nwant\n%s", what, described(got), described(want))
	}
}

// newCharacterFilter makes a character filter, which the test closes.
func newCharacterFilter(t testing.TB, kind string, args any) *CharacterFilter {
	t.Helper()
	filter, err := NewCharacterFilter(kind, args)
	if err != nil {
		t.Fatalf("the character filter %s: %v", kind, err)
	}
	t.Cleanup(func() { filter.Close() })
	return filter
}

// newTokenFilter makes a token filter, which the test closes.
func newTokenFilter(t testing.TB, kind string, args any) *TokenFilter {
	t.Helper()
	filter, err := NewTokenFilter(kind, args)
	if err != nil {
		t.Fatalf("the token filter %s: %v", kind, err)
	}
	t.Cleanup(func() { filter.Close() })
	return filter
}

// applied applies a token filter to tokens, which must succeed.
func applied(t testing.TB, filter *TokenFilter, tokens []Token, dictionary *Dictionary) []Token {
	t.Helper()
	filtered, err := filter.Apply(tokens, dictionary)
	if err != nil {
		t.Fatal(err)
	}
	return filtered
}

// Each shared case gives its tokens in four ways: with the filters applied
// one by one, with the filters appended to a builder as objects, with the
// filters appended by their names, and with the settings and the filters as
// one configuration.
func TestTheSharedCasesOfTheFilters(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	cases, _ := sharedFilterCases(t)
	ran := 0
	for _, c := range cases {
		// The Korean cases need ko-dic, which the library of the tests
		// does not have.
		if c.Dictionary != "embedded://ipadic" {
			continue
		}
		ran++
		t.Run(c.Name, func(t *testing.T) {
			want := c.want()
			mode, err := ParseMode(c.Mode)
			if err != nil {
				t.Fatal(err)
			}
			var userDictionary *UserDictionary
			if c.UserDictionary != nil {
				if userDictionary, err = LoadUserDictionaryFor(*c.UserDictionary, dictionary); err != nil {
					t.Fatal(err)
				}
				defer userDictionary.Close()
			}

			text := c.Text
			var texts []FilteredText
			for _, f := range c.CharacterFilters {
				filtered, err := newCharacterFilter(t, f.Kind, f.Args).Apply(text)
				if err != nil {
					t.Fatal(err)
				}
				texts = append(texts, filtered)
				text = filtered.Text
			}
			if text != c.FilteredText {
				t.Errorf("the filtered text is %q, want %q", text, c.FilteredText)
			}
			tokenizer := newTestTokenizer(t, dictionary, WithMode(mode), WithUserDictionary(userDictionary))
			tokens := tokenize(t, tokenizer, text)
			for _, f := range c.TokenFilters {
				given := cloned(tokens)
				filtered := applied(t, newTokenFilter(t, f.Kind, f.Args), tokens, dictionary)
				wantTokens(t, "the tokens given to "+f.Kind+": Apply", tokens, given)
				tokens = filtered
			}
			for i := range tokens {
				for _, filtered := range slices.Backward(texts) {
					tokens[i].ByteStart = filtered.CorrectStartOffset(tokens[i].ByteStart)
					tokens[i].ByteEnd = filtered.CorrectEndOffset(tokens[i].ByteEnd)
				}
			}
			wantTokens(t, "each filter applied by hand", tokens, want)

			objects := NewTokenizerBuilder().SetDictionaryInstance(dictionary).SetMode(mode)
			names := NewTokenizerBuilder().SetDictionary(c.Dictionary).SetMode(mode)
			defer objects.Close()
			defer names.Close()
			if c.UserDictionary != nil {
				objects.SetUserDictionaryInstance(userDictionary)
				names.SetUserDictionary(*c.UserDictionary)
			}
			for _, f := range c.CharacterFilters {
				objects.AppendCharacterFilterInstance(newCharacterFilter(t, f.Kind, f.Args))
				names.AppendCharacterFilter(f.Kind, f.Args)
			}
			for _, f := range c.TokenFilters {
				objects.AppendTokenFilterInstance(newTokenFilter(t, f.Kind, f.Args))
				names.AppendTokenFilter(f.Kind, f.Args)
			}
			wantTokens(t, "a tokenizer with the filters as objects", tokenize(t, build(t, objects), c.Text), want)
			wantTokens(t, "a tokenizer with the filters by name", tokenize(t, build(t, names), c.Text), want)

			segmenter := map[string]any{"dictionary": c.Dictionary, "mode": c.Mode}
			if c.UserDictionary != nil {
				segmenter["user_dictionary"] = *c.UserDictionary
			}
			config, err := NewTokenizerBuilderFromConfig(map[string]any{
				"segmenter": segmenter, "character_filters": c.CharacterFilters, "token_filters": c.TokenFilters,
			})
			if err != nil {
				t.Fatal(err)
			}
			defer config.Close()
			wantTokens(t, "a tokenizer of a configuration", tokenize(t, build(t, config), c.Text), want)
		})
	}
	if ran < 30 {
		t.Errorf("%d shared cases ran: the test did not find the cases it expects", ran)
	}
}

func TestAWrongFilterFailsWhenItIsMade(t *testing.T) {
	_, refused := sharedFilterCases(t)
	if len(refused) < 10 {
		t.Fatalf("%d filters are refused: the test did not find the cases it expects", len(refused))
	}
	for _, f := range refused {
		var err error
		switch f.Filter {
		case "character_filter":
			var filter *CharacterFilter
			if filter, err = NewCharacterFilter(f.Kind, f.Args); filter != nil {
				t.Errorf("%s with %v gives a filter", f.Kind, f.Args)
			}
		case "token_filter":
			var filter *TokenFilter
			if filter, err = NewTokenFilter(f.Kind, f.Args); filter != nil {
				t.Errorf("%s with %v gives a filter", f.Kind, f.Args)
			}
		default:
			t.Fatalf("%s is no filter", f.Filter)
		}
		var e *Error
		if !errors.As(err, &e) || e.Message != f.Message {
			t.Errorf("%s with %v fails with %v, want the message %q", f.Kind, f.Args, err, f.Message)
		}
	}

	// A file the arguments name is read when the filter is made.
	if _, err := NewTokenFilter("japanese_dependency", map[string]any{"model": "/no/such.model"}); !errors.Is(err, ErrIO) {
		t.Errorf("a model that is not there: err = %v, want an error of the kind io", err)
	}
}

// The arguments are those of the methods of the builder: what encoding/json
// makes a JSON object of.
func TestTheArgumentsOfAFilterThatIsMade(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	type stopTagsArgs struct {
		Tags []string `json:"tags"`
	}
	tokens := tokenize(t, newTestTokenizer(t, dictionary), "東京は")
	for _, args := range []any{
		map[string]any{"tags": []string{"助詞,係助詞"}},
		stopTagsArgs{Tags: []string{"助詞,係助詞"}},
		json.RawMessage(`{"tags":["助詞,係助詞"]}`),
	} {
		filter := newTokenFilter(t, "japanese_stop_tags", args)
		if got := surfaces(applied(t, filter, tokens, dictionary)); !slices.Equal(got, []string{"東京"}) {
			t.Errorf("the arguments %v give %q", args, got)
		}
	}
	for _, args := range []any{nil, map[string]any{}} {
		newTokenFilter(t, "lowercase", args)
	}
	for _, args := range []any{math.NaN(), make(chan int), "{}", []string{"a"}} {
		if _, err := NewCharacterFilter("mapping", args); !errors.Is(err, ErrInvalidArgument) {
			t.Errorf("a character filter with the arguments %v: err = %v, want an invalid argument", args, err)
		}
		if _, err := NewTokenFilter("lowercase", args); !errors.Is(err, ErrInvalidArgument) {
			t.Errorf("a token filter with the arguments %v: err = %v, want an invalid argument", args, err)
		}
	}
}

// A filtered text is a value: it needs neither the filter nor the library.
func TestAFilteredTextCorrectsOffsets(t *testing.T) {
	filter := newCharacterFilter(t, "mapping", map[string]any{
		"mapping": map[string]string{"㍿": "株式会社", "リンデラ": "L", "、": "", "!": "."},
	})
	filtered, err := filter.Apply("㍿のリンデラ、本!")
	if err != nil {
		t.Fatal(err)
	}
	filter.Close()
	if want := "株式会社のL本."; filtered.Text != want {
		t.Fatalf("the filtered text is %q, want %q", filtered.Text, want)
	}
	for _, c := range []struct{ offset, start, end int }{
		// The start and the end of 株式会社, which replaced ㍿ (3 bytes).
		{0, 0, 0}, {12, 3, 3},
		// の, whose end is the start of リンデラ (12 bytes).
		{13, 4, 4}, {15, 6, 6},
		// The end of L is that of リンデラ, before the comma, which was
		// removed, and the start of 本 is after the comma.
		{16, 21, 18},
		{17, 22, 22}, {19, 24, 24},
		// A replacement of as many bytes.
		{20, 25, 25},
		// Outside of the text.
		{-1, 0, 0}, {21, 25, 25}, {math.MaxInt, 25, 25}, {math.MinInt, 0, 0},
	} {
		if got := filtered.CorrectStartOffset(c.offset); got != c.start {
			t.Errorf("CorrectStartOffset(%d) = %d, want %d", c.offset, got, c.start)
		}
		if got := filtered.CorrectEndOffset(c.offset); got != c.end {
			t.Errorf("CorrectEndOffset(%d) = %d, want %d", c.offset, got, c.end)
		}
	}

	// Offsets no filter changed.
	unchanged, err := newCharacterFilter(t, "mapping", map[string]any{"mapping": map[string]string{"a": "b"}}).Apply("banana")
	if err != nil {
		t.Fatal(err)
	}
	for _, text := range []FilteredText{unchanged, {Text: "bbnbnb"}} {
		for name, correct := range map[string]func(int) int{
			"CorrectStartOffset": text.CorrectStartOffset, "CorrectEndOffset": text.CorrectEndOffset,
		} {
			if text.Text != "bbnbnb" || correct(4) != 4 || correct(7) != 6 {
				t.Errorf("%s of %+v corrects 4 to %d and 7 to %d", name, text, correct(4), correct(7))
			}
		}
	}
	var none FilteredText
	if start, end := none.CorrectStartOffset(3), none.CorrectEndOffset(3); start != 0 || end != 0 {
		t.Errorf("no text corrects 3 to %d and %d", start, end)
	}
	// A filter that deleted the whole text.
	all, err := newCharacterFilter(t, "regex", map[string]any{"pattern": "a", "replacement": ""}).Apply("aaa")
	if err != nil {
		t.Fatal(err)
	}
	if start, end := all.CorrectStartOffset(0), all.CorrectEndOffset(0); all.Text != "" || start != 3 || end != 0 {
		t.Errorf("%q, whose text was deleted, corrects 0 to %d and %d, want 3 and 0", all.Text, start, end)
	}
}

// The table of a filtered text is what a tokenizer with the filter corrects
// the offsets of its tokens by, for every kind of filter and at every token.
func TestTheCorrectionsAreWhatATokenizerDoes(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	const text = "㍿リンデラは、㌔㍍の   ﾊﾝｶｸと時々①②③…を　読んだ㌢。"
	for _, f := range []sharedFilter{
		{"unicode_normalize", map[string]any{"kind": "nfkc"}},
		{"unicode_normalize", map[string]any{"kind": "nfkd"}},
		{"mapping", map[string]any{"mapping": map[string]string{"リンデラ": "L", "、": "", "読": "yomu"}}},
		{"regex", map[string]any{"pattern": `\s+`, "replacement": ""}},
		{"japanese_iteration_mark", map[string]any{"normalize_kanji": true, "normalize_kana": true}},
	} {
		filter := newCharacterFilter(t, f.Kind, f.Args)
		filtered, err := filter.Apply(text)
		if err != nil {
			t.Fatal(err)
		}
		tokens := tokenize(t, newTestTokenizer(t, dictionary), filtered.Text)
		for i := range tokens {
			tokens[i].ByteStart = filtered.CorrectStartOffset(tokens[i].ByteStart)
			tokens[i].ByteEnd = filtered.CorrectEndOffset(tokens[i].ByteEnd)
		}
		builder := NewTokenizerBuilder().SetDictionaryInstance(dictionary).AppendCharacterFilterInstance(filter)
		defer builder.Close()
		wantTokens(t, f.Kind, tokens, tokenize(t, build(t, builder), text))
	}
}

func TestATextThatIsNotUTF8IsNotFiltered(t *testing.T) {
	filter := newCharacterFilter(t, "unicode_normalize", map[string]any{"kind": "nfkc"})
	if filtered, err := filter.Apply("\xff"); !errors.Is(err, ErrInvalidArgument) || filtered.Text != "" {
		t.Errorf("Apply = %q, %v, want an invalid argument", filtered.Text, err)
	}
	if filtered, err := filter.Apply(""); err != nil || filtered.Text != "" {
		t.Errorf("Apply of no text = %q, %v", filtered.Text, err)
	}
}

// Every field of a token a program makes reaches the filter, and comes back:
// the filter lowercase changes the surface alone.
func TestTheTokensOfAProgram(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	lowercase := newTokenFilter(t, "lowercase", nil)
	tokens := []Token{
		{
			Surface: "ABC", ByteStart: 3, ByteEnd: 6, Position: 4, PositionLength: 2,
			Details: []string{"名詞", "", "固有名詞"}, WordID: 7, Unknown: true,
			Dependency: &Dependency{Score: -0.5, Sentence: 1, Bunsetsu: 2, Head: 3, Role: RoleHeadFunction},
		},
		{
			Surface: "", ByteStart: 6, ByteEnd: 6, Position: 6, PositionLength: 1, Details: []string{},
			Dependency: &Dependency{Score: 1, Head: NoHead, Role: RoleOther},
		},
		{Surface: "東京", ByteStart: 6, ByteEnd: 12, Position: 7, PositionLength: 1, Details: []string{"名詞"}},
	}
	want := cloned(tokens)
	want[0].Surface = "abc"
	got := applied(t, lowercase, tokens, dictionary)
	wantTokens(t, "lowercase", got, want)

	// The tokens returned share nothing with those passed in.
	tokens[0].Details[0] = "動詞"
	tokens[0].Dependency.Score = 9
	tokens[2].Details[0] = "動詞"
	wantTokens(t, "lowercase, after a change of the tokens passed in,", got, want)

	// What is left out: one position, no details, no dependency.
	got = applied(t, lowercase, []Token{{Surface: "A", ByteEnd: 1}}, dictionary)
	wantTokens(t, "lowercase", got, []Token{{Surface: "a", ByteEnd: 1, PositionLength: 1, Details: []string{}}})

	for _, none := range [][]Token{nil, {}} {
		if got := applied(t, lowercase, none, dictionary); len(got) != 0 {
			t.Errorf("no token gives %v", got)
		}
	}
}

func TestTokensThatCannotBeAreRefused(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	lowercase := newTokenFilter(t, "lowercase", nil)
	for _, c := range []struct {
		name    string
		token   Token
		message string
	}{
		{"an end before the start", Token{Surface: "B", ByteStart: 2, ByteEnd: 1}, "token 1"},
		{"a negative start", Token{ByteStart: -1}, "tokens[1].ByteStart is negative: -1"},
		{"a negative end", Token{ByteEnd: -2}, "tokens[1].ByteEnd is negative: -2"},
		{"a negative position", Token{Position: -3}, "tokens[1].Position is negative: -3"},
		{"a negative position length", Token{PositionLength: -4}, "tokens[1].PositionLength is negative: -4"},
		{"a surface that is not UTF-8", Token{Surface: "\xff", ByteEnd: 1}, "tokens[1].surface"},
		{"a detail that is not UTF-8", Token{Details: []string{"a", "\xff"}}, "tokens[1].details[1]"},
		{"a negative sentence", Token{Dependency: &Dependency{Sentence: -1}}, "tokens[1].Dependency.Sentence is out of range: -1"},
		{"a negative bunsetsu", Token{Dependency: &Dependency{Bunsetsu: -1}}, "tokens[1].Dependency.Bunsetsu is out of range: -1"},
		{"a head that is not NoHead", Token{Dependency: &Dependency{Head: -2}}, "tokens[1].Dependency.Head is out of range: -2"},
		{"a head of 32 bits that stands for none", Token{Dependency: &Dependency{Head: math.MaxUint32}}, "tokens[1].Dependency.Head is out of range: 4294967295"},
		{"a sentence of more than 32 bits", Token{Dependency: &Dependency{Sentence: 1 << 32}}, "tokens[1].Dependency.Sentence is out of range: 4294967296"},
		{"a role that is none", Token{Dependency: &Dependency{Role: 9}}, "role: 9"},
	} {
		filtered, err := lowercase.Apply([]Token{{Surface: "A", ByteEnd: 1}, c.token}, dictionary)
		if !errors.Is(err, ErrInvalidArgument) || !strings.Contains(err.Error(), c.message) || filtered != nil {
			t.Errorf("%s: Apply = %v, %v, want an invalid argument with %q", c.name, filtered, err, c.message)
		}
	}
	// The filter stays usable.
	if got := surfaces(applied(t, lowercase, []Token{{Surface: "A", ByteEnd: 1}}, dictionary)); !slices.Equal(got, []string{"a"}) {
		t.Errorf("after the failures, lowercase gives %q", got)
	}
}

// The C memory the package stores pointers in is zeroed first. What it held
// before can be the address of Go memory that was freed, which stops the
// program ("found bad pointer in Go heap") when a pointer replaces it while
// the garbage collector marks. The byte after the last string, which nothing
// writes, shows whether it was.
func TestTheMemoryOfAnArgumentIsZeroed(t *testing.T) {
	// The C library gives a thread the memory it freed last.
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	texts, tokens := []string{"a", "bc", ""}, []Token{{}}
	array, free := textsArg(texts)
	free()
	list, free, err := tokensArg(tokens)
	if err != nil {
		t.Fatal(err)
	}
	free()
	for range 10 {
		testSpoiledMemory(t, len(texts)*int(unsafe.Sizeof(array[0]))+len("abc")+1)
		array, free = textsArg(texts)
		if after := *array[2].ptr; after != 0 {
			t.Errorf("the memory of the texts has the byte %#x of before", after)
		}
		free()

		testSpoiledMemory(t, int(unsafe.Sizeof(list[0]))+1)
		if list, free, err = tokensArg(tokens); err != nil {
			t.Fatal(err)
		}
		if after := *list[0].surface.ptr; after != 0 {
			t.Errorf("the memory of the tokens has the byte %#x of before", after)
		}
		free()
	}
}

// What is closed, or nil, is an error of the call, and the first error of a
// builder.
func TestFiltersThatAreClosed(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	closedDictionary, err := LoadDictionary(testDictionary(t))
	if err != nil {
		t.Fatal(err)
	}
	userDictionary, err := LoadUserDictionaryFor(userDictionaryFile(t), dictionary)
	if err != nil {
		t.Fatal(err)
	}
	closedCharacterFilter := newCharacterFilter(t, "unicode_normalize", map[string]any{"kind": "nfkc"})
	closedTokenFilter := newTokenFilter(t, "lowercase", nil)
	for _, closer := range []interface{ Close() error }{closedDictionary, userDictionary, closedCharacterFilter, closedTokenFilter} {
		// A second call does nothing.
		for range 2 {
			if err := closer.Close(); err != nil {
				t.Fatal(err)
			}
		}
	}
	lowercase := newTokenFilter(t, "lowercase", nil)
	apply := func(filter *TokenFilter, dictionary *Dictionary) func() error {
		return func() error { _, err := filter.Apply(nil, dictionary); return err }
	}
	filterText := func(filter *CharacterFilter) func() error {
		return func() error { _, err := filter.Apply("a"); return err }
	}
	set := func(change func(*TokenizerBuilder) *TokenizerBuilder) func() error {
		return func() error {
			builder := NewTokenizerBuilder()
			defer builder.Close()
			tokenizer, err := change(builder).SetDictionaryInstance(dictionary).Build()
			if tokenizer != nil {
				t.Error("a builder with an error built a tokenizer")
			}
			return err
		}
	}
	for _, c := range []struct {
		name string
		call func() error
		want error
	}{
		{"a closed character filter", filterText(closedCharacterFilter), ErrClosed},
		{"no character filter", filterText(nil), ErrInvalidArgument},
		{"a closed token filter", apply(closedTokenFilter, dictionary), ErrClosed},
		{"no token filter", apply(nil, dictionary), ErrInvalidArgument},
		{"a token filter with a closed dictionary", apply(lowercase, closedDictionary), ErrClosed},
		{"a token filter without a dictionary", apply(lowercase, nil), ErrInvalidArgument},
		{"a builder with a closed character filter", set(func(b *TokenizerBuilder) *TokenizerBuilder {
			return b.AppendCharacterFilterInstance(closedCharacterFilter)
		}), ErrClosed},
		{"a builder with no character filter", set(func(b *TokenizerBuilder) *TokenizerBuilder { return b.AppendCharacterFilterInstance(nil) }), ErrInvalidArgument},
		{"a builder with a closed token filter", set(func(b *TokenizerBuilder) *TokenizerBuilder { return b.AppendTokenFilterInstance(closedTokenFilter) }), ErrClosed},
		{"a builder with no token filter", set(func(b *TokenizerBuilder) *TokenizerBuilder { return b.AppendTokenFilterInstance(nil) }), ErrInvalidArgument},
		{"a builder with a closed dictionary", set(func(b *TokenizerBuilder) *TokenizerBuilder { return b.SetDictionaryInstance(closedDictionary) }), ErrClosed},
		{"a builder with no dictionary", set(func(b *TokenizerBuilder) *TokenizerBuilder { return b.SetDictionaryInstance(nil) }), ErrInvalidArgument},
		{"a builder with a closed user dictionary", set(func(b *TokenizerBuilder) *TokenizerBuilder { return b.SetUserDictionaryInstance(userDictionary) }), ErrClosed},
		{"a builder with no user dictionary", set(func(b *TokenizerBuilder) *TokenizerBuilder { return b.SetUserDictionaryInstance(nil) }), ErrInvalidArgument},
	} {
		if err := c.call(); !errors.Is(err, c.want) {
			t.Errorf("%s: err = %v, want %v", c.name, err, c.want)
		}
	}
}

func TestObjectsAndNamesRunInTheOrderTheyWereAppended(t *testing.T) {
	mapping := func(from, to string) map[string]any {
		return map[string]any{"mapping": map[string]string{from: to}}
	}
	builder := NewTokenizerBuilder().
		SetDictionaryInstance(testLoadedDictionary(t)).
		AppendCharacterFilter("mapping", mapping("a", "b")).
		AppendCharacterFilterInstance(newCharacterFilter(t, "mapping", mapping("b", "c"))).
		AppendCharacterFilter("mapping", mapping("c", "d")).
		AppendTokenFilterInstance(newTokenFilter(t, "mapping", mapping("d", "e"))).
		AppendTokenFilter("mapping", mapping("e", "f")).
		AppendTokenFilterInstance(newTokenFilter(t, "mapping", mapping("f", "g")))
	defer builder.Close()
	if got := surfaces(tokenize(t, build(t, builder), "a")); !slices.Equal(got, []string{"g"}) {
		t.Errorf("a becomes %q, want g", got)
	}
}

// The builders and the tokenizers do not need the objects: they are closed
// before the tokenizers are built and used. One filter serves several
// builders.
func TestABuilderDoesNotNeedTheObjectsAfterwards(t *testing.T) {
	dictionary, err := LoadDictionary(testDictionary(t))
	if err != nil {
		t.Fatal(err)
	}
	userDictionary, err := LoadUserDictionaryFor(userDictionaryFile(t), dictionary)
	if err != nil {
		t.Fatal(err)
	}
	normalize := newCharacterFilter(t, "unicode_normalize", map[string]any{"kind": "nfkc"})
	baseForm := newTokenFilter(t, "japanese_base_form", nil)
	var builders []*TokenizerBuilder
	for range 2 {
		builders = append(builders, NewTokenizerBuilder().
			SetDictionaryInstance(dictionary).
			SetUserDictionaryInstance(userDictionary).
			AppendCharacterFilterInstance(normalize).
			AppendTokenFilterInstance(baseForm))
	}
	for _, closer := range []interface{ Close() error }{dictionary, userDictionary, normalize, baseForm} {
		closer.Close()
	}
	for _, builder := range builders {
		defer builder.Close()
		got := surfaces(tokenize(t, build(t, builder), "㍿と東京スカイツリーで読んだ"))
		if want := []string{"株式会社", "と", "東京スカイツリー", "で", "読む", "だ"}; !slices.Equal(got, want) {
			t.Errorf("surfaces = %q, want %q", got, want)
		}
	}
}

// Of the dictionaries set, by a path or as an object, the last one is used.
func TestTheLastDictionarySetIsUsed(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	userDictionary, err := LoadUserDictionaryFor(userDictionaryFile(t), dictionary)
	if err != nil {
		t.Fatal(err)
	}
	defer userDictionary.Close()
	builder := NewTokenizerBuilder().
		SetDictionary("/no/such/dictionary").
		SetDictionaryInstance(dictionary).
		SetUserDictionary("/no/such/user_dictionary.csv").
		SetUserDictionaryInstance(userDictionary)
	defer builder.Close()
	if first := firstToken(t, build(t, builder)); first.Surface != "東京スカイツリー" {
		t.Errorf("the first token is %q", first.Surface)
	}
	if _, err := builder.SetUserDictionary("/no/such/user_dictionary.csv").Build(); err == nil {
		t.Error("a user dictionary that is not there was loaded")
	}
	builder.SetUserDictionaryInstance(userDictionary)
	if _, err := builder.SetDictionary("/no/such/dictionary").Build(); err == nil {
		t.Error("a dictionary that is not there was loaded")
	}
}

// Goroutines may apply one filter at the same time, and Close waits for
// them: a call gives what it gives alone, or ErrClosed.
func TestGoroutinesShareAFilter(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	normalize := newCharacterFilter(t, "unicode_normalize", map[string]any{"kind": "nfkc"})
	baseForm := newTokenFilter(t, "japanese_base_form", nil)
	tokens := tokenize(t, newTestTokenizer(t, dictionary), "本を読んだ")
	want := applied(t, baseForm, tokens, dictionary)

	started := make(chan struct{}, 8)
	var group sync.WaitGroup
	for range 8 {
		group.Go(func() {
			for i := 0; ; i++ {
				filtered, err := normalize.Apply("㍿")
				if err == nil && (filtered.Text != "株式会社" || filtered.CorrectEndOffset(12) != 3) {
					t.Errorf("Apply = %+v", filtered)
				}
				got, tokenErr := baseForm.Apply(tokens, dictionary)
				if tokenErr == nil {
					wantTokens(t, "japanese_base_form", got, want)
				}
				if i == 0 {
					started <- struct{}{}
				}
				if err != nil && tokenErr != nil {
					if !errors.Is(err, ErrClosed) || !errors.Is(tokenErr, ErrClosed) {
						t.Errorf("Apply after Close: %v, %v", err, tokenErr)
					}
					return
				}
			}
		})
	}
	for range 8 {
		<-started
	}
	normalize.Close()
	baseForm.Close()
	group.Wait()
}

// The left-space penalty as a Go value is the one of its JSON text. The rule
// is one IPADIC can show: a particle right after a space costs so much that
// は is no longer read as one.
func TestSpacePenaltyAsAValue(t *testing.T) {
	type rule struct {
		POS  []string `json:"pos"`
		Cost int      `json:"cost"`
	}
	type rules struct {
		Rules []rule `json:"rules"`
	}
	dictionary := testLoadedDictionary(t)
	particle := func(tokenizer *Tokenizer) bool {
		return tokenize(t, tokenizer, "私 は 学生 です")[1].Details[0] == "助詞"
	}
	for _, c := range []struct {
		name     string
		penalty  any
		particle bool
	}{
		{"nil", nil, true},
		{"false", false, true},
		{"a map", map[string]any{"rules": []any{map[string]any{"pos": []string{"助詞"}, "cost": 30000}}}, false},
		{"a struct", rules{[]rule{{[]string{"助詞"}, 30000}}}, false},
		{"JSON text", json.RawMessage(`{"rules":[{"pos":["助詞"],"cost":30000}]}`), false},
	} {
		if got := particle(newTestTokenizer(t, dictionary, WithSpacePenalty(c.penalty))); got != c.particle {
			t.Errorf("NewTokenizer with the penalty %s: は is a particle: %v, want %v", c.name, got, c.particle)
		}
		// It replaces a penalty that was set before.
		builder := ipadicBuilder(t).SetSpacePenaltyJSON(`{"rules":[{"pos":["名詞"],"cost":1}]}`).SetSpacePenalty(c.penalty)
		defer builder.Close()
		if got := particle(build(t, builder)); got != c.particle {
			t.Errorf("a builder with the penalty %s: は is a particle: %v, want %v", c.name, got, c.particle)
		}
	}

	// IPADIC ships no rules, which true requires.
	if tokenizer, err := NewTokenizer(dictionary, WithSpacePenalty(true)); !errors.Is(err, ErrDictionary) || tokenizer != nil {
		t.Errorf("NewTokenizer with the penalty true = %v, %v, want an error of the kind dictionary", tokenizer, err)
	}
	for _, penalty := range []any{1, "false", []string{"JKS"}, math.NaN(), make(chan int)} {
		if tokenizer, err := NewTokenizer(dictionary, WithSpacePenalty(penalty)); !errors.Is(err, ErrInvalidArgument) || tokenizer != nil {
			t.Errorf("NewTokenizer with the penalty %v = %v, %v, want an invalid argument", penalty, tokenizer, err)
		}
		builder := ipadicBuilder(t).SetSpacePenalty(penalty)
		if err := builder.Err(); !errors.Is(err, ErrInvalidArgument) {
			t.Errorf("a builder with the penalty %v: err = %v, want an invalid argument", penalty, err)
		}
		builder.Close()
	}
}

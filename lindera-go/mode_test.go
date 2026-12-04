package lindera

import (
	"errors"
	"reflect"
	"testing"
)

// The penalty and the mode, and what a tokenizer does with them. The text
// and the tokens each mode gives are those of the C tests
// (lindera-c/tests/c/test_modes.c).

const modeText = "関西国際空港限定トートバッグ"

var (
	normalSurfaces    = []string{"関西国際空港", "限定", "トートバッグ"}
	decomposeSurfaces = []string{"関西", "国際", "空港", "限定", "トートバッグ"}
	// With a threshold of 4 for the words that are not of kanji alone.
	shortKatakanaSurfaces = []string{"関西", "国際", "空港", "限定", "トー", "トバッグ"}
)

// shortKatakana is the penalty that gives shortKatakanaSurfaces.
var shortKatakana = Penalty{
	KanjiPenaltyLengthThreshold: 2,
	KanjiPenaltyLengthPenalty:   3000,
	OtherPenaltyLengthThreshold: 4,
	OtherPenaltyLengthPenalty:   3000,
}

// noPenalty costs a long word nothing: decompose mode keeps the compound
// whole, as normal mode does.
var noPenalty = Penalty{KanjiPenaltyLengthThreshold: 2, OtherPenaltyLengthThreshold: 7}

// testLoadedDictionary loads the dictionary of the tests, which the test
// closes.
func testLoadedDictionary(t testing.TB) *Dictionary {
	t.Helper()
	dictionary, err := LoadDictionary(testDictionary(t))
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { dictionary.Close() })
	return dictionary
}

// newTestTokenizer makes a tokenizer from a dictionary, which the test
// closes.
func newTestTokenizer(t testing.TB, dictionary *Dictionary, opts ...TokenizerOption) *Tokenizer {
	t.Helper()
	tokenizer, err := NewTokenizer(dictionary, opts...)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { tokenizer.Close() })
	return tokenizer
}

// wantSurfaces fails the test unless the tokenizer gives these surfaces for
// the text of the modes.
func wantSurfaces(t *testing.T, what string, tokenizer *Tokenizer, want []string) {
	t.Helper()
	if got := surfaces(tokenize(t, tokenizer, modeText)); !reflect.DeepEqual(got, want) {
		t.Errorf("%s: surfaces = %q, want %q", what, got, want)
	}
}

func TestDefaultPenalty(t *testing.T) {
	penalty, err := DefaultPenalty()
	if err != nil {
		t.Fatal(err)
	}
	want := Penalty{
		KanjiPenaltyLengthThreshold: 2,
		KanjiPenaltyLengthPenalty:   3000,
		OtherPenaltyLengthThreshold: 7,
		OtherPenaltyLengthPenalty:   1700,
	}
	if penalty != want {
		t.Errorf("DefaultPenalty() = %+v, want %+v", penalty, want)
	}
}

func TestModeNamesAndKinds(t *testing.T) {
	var zero Mode
	for _, c := range []struct {
		what      string
		mode      Mode
		name      string
		decompose bool
	}{
		{"NormalMode()", NormalMode(), "normal", false},
		{"the zero value", zero, "normal", false},
		{"DecomposeMode()", DecomposeMode(), "decompose", true},
		{"DecomposeModeWithPenalty", DecomposeModeWithPenalty(shortKatakana), "decompose", true},
	} {
		if got := c.mode.String(); got != c.name {
			t.Errorf("%s: String() = %q, want %q", c.what, got, c.name)
		}
		if c.mode.IsDecompose() != c.decompose || c.mode.IsNormal() == c.decompose {
			t.Errorf("%s: IsNormal() = %v, IsDecompose() = %v", c.what, c.mode.IsNormal(), c.mode.IsDecompose())
		}
	}
}

func TestModePenalty(t *testing.T) {
	// The normal mode has no penalty.
	if penalty, ok := NormalMode().Penalty(); ok || penalty != (Penalty{}) {
		t.Errorf("NormalMode().Penalty() = %+v, %v", penalty, ok)
	}
	// The decompose mode has the default of the library, or the one it
	// was made with.
	defaults, err := DefaultPenalty()
	if err != nil {
		t.Fatal(err)
	}
	if penalty, ok := DecomposeMode().Penalty(); !ok || penalty != defaults {
		t.Errorf("DecomposeMode().Penalty() = %+v, %v, want %+v", penalty, ok, defaults)
	}
	custom := Penalty{
		KanjiPenaltyLengthThreshold: 11,
		KanjiPenaltyLengthPenalty:   -22,
		OtherPenaltyLengthThreshold: 33,
		OtherPenaltyLengthPenalty:   44,
	}
	if penalty, ok := DecomposeModeWithPenalty(custom).Penalty(); !ok || penalty != custom {
		t.Errorf("DecomposeModeWithPenalty(...).Penalty() = %+v, %v, want %+v", penalty, ok, custom)
	}
}

// Two modes are the same when they are both normal, or both decompose with
// the same penalty.
func TestModeEqual(t *testing.T) {
	defaults, err := DefaultPenalty()
	if err != nil {
		t.Fatal(err)
	}
	var zero Mode
	negative := DecomposeModeWithPenalty(Penalty{KanjiPenaltyLengthThreshold: -1})
	for _, c := range []struct {
		what  string
		a, b  Mode
		equal bool
	}{
		{"normal and normal", NormalMode(), NormalMode(), true},
		{"normal and the zero value", NormalMode(), zero, true},
		{"decompose and decompose", DecomposeMode(), DecomposeMode(), true},
		{"decompose and the default penalty", DecomposeMode(), DecomposeModeWithPenalty(defaults), true},
		{"the same penalty", DecomposeModeWithPenalty(shortKatakana), DecomposeModeWithPenalty(shortKatakana), true},
		{"decompose and normal", DecomposeMode(), NormalMode(), false},
		{"decompose and another penalty", DecomposeMode(), DecomposeModeWithPenalty(shortKatakana), false},
		{"two penalties", DecomposeModeWithPenalty(noPenalty), DecomposeModeWithPenalty(shortKatakana), false},
		{"a penalty that is not valid and itself", negative, negative, false},
		{"normal and a penalty that is not valid", NormalMode(), negative, false},
	} {
		if got := c.a.Equal(c.b); got != c.equal {
			t.Errorf("%s: Equal = %v, want %v", c.what, got, c.equal)
		}
		if got := c.b.Equal(c.a); got != c.equal {
			t.Errorf("%s, the other way: Equal = %v, want %v", c.what, got, c.equal)
		}
	}
}

// Each of the four values of a penalty reaches the library: a mode whose
// penalty differs from the default in one value is another mode.
func TestModeEqualTellsEachValueOfThePenalty(t *testing.T) {
	defaults, err := DefaultPenalty()
	if err != nil {
		t.Fatal(err)
	}
	for _, c := range []struct {
		value  string
		change func(*Penalty)
	}{
		{"KanjiPenaltyLengthThreshold", func(p *Penalty) { p.KanjiPenaltyLengthThreshold++ }},
		{"KanjiPenaltyLengthPenalty", func(p *Penalty) { p.KanjiPenaltyLengthPenalty++ }},
		{"OtherPenaltyLengthThreshold", func(p *Penalty) { p.OtherPenaltyLengthThreshold++ }},
		{"OtherPenaltyLengthPenalty", func(p *Penalty) { p.OtherPenaltyLengthPenalty++ }},
	} {
		penalty := defaults
		c.change(&penalty)
		mode := DecomposeModeWithPenalty(penalty)
		if mode.Equal(DecomposeMode()) {
			t.Errorf("a mode with another %s equals the mode of the default penalty", c.value)
		}
		if !mode.Equal(DecomposeModeWithPenalty(penalty)) {
			t.Errorf("a mode with another %s does not equal itself", c.value)
		}
	}
}

func TestParseMode(t *testing.T) {
	normal, err := ParseMode("normal")
	if err != nil || !normal.IsNormal() || !normal.Equal(NormalMode()) {
		t.Errorf("ParseMode(normal) = %v, %v", normal, err)
	}
	decompose, err := ParseMode("decompose")
	if err != nil || !decompose.IsDecompose() || !decompose.Equal(DecomposeMode()) {
		t.Errorf("ParseMode(decompose) = %v, %v", decompose, err)
	}
	// A name that is no mode.
	for _, name := range []string{"search", "", "Normal"} {
		mode, err := ParseMode(name)
		if !errors.Is(err, ErrInvalidArgument) || !mode.IsNormal() {
			t.Errorf("ParseMode(%q) = %v, %v, want an invalid argument", name, mode, err)
		}
	}
}

// A tokenizer from a builder with a mode.
func TestBuilderSetsTheMode(t *testing.T) {
	// The default is the normal mode.
	wantSurfaces(t, "no mode", build(t, ipadicBuilder(t)), normalSurfaces)
	wantSurfaces(t, "the normal mode", build(t, ipadicBuilder(t).SetMode(NormalMode())), normalSurfaces)
	wantSurfaces(t, "the decompose mode", build(t, ipadicBuilder(t).SetMode(DecomposeMode())), decomposeSurfaces)
	wantSurfaces(t, "a penalty", build(t, ipadicBuilder(t).SetMode(DecomposeModeWithPenalty(shortKatakana))), shortKatakanaSurfaces)
	wantSurfaces(t, "no penalty", build(t, ipadicBuilder(t).SetMode(DecomposeModeWithPenalty(noPenalty))), normalSurfaces)
	// The last mode that was set is the mode.
	wantSurfaces(t, "two modes", build(t, ipadicBuilder(t).SetMode(DecomposeMode()).SetMode(NormalMode())), normalSurfaces)

	// A penalty that is not valid is the error of the builder.
	builder := ipadicBuilder(t).SetMode(DecomposeModeWithPenalty(Penalty{OtherPenaltyLengthThreshold: -1}))
	defer builder.Close()
	if err := builder.Err(); !errors.Is(err, ErrInvalidArgument) {
		t.Fatalf("Err() = %v, want an invalid argument", err)
	}
	if _, err := builder.SetMode(NormalMode()).Build(); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("Build() = %v, want the invalid argument", err)
	}
}

// A tokenizer from a dictionary that is loaded, and a mode.
func TestNewTokenizerWithAMode(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	wantSurfaces(t, "no option", newTestTokenizer(t, dictionary), normalSurfaces)
	wantSurfaces(t, "an option that is nil", newTestTokenizer(t, dictionary, nil), normalSurfaces)
	wantSurfaces(t, "the normal mode", newTestTokenizer(t, dictionary, WithMode(NormalMode())), normalSurfaces)
	wantSurfaces(t, "the decompose mode", newTestTokenizer(t, dictionary, WithMode(DecomposeMode())), decomposeSurfaces)
	wantSurfaces(t, "a penalty", newTestTokenizer(t, dictionary, WithMode(DecomposeModeWithPenalty(shortKatakana))), shortKatakanaSurfaces)
	wantSurfaces(t, "no penalty", newTestTokenizer(t, dictionary, WithMode(DecomposeModeWithPenalty(noPenalty))), normalSurfaces)
	// The last option is the mode.
	wantSurfaces(t, "two modes", newTestTokenizer(t, dictionary, WithMode(DecomposeMode()), WithMode(NormalMode())), normalSurfaces)

	// A penalty that is not valid.
	if tokenizer, err := NewTokenizer(dictionary, WithMode(DecomposeModeWithPenalty(Penalty{KanjiPenaltyLengthThreshold: -1}))); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("NewTokenizer with a negative threshold = %v, %v, want an invalid argument", tokenizer, err)
	}

	// The tokenizer keeps what it needs of the dictionary: it works after
	// the dictionary is closed, and so do its copies.
	tokenizer := newTestTokenizer(t, dictionary, WithMode(DecomposeMode()))
	if err := dictionary.Close(); err != nil {
		t.Fatal(err)
	}
	wantSurfaces(t, "after the dictionary is closed", tokenizer, decomposeSurfaces)
	tokenizer.handles.limit = 2
	first, giveBack := borrowed(t, tokenizer.handles)
	wantSurfaces(t, "a copy, after the dictionary is closed", tokenizer, decomposeSurfaces)
	giveBack()
	if first != tokenizer.handles.first {
		t.Errorf("the handle that was lent first is not the one the tokenizer was made with")
	}
}

func TestNewTokenizerWithoutADictionary(t *testing.T) {
	tokenizer, err := NewTokenizer(nil)
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindInvalidArgument || e.Message != "the dictionary is nil" || tokenizer != nil {
		t.Errorf("NewTokenizer(nil) = %v, %v, want an invalid argument", tokenizer, err)
	}
	dictionary := testLoadedDictionary(t)
	if err := dictionary.Close(); err != nil {
		t.Fatal(err)
	}
	if tokenizer, err := NewTokenizer(dictionary); !errors.Is(err, ErrClosed) || tokenizer != nil {
		t.Errorf("NewTokenizer of a dictionary that is closed = %v, %v, want ErrClosed", tokenizer, err)
	}
}

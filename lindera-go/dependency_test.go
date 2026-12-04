package lindera

import (
	"errors"
	"testing"
)

// dependencyTokenizer is a tokenizer with the token filter
// japanese_dependency. The model is the one of the tests of lindera-analysis
// (resources/dependency/test_model_ipadic.bin): a chunker over the part of
// speech and a parser that makes every bunsetsu depend on the next. The
// expected values are those of the C tests (lindera-c/tests/c/test_dependency.c).
func dependencyTokenizer(t *testing.T) *Tokenizer {
	t.Helper()
	if !HasFeature("dependency") {
		t.Skip("the library has no feature dependency")
	}
	model := repoFile(t, "resources/dependency/test_model_ipadic.bin")
	return build(t, ipadicBuilder(t).AppendTokenFilter("japanese_dependency", map[string]string{"model": model}))
}

func TestDependency(t *testing.T) {
	tokenizer := dependencyTokenizer(t)
	want := []struct {
		surface  string
		bunsetsu int
		head     int
		role     BunsetsuRole
		score    float64
	}{
		{"彼", 0, 1, RoleHead, 1.0},
		{"は", 0, 1, RoleFunction, 1.0},
		{"本", 1, 2, RoleHead, 0.0},
		{"を", 1, 2, RoleFunction, 0.0},
		{"読ん", 2, NoHead, RoleHead, 0.0},
		{"だ", 2, NoHead, RoleFunction, 0.0},
		{"。", 2, NoHead, RoleOther, 0.0},
	}
	tokens := tokenize(t, tokenizer, "彼は本を読んだ。")
	if len(tokens) != len(want) {
		t.Fatalf("surfaces = %q", surfaces(tokens))
	}
	for i, token := range tokens {
		dependency := token.Dependency
		if dependency == nil {
			t.Fatalf("token %d (%s) has no dependency", i, token.Surface)
		}
		got := Dependency{Score: want[i].score, Sentence: 0, Bunsetsu: want[i].bunsetsu, Head: want[i].head, Role: want[i].role}
		if token.Surface != want[i].surface || *dependency != got {
			t.Errorf("token %d: %s %+v, want %s %+v", i, token.Surface, *dependency, want[i].surface, got)
		}
	}

	// The sentences of a text are numbered, and the bunsetsu of each start
	// at 0.
	tokens = tokenize(t, tokenizer, "彼は本を読んだ。本を読んだ。")
	if len(tokens) != 12 {
		t.Fatalf("surfaces = %q", surfaces(tokens))
	}
	if tokens[6].Dependency.Sentence != 0 || tokens[7].Surface != "本" ||
		tokens[7].Dependency.Sentence != 1 || tokens[7].Dependency.Bunsetsu != 0 {
		t.Errorf("tokens 6 and 7: %+v, %s %+v", *tokens[6].Dependency, tokens[7].Surface, *tokens[7].Dependency)
	}
	// Each token has a dependency of its own.
	if tokens[0].Dependency == tokens[1].Dependency {
		t.Errorf("two tokens share one dependency")
	}
}

func TestBunsetsuRoleNames(t *testing.T) {
	for role, want := range map[BunsetsuRole]string{
		RoleHead:         "head",
		RoleFunction:     "function",
		RoleHeadFunction: "head_function",
		RoleOther:        "other",
		4:                "unknown",
	} {
		if got := role.String(); got != want {
			t.Errorf("the name of the role %d is %q, want %q", role, got, want)
		}
	}
}

// A model that cannot be read is an error of the build, with a message.
func TestDependencyModelThatCannotBeRead(t *testing.T) {
	if !HasFeature("dependency") {
		t.Skip("the library has no feature dependency")
	}
	tokenizer, err := ipadicBuilder(t).
		AppendTokenFilter("japanese_dependency", map[string]string{"model": "no/such/model.bin"}).
		Build()
	var e *Error
	if tokenizer != nil || !errors.As(err, &e) || e.Kind == KindPanic || e.Message == "" {
		t.Errorf("Build() = %v, %#v", tokenizer, err)
	}
}

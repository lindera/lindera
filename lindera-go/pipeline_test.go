package lindera

import (
	"strings"
	"testing"
)

// The character filters and the token filters of the page of the
// documentation on the text processing pipeline, one at a time and together,
// with the texts and the tokens the page gives (IPADIC), which are those of
// the C tests (lindera-c/tests/c/test_pipeline.c). The arguments are the Go
// values the page shows.

// pipelineFilter is a filter of a test: a character filter or a token
// filter, its name and its arguments.
type pipelineFilter struct {
	character bool
	kind      string
	args      any
}

// stopTags are the parts of speech the page removes.
var stopTags = []string{"助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"}

func TestTheFiltersOfThePipelinePage(t *testing.T) {
	for _, c := range []struct {
		name    string
		filters []pipelineFilter
		text    string
		want    string
	}{
		{"no filter, full-width letters", nil, "Ｌｉｎｄｅｒａ", "Ｌｉｎｄｅｒａ"},
		{"unicode_normalize", []pipelineFilter{{true, "unicode_normalize", map[string]any{"kind": "nfkc"}}}, "Ｌｉｎｄｅｒａ", "Lindera"},
		{"mapping", []pipelineFilter{{true, "mapping", map[string]any{"mapping": map[string]string{"リンデラ": "Lindera"}}}}, "リンデラは", "Lindera/は"},
		{"no filter, an iteration mark", nil, "時々", "時々"},
		{"japanese_iteration_mark", []pipelineFilter{{true, "japanese_iteration_mark", map[string]any{"normalize_kanji": true, "normalize_kana": true}}}, "時々", "時時"},
		{"lowercase", []pipelineFilter{{false, "lowercase", nil}}, "Lindera", "lindera"},
		{"no filter, an inflected word", nil, "食べた", "食べ/た"},
		{"japanese_base_form", []pipelineFilter{{false, "japanese_base_form", nil}}, "食べた", "食べる/た"},
		{"no filter, particles", nil, "東京は晴れです", "東京/は/晴れ/です"},
		{"japanese_stop_tags", []pipelineFilter{{false, "japanese_stop_tags", map[string]any{"tags": stopTags}}}, "東京は晴れです", "東京/晴れ"},
		{"no filter, parts of speech", nil, "形態素解析を行う", "形態素/解析/を/行う"},
		{"japanese_keep_tags", []pipelineFilter{{false, "japanese_keep_tags", map[string]any{"tags": []string{"名詞,一般"}}}}, "形態素解析を行う", "形態素"},
		{"no filter, a prolonged sound mark", nil, "ライブラリー", "ライブラリー"},
		{"japanese_katakana_stem", []pipelineFilter{{false, "japanese_katakana_stem", map[string]any{"min": 3}}}, "ライブラリー", "ライブラリ"},
		// The filters run in the order they were appended: the
		// character filters on the text, then the token filters on the
		// tokens.
		{"the whole pipeline", []pipelineFilter{
			{true, "unicode_normalize", map[string]any{"kind": "nfkc"}},
			{true, "japanese_iteration_mark", map[string]any{"normalize_kanji": true, "normalize_kana": true}},
			{false, "japanese_base_form", nil},
			{false, "japanese_stop_tags", map[string]any{"tags": append(append([]string{}, stopTags...), "記号,句点", "記号,読点")}},
			{false, "lowercase", nil},
		}, "Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。", "lindera/形態素/解析/行う/ライブラリ"},
	} {
		builder := ipadicBuilder(t)
		for _, filter := range c.filters {
			if filter.character {
				builder.AppendCharacterFilter(filter.kind, filter.args)
			} else {
				builder.AppendTokenFilter(filter.kind, filter.args)
			}
		}
		tokenizer := build(t, builder)
		builder.Close()
		if got := strings.Join(surfaces(tokenize(t, tokenizer, c.text)), "/"); got != c.want {
			t.Errorf("%s: %s gives %s, want %s", c.name, c.text, got, c.want)
		}
	}
}

// A tokenizer that is made from a dictionary has no filters, and a builder
// with a mode and a user dictionary has its filters too.
func TestFiltersWithAModeAndAUserDictionary(t *testing.T) {
	builder := ipadicBuilder(t).
		SetMode(DecomposeMode()).
		SetUserDictionary(userDictionaryFile(t)).
		AppendCharacterFilter("unicode_normalize", map[string]any{"kind": "nfkc"}).
		AppendTokenFilter("japanese_stop_tags", map[string]any{"tags": stopTags})
	defer builder.Close()
	tokenizer := build(t, builder)
	got := strings.Join(surfaces(tokenize(t, tokenizer, "東京スカイツリーは関西国際空港の東です")), "/")
	if want := "東京スカイツリー/関西/国際/空港/東"; got != want {
		t.Errorf("surfaces = %s, want %s", got, want)
	}
}

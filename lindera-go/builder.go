package lindera

// #include "lindera.h"
import "C"

import (
	"encoding/json"
	"runtime"
)

// TokenizerBuilder collects the settings of a tokenizer, and its Build makes
// the tokenizer. [NewTokenizerBuilder] and [NewTokenizerBuilderFromFile]
// give one.
//
// The methods that set something return the builder, so that the calls can
// be chained. They do not return an error: the builder keeps the first one,
// does nothing after it, and Build returns it (Err does too).
//
//	tokenizer, err := lindera.NewTokenizerBuilder().
//		SetDictionary("/path/to/lindera-ipadic").
//		AppendTokenFilter("lowercase", nil).
//		Build()
//
// A builder is for one goroutine at a time. It is freed when it is no longer
// reachable; Close frees it at once.
type TokenizerBuilder struct {
	_ noCopy

	ptr *C.LinderaTokenizerBuilder
	// err is the first error of a method, which stops the others.
	err error
	// cleanup frees ptr when the builder is unreachable and was not
	// closed.
	cleanup runtime.Cleanup
}

// NewTokenizerBuilder makes a builder with the default settings, or with
// those of the configuration file that the environment variable
// LINDERA_CONFIG_FILE names. A library should use
// [NewTokenizerBuilderFromConfig], which does not read the environment. A
// failure to make the builder is kept as its error.
func NewTokenizerBuilder() *TokenizerBuilder {
	if err := checkLibrary(); err != nil {
		return &TokenizerBuilder{err: err}
	}
	var out *C.LinderaTokenizerBuilder
	var cerr *C.LinderaError
	status := C.lindera_tokenizer_builder_new(&out, &cerr)
	if err := takeError(status, cerr); err != nil {
		return &TokenizerBuilder{err: err}
	}
	return newTokenizerBuilder(out)
}

// NewTokenizerBuilderFromFile makes a builder from a YAML configuration
// file, with its settings and its filters.
//
// It fails with an error of the kind [KindIO] when the file cannot be
// opened, and of the kind [KindParse] when it is no configuration.
func NewTokenizerBuilderFromFile(path string) (*TokenizerBuilder, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var out *C.LinderaTokenizerBuilder
	var cerr *C.LinderaError
	p, n := textArg(path)
	status := C.lindera_tokenizer_builder_from_file(p, n, &out, &cerr)
	runtime.KeepAlive(path)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	return newTokenizerBuilder(out), nil
}

// NewTokenizerBuilderFromConfig makes a builder from a configuration, without
// reading the environment. config has what a configuration file holds,
// "segmenter", "character_filters" and "token_filters", each of which can be
// left out: nil for a builder without settings, or a value that encoding/json
// encodes as a JSON object, such as a map[string]any or a struct with json
// tags (a json.RawMessage is the JSON text it holds).
//
// It fails with an error of the kind [KindInvalidArgument] when the
// configuration, or its segmenter, is not such an object. A dictionary, a mode
// or a filter that is invalid is reported when the tokenizer is built.
func NewTokenizerBuilderFromConfig(config any) (*TokenizerBuilder, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	encoded, err := objectText("the configuration", config)
	if err != nil {
		return nil, err
	}
	var out *C.LinderaTokenizerBuilder
	var cerr *C.LinderaError
	p, n := textArg(encoded)
	status := C.lindera_tokenizer_builder_from_config(p, n, &out, &cerr)
	runtime.KeepAlive(encoded)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	return newTokenizerBuilder(out), nil
}

// newTokenizerBuilder makes the builder of a builder of the library, which
// it owns from then on.
func newTokenizerBuilder(ptr *C.LinderaTokenizerBuilder) *TokenizerBuilder {
	b := &TokenizerBuilder{ptr: ptr}
	b.cleanup = runtime.AddCleanup(b, func(ptr *C.LinderaTokenizerBuilder) {
		C.lindera_tokenizer_builder_free(ptr)
	}, ptr)
	return b
}

// set runs a function of the library that changes the builder, unless an
// earlier method failed, and keeps its error.
func (b *TokenizerBuilder) set(f func(ptr *C.LinderaTokenizerBuilder, cerr **C.LinderaError) C.LinderaStatus) *TokenizerBuilder {
	return b.change(func(ptr *C.LinderaTokenizerBuilder) error {
		var cerr *C.LinderaError
		status := f(ptr, &cerr)
		return takeError(status, cerr)
	})
}

// change runs a function that changes the builder, unless an earlier method
// failed, and keeps its error.
func (b *TokenizerBuilder) change(f func(ptr *C.LinderaTokenizerBuilder) error) *TokenizerBuilder {
	if b.err != nil {
		return b
	}
	if b.ptr == nil {
		b.err = ErrClosed
		return b
	}
	b.err = f(b.ptr)
	runtime.KeepAlive(b)
	return b
}

// SetMode sets the mode: the normal mode, which is the default, or the
// decompose mode with its penalty.
func (b *TokenizerBuilder) SetMode(mode Mode) *TokenizerBuilder {
	return b.change(func(ptr *C.LinderaTokenizerBuilder) error {
		return mode.use(func(handle *C.LinderaMode) error {
			var cerr *C.LinderaError
			status := C.lindera_tokenizer_builder_set_mode(ptr, handle, &cerr)
			return takeError(status, cerr)
		})
	})
}

// SetDictionary sets the dictionary: the path of a directory that holds a
// built dictionary, or "embedded://<name>" for a dictionary the library was
// built with. The dictionary is loaded when the tokenizer is built.
func (b *TokenizerBuilder) SetDictionary(uri string) *TokenizerBuilder {
	return b.set(func(ptr *C.LinderaTokenizerBuilder, cerr **C.LinderaError) C.LinderaStatus {
		p, n := textArg(uri)
		defer runtime.KeepAlive(uri)
		return C.lindera_tokenizer_builder_set_dictionary(ptr, p, n, cerr)
	})
}

// SetDictionaryInstance sets a dictionary that is loaded, in place of the one
// set before. The builder and its tokenizers share the data of the
// dictionary, which is not loaded again, and the dictionary can be closed
// before them.
func (b *TokenizerBuilder) SetDictionaryInstance(dictionary *Dictionary) *TokenizerBuilder {
	return b.change(func(ptr *C.LinderaTokenizerBuilder) error {
		return dictionary.use(func(handle *C.LinderaDictionary) error {
			var cerr *C.LinderaError
			status := C.lindera_tokenizer_builder_set_dictionary_instance(ptr, handle, &cerr)
			return takeError(status, cerr)
		})
	})
}

// SetUserDictionary sets the user dictionary: the path of a .csv file, which
// is built with the metadata of the dictionary, or of a .bin file that was
// built before. It is loaded when the tokenizer is built.
func (b *TokenizerBuilder) SetUserDictionary(uri string) *TokenizerBuilder {
	return b.set(func(ptr *C.LinderaTokenizerBuilder, cerr **C.LinderaError) C.LinderaStatus {
		p, n := textArg(uri)
		defer runtime.KeepAlive(uri)
		return C.lindera_tokenizer_builder_set_user_dictionary(ptr, p, n, cerr)
	})
}

// SetUserDictionaryInstance sets a user dictionary that is loaded, in place
// of the one set before. It is one that was loaded for the dictionary of the
// builder ([LoadUserDictionaryFor]). The builder takes a copy, and the user
// dictionary can be closed before it.
func (b *TokenizerBuilder) SetUserDictionaryInstance(userDictionary *UserDictionary) *TokenizerBuilder {
	if userDictionary == nil {
		return b.fail(invalidArgument("the user dictionary is nil", nil))
	}
	return b.change(func(ptr *C.LinderaTokenizerBuilder) error {
		return userDictionary.use(func(handle *C.LinderaUserDictionary) error {
			var cerr *C.LinderaError
			status := C.lindera_tokenizer_builder_set_user_dictionary_instance(ptr, handle, &cerr)
			return takeError(status, cerr)
		})
	})
}

// SetSpacePenalty sets the left-space penalty (Korean):
//
//   - nil: the default, which is the rules the dictionary ships, if any
//     (ko-dic ships those of mecab-ko-dic);
//   - false: no penalty;
//   - true: the rules of the dictionary, which must ship some (the tokenizer
//     is not built otherwise);
//   - a value that encoding/json encodes as an object such as
//     {"rules":[{"pos":["JKS"],"cost":6000}]}, for example a map[string]any:
//     these rules.
//
// Another value is an error of the kind [KindInvalidArgument].
func (b *TokenizerBuilder) SetSpacePenalty(penalty any) *TokenizerBuilder {
	encoded, err := spacePenaltyText(penalty)
	if err != nil {
		return b.fail(err)
	}
	return b.SetSpacePenaltyJSON(encoded)
}

// SetSpacePenaltyJSON sets the left-space penalty (Korean), as JSON text:
//
//   - "null", or an empty text: the default, which is the rules the
//     dictionary ships, if any (ko-dic ships those of mecab-ko-dic);
//   - "false": no penalty;
//   - "true": the rules of the dictionary, which must ship some (the
//     tokenizer is not built otherwise);
//   - an object such as {"rules":[{"pos":["JKS"],"cost":6000}]}: these
//     rules.
//
// Another value is an error of the kind [KindInvalidArgument].
func (b *TokenizerBuilder) SetSpacePenaltyJSON(text string) *TokenizerBuilder {
	return b.set(func(ptr *C.LinderaTokenizerBuilder, cerr **C.LinderaError) C.LinderaStatus {
		p, n := textArg(text)
		defer runtime.KeepAlive(text)
		return C.lindera_tokenizer_builder_set_space_penalty(ptr, p, n, cerr)
	})
}

// SetKeepWhitespace sets whether whitespace tokens are in the output. Kept
// whitespace also stays in the lattice, so the other tokens can differ from
// those of the default output, which skips whitespace as MeCab does.
func (b *TokenizerBuilder) SetKeepWhitespace(keep bool) *TokenizerBuilder {
	return b.set(func(ptr *C.LinderaTokenizerBuilder, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_tokenizer_builder_set_keep_whitespace(ptr, C.bool(keep), cerr)
	})
}

// SetSkipWhitespace sets whether whitespace is skipped in the lattice: true
// skips it, so that the words on either side connect directly, as MeCab
// does; false keeps it as a node of its own, which is still left out of the
// output. The setting overrides the default of the dictionary and a
// configuration file; ResetSkipWhitespace removes it. It has no effect while
// whitespace tokens are kept.
func (b *TokenizerBuilder) SetSkipWhitespace(skip bool) *TokenizerBuilder {
	return b.set(func(ptr *C.LinderaTokenizerBuilder, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_tokenizer_builder_set_skip_whitespace(ptr, C.bool(skip), cerr)
	})
}

// ResetSkipWhitespace removes the setting of SetSkipWhitespace, so that the
// default of the dictionary applies.
func (b *TokenizerBuilder) ResetSkipWhitespace() *TokenizerBuilder {
	return b.set(func(ptr *C.LinderaTokenizerBuilder, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_tokenizer_builder_reset_skip_whitespace(ptr, cerr)
	})
}

// SetBreakCharacters sets the break characters: each character of the
// argument becomes one. No unknown word, nor, in decompose mode, any word of
// the dictionary, crosses a boundary between a break character and another
// character. An empty text turns the rule off, which gives the segmentation
// of MeCab; ResetBreakCharacters restores the default.
func (b *TokenizerBuilder) SetBreakCharacters(characters string) *TokenizerBuilder {
	return b.set(func(ptr *C.LinderaTokenizerBuilder, cerr **C.LinderaError) C.LinderaStatus {
		p, n := textArg(characters)
		defer runtime.KeepAlive(characters)
		return C.lindera_tokenizer_builder_set_break_characters(ptr, p, n, cerr)
	})
}

// ResetBreakCharacters restores the default break characters.
func (b *TokenizerBuilder) ResetBreakCharacters() *TokenizerBuilder {
	return b.set(func(ptr *C.LinderaTokenizerBuilder, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_tokenizer_builder_reset_break_characters(ptr, cerr)
	})
}

// AppendCharacterFilter appends a character filter. kind is the name of the
// filter, for example "unicode_normalize", and args its arguments: nil for
// none, or a value that encoding/json encodes as a JSON object, such as a
// map[string]any or a struct with json tags (a json.RawMessage is the JSON
// text it holds). The filters run in the order they were appended. A name that
// is no filter, and arguments the filter cannot work with, are reported when
// the tokenizer is built. Some mistakes, such as an argument that the filter
// does not know, are ignored with a warning in v7, and will be errors in
// v8.0.0.
func (b *TokenizerBuilder) AppendCharacterFilter(kind string, args any) *TokenizerBuilder {
	encoded, err := filterArgs(args)
	if err != nil {
		return b.fail(err)
	}
	return b.set(func(ptr *C.LinderaTokenizerBuilder, cerr **C.LinderaError) C.LinderaStatus {
		kp, kn := textArg(kind)
		ap, an := textArg(encoded)
		defer runtime.KeepAlive(kind)
		defer runtime.KeepAlive(encoded)
		return C.lindera_tokenizer_builder_append_character_filter(ptr, kp, kn, ap, an, cerr)
	})
}

// AppendTokenFilter appends a token filter. kind is the name of the filter,
// for example "lowercase", and args its arguments, as those of
// AppendCharacterFilter: nil for none, or a value that encoding/json encodes
// as a JSON object. The filters run in the order they were appended. A name
// that is no filter, and arguments the filter cannot work with, are reported
// when the tokenizer is built. Some mistakes, such as an argument that the
// filter does not know, are ignored with a warning in v7, and will be errors in
// v8.0.0.
func (b *TokenizerBuilder) AppendTokenFilter(kind string, args any) *TokenizerBuilder {
	encoded, err := filterArgs(args)
	if err != nil {
		return b.fail(err)
	}
	return b.set(func(ptr *C.LinderaTokenizerBuilder, cerr **C.LinderaError) C.LinderaStatus {
		kp, kn := textArg(kind)
		ap, an := textArg(encoded)
		defer runtime.KeepAlive(kind)
		defer runtime.KeepAlive(encoded)
		return C.lindera_tokenizer_builder_append_token_filter(ptr, kp, kn, ap, an, cerr)
	})
}

// AppendCharacterFilterInstance appends a character filter that
// [NewCharacterFilter] made. It runs where it was appended, before or after
// the character filters appended by their names. The filter can be closed
// before the builder, and appended to other builders.
func (b *TokenizerBuilder) AppendCharacterFilterInstance(filter *CharacterFilter) *TokenizerBuilder {
	return b.change(func(ptr *C.LinderaTokenizerBuilder) error {
		return filter.use(func(handle *C.LinderaCharacterFilter) error {
			var cerr *C.LinderaError
			status := C.lindera_tokenizer_builder_append_character_filter_instance(ptr, handle, &cerr)
			return takeError(status, cerr)
		})
	})
}

// AppendTokenFilterInstance appends a token filter that [NewTokenFilter]
// made. It runs where it was appended, before or after the token filters
// appended by their names. The filter can be closed before the builder, and
// appended to other builders.
func (b *TokenizerBuilder) AppendTokenFilterInstance(filter *TokenFilter) *TokenizerBuilder {
	return b.change(func(ptr *C.LinderaTokenizerBuilder) error {
		return filter.use(func(handle *C.LinderaTokenFilter) error {
			var cerr *C.LinderaError
			status := C.lindera_tokenizer_builder_append_token_filter_instance(ptr, handle, &cerr)
			return takeError(status, cerr)
		})
	})
}

// filterArgs makes the JSON text of the arguments of a filter: nil is no
// arguments, and any other value is encoded with encoding/json, so a
// map[string]any, or a struct with json tags, is an object, and a
// json.RawMessage is the JSON text it holds.
//
// The arguments of a filter are a JSON object: a string is encoded as a JSON
// string, which a filter does not take.
func filterArgs(args any) (string, error) {
	return objectText("the arguments of the filter", args)
}

// objectText makes the JSON text of a value that is to be a JSON object: nil
// is no text, which the library takes as an empty object. what names the
// value in the error.
func objectText(what string, value any) (string, error) {
	if value == nil {
		return "", nil
	}
	encoded, err := json.Marshal(value)
	if err != nil {
		return "", invalidArgument(what+" cannot be encoded as JSON: "+err.Error(), err)
	}
	return string(encoded), nil
}

// spacePenaltyText makes the JSON text of a left-space penalty: nil is null,
// which is the default.
func spacePenaltyText(penalty any) (string, error) {
	encoded, err := json.Marshal(penalty)
	if err != nil {
		return "", invalidArgument("the space penalty cannot be encoded as JSON: "+err.Error(), err)
	}
	return string(encoded), nil
}

// fail keeps an error as the first error of the builder, unless it has one.
func (b *TokenizerBuilder) fail(err error) *TokenizerBuilder {
	if b.err == nil {
		b.err = err
	}
	return b
}

// Err returns the first error of the methods of the builder, or nil.
func (b *TokenizerBuilder) Err() error {
	return b.err
}

// Build builds a tokenizer from the settings. The builder can build again,
// and can be changed in between.
//
// It returns the first error of the methods of the builder, if there is
// one. It fails when no dictionary is set, when the dictionary cannot be
// loaded, or when a setting or a filter is not valid.
func (b *TokenizerBuilder) Build() (*Tokenizer, error) {
	if b.err != nil {
		return nil, b.err
	}
	if b.ptr == nil {
		return nil, ErrClosed
	}
	var out *C.LinderaTokenizer
	var cerr *C.LinderaError
	status := C.lindera_tokenizer_builder_build(b.ptr, &out, &cerr)
	runtime.KeepAlive(b)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	return newTokenizer(out), nil
}

// Close frees the builder. A second call does nothing. The tokenizers it
// built do not need it.
func (b *TokenizerBuilder) Close() error {
	if b.ptr != nil {
		b.cleanup.Stop()
		C.lindera_tokenizer_builder_free(b.ptr)
		b.ptr = nil
	}
	return nil
}

package lindera

import (
	"errors"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
)

// Building a dictionary and a user dictionary, and loading what was built.
// The dictionary is built from resources/connection_id_mapping, the source
// of a dictionary with one entry (東京). The values are those of the C tests
// (lindera-c/tests/c/test_build.c).

// builtDictionary builds the dictionary of the fixture into a directory of
// the test, and returns the directory.
func builtDictionary(t *testing.T, opts ...BuildOption) string {
	t.Helper()
	// A directory that the build makes.
	output := filepath.Join(t.TempDir(), "made", "dictionary")
	if err := BuildDictionary(fixtureFile(t, "source"), output, fixtureMetadata(t), opts...); err != nil {
		t.Fatal(err)
	}
	return output
}

// loaded loads a dictionary, which the test closes.
func loaded(t *testing.T, uri string) *Dictionary {
	t.Helper()
	dictionary, err := LoadDictionary(uri)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { dictionary.Close() })
	return dictionary
}

func TestBuildDictionary(t *testing.T) {
	for what, opts := range map[string][]BuildOption{
		"without a histogram":        nil,
		"with an option that is nil": {nil},
		"with the histogram":         {WithContextIDFreq(fixtureFile(t, "context_id_freq.txt"))},
		"with two options, the last": {WithContextIDFreq("/no/such/histogram.txt"), WithContextIDFreq(fixtureFile(t, "context_id_freq.txt"))},
	} {
		dictionary := loaded(t, builtDictionary(t, opts...))
		if got := dictionary.Name(); got != "connection_id_mapping" {
			t.Errorf("%s: the name of the dictionary = %q", what, got)
		}
		tokenizer := newTestTokenizer(t, dictionary)
		// The entry of the dictionary, and a word that is not in it.
		for text, want := range map[string][]string{"東京": {"東京"}, "東京都": {"東京", "都"}} {
			if got := surfaces(tokenize(t, tokenizer, text)); !reflect.DeepEqual(got, want) {
				t.Errorf("%s: %s gives %q, want %q", what, text, got, want)
			}
		}
		tokens := tokenize(t, tokenizer, "東京都")
		if got := strings.Join(tokens[0].Details, ","); got != "名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ" {
			t.Errorf("%s: the details of the entry = %q", what, got)
		}

		// The metadata of the dictionary that was built is the one it
		// was built with.
		metadata, err := dictionary.Metadata()
		if err != nil {
			t.Fatal(err)
		}
		if metadata.Name() != "connection_id_mapping" || metadata.Encoding() != "UTF-8" {
			t.Errorf("%s: the metadata = %q, %q", what, metadata.Name(), metadata.Encoding())
		}
		schema, err := metadata.DictionarySchema()
		if err != nil {
			t.Fatal(err)
		}
		if name, ok := schema.FieldName(4); schema.FieldCount() != 13 || !ok || name != "part_of_speech" {
			t.Errorf("%s: the schema has %d fields, and the fifth is %q", what, schema.FieldCount(), name)
		}
	}
}

func TestBuildDictionaryFailures(t *testing.T) {
	source := fixtureFile(t, "source")
	metadata := fixtureMetadata(t)
	output := t.TempDir()

	// No metadata.
	err := BuildDictionary(source, filepath.Join(output, "no-metadata"), nil)
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindInvalidArgument || e.Message != "metadata is null" {
		t.Errorf("without a metadata: %v, want an invalid argument", err)
	}
	// A source that is not there.
	err = BuildDictionary(filepath.Join(source, "no-such-source"), filepath.Join(output, "no-source"), metadata)
	if !errors.As(err, &e) || e.Kind != KindIO || !strings.HasPrefix(e.Message, "Failed to build dictionary: ") {
		t.Errorf("a source that is not there: %v, want an error of the kind io", err)
	}
	// A histogram that is not there.
	err = BuildDictionary(source, filepath.Join(output, "no-histogram"), metadata, WithContextIDFreq(filepath.Join(output, "no-such-histogram.txt")))
	if !errors.Is(err, ErrIO) {
		t.Errorf("a histogram that is not there: %v, want an error of the kind io", err)
	}
	// A path that is not UTF-8.
	err = BuildDictionary("\xe8\xaa", filepath.Join(output, "no-utf8"), metadata)
	if !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("a path that is not UTF-8: %v, want an invalid argument", err)
	}
}

// firstTokenOfTheWord is the first token of the word the user dictionary of
// the tests adds to IPADIC, with a tokenizer of the dictionary and of a user
// dictionary (or none).
func firstTokenOfTheWord(t *testing.T, dictionary *Dictionary, userDictionary *UserDictionary) Token {
	t.Helper()
	tokenizer := newTestTokenizer(t, dictionary, WithUserDictionary(userDictionary))
	tokens := tokenize(t, tokenizer, "東京スカイツリー")
	if len(tokens) == 0 {
		t.Fatalf("no token")
	}
	return tokens[0]
}

// wantTheWord fails the test unless the user dictionary adds its word.
func wantTheWord(t *testing.T, what string, dictionary *Dictionary, userDictionary *UserDictionary) {
	t.Helper()
	first := firstTokenOfTheWord(t, dictionary, userDictionary)
	if first.Surface != "東京スカイツリー" || first.Details[0] != "カスタム名詞" {
		t.Errorf("%s: the first token = %q %q, want the word of the user dictionary", what, first.Surface, first.Details)
	}
}

// A user dictionary built for a dictionary, and loaded for it.
func TestBuildUserDictionaryFor(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	csv := userDictionaryFile(t)
	// Without a user dictionary the word is several tokens.
	if first := firstTokenOfTheWord(t, dictionary, nil); first.Surface == "東京スカイツリー" {
		t.Fatalf("the word is a token without the user dictionary")
	}

	// Into a directory that the build makes.
	bin := filepath.Join(t.TempDir(), "for-ipadic", "userdic.bin")
	if err := BuildUserDictionaryFor(csv, bin, dictionary); err != nil {
		t.Fatal(err)
	}
	userDictionary, err := LoadUserDictionaryFor(bin, dictionary)
	if err != nil {
		t.Fatal(err)
	}
	defer userDictionary.Close()
	wantTheWord(t, "built and loaded for the dictionary", dictionary, userDictionary)

	// A row outside the connection matrix fails the build, with the line
	// and the surface, and no file is written.
	outside := filepath.Join(t.TempDir(), "outside.csv")
	lines := "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n" +
		"東武スカイツリーライン,5000,5000,1000,カスタム名詞,*,*,*,*,*,東武スカイツリーライン,トウブスカイツリーライン,トウブスカイツリーライン\n"
	if err := os.WriteFile(outside, []byte(lines), 0o600); err != nil {
		t.Fatal(err)
	}
	notWritten := filepath.Join(t.TempDir(), "outside.bin")
	err = BuildUserDictionaryFor(outside, notWritten, dictionary)
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindParse || !strings.Contains(e.Message, "line 2 (surface: '東武スカイツリーライン')") {
		t.Errorf("a row outside the matrix: %v, want an error of the kind parse that names the line", err)
	}
	if _, err := os.Stat(notWritten); !errors.Is(err, os.ErrNotExist) {
		t.Errorf("a file was written for a CSV that does not build: %v", err)
	}

	// No dictionary, a dictionary that is closed, and a CSV that is not
	// there.
	if err := BuildUserDictionaryFor(csv, filepath.Join(t.TempDir(), "no-dictionary.bin"), nil); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("no dictionary: %v, want an invalid argument", err)
	}
	if err := BuildUserDictionaryFor("/no/such/userdic.csv", filepath.Join(t.TempDir(), "no-csv.bin"), dictionary); !errors.Is(err, ErrIO) {
		t.Errorf("a CSV that is not there: %v, want an error of the kind io", err)
	}
	closed := loaded(t, testDictionary(t))
	closed.Close()
	if err := BuildUserDictionaryFor(csv, filepath.Join(t.TempDir(), "closed.bin"), closed); !errors.Is(err, ErrClosed) {
		t.Errorf("a dictionary that is closed: %v, want ErrClosed", err)
	}
}

// A user dictionary built and loaded with a metadata.
func TestUserDictionaryWithAMetadata(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	csv := userDictionaryFile(t)
	metadata, err := dictionary.Metadata()
	if err != nil {
		t.Fatal(err)
	}
	if got := metadata.Name(); got != "ipadic" {
		t.Fatalf("the name of the metadata of the dictionary of the tests = %q", got)
	}

	// The CSV, loaded with the metadata of the dictionary.
	fromCSV, err := LoadUserDictionary(csv, metadata)
	if err != nil {
		t.Fatal(err)
	}
	defer fromCSV.Close()
	wantTheWord(t, "the CSV, loaded with the metadata", dictionary, fromCSV)

	// Built with the metadata, and loaded with it.
	bin := filepath.Join(t.TempDir(), "with-metadata", "userdic.bin")
	if err := BuildUserDictionary(csv, bin, metadata); err != nil {
		t.Fatal(err)
	}
	fromBin, err := LoadUserDictionary(bin, metadata)
	if err != nil {
		t.Fatal(err)
	}
	defer fromBin.Close()
	wantTheWord(t, "built and loaded with the metadata", dictionary, fromBin)

	// No metadata is the default metadata for a build.
	defaults := filepath.Join(t.TempDir(), "userdic.bin")
	if err := BuildUserDictionary(csv, defaults, nil); err != nil {
		t.Errorf("BuildUserDictionary without a metadata: %v", err)
	}
	if info, err := os.Stat(defaults); err != nil || info.Size() == 0 {
		t.Errorf("the user dictionary built without a metadata: %v", err)
	}

	// A user dictionary is loaded with a metadata, from a file that is
	// there.
	userDictionary, err := LoadUserDictionary(csv, nil)
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindInvalidArgument || e.Message != "metadata is null" || userDictionary != nil {
		t.Errorf("LoadUserDictionary without a metadata = %v, %v, want an invalid argument", userDictionary, err)
	}
	if userDictionary, err := LoadUserDictionary("/no/such/userdic.csv", metadata); !errors.Is(err, ErrIO) || userDictionary != nil {
		t.Errorf("LoadUserDictionary of a file that is not there = %v, %v, want an error of the kind io", userDictionary, err)
	}
	err = BuildUserDictionary("/no/such/userdic.csv", filepath.Join(t.TempDir(), "no-csv.bin"), metadata)
	if !errors.As(err, &e) || e.Kind != KindIO || !strings.HasPrefix(e.Message, "Failed to build user dictionary: ") {
		t.Errorf("BuildUserDictionary of a CSV that is not there = %v, want an error of the kind io", err)
	}
}

package lindera

import (
	_ "embed"
	"errors"
	"fmt"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"reflect"
	"regexp"
	"runtime/debug"
	"slices"
	"strconv"
	"strings"
	"testing"
)

// Loading a dictionary and a user dictionary from the contents of their
// files. What is loaded is compared with what the functions that take a path
// load.

// dictionaryFiles are the files a dictionary is loaded from.
var dictionaryFiles = []string{
	"metadata.json", "char_def.bin", "matrix.mtx", "dict.trie", "dict.valsidx",
	"dict.vals", "dict.wordsidx", "dict.words", "unk.bin",
}

// embeddedReadme is a file a dictionary does not have, in the memory of the
// program: not in that of the garbage collector, as the content of a file
// that is read is.
//
//go:embed README.md
var embeddedReadme []byte

// contentsOf reads the files of a directory: the content of each by its
// name.
func contentsOf(t testing.TB, directory string) map[string][]byte {
	t.Helper()
	entries, err := os.ReadDir(directory)
	if err != nil {
		t.Fatal(err)
	}
	files := map[string][]byte{}
	for _, entry := range entries {
		content, err := os.ReadFile(filepath.Join(directory, entry.Name()))
		if err != nil {
			t.Fatal(err)
		}
		files[entry.Name()] = content
	}
	return files
}

// contentOf reads a file.
func contentOf(t testing.TB, file string) []byte {
	t.Helper()
	content, err := os.ReadFile(file)
	if err != nil {
		t.Fatal(err)
	}
	return content
}

// wantError fails the test unless an error is of a kind, and its message has
// some text.
func wantError(t *testing.T, what string, err error, kind ErrorKind, message string) {
	t.Helper()
	var e *Error
	if !errors.As(err, &e) || e.Kind != kind || !strings.Contains(e.Message, message) {
		t.Errorf("%s: %v, want an error of the kind %s with %q", what, err, kind, message)
	}
}

func TestLoadDictionaryFromBytes(t *testing.T) {
	directory := builtDictionary(t)
	fromDirectory := loaded(t, directory)
	want := tokenize(t, newTestTokenizer(t, fromDirectory), "東京都")
	if got := surfaces(want); !reflect.DeepEqual(got, []string{"東京", "都"}) {
		t.Fatalf("the dictionary gives %q from its directory", got)
	}
	wantMetadata, err := fromDirectory.Metadata()
	if err != nil {
		t.Fatal(err)
	}
	wantSchema, err := wantMetadata.DictionarySchema()
	if err != nil {
		t.Fatal(err)
	}

	files := contentsOf(t, directory)
	if got := slices.Sorted(maps.Keys(files)); !reflect.DeepEqual(got, slices.Sorted(slices.Values(dictionaryFiles))) {
		t.Fatalf("a built dictionary has the files %q", got)
	}
	// Files that a dictionary does not have are ignored: one in the memory
	// of the program, two of no content, and one without a name.
	others := maps.Clone(files)
	others["NOTICE.txt"] = embeddedReadme
	others["empty"] = []byte{}
	others["nil"] = nil
	others[""] = []byte("a file without a name")

	for what, files := range map[string]map[string][]byte{
		"the nine files":  files,
		"and other files": others,
	} {
		// The contents are the program's again after the call: a copy of
		// them, which the test overwrites.
		own := map[string][]byte{}
		for name, content := range files {
			own[name] = slices.Clone(content)
		}
		if what == "and other files" {
			own["NOTICE.txt"] = embeddedReadme
		}
		dictionary, err := LoadDictionaryFromBytes(own)
		if err != nil {
			t.Fatalf("%s: %v", what, err)
		}
		defer dictionary.Close()
		for _, name := range dictionaryFiles {
			clear(own[name])
		}

		if dictionary.Name() != "connection_id_mapping" || dictionary.Encoding() != "UTF-8" {
			t.Errorf("%s: the dictionary is %q, %q", what, dictionary.Name(), dictionary.Encoding())
		}
		if got := tokenize(t, newTestTokenizer(t, dictionary), "東京都"); !reflect.DeepEqual(got, want) {
			t.Errorf("%s: the tokens are %v, and %v from the directory", what, got, want)
		}
		metadata, err := dictionary.Metadata()
		if err != nil {
			t.Fatal(err)
		}
		schema, err := metadata.DictionarySchema()
		if err != nil {
			t.Fatal(err)
		}
		if !reflect.DeepEqual(schema.Fields(), wantSchema.Fields()) {
			t.Errorf("%s: the fields are %q, and %q from the directory", what, schema.Fields(), wantSchema.Fields())
		}
		if err := dictionary.Close(); err != nil {
			t.Fatal(err)
		}
		if _, err := NewTokenizer(dictionary); !errors.Is(err, ErrClosed) {
			t.Errorf("%s: a dictionary that is closed: err = %v, want ErrClosed", what, err)
		}
	}
}

func TestLoadDictionaryFromBytesFailures(t *testing.T) {
	files := contentsOf(t, builtDictionary(t))
	// changed is the files with one of them changed, or without it (nil).
	changed := func(name string, content []byte) map[string][]byte {
		own := maps.Clone(files)
		if content == nil {
			delete(own, name)
		} else {
			own[name] = content
		}
		return own
	}
	const prefix = "Failed to load dictionary from bytes: "

	// Each of the files, missing.
	for _, name := range dictionaryFiles {
		dictionary, err := LoadDictionaryFromBytes(changed(name, nil))
		wantError(t, "without "+name, err, KindDictionary, "have no "+name)
		wantError(t, "without "+name, err, KindDictionary, prefix)
		if dictionary != nil {
			t.Errorf("without %s: a dictionary is returned with the error", name)
		}
	}
	// No file at all.
	for what, files := range map[string]map[string][]byte{"nil": nil, "an empty map": {}} {
		_, err := LoadDictionaryFromBytes(files)
		wantError(t, what, err, KindDictionary, prefix)
	}

	// A dictionary of another format version: the message says which.
	version := regexp.MustCompile(`"format_version":\s*(\d+)`)
	match := version.FindSubmatch(files["metadata.json"])
	if match == nil {
		t.Fatalf("metadata.json has no format version: %s", files["metadata.json"])
	}
	_, err := LoadDictionaryFromBytes(changed("metadata.json", version.ReplaceAll(files["metadata.json"], []byte(`"format_version": 9999`))))
	wantError(t, "another format version", err, KindParse, "9999")
	wantError(t, "another format version", err, KindParse, prefix)
	t.Logf("another format version: %v", err)
	// A content that cannot be read.
	_, err = LoadDictionaryFromBytes(changed("metadata.json", []byte("no JSON")))
	wantError(t, "a metadata that is no JSON", err, KindParse, prefix)

	// A name that is not UTF-8. The message has the name: a map has no
	// order, so an index would say nothing.
	_, err = LoadDictionaryFromBytes(changed("dict\xff", []byte("content")))
	wantError(t, "a name that is not UTF-8", err, KindInvalidArgument, `"dict\xff"`)
}

// userDictionaryTokens are the tokens of the text of the user dictionary of
// the tests, with a user dictionary, which is closed.
func userDictionaryTokens(t *testing.T, dictionary *Dictionary, userDictionary *UserDictionary, err error) []Token {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	defer userDictionary.Close()
	return tokenize(t, newTestTokenizer(t, dictionary, WithUserDictionary(userDictionary)), userDictionaryText)
}

// The three functions give what the functions that take a path give.
func TestLoadUserDictionaryFromBytes(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	metadata, err := dictionary.Metadata()
	if err != nil {
		t.Fatal(err)
	}
	csv := userDictionaryFile(t)
	bin := filepath.Join(t.TempDir(), "userdic.bin")
	if err := BuildUserDictionaryFor(csv, bin, dictionary); err != nil {
		t.Fatal(err)
	}

	fromPath, err := LoadUserDictionaryFor(csv, dictionary)
	want := userDictionaryTokens(t, dictionary, fromPath, err)
	if want[0].Surface != "東京スカイツリー" || want[0].Details[0] != "カスタム名詞" {
		t.Fatalf("the first token = %v, want the word of the user dictionary", want[0])
	}
	for what, load := range map[string]func(content []byte) (*UserDictionary, error){
		"for a dictionary": func(content []byte) (*UserDictionary, error) {
			return LoadUserDictionaryFromBytesFor(content, dictionary)
		},
		"with a metadata": func(content []byte) (*UserDictionary, error) {
			return LoadUserDictionaryFromBytes(content, metadata)
		},
		"a .bin": LoadUserDictionaryBinFromBytes,
	} {
		file := csv
		if what == "a .bin" {
			file = bin
		}
		content := contentOf(t, file)
		userDictionary, err := load(content)
		// The content is the program's again.
		clear(content)
		if got := userDictionaryTokens(t, dictionary, userDictionary, err); !reflect.DeepEqual(got, want) {
			t.Errorf("%s: the tokens are %v, and %v from the path", what, got, want)
		}
	}

	// A CSV without a line is a user dictionary without a word, as a file
	// that is empty is.
	userDictionary, err := LoadUserDictionaryFromBytesFor(nil, dictionary)
	if first := userDictionaryTokens(t, dictionary, userDictionary, err)[0]; first.Surface == "東京スカイツリー" {
		t.Errorf("a user dictionary without a line has the word")
	}
}

func TestLoadUserDictionaryFromBytesFailures(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	metadata, err := dictionary.Metadata()
	if err != nil {
		t.Fatal(err)
	}
	const prefix = "Failed to load user dictionary from bytes: "

	// The second line is outside the connection matrix. The dictionary
	// refuses it, with its line; with a metadata, the tokenizer does.
	outside := []byte("東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n" +
		"東武スカイツリーライン,5000,5000,1000,カスタム名詞,*,*,*,*,*,東武スカイツリーライン,トウブスカイツリーライン,トウブスカイツリーライン\n")
	userDictionary, err := LoadUserDictionaryFromBytesFor(outside, dictionary)
	wantError(t, "a line outside the matrix", err, KindParse, "line 2 (surface: '東武スカイツリーライン')")
	wantError(t, "a line outside the matrix", err, KindParse, prefix)
	if userDictionary != nil {
		t.Errorf("a line outside the matrix: a user dictionary is returned with the error")
	}
	userDictionary, err = LoadUserDictionaryFromBytes(outside, metadata)
	if err != nil {
		t.Fatalf("a line outside the matrix, with a metadata: %v", err)
	}
	defer userDictionary.Close()
	if tokenizer, err := NewTokenizer(dictionary, WithUserDictionary(userDictionary)); err == nil {
		tokenizer.Close()
		t.Errorf("a tokenizer was made with a user dictionary that has a line outside the matrix")
	}

	// More lines with one surface than a user dictionary can hold.
	var many strings.Builder
	for i := range 256 {
		fmt.Fprintf(&many, "東京スカイツリー,カスタム名詞,ヨミ%d\n", i)
	}
	_, err = LoadUserDictionaryFromBytesFor([]byte(many.String()), dictionary)
	wantError(t, "256 lines with one surface, for a dictionary", err, KindBuild, prefix)
	_, err = LoadUserDictionaryFromBytes([]byte(many.String()), metadata)
	wantError(t, "256 lines with one surface, with a metadata", err, KindBuild, prefix)

	// A content that is not that of a .bin.
	for what, content := range map[string][]byte{"a CSV": outside, "nil": nil} {
		_, err = LoadUserDictionaryBinFromBytes(content)
		wantError(t, what+" as a .bin", err, KindParse, prefix)
	}

	// No metadata, no dictionary, and a dictionary that is closed.
	_, err = LoadUserDictionaryFromBytes(outside, nil)
	wantError(t, "no metadata", err, KindInvalidArgument, "metadata is null")
	_, err = LoadUserDictionaryFromBytesFor(outside, nil)
	wantError(t, "no dictionary", err, KindInvalidArgument, "the dictionary is nil")
	if err := dictionary.Close(); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadUserDictionaryFromBytesFor(outside, dictionary); !errors.Is(err, ErrClosed) {
		t.Errorf("a dictionary that is closed: err = %v, want ErrClosed", err)
	}
}

// runProgram runs the program of a directory with `go run`, and returns what
// it printed on the standard output and on the standard error.
func runProgram(t *testing.T, directory string, args ...string) (string, string, error) {
	t.Helper()
	// The tags of the tests, which say how the package links the library.
	tags := ""
	if info, ok := debug.ReadBuildInfo(); ok {
		for _, setting := range info.Settings {
			if setting.Key == "-tags" {
				tags = setting.Value
			}
		}
	}
	command := exec.Command("go", append([]string{"run", "-tags", tags, "."}, args...)...)
	command.Dir = directory
	// The module needs nothing to be fetched. GOGC is that of the tests,
	// which can be 1: the go command would take minutes with it.
	command.Env = append(os.Environ(), "GOFLAGS="+os.Getenv("GOFLAGS")+" -mod=mod", "GOPROXY=off", "GOWORK=off", "GOGC=100")
	var stdout, stderr strings.Builder
	command.Stdout, command.Stderr = &stdout, &stderr
	err := command.Run()
	return stdout.String(), stderr.String(), err
}

// The example that embeds a dictionary (examples/embed), built in a module
// of its own as a program of a user is: its dictionary, from an embed.FS,
// gives the tokens the dictionary gives from its directory.
func TestTheExampleThatEmbedsADictionary(t *testing.T) {
	if _, err := exec.LookPath("go"); err != nil {
		t.Skip("the go command is not there")
	}
	// The two files of the example, and not a dictionary that someone who
	// tried it put there.
	module := t.TempDir()
	if err := os.Mkdir(filepath.Join(module, "dictionary"), 0o700); err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"main.go", filepath.Join("dictionary", "README.md")} {
		content := contentOf(t, filepath.Join("examples", "embed", name))
		if err := os.WriteFile(filepath.Join(module, name), content, 0o600); err != nil {
			t.Fatal(err)
		}
	}
	here, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	mod := string(contentOf(t, "go.mod"))
	path := regexp.MustCompile(`(?m)^module (\S+)\r?$`).FindStringSubmatch(mod)
	version := regexp.MustCompile(`(?m)^go (\S+)\r?$`).FindStringSubmatch(mod)
	if path == nil || version == nil {
		t.Fatalf("go.mod has no module or no version of Go:\n%s", mod)
	}
	mod = fmt.Sprintf("module example.com/embed\n\ngo %s\n\nrequire %s v%s\n\nreplace %s => %s\n",
		version[1], path[1], ModuleVersion, path[1], strconv.Quote(filepath.ToSlash(here)))
	if err := os.WriteFile(filepath.Join(module, "go.mod"), []byte(mod), 0o600); err != nil {
		t.Fatal(err)
	}

	// As it is in the repository, without a dictionary, it compiles, and
	// says what is missing.
	stdout, stderr, err := runProgram(t, module, "東京都")
	if err == nil || stdout != "" || !strings.Contains(stderr, "lindera: dictionary: ") || !strings.Contains(stderr, "have no metadata.json") {
		t.Fatalf("without a dictionary: %v\n%s\n%s", err, stdout, stderr)
	}

	directory := builtDictionary(t)
	for name, content := range contentsOf(t, directory) {
		if err := os.WriteFile(filepath.Join(module, "dictionary", name), content, 0o600); err != nil {
			t.Fatal(err)
		}
	}
	var want strings.Builder
	for _, token := range tokenize(t, newTestTokenizer(t, loaded(t, directory)), "東京都") {
		fmt.Fprintf(&want, "%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
	}
	want.WriteString("EOS\n")
	stdout, stderr, err = runProgram(t, module, "東京都")
	if err != nil {
		t.Fatalf("with a dictionary: %v\n%s", err, stderr)
	}
	if stdout != want.String() {
		t.Errorf("the program prints\n%s\nand the dictionary gives from its directory\n%s", stdout, want.String())
	}
}

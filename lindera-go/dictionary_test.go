package lindera

import (
	"errors"
	"os"
	"regexp"
	"testing"
)

func TestVersion(t *testing.T) {
	version := Version()
	if !regexp.MustCompile(`^\d+\.\d+\.\d+$`).MatchString(version) {
		t.Fatalf("Version() = %q", version)
	}
	// The library of the tests is built from the sources the module is in:
	// the two versions are the same.
	if testLibrary && version != ModuleVersion {
		t.Errorf("Version() = %q, and ModuleVersion = %q", version, ModuleVersion)
	}
	if err := checkLibrary(); err != nil {
		t.Errorf("checkLibrary() = %v", err)
	}
}

// The version of the module is written in three places, which
// scripts/bump-up-version.sh keeps the same: ModuleVersion, the numbers the
// header is compared with when the package is compiled, and, for the major
// version, the path of the module.
func TestModuleVersionIsTheSameEverywhere(t *testing.T) {
	cgo, err := os.ReadFile("cgo.go")
	if err != nil {
		t.Fatal(err)
	}
	numbers := regexp.MustCompile(`(?m)^#define LINDERA_GO_VERSION_(MAJOR|MINOR|PATCH) (\d+)\r?$`).FindAllStringSubmatch(string(cgo), -1)
	if len(numbers) != 3 {
		t.Fatalf("cgo.go has %d of the three numbers of the version", len(numbers))
	}
	if got := numbers[0][2] + "." + numbers[1][2] + "." + numbers[2][2]; got != ModuleVersion {
		t.Errorf("cgo.go has the version %s, and ModuleVersion = %q", got, ModuleVersion)
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	path := regexp.MustCompile(`(?m)^module (\S+)\r?$`).FindStringSubmatch(string(mod))
	if want := "github.com/lindera/lindera/lindera-go/v" + numbers[0][2]; path == nil || path[1] != want {
		t.Errorf("the module of go.mod is %q, want %s", path, want)
	}
}

func TestHasFeature(t *testing.T) {
	if HasFeature("no-such-feature") || HasFeature("") {
		t.Errorf("a name that is no feature is one")
	}
	// The tokens of the tests need neither, but the library of a release
	// and the one of the tests have both.
	for _, feature := range []string{"train", "dependency"} {
		if !HasFeature(feature) {
			t.Errorf("the library has no feature %q", feature)
		}
	}
}

func TestLoadDictionary(t *testing.T) {
	dictionary, err := LoadDictionary(testDictionary(t))
	if err != nil {
		t.Fatal(err)
	}
	if got := dictionary.Name(); got != "ipadic" {
		t.Errorf("Name() = %q", got)
	}
	if got := dictionary.Encoding(); got != "UTF-8" {
		t.Errorf("Encoding() = %q", got)
	}
	if err := dictionary.Close(); err != nil {
		t.Fatal(err)
	}
	if err := dictionary.Close(); err != nil {
		t.Fatalf("a second Close: %v", err)
	}
	// What was read when the dictionary was loaded stays.
	if got := dictionary.Name(); got != "ipadic" {
		t.Errorf("Name() after Close = %q", got)
	}
}

func TestLoadDictionaryFails(t *testing.T) {
	for uri, want := range map[string]error{
		"/no/such/dictionary":           ErrIO,
		"embedded://no-such-dictionary": ErrDictionary,
		"\xff\xfe":                      ErrInvalidArgument,
	} {
		dictionary, err := LoadDictionary(uri)
		if dictionary != nil || !errors.Is(err, want) {
			t.Errorf("LoadDictionary(%q) = %v, %v; want %v", uri, dictionary, err, want)
		}
	}
}

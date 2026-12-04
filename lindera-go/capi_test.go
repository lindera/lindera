package lindera

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"
)

// notUsed is what the package does not use of the C API, for good, with the
// reason.
var notUsed = map[string]string{
	"lindera_error_status":         "the status of a failure is what the function returned",
	"lindera_field_definition_new": "a FieldDefinition is a Go struct, and no function of the library takes a definition",
}

// notYetUsed is what the package does not use of the C API yet: the pull
// requests that follow wrap it, and the list is empty when the binding has
// the whole C API.
var notYetUsed = []string{
	"lindera_trainer_config_free",
	"lindera_trainer_config_new",
	"lindera_trainer_config_set_char_def",
	"lindera_trainer_config_set_corpus",
	"lindera_trainer_config_set_elastic_net_l1_ratio",
	"lindera_trainer_config_set_eta",
	"lindera_trainer_config_set_feature_def",
	"lindera_trainer_config_set_lambda",
	"lindera_trainer_config_set_max_iter",
	"lindera_trainer_config_set_max_threads",
	"lindera_trainer_config_set_output",
	"lindera_trainer_config_set_regularization",
	"lindera_trainer_config_set_rewrite_def",
	"lindera_trainer_config_set_seed",
	"lindera_trainer_config_set_unk_def",
	"lindera_trainer_export",
	"lindera_trainer_train",
}

// usedOfC are the names the sources of the package take from C (C.<name>),
// test files left out: a test file cannot use cgo.
func usedOfC(t *testing.T) map[string]bool {
	t.Helper()
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	used := map[string]bool{}
	files := token.NewFileSet()
	for _, entry := range entries {
		name := entry.Name()
		if !strings.HasSuffix(name, ".go") || strings.HasSuffix(name, "_test.go") {
			continue
		}
		file, err := parser.ParseFile(files, name, nil, parser.SkipObjectResolution)
		if err != nil {
			t.Fatal(err)
		}
		ast.Inspect(file, func(node ast.Node) bool {
			if selector, ok := node.(*ast.SelectorExpr); ok {
				if x, ok := selector.X.(*ast.Ident); ok && x.Name == "C" {
					used[selector.Sel.Name] = true
				}
			}
			return true
		})
	}
	return used
}

// namesOfTheCAPI are the functions the library exports
// (lindera-c/abi/symbols.txt) and the constants of the header.
func namesOfTheCAPI(t *testing.T) []string {
	t.Helper()
	symbols, err := os.ReadFile(repoFile(t, "lindera-c/abi/symbols.txt"))
	if err != nil {
		t.Fatal(err)
	}
	header, err := os.ReadFile(repoFile(t, "lindera-c/include/lindera.h"))
	if err != nil {
		t.Fatal(err)
	}
	var names []string
	for _, line := range strings.Split(strings.ReplaceAll(string(symbols), "\r\n", "\n"), "\n") {
		if line != "" && !strings.HasPrefix(line, "#") {
			names = append(names, line)
		}
	}
	functions := len(names)
	for _, match := range regexp.MustCompile(`(?m)^#define (LINDERA_[A-Z0-9_]+)\b`).FindAllStringSubmatch(string(header), -1) {
		if match[1] != "LINDERA_H" {
			names = append(names, match[1])
		}
	}
	if functions < 100 || len(names)-functions < 20 {
		t.Fatalf("%d functions and %d constants were read: the files are not what the test expects", functions, len(names)-functions)
	}
	return names
}

// Every function and every constant of the C API is used by the package, or
// listed with the reason it is not: one the C API gains fails this test
// until the package uses it or lists it.
func TestThePackageUsesTheWholeCAPI(t *testing.T) {
	names := namesOfTheCAPI(t)
	used := usedOfC(t)
	listed := map[string]string{}
	for name, reason := range notUsed {
		if reason == "" {
			t.Errorf("%s is listed as not used without a reason", name)
		}
		listed[name] = "notUsed"
	}
	for _, name := range notYetUsed {
		if _, twice := listed[name]; twice {
			t.Errorf("%s is listed twice", name)
		}
		listed[name] = "notYetUsed"
	}
	var missing []string
	for _, name := range names {
		list, isListed := listed[name]
		switch {
		case used[name] && isListed:
			t.Errorf("%s is used by the package, and listed in %s", name, list)
		case !used[name] && !isListed:
			missing = append(missing, name)
		}
	}
	if len(missing) > 0 {
		t.Errorf("%d names of the C API are neither used by the package nor listed:\n\t\"%s\",", len(missing), strings.Join(missing, "\",\n\t\""))
	}
	for name, list := range listed {
		if !slices.Contains(names, name) {
			t.Errorf("%s is listed in %s, and is not in the C API", name, list)
		}
	}
}

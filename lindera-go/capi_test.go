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

// notUsed is what the package does not use of the C API, with the reason:
// for good, or until a later pull request uses it.
var notUsed = map[string]string{
	"lindera_error_status":                              "the status of a failure is what the function returned",
	"lindera_field_definition_new":                      "a FieldDefinition is a Go struct, and no function of the library takes a definition",
	"lindera_chunker_trainer_config_free":               "the package does not train a dependency model yet: the pull request of #1544 for Go adds it",
	"lindera_chunker_trainer_config_new":                "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_reset_lambda":       "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_set_columns":        "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_set_dictionary":     "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_set_eta":            "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_set_input":          "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_set_lambda":         "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_set_max_iterations": "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_set_output":         "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_set_regularization": "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_set_sentences_only": "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_set_template":       "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_config_set_threads":        "as lindera_chunker_trainer_config_free",
	"lindera_chunker_trainer_train":                     "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_free":                "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_new":                 "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_reset_cost":          "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_algorithm":       "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_averaged":        "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_bits":            "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_chunker":         "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_cost":            "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_dictionary":      "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_features":        "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_input":           "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_iterations":      "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_min_count":       "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_min_support":     "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_output":          "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_pair_threshold":  "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_pairs":           "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_quantization":    "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_config_set_seed":            "as lindera_chunker_trainer_config_free",
	"lindera_parser_trainer_train":                      "as lindera_chunker_trainer_config_free",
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
// listed with the reason it is not (notUsed): one the C API gains fails this
// test until the package uses it or lists it.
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

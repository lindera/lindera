package lindera

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// trimmedLines are the lines of a text, each without the space around it:
// how a page indents code is not what the test compares.
func trimmedLines(text string) []string {
	lines := strings.Split(strings.ReplaceAll(text, "\r\n", "\n"), "\n")
	for i, line := range lines {
		lines[i] = strings.TrimSpace(line)
	}
	return lines
}

// hasLines reports whether the lines of a block follow each other somewhere
// in the lines of a source.
func hasLines(source, block []string) bool {
	for start := 0; start+len(block) <= len(source); start++ {
		found := true
		for i, line := range block {
			if source[start+i] != line {
				found = false
				break
			}
		}
		if found {
			return true
		}
	}
	return false
}

// The Go code of the documentation is code of this module that is compiled
// and run: each `go` block of the pages of the chapter, in English and in
// Japanese, and of the README is the example of the Quick Start
// (examples/tokenize/main.go) or lines of the examples of the package
// (example_test.go), whose output `go test` compares. A page that shows code
// of its own would show code nothing checks.
func TestTheDocumentationQuotesCodeThatRuns(t *testing.T) {
	program, err := os.ReadFile(filepath.Join("examples", "tokenize", "main.go"))
	if err != nil {
		t.Fatal(err)
	}
	examples, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	sources := [][]string{trimmedLines(string(program)), trimmedLines(string(examples))}

	pages := []string{"README.md"}
	for _, book := range []string{"docs/src", "docs/ja/src"} {
		pages = append(pages, repoFile(t, book+"/lindera-go.md"))
		chapter, err := filepath.Glob(filepath.Join(filepath.Dir(repoFile(t, book+"/lindera-go.md")), "lindera-go", "*.md"))
		if err != nil {
			t.Fatal(err)
		}
		if len(chapter) < 4 {
			t.Fatalf("%s/lindera-go has %d pages", book, len(chapter))
		}
		pages = append(pages, chapter...)
	}

	blocks := 0
	whole := 0
	goBlock := regexp.MustCompile("(?s)```go\n(.*?)\n```")
	for _, page := range pages {
		text, err := os.ReadFile(page)
		if err != nil {
			t.Fatal(err)
		}
		for _, match := range goBlock.FindAllStringSubmatch(strings.ReplaceAll(string(text), "\r\n", "\n"), -1) {
			blocks++
			block := trimmedLines(match[1])
			found := false
			for _, source := range sources {
				if hasLines(source, block) {
					found = true
					break
				}
			}
			if !found {
				t.Errorf("%s has Go code that is neither of examples/tokenize/main.go nor of example_test.go:\n%s", page, match[1])
			}
			if strings.TrimSpace(match[1]) == strings.TrimSpace(strings.ReplaceAll(string(program), "\r\n", "\n")) {
				whole++
			}
		}
	}
	// The Quick Start of each language shows the whole program.
	if whole != 2 {
		t.Errorf("%d pages show the whole of examples/tokenize/main.go, want 2 (the Quick Start in English and in Japanese)", whole)
	}
	if blocks < 24 {
		t.Errorf("the pages have %d blocks of Go code: the test did not find the pages it expects", blocks)
	}
}

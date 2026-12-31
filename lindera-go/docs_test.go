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
// Japanese, and of the README is one of the programs in examples, the one of
// the Quick Start (tokenize) and the one that embeds a dictionary (embed), or
// lines of the examples of the package (example_test.go), whose output
// `go test` compares. A page that shows code of its own would show code
// nothing checks.
func TestTheDocumentationQuotesCodeThatRuns(t *testing.T) {
	examples, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	sources := [][]string{trimmedLines(string(examples))}
	// The programs, and the number of pages that show the whole of each.
	programs := map[string]string{}
	whole := map[string]int{}
	for _, name := range []string{"tokenize", "embed"} {
		program, err := os.ReadFile(filepath.Join("examples", name, "main.go"))
		if err != nil {
			t.Fatal(err)
		}
		programs[name] = strings.TrimSpace(strings.ReplaceAll(string(program), "\r\n", "\n"))
		sources = append(sources, trimmedLines(string(program)))
	}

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
				t.Errorf("%s has Go code that is neither of a program in examples nor of example_test.go:\n%s", page, match[1])
			}
			for name, program := range programs {
				if strings.TrimSpace(match[1]) == program {
					whole[name]++
				}
			}
		}
	}
	// A page of each language shows the whole of each program: the Quick
	// Start, and Dictionary Management.
	for name := range programs {
		if whole[name] != 2 {
			t.Errorf("%d pages show the whole of examples/%s/main.go, want 2 (in English and in Japanese)", whole[name], name)
		}
	}
	if blocks < 28 {
		t.Errorf("the pages have %d blocks of Go code: the test did not find the pages it expects", blocks)
	}
}

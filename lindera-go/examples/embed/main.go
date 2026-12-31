// Tokenizes a text with a dictionary that is embedded in the program, and
// prints each token with its details, one per line.
//
//	embed [<text>]
//
// The directory dictionary has the files of a built dictionary when the
// program is compiled: the program then needs no file when it runs. In the
// repository of Lindera the directory has only a README.md, so the files are
// put there first. <text> is UTF-8.
package main

import (
	"embed"
	"fmt"
	"io/fs"
	"os"
	"path"
	"strings"

	"github.com/lindera/lindera/lindera-go/v7"
)

//go:embed dictionary
var embedded embed.FS

func main() {
	text := "関西国際空港限定トートバッグ"
	if len(os.Args) > 1 {
		text = os.Args[1]
	}
	if err := tokenize(text); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

// loadDictionary loads a dictionary from the files of a directory of fsys.
func loadDictionary(fsys fs.FS, directory string) (*lindera.Dictionary, error) {
	entries, err := fs.ReadDir(fsys, directory)
	if err != nil {
		return nil, err
	}
	// The content of each file by its name, without the directory. The
	// files a dictionary does not have, such as README.md, are ignored.
	files := make(map[string][]byte, len(entries))
	for _, entry := range entries {
		content, err := fs.ReadFile(fsys, path.Join(directory, entry.Name()))
		if err != nil {
			return nil, err
		}
		files[entry.Name()] = content
	}
	return lindera.LoadDictionaryFromBytes(files)
}

func tokenize(text string) error {
	dictionary, err := loadDictionary(embedded, "dictionary")
	if err != nil {
		return err
	}
	defer dictionary.Close()

	// The dictionary is one like any other.
	tokenizer, err := lindera.NewTokenizer(dictionary)
	if err != nil {
		return err
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize(text)
	if err != nil {
		return err
	}
	for _, token := range tokens {
		fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
	}
	fmt.Println("EOS")
	return nil
}

// Tokenizes a text and prints each token with its details, one per line, as
// `lindera tokenize` does.
//
//	tokenize <dictionary> [<text>]
//
// <dictionary> is the path of a directory that holds a built dictionary, or
// "embedded://<name>" for a dictionary the library was built with. <text> is
// UTF-8.
package main

import (
	"fmt"
	"os"
	"strings"

	"github.com/lindera/lindera/lindera-go/v7"
)

func main() {
	if len(os.Args) < 2 {
		fmt.Fprintln(os.Stderr, "usage: tokenize <dictionary> [<text>]")
		os.Exit(2)
	}
	text := "関西国際空港限定トートバッグ"
	if len(os.Args) > 2 {
		text = os.Args[2]
	}
	if err := tokenize(os.Args[1], text); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func tokenize(dictionary, text string) error {
	// A builder collects the settings; the tokenizer is built from them.
	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary(dictionary).
		Build()
	if err != nil {
		return err
	}
	defer tokenizer.Close()

	// The tokens are Go values: there is nothing to free after them.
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

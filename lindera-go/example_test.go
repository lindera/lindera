//go:build lindera_test_library

// The examples run with the library of the tests of the repository, which is
// built with an embedded dictionary (the build tag lindera_test_library says
// that the library is that one). With the library of a release, the
// dictionary is the path of a directory: see the installation page.

package lindera_test

import (
	"errors"
	"fmt"
	"log"
	"strings"

	"github.com/lindera/lindera/lindera-go/v7"
)

// Tokenizes a text and prints each token with its details, one per line, as
// `lindera tokenize` does.
func Example() {
	// The dictionary is the path of a directory that holds a built
	// dictionary, or "embedded://<name>" for one the library was built
	// with.
	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary("embedded://ipadic").
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize("関西国際空港限定トートバッグ")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
	}
	fmt.Println("EOS")
	// Output:
	// 関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
	// 限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
	// トートバッグ	名詞,一般,*,*,*,*,*,*,*
	// EOS
}

// Filters change the text before it is tokenized and the tokens after: here
// the text is normalized (NFKC) and the tokens are made lowercase.
func ExampleTokenizerBuilder() {
	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary("embedded://ipadic").
		AppendCharacterFilter("unicode_normalize", map[string]any{"kind": "nfkc"}).
		AppendTokenFilter("lowercase", nil).
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize("ＬＩＮＤＥＲＡ")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Println(token.Surface)
	}
	// Output:
	// lindera
}

// A token has its place in the text and the fields of its word in the
// dictionary.
func ExampleToken() {
	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary("embedded://ipadic").
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize("東京都")
	if err != nil {
		log.Fatal(err)
	}
	token := tokens[0]
	fmt.Println("Surface:", token.Surface)
	fmt.Println("Byte range:", token.ByteStart, token.ByteEnd)
	fmt.Println("Position:", token.Position)
	fmt.Println("Unknown:", token.Unknown)
	fmt.Println("Details:", len(token.Details))
	fmt.Println("Part of speech:", token.Details[0])
	// Output:
	// Surface: 東京
	// Byte range: 0 6
	// Position: 0
	// Unknown: false
	// Details: 9
	// Part of speech: 名詞
}

// errors.Is tells the kind of an error of the library.
func ExampleError() {
	_, err := lindera.LoadDictionary("/no/such/dictionary")
	fmt.Println(errors.Is(err, lindera.ErrIO))

	var e *lindera.Error
	if errors.As(err, &e) {
		fmt.Println(e.Kind)
	}
	// Output:
	// true
	// io
}

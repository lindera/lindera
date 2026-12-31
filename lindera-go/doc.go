// Package lindera is the Go binding of Lindera, a morphological analysis
// library: it tokenizes Japanese, Korean and Chinese text with a dictionary.
//
// The package calls the C API of Lindera (lindera.h and its library) through
// cgo, so a C compiler is needed to build it, and the library has to be
// installed: each release of Lindera has an archive of it for each system,
// lindera-c-<target>-<version>.zip, of the version of this module. See the
// installation page of the documentation for how the package finds it.
//
// # Tokenizing
//
// A [TokenizerBuilder] collects the settings (the dictionary, the filters),
// and its Build makes a [Tokenizer]:
//
//	tokenizer, err := lindera.NewTokenizerBuilder().
//		SetDictionary("/path/to/lindera-ipadic").
//		Build()
//	if err != nil {
//		return err
//	}
//	defer tokenizer.Close()
//
//	tokens, err := tokenizer.Tokenize("関西国際空港限定トートバッグ")
//
// [NewTokenizer] makes a tokenizer from a [Dictionary] that is loaded,
// without filters, with options: a [Mode], which is the normal mode or the
// decompose mode with its [Penalty], and a [UserDictionary]. Beside the
// tokens of a text, a tokenizer gives the surfaces alone
// ([Tokenizer.TokenizeSurfaces]), the N best tokenizations
// ([Tokenizer.TokenizeNBest]), and the tokens of several texts in one call
// ([Tokenizer.TokenizeBatch]).
//
// # Filters
//
// The filters of a builder are appended by their names
// ([TokenizerBuilder.AppendCharacterFilter],
// [TokenizerBuilder.AppendTokenFilter]). A [CharacterFilter] and a
// [TokenFilter] are filters as objects, which are applied on their own, to a
// text and to tokens, or appended to builders. A [FilteredText] is what a
// character filter gives: the text, and where its offsets are in the text
// before the filter.
//
// # Dictionaries
//
// [LoadDictionary] loads a dictionary from its directory, and
// [LoadDictionaryFromBytes] from the contents of its files, such as those a
// program embeds with go:embed.
//
// [BuildDictionary] builds a dictionary from its source files, with a
// [Metadata], which says how the files are read and has the [Schema] of the
// dictionary. [BuildUserDictionaryFor] builds a user dictionary for a
// dictionary. [Train] trains a model from an annotated corpus, and
// [ExportModel] writes the source files of a dictionary from it.
//
// # Lifetimes
//
// A [Dictionary], a [UserDictionary], a [Tokenizer], a [TokenizerBuilder], a
// [CharacterFilter] and a [TokenFilter] hold memory of the library, which
// Close frees. One that is no longer reachable is freed when the garbage
// collector finds it, but a program that makes many of them should close
// them. A [Metadata] and a [Schema] have no Close. The tokens of a result
// and a [FilteredText] are Go values, and need no Close.
//
// # Goroutines
//
// Goroutines may tokenize with one [Tokenizer] at the same time, and their
// calls run in parallel: the tokenizer keeps a copy of itself for each call
// that runs, up to the number of CPUs the program uses. They may also apply
// one filter at the same time. A [TokenizerBuilder] is for one goroutine at
// a time.
//
// # Errors
//
// An error of the library is an [*Error], with the kind of the failure and a
// message. errors.Is tells the kind:
//
//	if errors.Is(err, lindera.ErrIO) {
//		// a file or a directory could not be read
//	}
package lindera

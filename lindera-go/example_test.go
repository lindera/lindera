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
	"os"
	"path/filepath"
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

// The settings and the filters are one configuration, as in a configuration
// file.
func ExampleNewTokenizerBuilderFromConfig() {
	builder, err := lindera.NewTokenizerBuilderFromConfig(map[string]any{
		"segmenter":     map[string]any{"mode": "normal", "dictionary": "embedded://ipadic"},
		"token_filters": []any{map[string]any{"kind": "lowercase"}},
	})
	if err != nil {
		log.Fatal(err)
	}
	defer builder.Close()
	tokenizer, err := builder.Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize("Linderaを使う")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Println(token.Surface)
	}
	// Output:
	// lindera
	// を
	// 使う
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

// A tokenizer from a dictionary that is loaded, with a mode: the decompose
// mode prefers the shorter words a long word is made of.
func ExampleNewTokenizer() {
	dictionary, err := lindera.LoadDictionary("embedded://ipadic")
	if err != nil {
		log.Fatal(err)
	}
	defer dictionary.Close()

	tokenizer, err := lindera.NewTokenizer(dictionary, lindera.WithMode(lindera.DecomposeMode()))
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize("関西国際空港限定トートバッグ")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Println(token.Surface)
	}
	// Output:
	// 関西
	// 国際
	// 空港
	// 限定
	// トートバッグ
}

// A mode is a value: the normal mode, or the decompose mode with its
// penalty.
func ExampleMode() {
	mode, err := lindera.ParseMode("decompose")
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(mode, mode.IsDecompose(), mode.Equal(lindera.DecomposeMode()))

	penalty, ok := mode.Penalty()
	fmt.Println(ok, penalty.KanjiPenaltyLengthThreshold, penalty.KanjiPenaltyLengthPenalty)
	fmt.Println(penalty.OtherPenaltyLengthThreshold, penalty.OtherPenaltyLengthPenalty)

	_, ok = lindera.NormalMode().Penalty()
	fmt.Println(lindera.NormalMode(), ok)
	// Output:
	// decompose true true
	// true 2 3000
	// 7 1700
	// normal false
}

// The penalty of the decompose mode says which words are long.
func ExampleDecomposeModeWithPenalty() {
	penalty, err := lindera.DefaultPenalty()
	if err != nil {
		log.Fatal(err)
	}
	// A word that is not of kanji alone is long over 4 characters.
	penalty.OtherPenaltyLengthThreshold = 4
	penalty.OtherPenaltyLengthPenalty = 3000

	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary("embedded://ipadic").
		SetMode(lindera.DecomposeModeWithPenalty(penalty)).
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
		fmt.Println(token.Surface)
	}
	// Output:
	// 関西
	// 国際
	// 空港
	// 限定
	// トー
	// トバッグ
}

// A user dictionary adds its words to those of a dictionary.
func ExampleLoadUserDictionaryFor() {
	// A line of the simplest CSV is a surface, a part of speech and a
	// reading.
	directory, err := os.MkdirTemp("", "lindera")
	if err != nil {
		log.Fatal(err)
	}
	defer os.RemoveAll(directory)
	file := filepath.Join(directory, "userdic.csv")
	line := "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n"
	if err := os.WriteFile(file, []byte(line), 0o600); err != nil {
		log.Fatal(err)
	}

	dictionary, err := lindera.LoadDictionary("embedded://ipadic")
	if err != nil {
		log.Fatal(err)
	}
	defer dictionary.Close()

	userDictionary, err := lindera.LoadUserDictionaryFor(file, dictionary)
	if err != nil {
		log.Fatal(err)
	}
	defer userDictionary.Close()

	tokenizer, err := lindera.NewTokenizer(dictionary, lindera.WithUserDictionary(userDictionary))
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize("東京スカイツリーの最寄り駅")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Printf("%s\t%s\n", token.Surface, token.Details[0])
	}
	// Output:
	// 東京スカイツリー	カスタム名詞
	// の	助詞
	// 最寄り駅	名詞
}

// Loads a user dictionary from the content of a CSV file, such as one that is
// embedded in the program.
func ExampleLoadUserDictionaryFromBytesFor() {
	dictionary, err := lindera.LoadDictionary("embedded://ipadic")
	if err != nil {
		log.Fatal(err)
	}
	defer dictionary.Close()

	csv := []byte("東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n")
	userDictionary, err := lindera.LoadUserDictionaryFromBytesFor(csv, dictionary)
	if err != nil {
		log.Fatal(err)
	}
	defer userDictionary.Close()

	tokenizer, err := lindera.NewTokenizer(dictionary, lindera.WithUserDictionary(userDictionary))
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize("東京スカイツリーの最寄り駅")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Printf("%s\t%s\n", token.Surface, token.Details[0])
	}
	// Output:
	// 東京スカイツリー	カスタム名詞
	// の	助詞
	// 最寄り駅	名詞
}

// The surfaces alone: the words and where they are, without their details.
func ExampleTokenizer_TokenizeSurfaces() {
	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary("embedded://ipadic").
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	surfaces, err := tokenizer.TokenizeSurfaces("関西国際空港限定トートバッグ")
	if err != nil {
		log.Fatal(err)
	}
	for _, surface := range surfaces {
		fmt.Println(surface.Surface, surface.ByteStart, surface.ByteEnd)
	}
	// Output:
	// 関西国際空港 0 18
	// 限定 18 24
	// トートバッグ 24 42
}

// The N best tokenizations of a text, the best first, each with its cost.
func ExampleTokenizer_TokenizeNBest() {
	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary("embedded://ipadic").
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	results, err := tokenizer.TokenizeNBest("東京都に住む", 3, lindera.WithUnique())
	if err != nil {
		log.Fatal(err)
	}
	for _, result := range results {
		var surfaces []string
		for _, token := range result.Tokens {
			surfaces = append(surfaces, token.Surface)
		}
		fmt.Println(result.Cost, strings.Join(surfaces, " "))
	}
	// Output:
	// 6327 東京 都 に 住む
	// 11287 東 京都 に 住む
	// 20019 東 京 都 に 住む
}

// Several texts in one call, tokenized on threads of the library.
func ExampleTokenizer_TokenizeBatch() {
	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary("embedded://ipadic").
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	texts := []string{"関西国際空港限定トートバッグ", "東京都に住む"}
	batch, err := tokenizer.TokenizeBatch(texts, lindera.WithMaxThreads(2))
	if err != nil {
		log.Fatal(err)
	}
	for i, tokens := range batch {
		fmt.Println(texts[i], len(tokens))
	}
	// Output:
	// 関西国際空港限定トートバッグ 3
	// 東京都に住む 4
}

// The arguments of a filter are a Go value that encoding/json makes a JSON
// object of: a map, or a struct with json tags.
func ExampleTokenizerBuilder_AppendTokenFilter() {
	type stopTags struct {
		Tags []string `json:"tags"`
	}
	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary("embedded://ipadic").
		AppendTokenFilter("japanese_stop_tags", stopTags{Tags: []string{"助詞,係助詞", "助動詞"}}).
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize("東京は晴れです")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Println(token.Surface)
	}
	// Output:
	// 東京
	// 晴れ
}

// Filters made first, as objects, and given to a builder.
func ExampleTokenizerBuilder_AppendTokenFilterInstance() {
	normalize, err := lindera.NewCharacterFilter("unicode_normalize", map[string]any{"kind": "nfkc"})
	if err != nil {
		log.Fatal(err)
	}
	defer normalize.Close()
	stopTags, err := lindera.NewTokenFilter("japanese_stop_tags", map[string]any{"tags": []string{"助詞,連体化"}})
	if err != nil {
		log.Fatal(err)
	}
	defer stopTags.Close()

	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary("embedded://ipadic").
		AppendCharacterFilterInstance(normalize).
		AppendTokenFilterInstance(stopTags).
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()
	tokens, err := tokenizer.Tokenize("㍿の本")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Println(token.Surface)
	}
	// Output:
	// 株式会社
	// 本
}

// A pipeline: character filters change the text, the tokenizer splits it,
// and token filters change or remove the tokens.
func Example_pipeline() {
	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary("embedded://ipadic").
		// Full-width letters become half-width (NFKC).
		AppendCharacterFilter("unicode_normalize", map[string]any{"kind": "nfkc"}).
		// Iteration marks become the characters they repeat.
		AppendCharacterFilter("japanese_iteration_mark", map[string]any{"normalize_kanji": true, "normalize_kana": true}).
		// An inflected word becomes its base form.
		AppendTokenFilter("japanese_base_form", nil).
		// Particles, auxiliary verbs and punctuation are removed.
		AppendTokenFilter("japanese_stop_tags", map[string]any{
			"tags": []string{"助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"},
		}).
		// Letters become lower case.
		AppendTokenFilter("lowercase", nil).
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize("Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
	}
	fmt.Println("EOS")
	// Output:
	// lindera	名詞,固有名詞,組織,*,*,*,*,*,*
	// 形態素	名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ
	// 解析	名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ
	// 行う	動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
	// ライブラリ	名詞,一般,*,*,*,*,ライブラリ,ライブラリ,ライブラリ
	// EOS
}

// Filters as objects: they are applied one after the other, and then the same
// objects are appended to a builder, whose tokenizer gives the same tokens.
func Example_filters() {
	dictionary, err := lindera.LoadDictionary("embedded://ipadic")
	if err != nil {
		log.Fatal(err)
	}
	defer dictionary.Close()

	normalize, err := lindera.NewCharacterFilter("unicode_normalize", map[string]any{"kind": "nfkc"})
	if err != nil {
		log.Fatal(err)
	}
	defer normalize.Close()
	baseForm, err := lindera.NewTokenFilter("japanese_base_form", nil)
	if err != nil {
		log.Fatal(err)
	}
	defer baseForm.Close()
	stopTags, err := lindera.NewTokenFilter("japanese_stop_tags", map[string]any{
		"tags": []string{"助詞,連体化", "助詞,格助詞,一般", "助動詞", "記号,句点"},
	})
	if err != nil {
		log.Fatal(err)
	}
	defer stopTags.Close()

	// The character filter runs on the text, a tokenizer without filters
	// splits it, and the token filters run on the tokens.
	text := "㍿リンデラの本を読んだ。"
	filtered, err := normalize.Apply(text)
	if err != nil {
		log.Fatal(err)
	}
	tokenizer, err := lindera.NewTokenizer(dictionary)
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()
	tokens, err := tokenizer.Tokenize(filtered.Text)
	if err != nil {
		log.Fatal(err)
	}
	for _, filter := range []*lindera.TokenFilter{baseForm, stopTags} {
		tokens, err = filter.Apply(tokens, dictionary)
		if err != nil {
			log.Fatal(err)
		}
	}
	// The offsets of the tokens are those of the filtered text.
	for _, token := range tokens {
		start, end := filtered.CorrectStartOffset(token.ByteStart), filtered.CorrectEndOffset(token.ByteEnd)
		fmt.Printf("%s\t%d-%d\t%s\n", token.Surface, start, end, text[start:end])
	}

	// The tokenizer corrects the offsets itself.
	analyzer, err := lindera.NewTokenizerBuilder().
		SetDictionaryInstance(dictionary).
		AppendCharacterFilterInstance(normalize).
		AppendTokenFilterInstance(baseForm).
		AppendTokenFilterInstance(stopTags).
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer analyzer.Close()
	tokens, err = analyzer.Tokenize(text)
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Printf("%s\t%d-%d\n", token.Surface, token.ByteStart, token.ByteEnd)
	}
	// Output:
	// 株式会社	0-3	㍿
	// リンデラ	3-15	リンデラ
	// 本	18-21	本
	// 読む	24-30	読ん
	// 株式会社	0-3
	// リンデラ	3-15
	// 本	18-21
	// 読む	24-30
}

// A character filter gives the text and says where its offsets are in the
// text before the filter.
func ExampleCharacterFilter_Apply() {
	normalize, err := lindera.NewCharacterFilter("unicode_normalize", map[string]any{"kind": "nfkc"})
	if err != nil {
		log.Fatal(err)
	}
	defer normalize.Close()

	filtered, err := normalize.Apply("㍿の本")
	if err != nil {
		log.Fatal(err)
	}
	// The end of 株式会社, and that of ㍿.
	end := len("株式会社")
	fmt.Println(filtered.Text, end, filtered.CorrectEndOffset(end))
	// Output:
	// 株式会社の本 12 3
}

// A token filter also takes tokens a program made itself.
func ExampleTokenFilter_Apply() {
	dictionary, err := lindera.LoadDictionary("embedded://ipadic")
	if err != nil {
		log.Fatal(err)
	}
	defer dictionary.Close()
	stopTags, err := lindera.NewTokenFilter("japanese_stop_tags", map[string]any{"tags": []string{"助詞,係助詞"}})
	if err != nil {
		log.Fatal(err)
	}
	defer stopTags.Close()

	tokens := []lindera.Token{
		{Surface: "東京", ByteStart: 0, ByteEnd: 6, Position: 0, Details: []string{"名詞", "固有名詞", "地域", "一般"}},
		{Surface: "は", ByteStart: 6, ByteEnd: 9, Position: 1, Details: []string{"助詞", "係助詞", "*", "*"}},
	}
	tokens, err = stopTags.Apply(tokens, dictionary)
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Println(token.Surface, token.PositionLength)
	}
	// Output:
	// 東京 1
}

// Builds a dictionary from its source files, as `lindera dictionary build`
// does, loads it, and tokenizes a text with it.
func ExampleBuildDictionary() {
	// The repository has the source of a small dictionary, with one entry
	// (東京): the lexicon (CSV), matrix.def, char.def and unk.def in a
	// directory, and the metadata.json that describes them.
	source := filepath.Join("..", "resources", "connection_id_mapping")
	output, err := os.MkdirTemp("", "lindera")
	if err != nil {
		log.Fatal(err)
	}
	defer os.RemoveAll(output)

	// The metadata says how the source files are read: their encoding and
	// the fields of their rows.
	metadata, err := lindera.LoadMetadata(filepath.Join(source, "metadata.json"))
	if err != nil {
		log.Fatal(err)
	}
	schema, err := metadata.DictionarySchema()
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(metadata.Name(), metadata.Encoding(), schema.FieldCount())

	if err := lindera.BuildDictionary(filepath.Join(source, "source"), output, metadata); err != nil {
		log.Fatal(err)
	}

	// The directory that was written is a dictionary like any other.
	dictionary, err := lindera.LoadDictionary(output)
	if err != nil {
		log.Fatal(err)
	}
	defer dictionary.Close()
	tokenizer, err := lindera.NewTokenizer(dictionary)
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize("東京都")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
	}
	fmt.Println("EOS")
	// Output:
	// connection_id_mapping UTF-8 13
	// 東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
	// 都	名詞,一般,*,*,*,*,*,*,*
	// EOS
}

// Trains a model from an annotated corpus, exports the source files of a
// dictionary from it, builds the dictionary, and tokenizes a text with it:
// what `lindera dictionary train`, `export` and `build` do.
func ExampleTrain() {
	// The repository has the files of a small training: a seed lexicon, a
	// corpus, the definitions and a metadata.json.
	training := filepath.Join("..", "resources", "training")
	output, err := os.MkdirTemp("", "lindera")
	if err != nil {
		log.Fatal(err)
	}
	defer os.RemoveAll(output)

	// The training writes its progress to the standard output and to the
	// standard error of the process.
	model := filepath.Join(output, "model.dat")
	err = lindera.Train(lindera.TrainFiles{
		Seed:       filepath.Join(training, "seed.csv"),
		Corpus:     filepath.Join(training, "corpus.txt"),
		CharDef:    filepath.Join(training, "char.def"),
		UnkDef:     filepath.Join(training, "unk.def"),
		FeatureDef: filepath.Join(training, "feature.def"),
		RewriteDef: filepath.Join(training, "rewrite.def"),
		Output:     model,
	}, lindera.WithMaxThreads(1))
	if err != nil {
		log.Fatal(err)
	}

	// The source files of a dictionary, with the metadata.json, which the
	// export updates with the values of the model.
	source := filepath.Join(output, "source")
	err = lindera.ExportModel(model, source, lindera.WithMetadataFile(filepath.Join(training, "metadata.json")))
	if err != nil {
		log.Fatal(err)
	}

	metadata, err := lindera.LoadMetadata(filepath.Join(source, "metadata.json"))
	if err != nil {
		log.Fatal(err)
	}
	dictionary := filepath.Join(output, "dictionary")
	if err := lindera.BuildDictionary(source, dictionary, metadata); err != nil {
		log.Fatal(err)
	}

	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary(dictionary).
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()
	tokens, err := tokenizer.Tokenize("これは外国人参政権です。")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
	}
	fmt.Println("EOS")
	// Output:
	// これ	名詞,代名詞,一般,*,*,*,これ,コレ,コレ
	// は	助詞,係助詞,*,*,*,*,は,ハ,ワ
	// 外国	名詞,一般,*,*,*,*,外国,ガイコク,ガイコク
	// 人	名詞,接尾,一般,*,*,*,人,ジン,ジン
	// 参政	名詞,サ変接続,*,*,*,*,参政,サンセイ,サンセイ
	// 権	名詞,接尾,一般,*,*,*,権,ケン,ケン
	// です	助動詞,*,*,*,特殊・デス,基本形,です,デス,デス
	// 。	記号,句点,*,*,*,*,。,。,。
	// EOS
}

// Builds a user dictionary into a file, for a dictionary that is loaded,
// and loads the file.
func ExampleBuildUserDictionaryFor() {
	directory, err := os.MkdirTemp("", "lindera")
	if err != nil {
		log.Fatal(err)
	}
	defer os.RemoveAll(directory)
	csv := filepath.Join(directory, "userdic.csv")
	line := "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n"
	if err := os.WriteFile(csv, []byte(line), 0o600); err != nil {
		log.Fatal(err)
	}

	dictionary, err := lindera.LoadDictionary("embedded://ipadic")
	if err != nil {
		log.Fatal(err)
	}
	defer dictionary.Close()

	// The file that is written ends with .bin: a user dictionary is
	// loaded by what its name ends with.
	bin := filepath.Join(directory, "userdic.bin")
	if err := lindera.BuildUserDictionaryFor(csv, bin, dictionary); err != nil {
		log.Fatal(err)
	}
	userDictionary, err := lindera.LoadUserDictionaryFor(bin, dictionary)
	if err != nil {
		log.Fatal(err)
	}
	defer userDictionary.Close()

	tokenizer, err := lindera.NewTokenizer(dictionary, lindera.WithUserDictionary(userDictionary))
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize("東京スカイツリー")
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(tokens[0].Surface, tokens[0].Details[0])
	// Output:
	// 東京スカイツリー カスタム名詞
}

// A metadata has the values of a metadata.json, which are read and set.
func ExampleMetadata() {
	metadata, err := lindera.NewMetadata()
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(metadata.Name(), metadata.Encoding(), metadata.DefaultWordCost())

	if err := metadata.SetName("my-dictionary"); err != nil {
		log.Fatal(err)
	}
	if err := metadata.SetDefaultWordCost(-5000); err != nil {
		log.Fatal(err)
	}
	fmt.Println(metadata.Name(), metadata.DefaultWordCost())

	// The schema of the user dictionaries: the fields of a simple entry.
	schema, err := metadata.UserDictionarySchema()
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(schema.Fields())
	// Output:
	// default UTF-8 -10000
	// my-dictionary -5000
	// [surface reading pronunciation]
}

// A schema is the names of the fields of a dictionary, in their order.
func ExampleSchema() {
	schema, err := lindera.NewSchema([]string{"surface", "left_context_id", "right_context_id", "cost", "pos", "reading"})
	if err != nil {
		log.Fatal(err)
	}
	// The fields after the first four are what a token gives as its
	// details.
	fmt.Println(schema.CustomFields())

	index, ok := schema.FieldIndex("reading")
	fmt.Println(index, ok)

	field, ok := schema.Field("cost")
	fmt.Println(field.Index, field.Name, field.Type, ok)

	// A row of a CSV is checked against the schema.
	err = schema.ValidateRecord([]string{"東京", "1", "2"})
	fmt.Println(errors.Is(err, lindera.ErrValidation), err)
	// Output:
	// [pos reading]
	// 5 true
	// 3 cost cost true
	// true lindera: validation: CSV row has 3 fields but schema requires 6 fields
}

// Trains the chunker and the parser of a dependency model on training data
// in the lattice format, into one model file, and parses a text with the
// token filter japanese_dependency and the model: what `lindera dependency
// train-chunker` and `train-parser` do.
func ExampleTrainParser() {
	// The repository has the training data of the tests of the bindings,
	// with the features of IPADIC.
	training := filepath.Join("..", "resources", "dependency", "training", "train.lattice")
	output, err := os.MkdirTemp("", "lindera")
	if err != nil {
		log.Fatal(err)
	}
	defer os.RemoveAll(output)

	// The training of the chunker writes a model file with the chunker
	// alone, and the training of the parser adds the parser to it. The
	// trainings write their summaries to the standard error of the process.
	chunker := filepath.Join(output, "chunker.bin")
	if err := lindera.TrainChunker(training, chunker, lindera.WithMaxThreads(1)); err != nil {
		log.Fatal(err)
	}
	model := filepath.Join(output, "model.bin")
	if err := lindera.TrainParser(training, model, lindera.WithChunker(chunker)); err != nil {
		log.Fatal(err)
	}

	tokenizer, err := lindera.NewTokenizerBuilder().
		SetDictionary("embedded://ipadic").
		AppendTokenFilter("japanese_dependency", map[string]string{"model": model}).
		Build()
	if err != nil {
		log.Fatal(err)
	}
	defer tokenizer.Close()
	tokens, err := tokenizer.Tokenize("彼は本を読んだ。")
	if err != nil {
		log.Fatal(err)
	}
	// Each token: its surface, the number of its bunsetsu, the number of
	// the bunsetsu that one depends on (- for the last), and its role.
	for _, token := range tokens {
		head := "-"
		if token.Dependency.Head != lindera.NoHead {
			head = fmt.Sprint(token.Dependency.Head)
		}
		fmt.Printf("%s\t%d\t%s\t%s\n", token.Surface, token.Dependency.Bunsetsu, head, token.Dependency.Role)
	}
	// Output:
	// 彼	0	2	head
	// は	0	2	function
	// 本	1	2	head
	// を	1	2	function
	// 読ん	2	-	head
	// だ	2	-	function
	// 。	2	-	other
}

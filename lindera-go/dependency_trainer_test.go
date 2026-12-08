package lindera

import (
	"bytes"
	"errors"
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// Training a dependency model: the chunker and the parser, on the training
// data of the tests of the bindings (resources/dependency/training).

// dependencyTraining is the training data of the tests of the bindings.
func dependencyTraining(t testing.TB) string {
	t.Helper()
	return repoFile(t, "resources/dependency/training/train.lattice")
}

// trainedDependency trains a chunker on one thread and a parser into its
// model file, with the options of the parser, and returns the bytes of the
// model file.
func trainedDependency(t *testing.T, opts ...ParserOption) []byte {
	t.Helper()
	dir := t.TempDir()
	chunker := filepath.Join(dir, "chunker.bin")
	model := filepath.Join(dir, "model.bin")
	if err := TrainChunker(dependencyTraining(t), chunker, WithMaxThreads(1)); err != nil {
		t.Fatal(err)
	}
	if err := TrainParser(dependencyTraining(t), model, append([]ParserOption{WithChunker(chunker)}, opts...)...); err != nil {
		t.Fatal(err)
	}
	return readFile(t, model)
}

// readFile is the bytes of a file.
func readFile(t *testing.T, path string) []byte {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	return data
}

// A chunker and a parser trained into one model file, which the token
// filter japanese_dependency reads: every token gets a dependency.
func TestTrainDependencyModel(t *testing.T) {
	needsTraining(t)
	if !HasFeature("dependency") {
		t.Skip("the library has no feature dependency")
	}
	dir := t.TempDir()
	chunker := filepath.Join(dir, "chunker.bin")
	model := filepath.Join(dir, "model.bin")
	if err := TrainChunker(dependencyTraining(t), chunker, WithMaxThreads(1)); err != nil {
		t.Fatal(err)
	}
	if err := TrainParser(dependencyTraining(t), model, WithChunker(chunker)); err != nil {
		t.Fatal(err)
	}
	tokenizer := build(t, ipadicBuilder(t).AppendTokenFilter("japanese_dependency", map[string]string{"model": model}))
	tokens, err := tokenizer.Tokenize("彼は本を読んだ。")
	if err != nil {
		t.Fatal(err)
	}
	if len(tokens) == 0 {
		t.Fatal("no token")
	}
	for _, token := range tokens {
		if token.Dependency == nil {
			t.Errorf("%s has no dependency", token.Surface)
		}
	}
}

// The same options give the same bytes, and another seed other bytes.
func TestTrainDependencyModelBytes(t *testing.T) {
	needsTraining(t)
	first := trainedDependency(t, WithSeed(1))
	if !bytes.Equal(first, trainedDependency(t, WithSeed(1))) {
		t.Error("the same options gave other bytes")
	}
	if bytes.Equal(first, trainedDependency(t, WithSeed(7))) {
		t.Error("another seed gave the same bytes")
	}
}

// Each option reaches the training: alone (or with the options it needs),
// it gives a model file other than the one of the options it is added to.
func TestTrainDependencyOptionsReachTheTraining(t *testing.T) {
	needsTraining(t)
	template := filepath.Join(t.TempDir(), "template.txt")
	if err := os.WriteFile(template, []byte("U00:%x[-1,0]\nU01:%x[0,0]\nU02:%x[1,0]\nU10:%x[0,1]\nB\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	chunkerOf := func(opts ...ChunkerOption) []byte {
		t.Helper()
		chunker := filepath.Join(t.TempDir(), "chunker.bin")
		if err := TrainChunker(dependencyTraining(t), chunker, append([]ChunkerOption{WithMaxThreads(1)}, opts...)...); err != nil {
			t.Fatal(err)
		}
		return readFile(t, chunker)
	}
	defaults := chunkerOf()
	for name, option := range map[string]ChunkerOption{
		"WithDependencyDictionary": WithDependencyDictionary("unidic"),
		"WithTemplate":             WithTemplate(template),
		"WithColumns":              WithColumns("pos,surface,cform"),
		"WithRegularization":       WithRegularization(RegularizationL2),
		"WithLambda":               WithLambda(0.05),
		"WithMaxIter":              WithMaxIter(3),
		"WithEta":                  WithEta(0.05),
		"WithSentencesOnly":        WithSentencesOnly(),
	} {
		if bytes.Equal(defaults, chunkerOf(option)) {
			t.Errorf("the chunker trained with %s is the one of the defaults", name)
		}
	}

	parserOf := func(opts ...ParserOption) []byte {
		t.Helper()
		model := filepath.Join(t.TempDir(), "model.bin")
		if err := TrainParser(dependencyTraining(t), model, opts...); err != nil {
			t.Fatal(err)
		}
		return readFile(t, model)
	}
	pa := []ParserOption{WithAlgorithm(AlgorithmPA)}
	exact := []ParserOption{WithAlgorithm(AlgorithmPA), WithPairs(PairsExact), WithQuantization(QuantizationF32)}
	for _, c := range []struct {
		name   string
		base   []ParserOption
		option ParserOption
	}{
		{"WithFeatures", nil, WithFeatures("source,target,distance")},
		{"WithAlgorithm", nil, WithAlgorithm(AlgorithmPA)},
		{"WithBits", nil, WithBits(10)},
		{"WithSeed", nil, WithSeed(7)},
		{"WithQuantization", nil, WithQuantization(QuantizationI16)},
		{"WithMinCount", nil, WithMinCount(2)},
		{"WithChunker", nil, WithChunker(writeFile(t, "chunker.bin", defaults))},
		{"WithCost", pa, WithCost(0.0002)},
		{"WithIterations", pa, WithIterations(1)},
		{"WithAveraged", pa, WithAveraged()},
		{"WithPairs", pa, WithPairs(PairsExact)},
		{"WithMinSupport", exact, WithMinSupport(2)},
		{"WithPairThreshold", exact, WithPairThreshold(0.01)},
	} {
		if bytes.Equal(parserOf(c.base...), parserOf(append(append([]ParserOption{}, c.base...), c.option)...)) {
			t.Errorf("the parser trained with %s is the one without it", c.name)
		}
	}
}

// writeFile writes data to a new file of a temporary directory, and returns
// its path.
func writeFile(t *testing.T, name string, data []byte) string {
	t.Helper()
	path := filepath.Join(t.TempDir(), name)
	if err := os.WriteFile(path, data, 0o644); err != nil {
		t.Fatal(err)
	}
	return path
}

// An option out of its range fails the training with an invalid argument
// that names it, and writes no model.
func TestTrainDependencyOptionsOutOfRange(t *testing.T) {
	needsTraining(t)
	output := filepath.Join(t.TempDir(), "model.bin")
	invalid := func(what string, err error, message string) {
		t.Helper()
		var e *Error
		if !errors.As(err, &e) || e.Kind != KindInvalidArgument || e.Message != message {
			t.Errorf("%s = %v, want an invalid argument with %q", what, err, message)
		}
	}
	for _, c := range []struct {
		option  ChunkerOption
		message string
	}{
		{WithDependencyDictionary("jumandic"), "there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic, unidic-cwj, unidic-csj"},
		{WithColumns("surface,color"), "unknown column `color`: expected surface, pos, ctype, cform or base"},
		{WithRegularization(RegularizationElasticNet), "regularization must be 'l1' or 'l2', got 'elasticnet'"},
		{WithLambda(-0.5), "lambda must be a finite number >= 0, got -0.5"},
		{WithMaxIter(0), "max_iterations must be an integer between 1 and 18446744073709551615, got 0"},
		{WithMaxIter(-1), "the maximum number of iterations is negative"},
		{WithEta(-1), "eta must be a finite number >= 0, got -1"},
		{WithMaxThreads(-1), "the number of threads is negative"},
	} {
		invalid("TrainChunker", TrainChunker(dependencyTraining(t), output, c.option), c.message)
	}
	for _, c := range []struct {
		option  ParserOption
		message string
	}{
		{WithDependencyDictionary("jumandic"), "there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic, unidic-cwj, unidic-csj"},
		{WithAlgorithm("svm"), "algorithm must be 'dcd' or 'pa', got 'svm'"},
		{WithCost(0), "cost must be a finite number > 0, got 0"},
		{WithIterations(0), "iterations must be an integer between 1 and 4294967295, got 0"},
		{WithIterations(-1), "the number of passes is negative"},
		{WithPairs("sparse"), "pairs must be 'exact' or 'hashed', got 'sparse'"},
		{WithMinSupport(-1), "the support of a pair is negative"},
		{WithBits(31), "bits must be an integer from 1 to 30, got 31"},
		{WithMinCount(-1), "the count of a feature is negative"},
		{WithPairThreshold(-0.5), "pair_threshold must be a finite number >= 0, got -0.5"},
		{WithQuantization("f16"), "quantization must be 'f32', 'i16' or 'i8', got 'f16'"},
	} {
		invalid("TrainParser", TrainParser(dependencyTraining(t), output, c.option), c.message)
	}
	// 2^32, which an int holds where it has 64 bits.
	if big := uint64(math.MaxUint32) + 1; uint64(math.MaxInt) >= big {
		invalid("TrainParser with 2^32 bits", TrainParser(dependencyTraining(t), output, WithBits(int(big))),
			"the number of bits of the table is larger than 4294967295")
	}
	if _, err := os.Stat(output); !errors.Is(err, os.ErrNotExist) {
		t.Errorf("a training that failed wrote the model: %v", err)
	}
}

// A training that cannot start or end says why, with the kind of what
// failed.
func TestTrainDependencyFailures(t *testing.T) {
	needsTraining(t)
	dir := t.TempDir()
	var e *Error

	err := TrainChunker(dependencyTraining(t), "")
	if !errors.As(err, &e) || e.Kind != KindInvalidArgument || e.Message != "output is not set" {
		t.Errorf("TrainChunker without an output = %v", err)
	}

	missing := filepath.Join(dir, "missing.lattice")
	err = TrainChunker(missing, filepath.Join(dir, "chunker.bin"))
	if !errors.As(err, &e) || e.Kind != KindIO || !strings.HasPrefix(e.Message, "cannot open "+missing+": ") {
		t.Errorf("TrainChunker from a missing file = %v", err)
	}

	parserOnly := filepath.Join(dir, "parser.bin")
	if err := TrainParser(dependencyTraining(t), parserOnly); err != nil {
		t.Fatal(err)
	}
	err = TrainParser(dependencyTraining(t), filepath.Join(dir, "model.bin"), WithChunker(parserOnly))
	if !errors.As(err, &e) || e.Kind != KindInvalidArgument || e.Message != parserOnly+": the model has no chunker" {
		t.Errorf("TrainParser with the model file of a parser as the chunker = %v", err)
	}
}

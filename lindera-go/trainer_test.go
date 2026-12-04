package lindera

import (
	"errors"
	"os"
	"path/filepath"
	"reflect"
	"testing"
)

// Training a model, exporting the source files of a dictionary from it, and
// building the dictionary. The files are those of resources/training, and
// the text and the tokens of the dictionary that is trained are those of
// the C tests (lindera-c/tests/c/test_training.c).

// trainingFile is a file of the small training of the repository.
func trainingFile(t testing.TB, name string) string {
	t.Helper()
	return repoFile(t, "resources/training/"+name)
}

// needsTraining skips a test with a library that was built without the
// feature train.
func needsTraining(t testing.TB) {
	t.Helper()
	if !HasFeature("train") {
		t.Skip("the library has no feature train")
	}
}

// trainFiles are the six files of the small training, and a model to write.
func trainFiles(t testing.TB, model string) TrainFiles {
	t.Helper()
	return TrainFiles{
		Seed:       trainingFile(t, "seed.csv"),
		Corpus:     trainingFile(t, "corpus.txt"),
		CharDef:    trainingFile(t, "char.def"),
		UnkDef:     trainingFile(t, "unk.def"),
		FeatureDef: trainingFile(t, "feature.def"),
		RewriteDef: trainingFile(t, "rewrite.def"),
		Output:     model,
	}
}

// trained trains the small training on one thread, into a directory that
// the training makes, and returns the model.
func trained(t *testing.T, opts ...TrainOption) string {
	t.Helper()
	model := filepath.Join(t.TempDir(), "models", "model.dat")
	if err := Train(trainFiles(t, model), append([]TrainOption{WithMaxThreads(1)}, opts...)...); err != nil {
		t.Fatal(err)
	}
	return model
}

// The surfaces the dictionary trained from the small training gives for the
// text of its corpus.
var trainedSurfaces = []string{"これ", "は", "外国", "人", "参政", "権", "です", "。"}

func TestTrainExportBuild(t *testing.T) {
	needsTraining(t)
	model := trained(t)

	// The source files of a dictionary, with a metadata.json.
	source := filepath.Join(t.TempDir(), "source")
	if err := ExportModel(model, source, WithMetadataFile(trainingFile(t, "metadata.json"))); err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"lex.csv", "matrix.def", "unk.def", "char.def", "feature.def", "rewrite.def", "left-id.def", "right-id.def", "metadata.json"} {
		if _, err := os.Stat(filepath.Join(source, name)); err != nil {
			t.Errorf("the export did not write %s: %v", name, err)
		}
	}
	// And without one (an option that is nil is none).
	without := filepath.Join(t.TempDir(), "source-without-metadata")
	if err := ExportModel(model, without, nil); err != nil {
		t.Fatal(err)
	}
	if _, err := os.Stat(filepath.Join(without, "metadata.json")); !errors.Is(err, os.ErrNotExist) {
		t.Errorf("the export without a metadata wrote one: %v", err)
	}
	if _, err := os.Stat(filepath.Join(without, "lex.csv")); err != nil {
		t.Errorf("the export without a metadata did not write lex.csv: %v", err)
	}

	// The files build into a dictionary, which tokenizes the corpus.
	metadata, err := LoadMetadata(filepath.Join(source, "metadata.json"))
	if err != nil {
		t.Fatal(err)
	}
	output := filepath.Join(t.TempDir(), "dictionary")
	if err := BuildDictionary(source, output, metadata); err != nil {
		t.Fatal(err)
	}
	tokenizer := newTestTokenizer(t, loaded(t, output))
	tokens := tokenize(t, tokenizer, "これは外国人参政権です。")
	if got := surfaces(tokens); !reflect.DeepEqual(got, trainedSurfaces) {
		t.Fatalf("surfaces = %q, want %q", got, trainedSurfaces)
	}
	if got := tokens[2].Details[0]; got != "名詞" {
		t.Errorf("the part of speech of 外国 = %q, want 名詞", got)
	}
}

// Each option reaches the library: a value out of its range fails the
// training, with the range in the message, and a value in it trains.
func TestTrainOptions(t *testing.T) {
	needsTraining(t)
	model := filepath.Join(t.TempDir(), "model.dat")
	files := trainFiles(t, model)
	for _, c := range []struct {
		option  TrainOption
		message string
	}{
		{WithLambda(-0.5), "lambda must be a finite number >= 0, got -0.5"},
		{WithMaxIter(0), "max_iter must be an integer between 1 and 18446744073709551615, got 0"},
		{WithElasticNetL1Ratio(1.5), "elastic_net_l1_ratio must be a number between 0 and 1, got 1.5"},
		{WithEta(-1), "eta must be a finite number >= 0, got -1"},
		{WithRegularization("l3"), "regularization must be 'l1', 'l2' or 'elasticnet', got 'l3'"},
	} {
		err := Train(files, c.option)
		var e *Error
		if !errors.As(err, &e) || e.Kind != KindInvalidArgument || e.Message != c.message {
			t.Errorf("Train with an option out of its range = %v, want an invalid argument with %q", err, c.message)
		}
	}
	if _, err := os.Stat(model); !errors.Is(err, os.ErrNotExist) {
		t.Errorf("a training that failed wrote the model: %v", err)
	}

	// The options Go refuses before the library sees them.
	for what, option := range map[string]TrainOption{
		"WithMaxIter(-1)":    WithMaxIter(-1),
		"WithMaxThreads(-1)": WithMaxThreads(-1),
	} {
		if err := Train(files, option); !errors.Is(err, ErrInvalidArgument) {
			t.Errorf("Train with %s = %v, want an invalid argument", what, err)
		}
	}

	// Every value in its range trains, and an option that is nil is none.
	err := Train(files, WithLambda(0.25), WithMaxIter(7), WithMaxThreads(1), nil,
		WithRegularization(RegularizationElasticNet), WithElasticNetL1Ratio(1), WithEta(0))
	if err != nil {
		t.Fatalf("Train with every option: %v", err)
	}
	if info, err := os.Stat(model); err != nil || info.Size() == 0 {
		t.Errorf("the training with every option wrote no model: %v", err)
	}
}

// The other names of the regularization the library takes.
func TestTrainRegularizationNames(t *testing.T) {
	needsTraining(t)
	files := trainFiles(t, filepath.Join(t.TempDir(), "model.dat"))
	for _, name := range []Regularization{RegularizationL1, RegularizationL2, "Elastic_Net", "elastic-net"} {
		if err := Train(files, WithRegularization(name), WithMaxIter(1), WithMaxThreads(1)); err != nil {
			t.Errorf("Train with the regularization %q: %v", name, err)
		}
	}
}

func TestTrainFailures(t *testing.T) {
	needsTraining(t)
	output := t.TempDir()

	// No file is given.
	err := Train(TrainFiles{})
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindInvalidArgument || e.Message != "seed is not set" {
		t.Errorf("Train of no file = %v, want an invalid argument", err)
	}
	// Each file is needed.
	files := trainFiles(t, filepath.Join(output, "model.dat"))
	for _, c := range []struct {
		name  string
		empty func(*TrainFiles)
	}{
		{"corpus", func(f *TrainFiles) { f.Corpus = "" }},
		{"char_def", func(f *TrainFiles) { f.CharDef = "" }},
		{"unk_def", func(f *TrainFiles) { f.UnkDef = "" }},
		{"feature_def", func(f *TrainFiles) { f.FeatureDef = "" }},
		{"rewrite_def", func(f *TrainFiles) { f.RewriteDef = "" }},
		{"output", func(f *TrainFiles) { f.Output = "" }},
	} {
		without := files
		c.empty(&without)
		err := Train(without)
		if !errors.As(err, &e) || e.Kind != KindInvalidArgument || e.Message != c.name+" is not set" {
			t.Errorf("Train without %s = %v, want %q", c.name, err, c.name+" is not set")
		}
	}
	// A corpus that is not there.
	missing := files
	missing.Corpus = "/no/such/corpus.txt"
	err = Train(missing)
	if !errors.As(err, &e) || e.Kind != KindIO || e.Message != "corpus file does not exist: /no/such/corpus.txt" {
		t.Errorf("Train of a corpus that is not there = %v, want an error of the kind io", err)
	}

	// A model that is not there, and a file that is no model.
	err = ExportModel("/no/such/model.dat", filepath.Join(output, "not-exported"))
	if !errors.As(err, &e) || e.Kind != KindIO || e.Message != "Model file does not exist: /no/such/model.dat" {
		t.Errorf("ExportModel of a model that is not there = %v, want an error of the kind io", err)
	}
	if err := ExportModel(trainingFile(t, "seed.csv"), filepath.Join(output, "not-exported")); !errors.Is(err, ErrRuntime) {
		t.Errorf("ExportModel of a file that is no model = %v, want an error of the kind runtime", err)
	}
	// A metadata that is not there.
	if err := ExportModel(trained(t), filepath.Join(output, "no-metadata"), WithMetadataFile("/no/such/metadata.json")); !errors.Is(err, ErrIO) {
		t.Errorf("ExportModel with a metadata that is not there = %v, want an error of the kind io", err)
	}
}

// WithMaxThreads is an option of a training and of a batch.
var (
	_ TrainOption = WithMaxThreads(1)
	_ BatchOption = WithMaxThreads(1)
)

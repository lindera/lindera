# Training

The functions of the package `lindera` that train a dictionary from an annotated corpus, as `lindera dictionary train` and `lindera dictionary export` do. A training goes in three steps:

1. `Train` trains a model (a CRF) from a seed lexicon and a corpus, and writes it to a file.
2. `ExportModel` writes the source files of a dictionary from the model.
3. [`BuildDictionary`](./dictionary_management.md#building-a-dictionary) builds the dictionary from the source files.

How an error is returned is in [Lindera Go](../lindera-go.md#errors).

## The feature train

The training needs the feature `train` of the library, which is in the default build (see the [Feature Flags](../lindera-c/installation.md#feature-flags) of Lindera C) and in the archives of a release. A library that was built without it has the same functions: `Train`, `ExportModel`, `TrainChunker` and `TrainParser` fail with an error of the kind `KindRuntime`, and `lindera.HasFeature("train")` tells a program which library it has.

## Training a model

`Train(files TrainFiles, opts ...TrainOption) error` trains a model from the files and writes it to the output file. The call returns when the training is over.

`TrainFiles` is a struct of the paths of the six files a training reads and of the one it writes. Every one is needed:

| Field | What it is |
| --- | --- |
| `Seed` | The seed lexicon: the words the dictionary starts from, as CSV |
| `Corpus` | The training corpus: text annotated with its words and their features |
| `CharDef` | The character definition (`char.def`) |
| `UnkDef` | The unknown word definition (`unk.def`) |
| `FeatureDef` | The feature definition (`feature.def`): the templates of the features the model learns |
| `RewriteDef` | The rewrite rules (`rewrite.def`) |
| `Output` | The model file the training writes. Its directory is made if it is not there |

The other settings are options, and have defaults:

| Option | Default | What it is |
| --- | --- | --- |
| `WithLambda(lambda float64)` | 1.0 | The regularization coefficient: finite and 0 or more. 0 disables regularization for every type. With L2, MeCab's `-c C` is `1 / C`, so 1.0 is MeCab's `-c 1.0` |
| `WithMaxIter(n int)` | 100 | The maximum number of iterations: 1 or more. Training stops earlier once the objective converges (see `WithEta`) |
| `WithMaxThreads(n int)` | 0 | The maximum number of threads. 0 is as many as the machine has CPUs. It is the option of the batches of a tokenizer and of `TrainChunker` too |
| `WithRegularization(regularization Regularization)` | `RegularizationL2` | The regularization type: `RegularizationL1`, `RegularizationL2` or `RegularizationElasticNet` |
| `WithElasticNetL1Ratio(ratio float64)` | 0.5 | The L1 ratio of Elastic Net regularization: between 0 and 1. 0 uses only L2, 1 uses only L1. Used only with `RegularizationElasticNet` |
| `WithEta(eta float64)` | 5e-5 | The tolerance of the convergence test: finite and 0 or more. Training stops before the maximum number of iterations once the relative change of the objective stays below it for 3 iterations in a row. 0 disables the test |

A `Regularization` is the name the library takes (`"l1"`, `"l2"` or `"elasticnet"`), which `lindera dictionary train --regularization` takes too; the library also takes `elastic_net` and `elastic-net`, in any case.

| What fails | Kind of the error |
| --- | --- |
| A file of `TrainFiles` is empty (`seed is not set`), or an option is out of its range; the message has the range (`lambda must be a finite number >= 0, got -0.5`) | `KindInvalidArgument` |
| An input file does not exist (`corpus file does not exist: /path/to/corpus.txt`), or the model cannot be written | `KindIO` |
| The files cannot be loaded, or the training fails | `KindRuntime` |

The settings and the files are checked before the training starts, so a value out of its range or a file that is missing fails at once.

To train with the default settings of Lindera 6 (L1 with a coefficient of 0.01, and no convergence test), the options are `WithRegularization(lindera.RegularizationL1)`, `WithLambda(0.01)` and `WithEta(0)`.

The training writes its progress to the standard output of the process (`Training with 3 examples...`, `Model saved to /tmp/model.dat`) and a line for each iteration to its standard error, as the training functions of the other bindings do. The library writes them, not Go: they do not go through `os.Stdout`.

## Exporting the source files of a dictionary

`ExportModel(model, outputDir string, opts ...ExportOption) error` writes the source files of a dictionary from a model, into the directory `outputDir`: `lex.csv`, `matrix.def`, `unk.def`, `char.def`, `feature.def`, `rewrite.def`, `left-id.def` and `right-id.def`. `model` is the file `Train` wrote.

The option `WithMetadataFile(path string)` gives the path of a `metadata.json`. The function updates it with the values of the model (`default_word_cost`, and a section `model_info` that records what the model was trained with) and writes it with the other files, so that the directory builds into a dictionary as it is.

The call fails with an error of the kind `KindIO` when the model or the metadata does not exist (`Model file does not exist: /path/to/model.dat`), and of the kind `KindRuntime` when the file is no model or the files cannot be written. The library lists the files it wrote on the standard output.

## From a corpus to a tokenizer

The example below trains a model, exports the source files of a dictionary, builds the dictionary, and tokenizes a text with it. The repository has the files of a small training, for its tests:

```go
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
```

The training and the export write their progress first, in lines that vary with the machine. What the program prints is the tokens:

```text
これ    名詞,代名詞,一般,*,*,*,これ,コレ,コレ
は    助詞,係助詞,*,*,*,*,は,ハ,ワ
外国    名詞,一般,*,*,*,*,外国,ガイコク,ガイコク
人    名詞,接尾,一般,*,*,*,人,ジン,ジン
参政    名詞,サ変接続,*,*,*,*,参政,サンセイ,サンセイ
権    名詞,接尾,一般,*,*,*,権,ケン,ケン
です    助動詞,*,*,*,特殊・デス,基本形,です,デス,デス
。    記号,句点,*,*,*,*,。,。,。
EOS
```

The code is an example of the package (`ExampleTrain` in `lindera-go/example_test.go`), which `go test` runs from the directory `lindera-go` and whose output it compares.

## Training a dependency model

`TrainChunker` and `TrainParser` train the chunker and the parser of a [dependency model](../lindera-dependency/model_file.md), as `lindera dependency train-chunker` and `train-parser` do. They call the same steps as the command, through the [C API](../lindera-c/training.md#training-a-dependency-model), so the same training data and options give the same model file. The training data is a file in the lattice format, which [`lindera dependency convert`](../lindera-dependency/training_data.md) makes from a corpus. A training goes in two steps:

1. `TrainChunker(input, output string, opts ...ChunkerOption) error` trains a chunker and writes a model file with the chunker alone.
2. `TrainParser(input, output string, opts ...ParserOption) error` trains a parser and, with `WithChunker`, adds it to the model file of the chunker; without it, the model file has the parser alone.

The token filter `japanese_dependency` needs both. The calls return when the training is over.

The options of the training of a chunker:

| Option | Default | What it is |
| --- | --- | --- |
| `WithDependencyDictionary(name string)` | `"ipadic"` | `"ipadic"`, `"unidic"`, `"unidic-cwj"` or `"unidic-csj"`, in lower case: the dictionary the model is for, whose schema and defaults the training takes. An option of `TrainParser` too |
| `WithTemplate(path string)` | The one of the dictionary | A file with the template of the features, in the format of CRF++ |
| `WithColumns(columns string)` | Those of the dictionary | The columns the template reads, as `"surface,pos,cform"` |
| `WithRegularization(regularization Regularization)` | `RegularizationL1` | `RegularizationL1` or `RegularizationL2` |
| `WithLambda(lambda float64)` | 0.5, and 0.25 with the three UniDic dictionaries | The regularization coefficient: finite and 0 or more |
| `WithMaxIter(n int)` | 1000 | The largest number of iterations: 1 or more |
| `WithEta(eta float64)` | 5e-5 | The tolerance of the convergence test: finite and 0 or more. 0 turns the test off |
| `WithMaxThreads(n int)` | 0 | The number of threads. 0 is as many as the machine has CPUs. The model does not depend on it |
| `WithSentencesOnly()` | Off | Train on the sentences alone, without the texts made from them |

`WithRegularization`, `WithLambda`, `WithMaxIter`, `WithEta` and `WithMaxThreads` are the options of `Train` too, with the defaults of each training.

The options of the training of a parser:

| Option | Default | What it is |
| --- | --- | --- |
| `WithChunker(path string)` | None | The model file of a chunker for the same dictionary, which the model file written starts from |
| `WithFeatures(groups string)` | Every group but `agree` | The groups of features, separated by commas: `distance`, `source`, `target`, `left`, `right`, `children`, `gap`, `after` and `agree` |
| `WithAlgorithm(algorithm Algorithm)` | `AlgorithmDCD` | `AlgorithmDCD` (dual coordinate descent, as CaboCha trains) or `AlgorithmPA` (passive-aggressive, as J.DepP trains) |
| `WithCost(cost float64)` | 0.0015 for `AlgorithmDCD`, 0.001 for `AlgorithmPA` | The most one training decision adds to the weights: finite and above 0 |
| `WithIterations(n int)` | 10 | For `AlgorithmPA`: the passes over the training decisions, 1 or more |
| `WithAveraged()` | Off | For `AlgorithmPA`: average the weights after every decision |
| `WithPairs(pairs Pairs)` | `PairsHashed` | `PairsHashed` (a table of a fixed size the pairs share) or `PairsExact` (a weight for every pair) |
| `WithMinSupport(n int)` | 1 | For `PairsExact`: the training decisions a pair has to be in to get a weight |
| `WithBits(bits int)` | 22 | For `PairsHashed`: the table has 2^bits weights, 1 to 30 |
| `WithMinCount(n int)` | 1 | The training decisions a feature has to be in to be used |
| `WithPairThreshold(threshold float64)` | 0 | For `PairsExact`: a pair whose weight is closer to 0 is left out; finite and 0 or more |
| `WithQuantization(quantization Quantization)` | `QuantizationI8` | The weights in the file: `QuantizationF32` as they are, `QuantizationI16` or `QuantizationI8` as whole numbers times a scale |
| `WithSeed(seed uint64)` | 1 | For `AlgorithmDCD`: the seed of the order of the decisions |

Each option means what the option of the same name of the command means: see [Chunking](../lindera-dependency/chunking.md#training-a-model) and [Parsing](../lindera-dependency/parsing.md#training-a-model). An `Algorithm`, a `Pairs` and a `Quantization` are the names the command takes (`"dcd"`, `"hashed"`, `"i8"` and so on).

| What fails | Kind of the error |
| --- | --- |
| A path is empty (`output is not set`), an option is out of its range (`bits must be an integer from 1 to 30, got 31`), the template cannot be parsed, or the model file of the chunker is for another dictionary or has no chunker | `KindInvalidArgument` |
| A file cannot be opened, read or written (`cannot open /path/to/train.lattice: No such file or directory (os error 2)`) | `KindIO` |
| The training data cannot be trained on, or the library was built without the feature `train` | `KindRuntime` |

The library writes the summary the command prints to the standard error of the process, and for the training of a chunker a line for each iteration of its optimizer too.

The program below trains the chunker and the parser into one model file, and tokenizes a text with the token filter `japanese_dependency` and the model:

```go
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
```

On the training data of the tests of the bindings, `resources/dependency/training/train.lattice`, it prints the bunsetsu of each token, its head (`-` for the last bunsetsu) and its role:

```text
彼	0	2	head
は	0	2	function
本	1	2	head
を	1	2	function
読ん	2	-	head
だ	2	-	function
。	2	-	other
```

The code is an example of the package (`ExampleTrainParser` in `lindera-go/example_test.go`), which `go test` runs from the directory `lindera-go` and whose output it compares.

Making training data from a corpus (`convert`), measuring a model (`evaluate`), the folds of a cross-validation (`split`), the training instances of the parser (`instances`) and the conversion of a model of CaboCha (`convert-cabocha`) are in the [command line tool](../lindera-dependency/command_line.md) only.

# Training

The classes of the package `dev.lindera` that train a dictionary from an annotated corpus, as `lindera dictionary train` and `lindera dictionary export` do. A training goes in three steps:

1. `Trainer.train` trains a model (a CRF) from a seed lexicon and a corpus, and writes it to a file.
2. `Trainer.exportModel` writes the source files of a dictionary from the model.
3. [`DictionaryBuilder.build`](./dictionary_management.md#building-a-dictionary) builds the dictionary from the source files.

How an error is thrown is in [Lindera Java](../lindera-java.md#errors).

## The feature train

The training needs the feature `train` of the native library, which the library of the jar has. A library that was built without it has the same methods: `train`, `exportModel`, `trainChunker` and `trainParser` throw a `LinderaException` of the kind `RUNTIME`, and `Lindera.hasFeature("train")` tells a program which library it has.

## Training a model

`Trainer.train(TrainFiles files)` and `Trainer.train(TrainFiles files, TrainOptions options)` train a model from the files and write it to the output file. The call returns when the training is over.

`TrainFiles` is a record of the paths of the six files a training reads and of the one it writes:

| Component | What it is |
| --- | --- |
| `seed` | The seed lexicon: the words the dictionary starts from, as CSV |
| `corpus` | The training corpus: text annotated with its words and their features |
| `charDef` | The character definition (`char.def`) |
| `unkDef` | The unknown word definition (`unk.def`) |
| `featureDef` | The feature definition (`feature.def`): the templates of the features the model learns |
| `rewriteDef` | The rewrite rules (`rewrite.def`) |
| `output` | The model file the training writes |

The other settings are made with `TrainOptions.builder()`, and have defaults:

| Setter | Default | What it is |
| --- | --- | --- |
| `lambda(double)` | 1.0 | The regularization coefficient: finite and 0 or more. 0 disables regularization for every type |
| `maxIterations(long)` | 100 | The maximum number of iterations: 1 or more. Training stops earlier once the objective converges (see `eta`) |
| `maxThreads(int)` | 0 | The maximum number of threads. 0 is as many as the machine has CPUs |
| `regularization(Regularization)` | `L2` | The regularization type: `Regularization.L1`, `L2` or `ELASTIC_NET` |
| `elasticNetL1Ratio(double)` | 0.5 | The L1 ratio of Elastic Net regularization: between 0 and 1. Used only with `ELASTIC_NET` |
| `eta(double)` | 5e-5 | The tolerance of the convergence test: finite and 0 or more. 0 disables the test |

| What fails | What is thrown |
| --- | --- |
| A negative `maxIterations` or `maxThreads` | `IllegalArgumentException`, from the builder |
| A file of `TrainFiles` is an empty path (`seed is not set`), or an option is out of its range; the message has the range (`lambda must be a finite number >= 0, got -0.5`) | `LinderaException` of the kind `INVALID_ARGUMENT` |
| An input file does not exist (`corpus file does not exist: /path/to/corpus.txt`), or the model cannot be written | `LinderaException` of the kind `IO` |
| The files cannot be loaded, or the training fails | `LinderaException` of the kind `RUNTIME` |

The settings and the files are checked before the training starts, so a value out of its range or a file that is missing fails at once.

The training writes its progress to the standard output of the process and a line for each iteration to its standard error, as the training functions of the other bindings do. The native library writes them, not Java: they do not go through `System.out`.

## Exporting the source files of a dictionary

`Trainer.exportModel(Path model, Path outputDir)` and `Trainer.exportModel(Path model, Path outputDir, ExportOptions options)` write the source files of a dictionary from a model into the directory `outputDir`: `lex.csv`, `matrix.def`, `unk.def`, `char.def`, `feature.def`, `rewrite.def`, `left-id.def` and `right-id.def`.

`ExportOptions.builder().metadataFile(Path)` is the path of a `metadata.json`, which the method updates with the values of the model and writes with the other files, so that the directory builds into a dictionary as it is.

The call throws a `LinderaException` of the kind `IO` when the model or the metadata does not exist (`Model file does not exist: /path/to/model.dat`), and of the kind `RUNTIME` when the file is no model or the files cannot be written.

## From a corpus to a tokenizer

The example below trains a model, exports the source files of a dictionary, builds the dictionary, and tokenizes a text with it. `training` is `resources/training` of the repository, the files of a small training, which the tests use:

```java
// The training writes its progress to the standard output and to the standard error.
Path model = output.resolve("model.dat");
Trainer.train(
    new TrainFiles(
        training.resolve("seed.csv"),
        training.resolve("corpus.txt"),
        training.resolve("char.def"),
        training.resolve("unk.def"),
        training.resolve("feature.def"),
        training.resolve("rewrite.def"),
        model),
    TrainOptions.builder().maxThreads(1).build());

// The source files of a dictionary, with the metadata.json, which the export updates with the
// values of the model.
Path source = output.resolve("source");
Trainer.exportModel(
    model,
    source,
    ExportOptions.builder().metadataFile(training.resolve("metadata.json")).build());

Path dictionary = output.resolve("dictionary");
try (Metadata metadata = Metadata.load(source.resolve("metadata.json"))) {
  DictionaryBuilder.build(source, dictionary, metadata);
}

try (TokenizerBuilder builder = new TokenizerBuilder().setDictionary(dictionary.toString());
    Tokenizer tokenizer = builder.build()) {
  for (Token token : tokenizer.tokenize("これは外国人参政権です。")) {
    System.out.println(token.surface() + "\t" + String.join(",", token.details()));
  }
  System.out.println("EOS");
}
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

## Training a dependency model

`Trainer.trainChunker` and `Trainer.trainParser` train the chunker and the parser of a [dependency model](../lindera-dependency/model_file.md), as `lindera dependency train-chunker` and `train-parser` do. They call the same steps as the command, through `lindera-binding`, so the same training data and settings give the same model file. The training data is a file in the lattice format, which [`lindera dependency convert`](../lindera-dependency/training_data.md) makes from a corpus. A training goes in two steps:

1. `Trainer.trainChunker(Path input, Path output, ChunkerTrainOptions options)` trains a chunker and writes a model file with the chunker alone.
2. `Trainer.trainParser(Path input, Path output, ParserTrainOptions options)` trains a parser and, with `chunker`, adds it to the model file of the chunker; without it, the model file has the parser alone.

The token filter `japanese_dependency` needs both. The calls return when the training is over. Each method has an overload without the settings, which takes the defaults of the command; the settings are made with `ChunkerTrainOptions.builder()` and `ParserTrainOptions.builder()`, and what is not set is the default.

The settings of `ChunkerTrainOptions.Builder`:

| Method | Default | What it is |
| --- | --- | --- |
| `dictionary(String)` | `ipadic` | `ipadic`, `unidic`, `unidic-cwj` or `unidic-csj`, in lower case: the dictionary the model is for, whose schema and defaults the training takes |
| `template(Path)` | The one of the dictionary | A file with the template of the features, in the format of CRF++ |
| `columns(String)` | Those of the dictionary | The columns the template reads, as `surface,pos,cform` |
| `regularization(Regularization)` | `Regularization.L1` | `Regularization.L1` or `Regularization.L2` |
| `lambda(double)` | 0.5, and 0.25 with the three UniDic dictionaries | The regularization coefficient: finite and 0 or more |
| `maxIterations(long)` | 1000 | The largest number of iterations: 1 or more |
| `eta(double)` | 0.00005 | The tolerance of the convergence test: finite and 0 or more. 0 turns the test off |
| `maxThreads(int)` | 0 | The number of threads. 0 is as many as the system has processors. The model does not depend on it |
| `sentencesOnly(boolean)` | `false` | Train on the sentences alone, without the texts made from them |

The settings of `ParserTrainOptions.Builder`:

| Method | Default | What it is |
| --- | --- | --- |
| `chunker(Path)` | None | The model file of a chunker for the same dictionary, which the model file written starts from |
| `dictionary(String)` | `ipadic` | The dictionary the model is for, as for the chunker |
| `features(String)` | Every group but `agree` | The groups of features, separated by commas: `distance`, `source`, `target`, `left`, `right`, `children`, `gap`, `after` and `agree` |
| `algorithm(ParserAlgorithm)` | `DUAL_COORDINATE_DESCENT` | `DUAL_COORDINATE_DESCENT` (as CaboCha trains) or `PASSIVE_AGGRESSIVE` (as J.DepP trains) |
| `cost(double)` | 0.0015 for `DUAL_COORDINATE_DESCENT`, 0.001 for `PASSIVE_AGGRESSIVE` | The most one training decision adds to the weights: finite and above 0 |
| `iterations(int)` | 10 | For `PASSIVE_AGGRESSIVE`: the passes over the training decisions, 1 or more |
| `averaged(boolean)` | `false` | For `PASSIVE_AGGRESSIVE`: average the weights after every decision |
| `pairs(ParserPairs)` | `HASHED` | `HASHED` (a table of a fixed size the pairs share) or `EXACT` (a weight for every pair) |
| `minSupport(int)` | 1 | For `EXACT`: the training decisions a pair has to be in to get a weight |
| `bits(int)` | 22 | For `HASHED`: the table has 2^bits weights, 1 to 30 |
| `minCount(int)` | 1 | The training decisions a feature has to be in to be used |
| `pairThreshold(double)` | 0 | For `EXACT`: a pair whose weight is closer to 0 is left out; finite and 0 or more |
| `quantization(ParserQuantization)` | `I8` | The weights in the file: `F32` as they are, `I16` or `I8` as whole numbers times a scale |
| `seed(long)` | 1 | For `DUAL_COORDINATE_DESCENT`: the seed of the order of the decisions |

Each setting means what the option of the same name of the command means: see [Chunking](../lindera-dependency/chunking.md#training-a-model) and [Parsing](../lindera-dependency/parsing.md#training-a-model).

| What fails | Exception |
| --- | --- |
| A path or a setting is null | `NullPointerException` |
| A negative count, number of threads or seed, when it is set on the builder | `IllegalArgumentException` |
| A setting is out of its range (`bits must be an integer from 1 to 30, got 31`), the template cannot be parsed, or the model file of the chunker is for another dictionary or has no chunker | `LinderaException` of the kind `INVALID_ARGUMENT` |
| A file cannot be opened, read or written (`cannot open /path/to/train.lattice: No such file or directory (os error 2)`) | `LinderaException` of the kind `IO` |
| The training data cannot be trained on, or the library was built without the feature `train` | `LinderaException` of the kind `RUNTIME` |

The library writes the summary the command prints to the standard error, and for the training of a chunker a line for each iteration of its optimizer too.

The example below trains the chunker and the parser into one model file, and tokenizes a text with the token filter `japanese_dependency` and the model. `training` is the training data of the tests of the bindings, `resources/dependency/training/train.lattice`, `output` a directory, and `json` a function that writes a string as JSON:

```java
// The training of the chunker writes a model file with the chunker alone, and the training
// of the parser adds the parser to it. The trainings write their summaries to the standard
// error.
Path chunker = output.resolve("chunker.bin");
Trainer.trainChunker(training, chunker, ChunkerTrainOptions.builder().maxThreads(1).build());
Path model = output.resolve("model.bin");
Trainer.trainParser(training, model, ParserTrainOptions.builder().chunker(chunker).build());

try (TokenizerBuilder builder =
        new TokenizerBuilder()
            .setDictionary("embedded://ipadic")
            .appendTokenFilter("japanese_dependency", "{\"model\": " + json(model.toString()) + "}");
    Tokenizer tokenizer = builder.build()) {
  // Each token: its surface, the number of its bunsetsu, the number of the bunsetsu that one
  // depends on (- for the last), and its role.
  for (Token token : tokenizer.tokenize("彼は本を読んだ。")) {
    Dependency dependency = token.dependency().orElseThrow();
    OptionalInt head = dependency.head();
    System.out.println(
        String.join(
            "\t",
            token.surface(),
            Integer.toString(dependency.bunsetsu()),
            head.isPresent() ? Integer.toString(head.getAsInt()) : "-",
            dependency.role().toString()));
  }
}
```

It prints the bunsetsu of each token, its head (`-` for the last bunsetsu) and its role:

```text
彼	0	2	HEAD
は	0	2	FUNCTION
本	1	2	HEAD
を	1	2	FUNCTION
読ん	2	-	HEAD
だ	2	-	FUNCTION
。	2	-	OTHER
```

A test of the binding runs the same steps and checks these lines (`fromTrainingDataToTheDependenciesOfAText` in `lindera-java/src/test/java/dev/lindera/DependencyTrainerTest.java`).

Making training data from a corpus (`convert`), measuring a model (`evaluate`), the folds of a cross-validation (`split`), the training instances of the parser (`instances`) and the conversion of a model of CaboCha (`convert-cabocha`) are in the [command line tool](../lindera-dependency/command_line.md) only.

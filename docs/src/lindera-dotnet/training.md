# Training

The types of the package `Lindera` that train a dictionary from an annotated corpus, as `lindera dictionary train` and `lindera dictionary export` do. A training goes in three steps:

1. `Trainer.Train` trains a model (a CRF) from a seed lexicon and a corpus, and writes it to a file.
2. `Trainer.ExportModel` writes the source files of a dictionary from the model.
3. [`DictionaryBuilder.Build`](./dictionary_management.md#building-a-dictionary) builds the dictionary from the source files.

How an error is thrown is in [Lindera .NET](../lindera-dotnet.md#errors).

## The feature train

The training needs the feature `train` of the library, which is in the default build (see the [Feature Flags](../lindera-c/installation.md#feature-flags) of Lindera C) and in the archives of a release. A library that was built without it has the same functions: `Train`, `ExportModel`, `TrainChunker` and `TrainParser` throw `LinderaException` of the kind `Runtime`, and `LinderaLibrary.HasFeature("train")` tells a program which library it has.

## Training a model

`Trainer.Train(TrainFiles files, TrainOptions? options = null)` trains a model from the files and writes it to the output file. The call returns when the training is over.

`TrainFiles` has the paths of the six files a training reads and of the one it writes, as `required` properties. Every one is needed:

| Property | What it is |
| --- | --- |
| `Seed` | The seed lexicon: the words the dictionary starts from, as CSV |
| `Corpus` | The training corpus: text annotated with its words and their features |
| `CharDef` | The character definition (`char.def`) |
| `UnkDef` | The unknown word definition (`unk.def`) |
| `FeatureDef` | The feature definition (`feature.def`): the templates of the features the model learns |
| `RewriteDef` | The rewrite rules (`rewrite.def`) |
| `Output` | The model file the training writes. Its directory is made if it is not there |

The other settings are the properties of `TrainOptions`, and have defaults:

| Property | Default | What it is |
| --- | --- | --- |
| `Lambda` | 1.0 | The regularization coefficient: finite and 0 or more. 0 disables regularization for every type. With L2, MeCab's `-c C` is `1 / C`, so 1.0 is MeCab's `-c 1.0` |
| `MaxIterations` | 100 | The maximum number of iterations: 1 or more. Training stops earlier once the objective converges (see `Eta`) |
| `MaxThreads` | 0 | The maximum number of threads. 0 is as many as the machine has CPUs |
| `Regularization` | `Regularization.L2` | The regularization type: `Regularization.L1`, `Regularization.L2` or `Regularization.ElasticNet` |
| `ElasticNetL1Ratio` | 0.5 | The L1 ratio of Elastic Net regularization: between 0 and 1. 0 uses only L2, 1 uses only L1. Used only with `Regularization.ElasticNet` |
| `Eta` | 5e-5 | The tolerance of the convergence test: finite and 0 or more. Training stops before the maximum number of iterations once the relative change of the objective stays below it for 3 iterations in a row. 0 disables the test |

A property that is not set (null, and 0 for `MaxThreads`) leaves the default of the library. The package gives a `Regularization` to the library by the name the library takes (`l1`, `l2` or `elasticnet`), which `lindera dictionary train --regularization` takes too.

| What fails | What is thrown |
| --- | --- |
| A negative `MaxIterations` or `MaxThreads`, or a `Regularization` that is no value of the enumeration | `ArgumentOutOfRangeException`, before the library is called |
| A file of `TrainFiles` is null or empty (`seed is not set`), or an option is out of its range; the message has the range (`lambda must be a finite number >= 0, got -0.5`) | `LinderaException` of the kind `InvalidArgument` |
| An input file does not exist (`corpus file does not exist: /path/to/corpus.txt`), or the model cannot be written | `LinderaException` of the kind `IO` |
| The files cannot be loaded, or the training fails | `LinderaException` of the kind `Runtime` |

The settings and the files are checked before the training starts, so a value out of its range or a file that is missing fails at once.

To train with the default settings of Lindera 6 (L1 with a coefficient of 0.01, and no convergence test), the options are `Regularization = Regularization.L1`, `Lambda = 0.01` and `Eta = 0`.

The training writes its progress to the standard output of the process (`Training with 3 examples...`, `Model saved to /tmp/model.dat`) and a line for each iteration to its standard error, as the training functions of the other bindings do. The library writes them, not .NET: they do not go through `Console.Out`.

## Exporting the source files of a dictionary

`Trainer.ExportModel(string model, string outputDir, ExportOptions? options = null)` writes the source files of a dictionary from a model, into the directory `outputDir`: `lex.csv`, `matrix.def`, `unk.def`, `char.def`, `feature.def`, `rewrite.def`, `left-id.def` and `right-id.def`. `model` is the file `Train` wrote.

`ExportOptions.MetadataFile` is the path of a `metadata.json`. The method updates it with the values of the model (`default_word_cost`, and a section `model_info` that records what the model was trained with) and writes it with the other files, so that the directory builds into a dictionary as it is.

The call throws `LinderaException` of the kind `IO` when the model or the metadata does not exist (`Model file does not exist: /path/to/model.dat`), and of the kind `Runtime` when the file is no model or the files cannot be written. The library lists the files it wrote on the standard output.

## From a corpus to a tokenizer

The example below trains a model, exports the source files of a dictionary, builds the dictionary, and tokenizes a text with it. The repository has the files of a small training, for its tests, in `resources/training`:

```csharp
// The training writes its progress to the standard output and
// to the standard error of the process.
string model = Path.Combine(output, "model.dat");
Trainer.Train(new TrainFiles
{
    Seed = Path.Combine(training, "seed.csv"),
    Corpus = Path.Combine(training, "corpus.txt"),
    CharDef = Path.Combine(training, "char.def"),
    UnkDef = Path.Combine(training, "unk.def"),
    FeatureDef = Path.Combine(training, "feature.def"),
    RewriteDef = Path.Combine(training, "rewrite.def"),
    Output = model,
}, new TrainOptions { MaxThreads = 1 });

// The source files of a dictionary, with the metadata.json,
// which the export updates with the values of the model.
string source = Path.Combine(output, "source");
Trainer.ExportModel(model, source, new ExportOptions { MetadataFile = Path.Combine(training, "metadata.json") });

string dictionary = Path.Combine(output, "dictionary");
using (Metadata metadata = Metadata.Load(Path.Combine(source, "metadata.json")))
{
    DictionaryBuilder.Build(source, dictionary, metadata);
}

using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary(dictionary);
using Tokenizer tokenizer = builder.Build();
foreach (Token token in tokenizer.Tokenize("これは外国人参政権です。"))
{
    Console.WriteLine($"{token.Surface}\t{string.Join(',', token.Details)}");
}
Console.WriteLine("EOS");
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

`Trainer.TrainChunker` and `Trainer.TrainParser` train the chunker and the parser of a [dependency model](../lindera-dependency/model_file.md), as `lindera dependency train-chunker` and `train-parser` do. They call the same steps as the command, through the [C API](../lindera-c/training.md#training-a-dependency-model), so the same training data and settings give the same model file. The training data is a file in the lattice format, which [`lindera dependency convert`](../lindera-dependency/training_data.md) makes from a corpus. A training goes in two steps:

1. `Trainer.TrainChunker(string input, string output, ChunkerTrainOptions? options = null)` trains a chunker and writes a model file with the chunker alone.
2. `Trainer.TrainParser(string input, string output, ParserTrainOptions? options = null)` trains a parser and, with `Chunker`, adds it to the model file of the chunker; without it, the model file has the parser alone.

The token filter `japanese_dependency` needs both. The calls return when the training is over. A property of the options that is not set leaves the default of the command.

`ChunkerTrainOptions`:

| Property | Default | What it is |
| --- | --- | --- |
| `Dictionary` | `ipadic` | `ipadic`, `unidic`, `unidic-cwj` or `unidic-csj`, in lower case: the dictionary the model is for, whose schema and defaults the training takes |
| `Template` | The one of the dictionary | A file with the template of the features, in the format of CRF++ |
| `Columns` | Those of the dictionary | The columns the template reads, as `surface,pos,cform` |
| `Regularization` | `Regularization.L1` | `Regularization.L1` or `Regularization.L2` |
| `Lambda` | 0.5, and 0.25 with the three UniDic dictionaries | The regularization coefficient: finite and 0 or more |
| `MaxIterations` | 1000 | The largest number of iterations: 1 or more |
| `Eta` | 5e-5 | The tolerance of the convergence test: finite and 0 or more. 0 turns the test off |
| `MaxThreads` | 0 | The number of threads. 0 is as many as the machine has CPUs. The model does not depend on it |
| `SentencesOnly` | `false` | Train on the sentences alone, without the texts made from them |

`ParserTrainOptions`:

| Property | Default | What it is |
| --- | --- | --- |
| `Chunker` | None | The model file of a chunker for the same dictionary, which the model file written starts from |
| `Dictionary` | `ipadic` | The dictionary the model is for, as for the chunker |
| `Features` | Every group but `agree` | The groups of features, separated by commas: `distance`, `source`, `target`, `left`, `right`, `children`, `gap`, `after` and `agree` |
| `Algorithm` | `ParserAlgorithm.DualCoordinateDescent` | `ParserAlgorithm.DualCoordinateDescent` (as CaboCha trains) or `ParserAlgorithm.PassiveAggressive` (as J.DepP trains) |
| `Cost` | 0.0015 for `DualCoordinateDescent`, 0.001 for `PassiveAggressive` | The most one training decision adds to the weights: finite and above 0 |
| `Iterations` | 10 | For `PassiveAggressive`: the passes over the training decisions, 1 or more |
| `Averaged` | `false` | For `PassiveAggressive`: average the weights after every decision |
| `Pairs` | `ParserPairs.Hashed` | `ParserPairs.Hashed` (a table of a fixed size the pairs share) or `ParserPairs.Exact` (a weight for every pair) |
| `MinSupport` | 1 | For `Exact`: the training decisions a pair has to be in to get a weight |
| `Bits` | 22 | For `Hashed`: the table has 2^bits weights, 1 to 30 |
| `MinCount` | 1 | The training decisions a feature has to be in to be used |
| `PairThreshold` | 0 | For `Exact`: a pair whose weight is closer to 0 is left out; finite and 0 or more |
| `Quantization` | `ParserQuantization.I8` | The weights in the file: `F32` as they are, `I16` or `I8` as whole numbers times a scale |
| `Seed` | 1 | For `DualCoordinateDescent`: the seed of the order of the decisions |

Each setting means what the option of the same name of the command means: see [Chunking](../lindera-dependency/chunking.md#training-a-model) and [Parsing](../lindera-dependency/parsing.md#training-a-model).

| What fails | Exception |
| --- | --- |
| `input` or `output` is null | `ArgumentNullException` |
| A negative count or number of threads, or a value that is no value of its enumeration | `ArgumentOutOfRangeException` |
| A path is empty (`output is not set`), a setting is out of its range (`bits must be an integer from 1 to 30, got 31`), the template cannot be parsed, or the model file of the chunker is for another dictionary or has no chunker | `LinderaException` of the kind `InvalidArgument` |
| A file cannot be opened, read or written (`cannot open /path/to/train.lattice: No such file or directory (os error 2)`) | `LinderaException` of the kind `IO` |
| The training data cannot be trained on, or the library was built without the feature `train` | `LinderaException` of the kind `Runtime` |

The library writes the summary the command prints to the standard error of the process, and for the training of a chunker a line for each iteration of its optimizer too.

The example below trains the chunker and the parser into one model file, and tokenizes a text with the token filter `japanese_dependency` and the model. `training` is the training data of the tests of the bindings, `resources/dependency/training/train.lattice`, and `output` a directory:

```csharp
// The training of the chunker writes a model file with the
// chunker alone, and the training of the parser adds the
// parser to it. The trainings write their summaries to the
// standard error of the process.
string chunker = Path.Combine(output, "chunker.bin");
Trainer.TrainChunker(training, chunker, new ChunkerTrainOptions { MaxThreads = 1 });
string model = Path.Combine(output, "model.bin");
Trainer.TrainParser(training, model, new ParserTrainOptions { Chunker = chunker });

using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    .AppendTokenFilter("japanese_dependency", $$"""{"model": {{System.Text.Json.JsonSerializer.Serialize(model)}}}""");
using Tokenizer tokenizer = builder.Build();
// Each token: its surface, the number of its bunsetsu, the
// number of the bunsetsu that one depends on (- for the
// last), and its role.
foreach (Token token in tokenizer.Tokenize("彼は本を読んだ。"))
{
    Dependency dependency = token.Dependency!.Value;
    Console.WriteLine($"{token.Surface}\t{dependency.Bunsetsu}\t{(dependency.Head is int head ? $"{head}" : "-")}\t{LinderaNames.Of(dependency.Role)}");
}
```

It prints the bunsetsu of each token, its head (`-` for the last bunsetsu) and its role:

```text
彼	0	2	head
は	0	2	function
本	1	2	head
を	1	2	function
読ん	2	-	head
だ	2	-	function
。	2	-	other
```

The tests of the binding run this code and compare what it prints (`From_training_data_to_the_dependencies_of_a_text` in `lindera-dotnet/tests/Lindera.Tests/DocsExamplesTests.cs`).

Making training data from a corpus (`convert`), measuring a model (`evaluate`), the folds of a cross-validation (`split`), the training instances of the parser (`instances`) and the conversion of a model of CaboCha (`convert-cabocha`) are in the [command line tool](../lindera-dependency/command_line.md) only.

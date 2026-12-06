# Training

The classes of the package `dev.lindera` that train a dictionary from an annotated corpus, as `lindera dictionary train` and `lindera dictionary export` do. A training goes in three steps:

1. `Trainer.train` trains a model (a CRF) from a seed lexicon and a corpus, and writes it to a file.
2. `Trainer.exportModel` writes the source files of a dictionary from the model.
3. [`DictionaryBuilder.build`](./dictionary_management.md#building-a-dictionary) builds the dictionary from the source files.

How an error is thrown is in [Lindera Java](../lindera-java.md#errors).

## The feature train

The training needs the feature `train` of the native library, which the library of the jar has. A library that was built without it has the same methods: `train` and `exportModel` throw a `LinderaException` of the kind `RUNTIME`, and `Lindera.hasFeature("train")` tells a program which library it has.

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

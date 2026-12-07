# Training

Lindera Ruby supports training custom CRF-based morphological analysis models from annotated corpora. This functionality requires the `train` feature.

## Prerequisites

Build lindera-ruby with the `train` feature enabled:

```bash
LINDERA_FEATURES="embed-ipadic,train" bundle exec rake compile
```

## Training a Model

Use `Lindera.train` to train a CRF model from a seed lexicon and annotated corpus:

```ruby
require 'lindera'

Lindera.train(
  'resources/training/seed.csv',
  'resources/training/corpus.txt',
  'resources/training/char.def',
  'resources/training/unk.def',
  'resources/training/feature.def',
  'resources/training/rewrite.def',
  '/tmp/model.dat',
  1.0,   # lambda (regularization coefficient)
  100,   # max_iter
  nil    # max_threads (nil = auto-detect CPU cores)
)
```

### Training Parameters

The first seven parameters are required positional arguments. `lambda`, `max_iter` and `max_threads` are optional positional arguments after them, and the regularization type, the Elastic Net ratio and `eta` are keyword arguments; `nil`, or leaving an argument out, selects its default:

| Position | Name | Type | Description |
| --- | --- | --- | --- |
| 1 | seed | `String` | Path to the seed lexicon file (CSV format) |
| 2 | corpus | `String` | Path to the annotated training corpus |
| 3 | char_def | `String` | Path to the character definition file (char.def) |
| 4 | unk_def | `String` | Path to the unknown word definition file (unk.def) |
| 5 | feature_def | `String` | Path to the feature definition file (feature.def) |
| 6 | rewrite_def | `String` | Path to the rewrite rule definition file (rewrite.def) |
| 7 | output | `String` | Output path for the trained model file |
| 8 | lambda | `Float` or `nil` | Regularization coefficient, finite and >= 0, default 1.0; `0` disables regularization for every type; with L2, MeCab's `-c C` is `1 / C`, so 1.0 is MeCab's `-c 1.0` |
| 9 | max_iter | `Integer` or `nil` | Maximum number of training iterations, 1 or more, default 100; training stops earlier once the objective converges (see `eta:`) |
| 10 | max_threads | `Integer` or `nil` | Number of threads, 1 or more (`nil` = auto-detect CPU cores) |
| keyword | regularization: | `String` or `nil` | Regularization type, default `'l2'`: `'l1'`, `'l2'` or `'elasticnet'`, in any case (`'elastic_net'` and `'elastic-net'` also select Elastic Net), as `lindera dictionary train --regularization` takes it |
| keyword | elastic_net_l1_ratio: | `Float` or `nil` | L1 ratio of Elastic Net regularization, between 0 and 1, default 0.5; `0` uses only L2, `1` uses only L1; used only with `'elasticnet'` |
| keyword | eta: | `Float` or `nil` | Tolerance of the convergence test, finite and >= 0, default 5e-5: training stops before `max_iter` once the relative change of the objective stays below it for 3 iterations in a row; `0` disables the test |

The settings are checked before any file is read: an unknown `regularization:` raises an `ArgumentError`, and a `lambda`, `elastic_net_l1_ratio:` or `eta:` outside its range a `RangeError`. To train with v6's default settings (the model still differs from v6's, since the first line search changed in [#1290](https://github.com/lindera/lindera/issues/1290)), pass a `lambda` of 0.01 and `regularization: 'l1'`, and `eta: 0` to stop only at `max_iter`:

```ruby
Lindera.train(*inputs, '/tmp/model.dat', 0.01, regularization: 'l1', eta: 0)
```

### Progress Output

`Lindera.train` writes its progress to standard output and a line per L-BFGS iteration to standard error, such as `iter: 1, cost: 0.5948643217470097, best_cost: 0.5948643217470097, gamma: 0.47689090558496994`, and `Lindera.export` writes the files it created to standard output. They are written as to a blocking stream: while a stream is full, the call waits until it takes the line, and a line that a stream can no longer take, such as a pipe whose reader has exited, is dropped while the training goes on ([#1312](https://github.com/lindera/lindera/issues/1312)). A program that trains in a child process must keep reading both streams of the child, or the training waits.

## Exporting a Trained Model

After training, export the model to dictionary source files using `Lindera.export`:

```ruby
require 'lindera'

Lindera.export(
  '/tmp/model.dat',
  '/tmp/dictionary_source',
  'resources/training/metadata.json'
)
```

### Export Parameters

| Position | Name | Type | Description |
| --- | --- | --- | --- |
| 1 | model | `String` | Path to the trained model file (.dat) |
| 2 | output | `String` | Output directory for dictionary source files |
| 3 | metadata | `String` or `nil` | Path to a base metadata.json file |

The export creates the following files in the output directory, the same files that [`lindera dictionary export`](../lindera-cli/commands.md#export) creates:

- `lex.csv` -- Lexicon entries with trained costs
- `matrix.def` -- Connection cost matrix
- `unk.def` -- Unknown word definitions
- `char.def` -- Character category definitions (copied from the trained model)
- `feature.def` -- Feature template definitions (copied from the trained model)
- `rewrite.def` -- Feature rewrite rules (copied from the trained model)
- `left-id.def` -- Left context ID to feature string mapping
- `right-id.def` -- Right context ID to feature string mapping
- `metadata.json` -- Updated metadata (when `metadata` parameter is provided)

The model file must come from this version's training. A model file written by an earlier version, which includes every model file written before 7.0.0, is rejected: `Lindera.export` fails with an error that asks you to re-run training. Train such a model again with `Lindera.train`.

## Complete Workflow

The full workflow for training and using a custom dictionary:

```ruby
require 'lindera'

# Step 1: Train the CRF model
Lindera.train(
  'resources/training/seed.csv',
  'resources/training/corpus.txt',
  'resources/training/char.def',
  'resources/training/unk.def',
  'resources/training/feature.def',
  'resources/training/rewrite.def',
  '/tmp/model.dat',
  1.0,   # lambda
  100,   # max_iter
  nil    # max_threads
)

# Step 2: Export to dictionary source files
Lindera.export(
  '/tmp/model.dat',
  '/tmp/dictionary_source',
  'resources/training/metadata.json'
)

# Step 3: Build the dictionary from exported source files
metadata = Lindera::Metadata.from_json_file('/tmp/dictionary_source/metadata.json')
Lindera.build_dictionary('/tmp/dictionary_source', '/tmp/dictionary', metadata)

# Step 4: Use the trained dictionary
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('/tmp/dictionary')
builder.set_mode(Lindera::Mode.normal)
tokenizer = builder.build

tokens = tokenizer.tokenize('形態素解析のテスト')
tokens.each do |token|
  puts "#{token.surface}\t#{token.details.join(',')}"
end
```

## Training a Dependency Model

`Lindera.train_chunker` and `Lindera.train_parser` train the chunker and the parser of a [dependency model](../lindera-dependency/model_file.md). They call the steps of [`lindera dependency train-chunker` and `train-parser`](../lindera-dependency/chunking.md#training-a-model), so the same training data and settings give the same model file. The training data is a file in the lattice format, which [`lindera dependency convert`](../lindera-dependency/training_data.md) makes from a corpus. The settings are the input and the output, then keywords.

```ruby
require 'lindera'

# The chunker: a model file with the chunker alone.
Lindera.train_chunker('resources/dependency/training/train.lattice', '/tmp/chunker.bin')

# The parser, added to the model file of the chunker.
Lindera.train_parser('resources/dependency/training/train.lattice', '/tmp/model.bin', chunker: '/tmp/chunker.bin')

# The token filter japanese_dependency reads the model.
builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('/path/to/lindera-ipadic')
builder.append_token_filter('japanese_dependency', { 'model' => '/tmp/model.bin' })
tokenizer = builder.build
```

The training of the chunker writes a model file with the chunker alone. The training of the parser adds the parser to the model file of a chunker when one is given (`chunker`), and writes a model file with the parser alone otherwise. The token filter `japanese_dependency` needs both.

### Settings of the Chunker

| Name | Default | Meaning |
| --- | --- | --- |
| `input` | Required | The training data, in the lattice format |
| `output` | Required | The model file to write |
| `dictionary` | `ipadic` | `ipadic`, `unidic`, `unidic-cwj` or `unidic-csj`: the dictionary the model is for, whose schema and defaults the training takes |
| `template` | The one of the dictionary | A file with the template |
| `columns` | Those of the dictionary | The columns the template reads, as `surface,pos,cform` |
| `regularization` | `l1` | `l1` or `l2` |
| `lambda` | 0.5 (0.25 with UniDic) | The regularization coefficient, finite and 0 or more |
| `max_iterations` | 1000 | The largest number of iterations, 1 or more |
| `eta` | 0.00005 | The tolerance of the convergence test, finite and 0 or more; 0 turns the test off |
| `threads` | The number of CPUs | The number of threads, 1 or more; the model does not depend on it |
| `sentences_only` | false | Train on the sentences alone, without the texts made from them |

### Settings of the Parser

| Name | Default | Meaning |
| --- | --- | --- |
| `input` | Required | The training data, in the lattice format, with the head of every bunsetsu |
| `output` | Required | The model file to write |
| `chunker` | None | The model file of a chunker for the same dictionary, which the model file written starts from |
| `dictionary` | `ipadic` | The dictionary the model is for, as for the chunker |
| `features` | Every group but `agree` | The groups of features |
| `algorithm` | `dcd` | `dcd` (dual coordinate descent) or `pa` (passive-aggressive) |
| `cost` | 0.0015 for `dcd`, 0.001 for `pa` | The most one decision adds to the weights, finite and above 0 |
| `iterations` | 10 | For `pa`: the passes, 1 or more |
| `averaged` | false | For `pa`: average the weights |
| `pairs` | `hashed` | `hashed` (a table of a fixed size) or `exact` (a weight for every pair) |
| `min_support` | 1 | With `exact`: the decisions a pair has to be in |
| `bits` | 22 | With `hashed`: the bits of the table, 1 to 30 |
| `min_count` | 1 | The training decisions a feature has to be in to be used |
| `pair_threshold` | 0 | With `exact`: a pair whose weight is closer to 0 is left out; finite and 0 or more |
| `quantization` | `i8` | `i8`, `i16` or `f32`: the weights in the file |
| `seed` | 1 | For `dcd`: the seed of the order of the decisions |

Each setting means what the option of the same name of the command means: see [Chunking](../lindera-dependency/chunking.md#training-a-model) and [Parsing](../lindera-dependency/parsing.md#training-a-model).

### Errors

A name that is not accepted is an `ArgumentError` and a number outside its range a `RangeError`, raised before any file is read; the model file of a chunker for another dictionary or without a chunker is an `ArgumentError` too. A file that cannot be read or written, or training data that cannot be trained on, is a `RuntimeError`.

### Output

The summary the command prints goes to the standard error, and so does a line an iteration of the optimizer of the chunker.

### What Stays with the Command Line Tool

Making training data from a corpus (`convert`), measuring a model (`evaluate`), the folds of a cross-validation (`split`), the training instances of the parser (`instances`) and the conversion of a model of CaboCha (`convert-cabocha`) are in the [command line tool](../lindera-dependency/command_line.md) only.

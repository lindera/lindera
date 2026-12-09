# Measurement scripts of the article on dependency parsing

The scripts that give the numbers and the outputs of the article in Japanese
「Lindera による日本語係り受け解析と、検索・テキストマイニングへの応用」
(dependency parsing with Lindera, and its use in search and text mining).
Like the scripts of `scripts/dependency/`, they are not part of the build, CI
does not run them (it lints them), and they need data this repository does not
hold. Unlike them, they also need the Python package `lindera` and, for some,
third-party packages and models; so they have a directory and a README of
their own.

The article ran them with Lindera 7.4.0. Its outputs are the same as those of
7.3.0 (the dictionary and the model are the same bytes); the speeds were taken
with 7.3.0 on a quiet machine, and `speed/speed_ab.sh` showed 7.4.0 within 2 %
of them, as CaboCha and J.DepP, which do not change, were.

## What they need

- **Linux on x86_64**: `setup.sh` downloads the command built for it.
- **The data of `scripts/dependency/`** (`scripts/dependency/data/`, which git
  ignores; see [its README](../README.md)): the corpora of
  `fetch_corpora.sh` in `gsd/` and `pud/`, their lattice files of
  `convert_corpora.sh` in `lattice/`; for the comparisons with CaboCha and
  J.DepP, the tools of `build_baselines.sh` in `tools/` and the outputs of
  `baselines.sh` in `baselines/`; for the speed of the table of the pairs, the
  models of the stage `speed` of `parser_experiments.sh` in `parser/`.
- **Python 3.10 or later** with `venv`. `setup.sh` makes a venv with the
  package `lindera` of the version. The article used CPython 3.12.11.
- **For the check of the formulas** (`training/verify_training/`): a Rust
  toolchain, and numpy, scipy and scikit-learn (the article used 2.5.5, 1.18.1
  and 1.9.1).
- **For GiNZA** (`accuracy/ginza_compare.py`): ginza 5.3.1 with ja_ginza 5.3.0,
  and in another venv ginza 5.3.1 with ja_ginza_electra 5.3.1 (spaCy 3.8.18,
  PyTorch 2.15.0).
- **For the embedding model** (`speed/speed_embedding.py`): sentence-transformers
  6.3.0, PyTorch 2.15.0 for the CPU, and `intfloat/multilingual-e5-base` in the
  cache of Hugging Face.
- **For the speeds**: a machine that nothing else runs on.

Everything the scripts download or write goes to `data/` of this directory,
which git ignores. Run them from the root of the repository.

```shell
bash scripts/dependency/fetch_corpora.sh
bash scripts/dependency/convert_corpora.sh
bash scripts/dependency/article/setup.sh 7.4.0
```

`setup.sh` writes `data/release-7.4.0/` (the command in `cli/`, IPADIC and the
dependency model in `dictionaries/`) and `data/venv-7.4.0/`. The scripts take
that release directory, and the corpora directory `scripts/dependency/data`,
as arguments.

## Using the parser

| Script | What it gives |
| --- | --- |
| `examples/examples.sh` | Every output of the chapters on using the parser and on how it works, each into a file of its own: the example sentence parsed by the command, with its arrows; the output of the Python program; the sentence of the steps of the parser; the sentence whose arcs cross; two sentences on a line, with and without `--line-as-sentence`; a sentence broken by a newline, with the command and with the token filter; the letters of an arc; the error on 友人と |
| `examples/commands.sh` | The shell commands of the article as it writes them |
| `examples/dependency.py` | The Python program of the article, as it is printed there |
| `examples/run.sh`, `examples/parse_arrows.sh`, `examples/arc_type_examples.sh`, `examples/comitative_examples.sh`, `examples/broken_line_filter.py` | The parts `examples.sh` runs |

```shell
A=scripts/dependency/article
bash $A/examples/examples.sh $A/data/release-7.4.0 $A/data/venv-7.4.0/bin/python $A/data/out/examples
```

## How the parser works

| Script | What it gives |
| --- | --- |
| `parsing/score_bins.py` | How often the head of a bunsetsu is right, by the score of the decision (the table of the scores: 16,440 bunsetsu of GSD dev and test and of PUD, from the outputs of `accuracy/parse_corpora.sh`) |
| `parsing/crossing_sentences_converted.py` | The sentences of the train file that the conversion drops for crossing arcs (24), with the arcs that cross |
| `parsing/left_arc_sentences.py` | The sentences of the train file with an arc to the left before coordination is put back (482); after the conversion, `convert_corpora.sh` reports 3 |
| `training/train_release_model.sh` | The training of the release with the released command: the numbers of the table of the two trainings (iterations, feature strings, weights, instances, sizes, times), and that the model is the released one |
| `training/verify_training/` | The formulas of the section on training, computed with code of its own from what the trainings learn: a Rust program that dumps it, with the released `lindera-dependency` of its `Cargo.toml`, and `verify_chunker.py` and `verify_training.py`, which compute the formulas from the dump |

```shell
A=scripts/dependency/article
D=scripts/dependency/data
python3 -I -B $A/parsing/score_bins.py \
    $D/lattice/ja_gsd-ud-dev.lattice $A/data/out/accuracy/ja_gsd-ud-dev.end.lattice \
    $D/lattice/ja_gsd-ud-test.lattice $A/data/out/accuracy/ja_gsd-ud-test.end.lattice \
    $D/lattice/ja_pud-ud-test.lattice $A/data/out/accuracy/ja_pud-ud-test.end.lattice
python3 -I -B $A/parsing/crossing_sentences_converted.py $D/gsd/ja_gsd-ud-train.conllu
R=$A/data/release-7.4.0
bash $A/training/train_release_model.sh $R/cli/lindera $R/dictionaries/ipadic \
    $R/dictionaries/dependency-ipadic/dependency.model $D/gsd $A/data/out/train
cargo build --release --manifest-path $A/training/verify_training/Cargo.toml
$A/training/verify_training/target/release/verify-training $D/lattice/ja_gsd-ud-train.lattice \
    $A/data/out/verify > $A/data/out/verify.out 2> $A/data/out/verify.err
python3 -I -B $A/training/verify_training/verify_training.py $A/data/out/verify $A/data/out/verify.err hashed
```

`verify_chunker.py` takes the same dump. Its fifth check solves the problem
again with SciPy for as many iterations as its third argument (the article
gave 800; without it, the check is left out), which takes about ten minutes.
The two lines of that check fail by design: the optimizer of Lindera stops
0.49 % above the minimum, which the article says.

## Accuracy

| Script | What it gives |
| --- | --- |
| `accuracy/parse_corpora.sh` | The outputs of Lindera on GSD dev and test and on PUD, from the morphemes and from the bunsetsu of the answer, with the counts of `lindera dependency evaluate` (the accuracies of the article: 97.02, 88.66 %, 84.72 %, 85.55 %, 86.11 %, and the 252 of 542 sentences all right), and the parses of the text for the comparison with GiNZA |
| `accuracy/mcnemar.sh` | The McNemar tests against CaboCha and J.DepP, by `lindera dependency evaluate --compare` on the outputs of `baselines.sh` |
| `accuracy/ginza_compare.py` | The comparison with GiNZA, counted by character positions: the accuracies of Lindera and of the two models, their tests, and the speed of GiNZA |

```shell
A=scripts/dependency/article
D=scripts/dependency/data
bash $A/accuracy/parse_corpora.sh $A/data/release-7.4.0 $D $A/data/out/accuracy
bash $A/accuracy/mcnemar.sh $A/data/release-7.4.0 $D $A/data/out/accuracy
python3 -I -B $A/accuracy/ginza_compare.py lindera $D/gsd/ja_gsd-ud-test.conllu $A/data/out/accuracy/gsd-test.lindera.lattice
<venv of ja_ginza>/bin/python -I -B $A/accuracy/ginza_compare.py mcnemar \
    $D/gsd/ja_gsd-ud-test.conllu $A/data/out/accuracy/gsd-test.lindera.lattice ja_ginza
<venv of ja_ginza>/bin/python -I -B $A/accuracy/ginza_compare.py ginza $D/gsd/ja_gsd-ud-test.conllu ja_ginza 3
```

The speed of GiNZA was taken on one core, with `OMP_NUM_THREADS=1` in the
environment of the command, as the best of 3 runs.

## Speed

| Script | What it gives |
| --- | --- |
| `speed/speed_all.sh` | Every speed and time of the article in one quiet run: the reading of the model and the sentences per second of `model_speed` for the two tables of the pairs, the command (`speed_tokenize_vs_parse.py`), the comparison with CaboCha and J.DepP (`speed_baselines.py`), the times of the training and of `--eta 1e-7`, and the embedding model (`speed_embedding.py`) |
| `speed/speed_ab.sh`, `speed/train_ab.sh`, `speed/summarize_ab.py` | Two versions side by side, in short tries kept only when the machine was quiet before and after: how 7.4.0 was checked against the speeds taken with 7.3.0 |

```shell
A=scripts/dependency/article
bash $A/speed/speed_all.sh 7.4.0 scripts/dependency/data 60 <python with sentence-transformers>
```

## The data and their licenses

Nothing that the scripts read or write is committed. UD Japanese-GSD is under
CC BY-SA 4.0 and UD Japanese-PUD under CC BY-SA 3.0 (see the README of
`scripts/dependency/`).

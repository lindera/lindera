# Measurement scripts of the article on dependency parsing

The scripts that give the numbers and the outputs of the article in Japanese
「Lindera による日本語係り受け解析と、全文検索・テキストマイニングへの応用」
(dependency parsing with Lindera, and its use in full-text search and text
mining).
Like the scripts of `scripts/dependency/`, they are not part of the build, CI
does not run them (it lints them), and they need data this repository does not
hold. Unlike them, they also need the Python package `lindera` and, for some,
third-party packages and models; so they have a directory and a README of
their own.

The article ran them with Lindera 7.4.2 (2026-12-15). Its outputs are the same
as those of 7.4.0 and 7.3.0, but for the lines that give a time (the
dictionary and the model are the same bytes). Its speeds are the medians of
`speed/speed_tries.sh` with 7.4.0 (2026-12-10, three tries of each part, every
one with the CPUs 1 % busy before and after it); `speed/speed_ab.sh` found
7.4.2 as fast as 7.4.0 (see [Speed](#speed)).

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
bash scripts/dependency/article/setup.sh 7.4.2
```

`setup.sh` writes `data/release-7.4.2/` (the command in `cli/`, IPADIC and the
dependency model in `dictionaries/`) and `data/venv-7.4.2/`. The scripts take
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
bash $A/examples/examples.sh $A/data/release-7.4.2 $A/data/venv-7.4.2/bin/python $A/data/out/examples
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
R=$A/data/release-7.4.2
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
bash $A/accuracy/parse_corpora.sh $A/data/release-7.4.2 $D $A/data/out/accuracy
bash $A/accuracy/mcnemar.sh $A/data/release-7.4.2 $D $A/data/out/accuracy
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
| `speed/speed_tries.sh`, `speed/summarize_tries.py` | Every speed and time of the article, each part in short tries kept only when the CPUs were less than 2 % busy before and less than 3 % after, and the medians of the tries: the reading of the model and the sentences per second of `model_speed` for the two tables of the pairs, the command (`speed_tokenize_vs_parse.py`), the comparison with CaboCha and J.DepP (`speed_baselines.py`), the times of the training and of `--eta 1e-7`, the embedding model (`speed_embedding.py`) and GiNZA (`../accuracy/ginza_compare.py`) |
| `speed/speed_all.sh` | The same in one run after the machine is quiet; on a machine other work runs on, the next job cuts such a run, and a gate of 5 % busy lowered the speeds of one core by up to a quarter |
| `speed/speed_ab.sh`, `speed/train_ab.sh`, `speed/summarize_ab.py` | Two versions side by side in short quiet tries: how 7.4.0 was checked against 7.3.0 (within 2 %, as CaboCha and J.DepP, which do not change), and 7.4.2 against 7.4.0 (2026-12-15, six tries with the CPUs 4 % busy before: the ratios of the medians of Lindera within 0.98 and 1.02, those of CaboCha and J.DepP 1.00 and 1.04) |

```shell
A=scripts/dependency/article
bash $A/speed/speed_tries.sh 7.4.2 scripts/dependency/data $A/data/out/speed-tries \
    <python with sentence-transformers> <directory of the GiNZA venvs>
python3 -I -B $A/speed/summarize_tries.py $A/data/out/speed-tries
```

## Search

The chapter on search also needs lindera-sqlite and lindera-tantivy, at the
commits the article measured with (7ae60f6 and c6e2436), and JQaRA; for the
searches in SQLite, a Python whose `sqlite3` loads extensions (the Python of
the system on Ubuntu does; the article used CPython 3.14.4). `setup_search.sh`
fetches lindera-sqlite into `data/lindera-sqlite/`, builds its extension
against Lindera 7.4.2 into `data/target-sqlite/`, and fetches JQaRA into
`data/jqara/`; `wikinews/fetch_wikinews.py` fetches the 1,704 articles of
Wikinews into `data/wikinews/` (about two hours, one request a second). It
takes the current text of each article: fetched again on 2026-12-10, the
1,800 files were the same bytes as those of 2026-12-05.

```shell
A=scripts/dependency/article
bash $A/search/setup_search.sh 7.4.2
python3 -I -B $A/search/wikinews/fetch_wikinews.py $A/data/wikinews
```

| Script | What it gives |
| --- | --- |
| `search/examples.sh` | The dependency pairs of the sentences of the chapter, without and with the particle, and the bunsetsu of the active and the passive sentence |
| `search/fts5_queries.py` | The documents that the OR, AND and phrase searches of the chapter find in FTS5 |
| `search/diagnostic/run_diagnostic.sh` | What the article added to the diagnostic of lindera-sqlite (its `examples/python/direction`, which gives the 300 groups and `score.py`): AND search (`and.py`), phrase search (`phrase.py`), the matches without a parser (`proximity.py`), the overlap of character n-grams (`ngram.py`), the passive voice put back (`passive.py`), e5 with `query:` on both sides (`score_e5_symmetric.py`), the long sentences (`long_build.py`, `long_overall.py`) and two clauses side by side (`plain_build.py`) |
| `search/jqara/run_jqara.sh` | The table of JQaRA: the keyword search with the dependency pairs, the number of words, and the proximity, with FTS5 (`eval-fts5/`) and with Tantivy (`eval-tantivy/`), two Rust programs that are copies of the `eval/` of lindera-sqlite and of lindera-tantivy with these ways added, each a workspace of its own |
| `search/wikinews/run_wikinews.sh` | The comparison on the news articles: the queries made from their sentences (`compound_queries.py`), the searches with the points 1, 2 and 4 times as large (`compound_search.py`), the ways with the index of the articles alone (`near_search.py`), their sign tests (`paired.py`) and the example of the article (`near_examples.py`), the weights in one SQL statement (`weight_in_sql.py`), the pairs with `compound` (`relations.py`), the search by the title (`title_search.py`), the vocabulary of the index (`relation_lookup.py`) and its size (`index_size.py`) |
| `search/wikinews/tally.py` | The counts of a blind reading of a sheet of `compound_search.py`, with its key (`judged/` holds the answers the article counts) |

```shell
A=scripts/dependency/article
P=$A/data/venv-7.4.2/bin/python
R=$A/data/release-7.4.2
bash $A/search/examples.sh $R $A/data/out/search
LINDERA_CONFIG_FILE=$A/data/lindera-sqlite/resources/lindera.yml \
    /usr/bin/python3 -I -B $A/search/fts5_queries.py $A/data/target-sqlite/release/liblindera_sqlite.so
bash $A/search/diagnostic/run_diagnostic.sh $P $R $A/data/out/diagnostic <python with sentence-transformers>
bash $A/search/jqara/run_jqara.sh $A/data/out/jqara
bash $A/search/wikinews/run_wikinews.sh $P $R $A/data/wikinews $A/data/out/wikinews
python3 -I -B $A/search/wikinews/tally.py $A/data/out/wikinews/x1/sheet_compound_sent3.txt.key \
    $A/search/wikinews/judged/compound_sent3.txt
```

The scores of the models in the diagnostic need the environment of its README
(sentence-transformers, PyTorch for the CPU) and the models in the cache of
Hugging Face; `score.py` pins their revisions.

## Text mining

The chapter on text mining counts, in the articles of Wikinews of the chapter
on search (`data/wikinews/`, fetched by `search/wikinews/fetch_wikinews.py`),
the pairs of a noun phrase marked が or を and the verb it depends on, and
checks them against the answers of GSD test and PUD (the lattice files of
`../convert_corpora.sh`).

| Script | What it gives |
| --- | --- |
| `text_mining/run_text_mining.sh` | Every number of the chapter: the text of each category (`make_lines.py`) with the count of its characters and of 容疑, the pairs of the program of the article (`count_pairs.py`, laid out by ruff) with the count of those whose verb is passive, the sentences, the relations, who did what for three verbs and the triples (`who_did_what.py`), the pairs frequent in one category (`category_pairs.py`), the pairs of the parser and of the nearest later verb (`pair_methods.py`, `methods_summary.py`), their accuracy against the answers with the sign test (`pair_accuracy.py`), the 30 relations that Claude judged (`sample_relations.py`, with its answers in `judged/sample30.txt`), and the six sentences the program counts badly |

```shell
A=scripts/dependency/article
bash $A/text_mining/run_text_mining.sh $A/data/venv-7.4.2/bin/python $A/data/release-7.4.2 \
    scripts/dependency/data $A/data/wikinews $A/data/out/text_mining
```

## The data and their licenses

Nothing that the scripts read or write is committed, but four small files
that the numbers need, three in `search/wikinews/` and one in `text_mining/`:

- `search/wikinews/titles/`: the titles of the 300 articles of each category
  of the Japanese Wikinews, chosen at random (seed 1205) among the members of
  the category on 2026-12-05;
- `search/wikinews/left_out.txt`: the 144 queries, made from sentences of the
  articles, that a reading left out because they do not read as a sentence or
  say something else than the sentence;
- `search/wikinews/judged/`: Claude's answers in the two blind readings of the
  sheets of `compound_search.py` (a line for each query of the sheet: its
  number and `x`, `y`, `b` for both or `n` for neither);
- `text_mining/judged/sample30.txt`: Claude's answers on the 30 relations of
  `sample_relations.py` (a line for each: its number and `right` or `wrong`,
  whether the relation depends on the bunsetsu it should).

Claude, not the author of the article, made these judgments, as the article
says.

The titles and the queries are made from the Japanese Wikinews
(<https://ja.wikinews.org/>), under CC BY 4.0. UD Japanese-GSD is under
CC BY-SA 4.0 and UD Japanese-PUD under CC BY-SA 3.0 (see the README of
`scripts/dependency/`). JQaRA is fetched from Hugging Face and not kept here.

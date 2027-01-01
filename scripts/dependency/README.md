# Measurement scripts of lindera-dependency

The scripts that give the numbers of the design notes of `lindera-dependency`
([English](../../docs/src/development/dependency_design.md),
[Japanese](../../docs/ja/src/development/dependency_design.md)) and of the
README of the crate, and the script that builds the model that is
released. They are not part of the build and CI does not run them: they
need corpora this repository does not hold.

The scripts behind the numbers of the article on dependency parsing, which
need more than the standard library of Python, are in
[`article/`](article/README.md).

## What they need

- **The corpora**, which `fetch_corpora.sh` gets at the commits the numbers
  were taken at: UD Japanese-GSD c662dc9 (CC BY-SA 4.0) and UD Japanese-PUD
  cf69c5c (CC BY-SA 3.0). They are not committed, and neither is anything
  made from them: everything goes to `scripts/dependency/data/`, which git
  ignores. See the README of the crate for what the licenses ask.
- **The dictionary**: IPADIC, embedded by the `embed-ipadic` feature: no
  dictionary has to be downloaded for it. The scripts that take
  `--dictionary unidic`, `unidic-cwj` or `unidic-csj` get that dictionary
  with `lindera dictionary download`, which installs the one of the release of the
  version of the workspace into `data/dictionaries`, or take the one of
  `--dict`. UniDic is not embedded: embedding UniDic CWJ or CSJ takes 8 to
  11 GiB of memory to compile.
- **Python 3.10 or later**, with the standard library only.
- **For the baselines**: CaboCha and J.DepP, with CRF++ and MeCab, which
  `build_baselines.sh` builds from their sources into
  `scripts/dependency/data/tools`. It needs a C++ compiler, make, curl and
  the helper scripts of automake. None of their sources is committed here.
- **For the models of CaboCha**: the same tools. The build of CaboCha
  leaves its models in text in `tools/build/cabocha/model` and compiled in
  `tools/lib/cabocha/model`. They are not under the license of CaboCha: its
  page limits their use to research and personal use. They and what is
  converted from them stay in the data directory, which git ignores.
- A Rust toolchain, as for the rest of the repository.

Run everything from the root of the repository.

## The scripts

| Script | What it reproduces |
| --- | --- |
| `fetch_corpora.sh` | Gets the two corpora |
| `convert_corpora.sh` | The reports of `lindera dependency convert` for GSD train, dev, test and PUD: the sentences kept and dropped, the bunsetsu merged, the agreement of the head word with the content head of the corpus. `--dictionary unidic`, `unidic-cwj` or `unidic-csj` converts with that dictionary, into `data/<name>/` |
| `dictionary.sh` | The arguments `--dictionary` and `--dict` of the scripts that take them; it is sourced, not run |
| `compare_dictionaries.py` | How much the output of two dictionaries differs on the same sentences: the sentences with the same morphemes, with the same part of speech too, and with the same bunsetsu and heads |
| `conversion_stats.py` | The conversion of word dependencies to bunsetsu dependencies, written independently in Python: the bunsetsu, the sentences kept, the arcs of type `P`, the causes of the sentences dropped |
| `projection_stats.py` | The projection onto the morphemes of IPADIC, written independently in Python: the boundaries that fit, the bunsetsu merged. It writes lattice files |
| `compare_outputs.py` | Compares the lattice files of `projection_stats.py` with those of `convert`, line by line |
| `baseline_next.py` | The baseline "every bunsetsu depends on the next one", counted independently of `lindera dependency evaluate` |
| `build_baselines.sh` | Builds the tools of the baselines from source, at fixed versions: CRF++ c603ea6, MeCab 61b90ba with its IPA dictionary and its JUMAN dictionary, CaboCha 96e100a, J.DepP 2022-03-18. Its header says what each needs to build with a current compiler |
| `baselines.sh` | The baselines: CaboCha and J.DepP trained on the train file with the morphemes of IPADIC, and run on dev, test and PUD. For each, the dependency accuracy with the bunsetsu of the answer, the one from the morphemes and the F of the chunking, counted by `lindera dependency evaluate`, next to what `cabocha-system-eval` and J.DepP report; and the arcs on which the two differ |
| `cabocha_chunker_cost.sh` | The cost of CaboCha's chunker, which the baseline takes at 4: the F of the chunking for each candidate, on dev and test and over a 10-fold cross-validation of train |
| `jdepp_format.py` | The input of J.DepP from a lattice file, and its outputs back in the lattice format. J.DepP takes a line by its first character, so a morpheme that starts with `*` or `#` is given to it with the full-width character |
| `baseline_numbers.py` | The lines `baselines.sh` prints, from the JSON of `evaluate` |
| `cabocha_models.sh` | The agreement of a converted model of CaboCha with CaboCha: the model for IPA, or with `--posset juman` or `--posset unidic` the one for JUMAN or for UniDic, is converted by `convert-cabocha`, with the defaults and without pruning, and the same morphemes are given to CaboCha and to `parse`: those of the four lattice files for IPA, those of MeCab with mecab-jumandic for the text of the four corpus files for JUMAN, and those of the lattice files of a UniDic dictionary (`--dictionary`, `unidic` by default) for UniDic, for which the text is not compared. For each file, the sentences with the same bunsetsu and the bunsetsu with the same head, head word and function word; the same from text, where CaboCha tokenizes with MeCab; and the time of the two |
| `cabocha_agreement.py` | The lines `cabocha_models.sh` prints: two outputs in the lattice format compared, on the same morphemes or on the same text |
| `mecab_morphemes.sh` | The agreement of the morphemes of `lindera tokenize` with those of MeCab, for a dictionary both have: the JUMAN dictionary (the default) or IPADIC, with `--dictionary`. The text is the sentences of the four corpus files. It prints the sentences with the same segmentation and with the same features, what the first difference of a sentence is, and the same counts without break characters. Under a minute, after `build_baselines.sh`; it builds `lindera` with the dictionary embedded |
| `mecab_agreement.py` | The lines `mecab_morphemes.sh` prints: two outputs in MeCab's format compared |
| `chunker_experiments.sh` | The experiments behind the defaults of the chunker: the cross-validation, the pairs of settings, the result. `--dictionary <name>` runs them with a UniDic dictionary; the stage `base` has the pairs around the base form, which the settings for UniDic rest on, and the stage `check` the settings for UniDic and their neighbours only. The stage `eta` trains with tolerances of the convergence test, each into a model file with the parser, and evaluates it from the morphemes (#1529) |
| `chunker_experiment.py`, `make_templates.py` | The driver and the feature templates of `chunker_experiments.sh` |
| `chunker_differences.py` | The morpheme boundaries two chunkers decide differently, against the answer: the wrong boundaries of each, the boundaries only one of the two has right with McNemar's exact test, and with `--kinds` the parts of speech before and after them (#1464) |
| `jdepp_chunker_cv.sh` | The chunker of J.DepP trained and run in the 10 folds of the cross-validation of `chunker_experiments.sh`, and left where its stage `jdepp` and `chunker_differences.py` compare it with the chunker here (#1464) |
| `parser_instances.sh` | The training instances of the parser for the four files, with `lindera dependency instances`: the sentences, the instances, and that the answer of every sentence gives its tree back. `--dictionary` as for `convert_corpora.sh` |
| `parser_experiments.sh` | The experiments behind the defaults of the parser: the cross-validations of the algorithm, the feature set, the pairs, their table and the quantization, the pairs of settings, the result on dev, test and PUD, and the speed. `--dictionary <name>` runs them with a UniDic dictionary. The stage `comitative` measures what #1528 tried for a と that means "with" and that the parser takes for a coordination |
| `parser_experiment.py` | The driver of `parser_experiments.sh` |
| `to_bunsetsu.py` | The bunsetsu that end with と, against the answer: by the part of speech of the と and the kind of its head, the ones each output has right, the pairs of two outputs with McNemar's exact test, and the scores of a と attached to the next bunsetsu; and a lattice file with the と of 並立助詞 written as a と of 格助詞 (#1528) |
| `arc_types.py` | The letter of an arc, `P` against `D`: the arcs `P` of the training data and the ends of their sources, the bunsetsu that end with や and the other coordinating particles; and an estimate of how well a decision on an arc could give `P`, by a rule and by logistic regression, with the heads of the answer and with those of the parser (#1527) |
| `jdepp_parser_cv.sh` | The parser of J.DepP trained and run in the 10 folds of `parser_experiments.sh`, with its algorithms shift-reduce, backward and tournament, and left where the stage `comitative` compares them (#1528) |
| `parse_speed.sh` | The sentences per second of `lindera dependency parse` on plain text, in the build with `embed-ipadic`: the text of the test file of UD Japanese-GSD, with and without the time to load the dictionary and the model. `--dict` gives another dictionary than the embedded IPADIC |
| `filter_speed.sh` | What the token filter `japanese_dependency` costs in `lindera tokenize`, in the build with `embed-ipadic,dependency`: the tokens per second without and with the filter on the text of the test file of UD Japanese-GSD, and the time the filter adds to a token. `--dict` as for `parse_speed.sh` |
| `build_model.sh` | The model for IPADIC as a release of Lindera publishes it: the directory `lindera-dependency-ipadic` with the model file, `model.json` and `NOTICE.txt`, and its archive, from the train file of UD Japanese-GSD and the sources of the repository, with the dependencies of `Cargo.lock`. `--check <sha256>` compares the model with a known digest. `release.yml` runs it for a release; a build from the repository embeds its model through `LINDERA_BUILD_DEPENDENCY_MODEL_IPADIC_FILE`. `--dictionary unidic`, `unidic-cwj` or `unidic-csj` builds the model for that dictionary, `lindera-dependency-<name>`, with the dictionary of `--dict` or the one `lindera dictionary download` installs |
| `model_notice.txt` | The template of the notice `build_model.sh` writes, for any dictionary |
| `model_accuracy.py` | The counts of a model file on GSD dev, GSD test and PUD: the dependency accuracy with the bunsetsu of the answer and from the morphemes, and the F of the chunking. `--dict` gives the dictionary of a model for UniDic. With `--expect model_accuracy_<dictionary>.json` it fails when a count is not the one of the documentation, which is how `release.yml` checks the model it is about to publish |
| `model_speed/` | The size of a model file, the time to read it, and the sentences per second of chunking, of parsing and of both; with a training file, also of a chunker in memory |
| `head_variants/` | The agreement of the head word for CaboCha's rule and for each addition of `Schema::ipadic()`, measured with `corpus::convert`; with `--dict` and a UniDic dictionary, the same for `Schema::unidic()`, and for the changes of it that were not taken |
| `head_rules.py` | The same in Python, with examples by surface and the variants that were not taken |

`head_variants/` and `model_speed/` are Rust programs, each with a workspace
of its own: they are not members of the workspace of the repository, CI does
not build them and they are not published. Their `Cargo.lock` is not
committed.

## The steps

```shell
# The corpora, then the training data and the reports of convert.
scripts/dependency/fetch_corpora.sh
scripts/dependency/convert_corpora.sh

data=scripts/dependency/data
corpora="$data/gsd/ja_gsd-ud-train.conllu $data/gsd/ja_gsd-ud-dev.conllu \
    $data/gsd/ja_gsd-ud-test.conllu $data/pud/ja_pud-ud-test.conllu"

# The same conversion and projection in Python, compared with convert.
python3 -I -B scripts/dependency/conversion_stats.py $corpora
cargo build --release -p lindera-cli --features embed-ipadic
python3 -I -B scripts/dependency/projection_stats.py \
    target/release/lindera embedded://ipadic $data/python $corpora
python3 -I -B scripts/dependency/compare_outputs.py $data/python $data/lattice \
    ja_gsd-ud-train ja_gsd-ud-dev ja_gsd-ud-test ja_pud-ud-test

# The baseline, by the script and by evaluate.
python3 -I -B scripts/dependency/baseline_next.py --write $data/next \
    $data/lattice/ja_gsd-ud-dev.lattice $data/lattice/ja_gsd-ud-test.lattice \
    $data/lattice/ja_pud-ud-test.lattice
target/release/lindera dependency evaluate \
    --gold $data/lattice/ja_gsd-ud-dev.lattice --system $data/next/ja_gsd-ud-dev.lattice

# The baselines of CaboCha and J.DepP: the tools (about a minute and a
# half, with the downloads), then the trainings and the counts (half a
# minute), and the cost of CaboCha's chunker (four minutes).
scripts/dependency/build_baselines.sh
scripts/dependency/baselines.sh
scripts/dependency/cabocha_chunker_cost.sh

# The model CaboCha distributes for IPA, converted and compared with
# CaboCha on the same input: about a minute, after build_baselines.sh.
# Then the one for JUMAN, which needs the corpora alone, and the one for
# UniDic, after convert_corpora.sh --dictionary unidic.
scripts/dependency/cabocha_models.sh
scripts/dependency/cabocha_models.sh --posset juman
scripts/dependency/cabocha_models.sh --posset unidic

# The morphemes of Lindera's JUMAN dictionary against MeCab's: under a
# minute, after build_baselines.sh.
scripts/dependency/mecab_morphemes.sh

# The chunker: about an hour for all the stages.
scripts/dependency/chunker_experiments.sh all

# The chunker of J.DepP in the same folds, and the templates with what it
# uses: about five minutes, after build_baselines.sh. Then the boundaries
# the two decide differently, on dev and over the cross-validation.
scripts/dependency/jdepp_chunker_cv.sh
scripts/dependency/chunker_experiments.sh jdepp
scripts/dependency/chunker_differences.py "$data/lattice/ja_gsd-ud-dev.lattice" \
    "$data/baselines/jdepp/ja_gsd-ud-dev.chunked.lattice" \
    "$data/chunker/full/default/ja_gsd-ud-dev.lattice" --kinds 8
scripts/dependency/chunker_differences.py "$data/chunker/cv/jdepp/gold.lattice" \
    "$data/chunker/cv/jdepp/system.lattice" \
    "$data/chunker/cv/cform-light-l1-0.5/system.lattice"

# The tolerance of the convergence test of the chunker: about 45 minutes,
# half of it the training without the test. The same for UniDic CWJ, after
# convert_corpora.sh --dictionary unidic-cwj: about an hour and a half.
scripts/dependency/chunker_experiments.sh eta
scripts/dependency/chunker_experiments.sh --dictionary unidic-cwj eta

# The parser: every experiment, about ten minutes. The model of the
# defaults is $data/parser/full/default/model.
scripts/dependency/parser_experiments.sh all

# A と that means "with": the parser of J.DepP in the same folds with three
# algorithms, about seven minutes, after build_baselines.sh; then the
# stage, about a minute and a half.
scripts/dependency/jdepp_parser_cv.sh
scripts/dependency/parser_experiments.sh comitative

# The letter P of an arc: what the files have, then the estimate on the
# outputs of the stage final above, a few seconds.
scripts/dependency/arc_types.py conllu "$data/gsd/ja_gsd-ud-train.conllu"
scripts/dependency/arc_types.py kinds "$data/lattice/ja_gsd-ud-train.lattice"
scripts/dependency/arc_types.py estimate "$data/lattice/ja_gsd-ud-train.lattice" \
    "$data/lattice/ja_gsd-ud-dev.lattice=$data/parser/full/default/ja_gsd-ud-dev.gold.lattice" \
    "$data/lattice/ja_gsd-ud-test.lattice=$data/parser/full/default/ja_gsd-ud-test.gold.lattice" \
    "$data/lattice/ja_pud-ud-test.lattice=$data/parser/full/default/ja_pud-ud-test.gold.lattice"

# The model file: its size, the time to read it, the speed; and the chunker
# in memory against the chunker of a file.
cargo run --release --manifest-path scripts/dependency/model_speed/Cargo.toml -- \
    $data/parser/full/default/model $data/lattice/ja_gsd-ud-train.lattice 7 \
    $data/lattice/ja_gsd-ud-train.lattice

# The model as a release publishes it: its directory and its archive go
# to $data/model. It needs a tree without uncommitted changes.
scripts/dependency/build_model.sh
python3 -I -B scripts/dependency/model_accuracy.py target/release/lindera \
    $data/model/lindera-dependency-ipadic/dependency.model $data/model/work/corpora \
    $data/model/work/accuracy --expect scripts/dependency/model_accuracy_ipadic.json

# The same for a UniDic dictionary: the experiments, the model, its counts.
# The chunker: about an hour and a quarter for all the stages; `check`
# alone, about a quarter of an hour, is what was run for unidic and for
# unidic-csj.
scripts/dependency/chunker_experiments.sh --dictionary unidic-cwj all
scripts/dependency/parser_experiments.sh --dictionary unidic-cwj all
scripts/dependency/build_model.sh --dictionary unidic-cwj \
    --dict $data/dictionaries/unidic-cwj $data/model-unidic-cwj
python3 -I -B scripts/dependency/model_accuracy.py target/release/lindera \
    $data/model-unidic-cwj/lindera-dependency-unidic-cwj/dependency.model \
    $data/model-unidic-cwj/work/corpora $data/model-unidic-cwj/work/accuracy \
    --dict $data/dictionaries/unidic-cwj \
    --expect scripts/dependency/model_accuracy_unidic-cwj.json
scripts/dependency/parse_speed.sh --dict $data/dictionaries/unidic-cwj \
    $data/model-unidic-cwj/lindera-dependency-unidic-cwj/dependency.model

# The training instances of the parser.
scripts/dependency/parser_instances.sh

# The head word.
cargo run --release --manifest-path scripts/dependency/head_variants/Cargo.toml -- $corpora
python3 -I -B scripts/dependency/head_rules.py $data table
python3 -I -B scripts/dependency/head_rules.py $data disagreements

# The same with a UniDic dictionary (unidic, unidic-cwj or unidic-csj): the
# dictionary goes to $data/dictionaries, the files to $data/unidic-cwj.
scripts/dependency/convert_corpora.sh --dictionary unidic-cwj
scripts/dependency/parser_instances.sh --dictionary unidic-cwj
cargo run --release --manifest-path scripts/dependency/head_variants/Cargo.toml -- \
    --dict $data/dictionaries/unidic-cwj $corpora

# How much the three UniDic dictionaries differ, once each is converted.
python3 -I -B scripts/dependency/compare_dictionaries.py \
    unidic=$data/unidic/lattice unidic-cwj=$data/unidic-cwj/lattice \
    unidic-csj=$data/unidic-csj/lattice
```

`-I -B` keeps Python from reading the environment and from writing
`__pycache__` into the repository.

## What to expect

With the corpora at the commits above and the IPADIC of this repository
(mecab-ipadic 2.7.0-20250920), the numbers do not depend on the machine.
The baselines were measured with the tools built by GCC 15.2 on Linux
(x86_64); another compiler or system was not tried.
The models of the chunker are the same bytes each time. The numbers for
UniDic are with the dictionaries of the release 7.0.0 of Lindera;
`lindera dictionary download` installs those of its own version.

The rows of the scripts that train with the defaults (`chunker_experiments.sh
default`, `parser_experiments.sh final`, `build_model.sh`, with and without
`--dictionary`) have the numbers of the sources as they are now. The rows
of the cross-validations, of the baselines and of the speeds have the
numbers of when they were run, with the chunker and the schema of Lindera
7.1 (before #1507 and #1499); the stages that compare settings of the
chunker pass `--sentences-only`.

| Step | Number |
| --- | --- |
| `conversion_stats.py` | GSD: 65,966 bunsetsu, each with exactly one word whose head is outside it; 8,072 of 8,100 sentences kept (train 7,024, dev 506, test 542). PUD: 994 of 1,000 |
| `convert_corpora.sh` | Bunsetsu boundaries on a morpheme boundary: 99.21% (train), 99.16% (dev), 99.10% (test), 99.45% (PUD). Bunsetsu written: 56,396, 4,147, 4,509, 9,843 |
| `compare_outputs.py` | `COMPARE_OK`, every line identical |
| `baseline_next.py` | Level 1: 64.10% (2,334 / 3,641) on dev, 62.77% (2,490 / 3,967) on test, 60.87% (5,386 / 8,849) on PUD; the same from `evaluate` |
| `build_baselines.sh` | `the tools are in ...`; a second run says that the tools of these versions are there |
| `baselines.sh` | CaboCha: level 1 89.84% (3,271 / 3,641) on dev, 88.51% (3,511 / 3,967) on test, 88.65% (7,845 / 8,849) on PUD; from the morphemes 85.00%, 84.25%, 85.69%; chunking F 96.79, 96.80, 97.81; the same counts from `cabocha-system-eval`. J.DepP: level 1 90.11% (3,281 / 3,641), 88.71% (3,519 / 3,967), 88.98% (7,874 / 8,849); from the morphemes 85.99%, 84.65%, 86.45%; chunking F 97.17, 97.02, 98.04; the same from J.DepP itself. The two differ on 127, 196 and 424 arcs. The same lines twice |
| `cabocha_chunker_cost.sh` | For the costs 0.5, 1, 2, 4, 8 and 16: chunking F 96.66, 96.64, 96.68, 96.79, 96.82, 96.86 on dev, and 96.45, 96.57, 96.63, 96.66, 96.66, 96.67 over the cross-validation |
| `cabocha_models.sh` | `pairs: 3727492 of 10141653 kept, 3713127 with a weight` and `bytes: 51809440` with the defaults, `10141653 of 10141653 kept, 9988000 with a weight` and `bytes: 102008424` without pruning. On the same morphemes, for dev, test, PUD and train: `same bunsetsu 100.00%` (506, 542, 994 and 7,024 sentences), `same head 100.00%` (3,740, 4,059, 9,076 and 50,718 bunsetsu), `same positions 100.00%`, `largest score difference 0.000001`; without pruning `same head` 99.65% (3,727), 99.73% (4,048), 99.79% (9,057) and 99.71% (50,573). On the same text: `same morphemes` 97.04% (491 / 506), 98.15% (532 / 542), 91.15% (906 / 994) and 96.48% (6,777 / 7,024), `of which the same sentence 100.00%`. The seconds depend on the machine: 3.03 for `parse` and 0.92 for CaboCha on the one the documentation was written on |
| `cabocha_models.sh --posset juman` | `pairs: 3687535 of 10578633 kept, 3676410 with a weight` and `bytes: 52011417` with the defaults, `10578633 of 10578633 kept, 10450076 with a weight` and `bytes: 106200745` without pruning. On the same morphemes, for dev, test, PUD and train: `same bunsetsu 100.00%` (507, 543, 1,000 and 7,050 sentences), `same head 100.00%` (3,870, 4,194, 9,430 and 52,811 bunsetsu), `same positions 100.00%`, `largest score difference 0.000001`; without pruning `same head` 99.77% (3,861), 99.69% (4,181), 99.63% (9,395) and 99.69% (52,648). On the same text: `same morphemes` 99.61% (505 / 507), 99.63% (541 / 543), 100.00% (1,000 / 1,000) and 99.79% (7,035 / 7,050), `of which the same sentence 100.00%`. The seconds were 3.03 for `parse` and 1.09 for CaboCha on a machine that was busy |
| `cabocha_models.sh --posset unidic` | `pairs: 3360320 of 8881051 kept, 3350964 with a weight` and `bytes: 47727972` with the defaults, `8881051 of 8881051 kept, 8782456 with a weight` and `bytes: 91179908` without pruning. On the same morphemes, for dev, test, PUD and train: `same bunsetsu 100.00%` (506, 542, 994 and 7,024 sentences), `same head 100.00%` (3,846, 4,169, 9,333 and 52,300 bunsetsu), `same positions 100.00%`, `largest score difference 0.000001`; without pruning `same head` 99.71% (3,835), 99.45% (4,146), 99.64% (9,299) and 99.63% (52,106). With `--dictionary unidic-cwj` and `unidic-csj` the same 100.00%, on 3,852, 4,172, 9,335 and 52,271 bunsetsu and on 3,850, 4,176, 9,336 and 52,244. The seconds were 2.60 for `parse` and 0.77 for CaboCha |
| `mecab_morphemes.sh` | The same segmentation in 99.61% (505/507) of dev, 99.63% (541/543) of test, 100.00% (1000/1000) of PUD and 99.79% (7035/7050) of train; the same in 6 columns in 90.93%, 93.74%, 91.30% and 90.30%, and in 7 columns in 2.96%, 4.05%, 0.00% and 2.81%. Without break characters, the same segmentation in all of dev, test and PUD, and in 99.97% (7048/7050) of train |
| `chunker_experiments.sh default` | F 96.97 on dev, 97.02 on test, 98.04 on PUD; 5,408 feature strings, 10,822 weights, 309,775 bytes |
| `chunker_experiments.sh cv` | F over the 10 folds of train, such as 96.83 for CaboCha's columns with L1 and 0.25, and 96.93 for the default setting; the README of the crate has the table |
| `jdepp_chunker_cv.sh` | `cv jdepp: F 96.98 P 97.07 R 96.90` |
| `chunker_experiments.sh eta` | 167, 365, 786, 1,689 and 20,000 iterations for 5e-5, 1e-5, 1e-6, 1e-7 and no test, and `the counts are those of model_accuracy_ipadic.json` for 5e-5. Over the 10 folds, F 96.98, 96.97, 96.97 and 96.98; the pairs with 5e-5 `first only 25 second only 20`, `29` and `25`, `30` and `33`, with `p 0.5515`, `0.6835`, `0.8013`. The design notes have every number ("Convergence of the training of the chunker") |
| `chunker_experiments.sh --dictionary unidic-cwj eta` | With the dictionary of the release 7.2.0: 224, 512, 1,230, 3,513 and 20,000 iterations, and `the counts are those of model_accuracy_unidic-cwj.json` for 5e-5. Over the 10 folds, F 97.22, 97.23, 97.24 and 97.22; the pairs with 5e-5 `first only 18 second only 23`, `28` and `33`, `36` and `32`, with `p 0.5327`, `0.6089`, `0.7163` |
| `chunker_experiments.sh jdepp` | F over the 10 folds: 96.93 for the default setting, 96.92, 96.96 and 96.95 for the three templates with L1 0.5, 96.83 for the largest with L1 1.0. The pairs with the default: `first only 46 second only 46 p 1.0000`, `34` and `43` with `p 0.3620`, `54` and `61` with `p 0.5760`, `107` and `74` with `p 0.0171`; and with J.DepP `first only 188 second only 203 neither 806 p 0.4790` |
| `chunker_differences.py` | J.DepP as the first and the default chunker as the second. On dev: `boundaries 11428`, wrong 86 and 93, `the two differ on 37 boundaries: only the first right 22, only the second right 15, p 0.3240`, 29 kinds. Over the cross-validation: `boundaries 155432`, wrong 1203 and 1220, `the two differ on 537 boundaries: only the first right 277, only the second right 260, p 0.4899` |
| `model_speed/` | 309,775 bytes; about 295 microseconds to read the file; chunking the train file at about 18,200 sentences per second with the model in memory and 16,600 on the bytes of the file. The times depend on the machine: these are of one core of an AMD Ryzen AI Max+ 395 |
| `parser_experiments.sh final` | With the bunsetsu of the answer 90.09% on dev, 88.66% on test, 88.72% on PUD; from the morphemes 85.55%, 84.72%, 86.11%; 6,304,266 bytes, the same bytes twice |
| `build_model.sh` | The model is 6,304,266 bytes, SHA-256 `53ff5be09de7bd3051751fbaaebd4cc9334936ed9ac053979b8f175263019e55`, on x86_64 Linux with glibc 2.43 and Rust 1.100.1; the same bytes as the model of `parser_experiments.sh final`. The same sources, corpus, toolchain and platform give the same bytes, and the same archive for the same version. Another platform is not known to: the training of the chunker calls `exp` and `ln_1p` of its mathematics library |
| `model_accuracy.py` | The counts of `parser_experiments.sh final`, and `the counts are those of model_accuracy_ipadic.json` |
| `parser_experiments.sh algorithm` and the other stages | Level 1 over the 10 folds of train, such as 88.96% for CaboCha's feature set and 89.21% for the default setting; the README of the crate has the tables |
| `jdepp_parser_cv.sh` | `cv jdepp-0: level 1 89.01 (43944/49372)`, `cv jdepp-2: level 1 86.75 (42829/49372)`, `cv jdepp-3: level 1 88.36 (43627/49372)` |
| `parser_experiments.sh comitative` | `to comitative-default: farther 310/518, with 13/93, next P 325/346, all 44027/49372`, the group `agree` 314, 14, 325 and 44043, the と of 並立助詞 written as 格助詞 302, 15, 323 and 44028; against the defaults, `farther: ... p 0.3877` and `p 0.1849`. The design notes have every number ("A と that is no coordination") |
| `arc_types.py conllu` | On train: `conj: 523`, `before や: nmod 492 of 525` |
| `arc_types.py kinds` | On train: `P: 489, head next 366, farther 123`, `P end と 助詞,並立助詞: 386 of 523`, `P end と 助詞,格助詞: 74 of 1590`, `coordinating や 助詞,並立助詞: P 0 of 514` |
| `arc_types.py estimate` | `ja_gsd-ud-dev.lattice learned, heads of the output: precision 82.1 (32/39) recall 76.2 (32/42) F 79.0`, 76.9 on test and 70.5 on PUD; the design notes have every number ("The type of a dependency") |
| `parser_experiments.sh speed` | About 16,600 sentences per second for parsing and 8,500 for chunking and parsing with the default model; the times depend on the machine |
| `parse_speed.sh <model>` | 543 sentences; about 6,800 sentences per second from the text to the lattice format, about 6 ms to load; the times depend on the machine |
| `filter_speed.sh <model>` | 12,644 tokens in 543 sentences, 20 times; about 2,900,000 tokens per second without the filter and 180,000 with it (7,700 sentences); the filter adds about 5.2 microseconds per token, and making it takes about 5 ms; the times depend on the machine |
| `chunker_experiments.sh --dictionary <name> check` | F over the 10 folds with the settings for IPADIC and with those for UniDic: 97.02 and 97.15 with `unidic`, 97.02 and 97.22 with `unidic-cwj`, 96.94 and 97.08 with `unidic-csj`; the README of the crate has the tables of UniDic CWJ |
| `chunker_experiments.sh --dictionary <name> default` | F on dev, test and PUD: 97.11, 97.11, 98.05 with `unidic`; 96.56, 96.88, 97.83 with `unidic-cwj`; 96.70, 96.91, 97.72 with `unidic-csj`. The chunker has 396,025, 388,688 and 405,170 bytes |
| `parser_experiments.sh --dictionary <name> final` | With the bunsetsu of the answer on dev, test and PUD: 89.69%, 88.74%, 88.70% with `unidic`; 89.35%, 88.91%, 88.52% with `unidic-cwj`; 89.81%, 88.88%, 88.60% with `unidic-csj`. From the morphemes: 85.01%, 84.81%, 86.00%; 84.01%, 84.58%, 85.64%; 84.71%, 84.68%, 85.50%. The same bytes twice |
| `build_model.sh --dictionary <name>` | The models are 6,291,246, 6,286,507 and 6,308,536 bytes, with the dictionaries of the release 7.1.0; each the same bytes as the model of `parser_experiments.sh --dictionary <name> final` |
| `model_accuracy.py --dict <dictionary>` | The counts of `parser_experiments.sh --dictionary <name> final`, and `the counts are those of model_accuracy_<name>.json` |
| `parse_speed.sh --dict <dictionary> <model>` | About 5,300 sentences per second with `unidic`, 4,500 with `unidic-cwj` and 4,500 with `unidic-csj`; about 6 ms to load with each, as the directory of the dictionary is mapped into memory and not read ahead; the times depend on the machine |
| `filter_speed.sh --dict <dictionary> <model>` | The filter adds about 6.3, 6.5 and 6.5 microseconds per token; the times depend on the machine |
| `parser_instances.sh` | Sentences 7,024, 506, 542, 994, as `convert` kept; instances 66,000, 4,881, 5,377, 12,739. The command stops at a tree that does not come back, so four reports mean that every tree did |
| `head_variants/` | The head word on the content head of the corpus: from 85.43% with CaboCha's rule to 96.54% with `Schema::ipadic()` on GSD train; 96.99% on dev, 96.92% on test, 97.45% on PUD |
| `convert_corpora.sh --dictionary <name>` | Bunsetsu boundaries of GSD train on a morpheme boundary: 99.87% with `unidic`, 99.95% with `unidic-cwj`, 99.94% with `unidic-csj`. Bunsetsu written for train: 56,724, 56,763, 56,759 |
| `parser_instances.sh --dictionary <name>` | Sentences as with IPADIC; instances of train 66,528 with `unidic`, 66,618 with `unidic-cwj`, 66,609 with `unidic-csj` |
| `head_variants/ --dict <UniDic CWJ>` | From 82.50% with CaboCha's rule to 97.73% with `Schema::unidic()` on GSD train; 97.61% on dev, 98.02% on test, 98.17% on PUD. The schema on train with `unidic` 97.55%, with `unidic-csj` 97.56%. Not taken: 91.14%, 96.75% and 97.50% on train |
| `compare_dictionaries.py` | Sentences of GSD train with the same morphemes, and with the same part of speech too: `unidic` and `unidic-cwj` 85.88% and 66.06%, `unidic` and `unidic-csj` 86.33% and 62.64%, `unidic-cwj` and `unidic-csj` 88.10% and 73.22% |

## What these scripts do not reproduce

Some numbers of the design notes came from prototypes that are lost, and
nothing here gives them: the learning curve, the bunsetsu boundaries per set of break
characters, the decoding of a CRF++ text model against CaboCha, and the
agreement of the head word for UniDic on the tags of the corpus itself
(`head_variants/` gives it through the output of Lindera). The design
notes mark each of them.

## Keeping them current

A pull request that changes a number these scripts give runs the script
again and updates the design notes and the README of the crate with it.
`head_variants/` checks that its last variant is `Schema::ipadic()`, or
`Schema::unidic()` for a UniDic dictionary, so a change of the schema that
it does not follow stops it.

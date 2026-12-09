# Commands

The Lindera CLI provides three main commands:

- **tokenize** - Perform morphological analysis on text
- **dictionary** - Work with dictionaries, with a subcommand for each operation:
  - **list** - List the morphological analysis dictionaries and their status
  - **download** - Download a pre-built dictionary from the GitHub releases page
  - **build** - Build a dictionary from source CSV files
  - **train** - Train a CRF model from annotated corpus data
  - **export** - Export a trained model to dictionary format
- **dependency** - Analyze bunsetsu dependencies, and train and evaluate the models of the analysis

## Warnings and log messages

Every command writes its results to standard output and the warnings of the Lindera libraries to standard error. For example, when `tokenize` reads more than 32 KiB of text without a sentence delimiter, it cuts the sentence there (see [Sentence Splitting](../lindera/segmenter.md#sentence-splitting)) and warns:

```shell
% head -c 40000 /dev/zero | tr '\0' a | lindera tokenize --dict embedded://ipadic -o wakati > /dev/null
[WARN  lindera_segmenter::segmenter] no sentence delimiter (\n, \t, 。, 、) found within 32768 bytes from offset 0; forcing a sentence boundary to bound lattice size (see https://github.com/lindera/lindera/issues/871)
```

The `RUST_LOG` environment variable selects the messages, for example `RUST_LOG=error` for errors only, and `RUST_LOG_STYLE=never` turns their colors off; see [RUST_LOG](../getting_started/environment_variables.md#rust_log).

## Errors

A command that fails writes the error to standard error and ends with exit code 1. The first line is `Error: LinderaError { kind: <kind>, source: <message> }`, with the kind of the error and its message, which holds the messages of the errors under it. For example, for a dictionary path that does not exist:

```shell
% echo 東京 | lindera tokenize --dict /no/such/dictionary
Error: LinderaError { kind: Parse, source: failed to build tokenizer: LinderaError(kind=Io, source=Dictionary path does not exist: /no/such/dictionary) }
```

Under `Caused by:` come the causes that the message does not hold, such as an error of the system under a message of Lindera, numbered when there are several. A cause that the message holds already is not written again.

## When standard output has no reader

When the program that reads the standard output of a command exits first, as `head` does once it has the lines it wants, the command ends quietly, with exit code 0 and no message:

- `tokenize`, `dictionary list` and `dictionary download` write their result there, so they stop at the first write that has no reader. `tokenize` reads no more of its input. Another error while they write, such as a full disk, is written to standard error, and the exit code is 1.
- `dictionary train` and `dictionary export` only report there on the files they write, so they drop the lines that cannot be written, as the training does with its progress, and write the model or the dictionary files all the same. Standard output never makes them fail.
- `dependency parse`, `dependency evaluate`, `dependency list` and `dependency download` write their result there, and stop at the first write that has no reader, as `tokenize` does. The other subcommands of `dependency` write files, and report on them on standard error.

When standard error has no reader, the commands drop their own messages there in the same way, such as the progress and notices of `dictionary download` and the notices of `dictionary list`, and go on to write their result. When standard error is non-blocking and full, as a parent process that reads it late can leave it, they wait until it takes each message, as the training does with its progress.

Up to v6.2.0, the commands failed instead; see the [migration guide](../migration_v6_to_v7.md#the-commands-end-quietly-when-their-standard-output-has-no-reader).

## tokenize

Perform morphological analysis (tokenization) on Japanese, Chinese, or Korean text using various dictionaries.

### Parameters

- `--dict` / `-d`: Dictionary URI or path (required)
  - File path: `/path/to/dictionary`, such as the path that `lindera dictionary download` prints, or `file:///path/to/dictionary`
  - Embedded: `embedded://ipadic`, `embedded://unidic`, etc.
  - A dictionary name alone, such as `ipadic`, is not accepted, unless a directory of that name exists. The error points to the embedded dictionary and to the directory of the downloaded one:

    ```text
    Error: LinderaError { kind: Args, source: --dict takes a URI or a path, and 'ipadic' names a dictionary: pass embedded://ipadic for the dictionary embedded in the CLI, or the path of a downloaded one, /home/user/.local/share/lindera/dictionaries/ipadic }
    ```

- `--output` / `-o`: Output format (default: mecab)
  - `mecab`: MeCab-compatible format with part-of-speech info
  - `wakati`: Space-separated tokens only, one line per input line (an empty line for a line without tokens)
  - `json`: Detailed JSON format with all token information
- `--user-dict` / `-u`: User dictionary path (optional). An entry whose context ID lies outside the system dictionary's connection matrix is an error (see [Context IDs](../concepts/user_dictionary.md#context-ids)).
- `--mode` / `-m`: Tokenization mode (default: normal)
  - `normal`: Standard tokenization
  - `decompose`: Decompose compound words
- `--char-filter` / `-c`: A character filter, as `<name>` or `<name>:<JSON of its arguments>`. It can be given several times (see [Advanced tokenization with filters](#advanced-tokenization-with-filters))
- `--token-filter` / `-t`: A token filter, in the same two forms. It can be given several times
- `--keep-whitespace`: Keep whitespace tokens in the output. Whitespace then also stays in the lattice, so the other tokens can differ from those of the default output, in which whitespace is dropped and, unless the dictionary's `metadata.json` turns it off (SudachiDict does), skipped in the lattice as MeCab does
- `--disable-skip-whitespace`: Keep whitespace in the lattice as a node of its own (a whitespace dictionary entry or the `SPACE` unknown word) instead of skipping it, while still dropping it from the output (the behavior before v7). With ko-dic, whose connection costs for that node are all zero, every space then resets the connection context. Skipping is on by default for every dictionary whose `metadata.json` does not turn it off (SudachiDict does). No effect with `--keep-whitespace`. See the [Segmenter](../lindera/segmenter.md#whitespace-handling) documentation
- `--max-grouping-len`: Cap on unknown-word grouping, in characters beyond the first (MeCab's `max-grouping-size`; MeCab defaults to 24). The cap is applied at each position: a run (characters that each share a `char.def` category with the one before, as in MeCab) longer than the cap is not grouped there, the single-character candidate (plus the length ladder and dictionary words) remains, and the remaining tail is grouped again once it fits, so no unknown token exceeds cap+1 characters. `0` or omitted: unbounded. See the [Segmenter](../lindera/segmenter.md#unknown-word-grouping) documentation for an example
- `--disable-unknown-word-ladder`: Disable the MeCab/Vibrato-inspired unknown-word length ladder (`char.def`'s `LENGTH` field). Enabled by default. Disabling it leaves out these candidates, as before v6; other changes since then, such as unknown words that start inside a grouped run, still apply. See the [Segmenter](../lindera/segmenter.md#unknown-word-grouping) documentation
- `--break-characters <CHARS>`: Break characters, each character of `CHARS` (default: `・`). No unknown word crosses a boundary between a break character and another character, in any mode, and in decompose mode no system-dictionary word does either; user-dictionary words and words of break characters only stay. See the [Segmenter](../lindera/segmenter.md#break-characters) documentation
- `--disable-break-characters`: Use no break characters, which gives MeCab's segmentation: with a dictionary whose `char.def` puts `・` in the katakana category (IPADIC and UniDic do, SudachiDict does not; the JUMAN dictionary puts it with the digits, and a number then runs through it, as in `66・0`), an unknown katakana word runs through `・` (`レノン・ジョン` stays one word), while a dictionary word before it still ends there (`ジョン・レノン` splits). Cannot be combined with `--break-characters`
- `--disable-space-penalty`: Disable the left-space penalty (mecab-ko's `left-space-penalty-factor`) that a dictionary shipping rules in its `metadata.json` applies by default (ko-dic ships mecab-ko-dic's). A candidate that starts right after whitespace and whose first part-of-speech tag is listed gets the cost added; disabling it together with `--disable-skip-whitespace` turns off both changes since v6.0 in how Korean is read around spaces (this penalty and whitespace skipping), but not the other output changes since then, such as the split of punctuation runs like `."`. See the [Segmenter](../lindera/segmenter.md#left-space-penalty-korean) documentation
- `--space-penalty-rules`: Use explicit left-space penalty rules as JSON instead of the dictionary's, e.g. `'{"rules":[{"pos":["JKS","JX"],"cost":6000}]}'`. Mutually exclusive with `--disable-space-penalty`
- `--mmap`: Use memory-mapped file loading for the dictionary directory's word list. Ignored for `embedded://` dictionaries and when the `mmap` feature is disabled. Rebuilding or truncating the dictionary directory while a process holds it mapped can cause a SIGBUS on the next lookup.
- `--nbest` / `-N`: Number of N-best results to return (default: 1). When set to 2 or more, N-best output is enabled.
- `--nbest-unique`: Deduplicate N-best results by removing paths that produce the same segmentation: each result is the cheapest path of its word boundaries.
- `--nbest-cost-threshold`: Maximum cost difference from the best result. Only results with cost within `best_cost + threshold` are returned; both costs are totals over the whole input line.
- `--max-threads`: Number of threads that tokenize, 1 or more (default: 1). The output is the same for every number. See [Tokenizing on several threads](#tokenizing-on-several-threads)
- Input file: Optional file path (default: stdin). The input is read line by line, and each line is tokenized on its own. Only the line terminator (`\n`, or `\r\n`) is removed: whitespace at the start or end of a line is handled as elsewhere in the line (spaces and tabs, which are `SPACE` characters, are skipped and dropped from the output; U+3000 is a token with IPADIC, IPADIC-NEologd and UniDic), and the byte offsets in the JSON output index the line. Unlike MeCab, which outputs the `\r` of a CRLF line as an unknown word, Lindera removes it

### Basic usage

```bash
# Tokenize text using a dictionary directory
echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict /path/to/dictionary

# Tokenize text using embedded dictionary
echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict embedded://ipadic

# Tokenize with different output format
echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict embedded://ipadic \
  --output json

# Tokenize text from file
lindera tokenize \
  --dict /path/to/dictionary \
  --output wakati \
  input.txt
```

### Examples with external dictionaries

#### Tokenize with external IPADIC (Japanese dictionary)

```shell
% echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict /tmp/lindera-ipadic-2.7.0-20250920
```

```text
日本語  名詞,一般,*,*,*,*,日本語,ニホンゴ,ニホンゴ
の      助詞,連体化,*,*,*,*,の,ノ,ノ
形態素  名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ
解析    名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ
を      助詞,格助詞,一般,*,*,*,を,ヲ,ヲ
行う    動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
こと    名詞,非自立,一般,*,*,*,こと,コト,コト
が      助詞,格助詞,一般,*,*,*,が,ガ,ガ
でき    動詞,自立,*,*,一段,連用形,できる,デキ,デキ
ます    助動詞,*,*,*,特殊・マス,基本形,ます,マス,マス
。      記号,句点,*,*,*,*,。,。,。
EOS
```

#### Tokenize with external IPADIC Neologd (Japanese dictionary)

```shell
% echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict /tmp/lindera-ipadic-neologd-0.0.7-20200820
```

```text
日本語  名詞,一般,*,*,*,*,日本語,ニホンゴ,ニホンゴ
の      助詞,連体化,*,*,*,*,の,ノ,ノ
形態素解析      名詞,固有名詞,一般,*,*,*,形態素解析,ケイタイソカイセキ,ケイタイソカイセキ
を      助詞,格助詞,一般,*,*,*,を,ヲ,ヲ
行う    動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
こと    名詞,非自立,一般,*,*,*,こと,コト,コト
が      助詞,格助詞,一般,*,*,*,が,ガ,ガ
でき    動詞,自立,*,*,一段,連用形,できる,デキ,デキ
ます    助動詞,*,*,*,特殊・マス,基本形,ます,マス,マス
。      記号,句点,*,*,*,*,。,。,。
EOS
```

#### Tokenize with external UniDic (Japanese dictionary)

```shell
% echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict /tmp/lindera-unidic-2.1.2
```

```text
日本    名詞,固有名詞,地名,国,*,*,ニッポン,日本,日本,ニッポン,日本,ニッポン,固,*,*,*,*
語      名詞,普通名詞,一般,*,*,*,ゴ,語,語,ゴ,語,ゴ,漢,*,*,*,*
の      助詞,格助詞,*,*,*,*,ノ,の,の,ノ,の,ノ,和,*,*,*,*
形態    名詞,普通名詞,一般,*,*,*,ケイタイ,形態,形態,ケータイ,形態,ケータイ,漢,*,*,*,*
素      接尾辞,名詞的,一般,*,*,*,ソ,素,素,ソ,素,ソ,漢,*,*,*,*
解析    名詞,普通名詞,サ変可能,*,*,*,カイセキ,解析,解析,カイセキ,解析,カイセキ,漢,*,*,*,*
を      助詞,格助詞,*,*,*,*,ヲ,を,を,オ,を,オ,和,*,*,*,*
行う    動詞,一般,*,*,五段-ワア行,連体形-一般,オコナウ,行う,行う,オコナウ,行う,オコナウ,和,*,*,*,*
こと    名詞,普通名詞,一般,*,*,*,コト,事,こと,コト,こと,コト,和,コ濁,基本形,*,*
が      助詞,格助詞,*,*,*,*,ガ,が,が,ガ,が,ガ,和,*,*,*,*
でき    動詞,非自立可能,*,*,上一段-カ行,連用形-一般,デキル,出来る,でき,デキ,できる,デキル,和,*,*,*,*
ます    助動詞,*,*,*,助動詞-マス,終止形-一般,マス,ます,ます,マス,ます,マス,和,*,*,*,*
。      補助記号,句点,*,*,*,*,,。,。,,。,,記号,*,*,*,*
EOS
```

#### Tokenize with external ko-dic (Korean dictionary)

```shell
% echo "한국어의형태해석을실시할수있습니다." | lindera tokenize \
  --dict /tmp/lindera-ko-dic-2.1.1-20180720
```

```text
한국어  NNG,*,F,한국어,Compound,*,*,한국/NNG/*+어/NNG/*
의      JKG,*,F,의,*,*,*,*
형태    NNG,*,F,형태,*,*,*,*
해석    NNG,행위,T,해석,*,*,*,*
을      JKO,*,T,을,*,*,*,*
실시    NNG,행위,F,실시,*,*,*,*
할      XSV+ETM,*,T,할,Inflect,XSV,ETM,하/XSV/*+ᆯ/ETM/*
수      NNB,*,F,수,*,*,*,*
있      VV,*,T,있,*,*,*,*
습니다  EF,*,F,습니다,*,*,*,*
.       SF,*,*,*,*,*,*,*
EOS
```

#### Tokenize with external CC-CEDICT (Chinese dictionary)

```shell
% echo "可以进行中文形态学分析。" | lindera tokenize \
  --dict /tmp/lindera-cc-cedict-0.1.0-20261021
```

```text
可以    *,*,*,*,ke3 yi3,可以,可以,can/may/possible/able to/not bad/pretty good/
进行    *,*,*,*,jin4 xing2,進行,进行,to advance/to conduct/underway/in progress/to do/to carry out/to carry on/to execute/
中文    *,*,*,*,Zhong1 wen2,中文,中文,Chinese language/
形态学  *,*,*,*,xing2 tai4 xue2,形態學,形态学,morphology (in biology or linguistics)/
分析    *,*,*,*,fen1 xi1,分析,分析,to analyze/analysis/CL:個|个[ge4]/
。      *,*,*,*,*,*,*,*
EOS
```

#### Tokenize with external Jieba (Chinese dictionary)

```shell
% echo "可以进行中文形态学分析。" | lindera tokenize \
  --dict /tmp/lindera-jieba-0.1.3
```

### Examples with embedded dictionaries

Lindera can include dictionaries directly in the binary when built with specific feature flags. This allows tokenization without external dictionary files.

#### Tokenize with embedded IPADIC (Japanese dictionary)

```shell
% echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict embedded://ipadic
```

```text
日本語  名詞,一般,*,*,*,*,日本語,ニホンゴ,ニホンゴ
の      助詞,連体化,*,*,*,*,の,ノ,ノ
形態素  名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ
解析    名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ
を      助詞,格助詞,一般,*,*,*,を,ヲ,ヲ
行う    動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
こと    名詞,非自立,一般,*,*,*,こと,コト,コト
が      助詞,格助詞,一般,*,*,*,が,ガ,ガ
でき    動詞,自立,*,*,一段,連用形,できる,デキ,デキ
ます    助動詞,*,*,*,特殊・マス,基本形,ます,マス,マス
。      記号,句点,*,*,*,*,。,。,。
EOS
```

NOTE: To include IPADIC dictionary in the binary, you must build with the `--features=embed-ipadic` option.

#### Tokenize with embedded UniDic (Japanese dictionary)

```shell
% echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict embedded://unidic
```

```text
日本    名詞,固有名詞,地名,国,*,*,ニッポン,日本,日本,ニッポン,日本,ニッポン,固,*,*,*,*
語      名詞,普通名詞,一般,*,*,*,ゴ,語,語,ゴ,語,ゴ,漢,*,*,*,*
の      助詞,格助詞,*,*,*,*,ノ,の,の,ノ,の,ノ,和,*,*,*,*
形態    名詞,普通名詞,一般,*,*,*,ケイタイ,形態,形態,ケータイ,形態,ケータイ,漢,*,*,*,*
素      接尾辞,名詞的,一般,*,*,*,ソ,素,素,ソ,素,ソ,漢,*,*,*,*
解析    名詞,普通名詞,サ変可能,*,*,*,カイセキ,解析,解析,カイセキ,解析,カイセキ,漢,*,*,*,*
を      助詞,格助詞,*,*,*,*,ヲ,を,を,オ,を,オ,和,*,*,*,*
行う    動詞,一般,*,*,五段-ワア行,連体形-一般,オコナウ,行う,行う,オコナウ,行う,オコナウ,和,*,*,*,*
こと    名詞,普通名詞,一般,*,*,*,コト,事,こと,コト,こと,コト,和,コ濁,基本形,*,*
が      助詞,格助詞,*,*,*,*,ガ,が,が,ガ,が,ガ,和,*,*,*,*
でき    動詞,非自立可能,*,*,上一段-カ行,連用形-一般,デキル,出来る,でき,デキ,できる,デキル,和,*,*,*,*
ます    助動詞,*,*,*,助動詞-マス,終止形-一般,マス,ます,ます,マス,ます,マス,和,*,*,*,*
。      補助記号,句点,*,*,*,*,,。,。,,。,,記号,*,*,*,*
EOS
```

NOTE: To include UniDic dictionary in the binary, you must build with the `--features=embed-unidic` option.

#### Tokenize with embedded IPADIC NEologd (Japanese dictionary)

```shell
% echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict embedded://ipadic-neologd
```

```text
日本語  名詞,一般,*,*,*,*,日本語,ニホンゴ,ニホンゴ
の      助詞,連体化,*,*,*,*,の,ノ,ノ
形態素解析      名詞,固有名詞,一般,*,*,*,形態素解析,ケイタイソカイセキ,ケイタイソカイセキ
を      助詞,格助詞,一般,*,*,*,を,ヲ,ヲ
行う    動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
こと    名詞,非自立,一般,*,*,*,こと,コト,コト
が      助詞,格助詞,一般,*,*,*,が,ガ,ガ
でき    動詞,自立,*,*,一段,連用形,できる,デキ,デキ
ます    助動詞,*,*,*,特殊・マス,基本形,ます,マス,マス
。      記号,句点,*,*,*,*,。,。,。
EOS
```

NOTE: To include UniDic dictionary in the binary, you must build with the `--features=embed-ipadic-neologd` option.

#### Tokenize with embedded ko-dic (Korean dictionary)

```shell
% echo "한국어의형태해석을실시할수있습니다." | lindera tokenize \
  --dict embedded://ko-dic
```

```text
한국어  NNG,*,F,한국어,Compound,*,*,한국/NNG/*+어/NNG/*
의      JKG,*,F,의,*,*,*,*
형태    NNG,*,F,형태,*,*,*,*
해석    NNG,행위,T,해석,*,*,*,*
을      JKO,*,T,을,*,*,*,*
실시    NNG,행위,F,실시,*,*,*,*
할      XSV+ETM,*,T,할,Inflect,XSV,ETM,하/XSV/*+ᆯ/ETM/*
수      NNB,*,F,수,*,*,*,*
있      VV,*,T,있,*,*,*,*
습니다  EF,*,F,습니다,*,*,*,*
.       SF,*,*,*,*,*,*,*
EOS
```

NOTE: To include ko-dic dictionary in the binary, you must build with the `--features=embed-ko-dic` option.

#### Tokenize with embedded CC-CEDICT (Chinese dictionary)

```shell
% echo "可以进行中文形态学分析。" | lindera tokenize \
  --dict embedded://cc-cedict
```

```text
可以    *,*,*,*,ke3 yi3,可以,可以,can/may/possible/able to/not bad/pretty good/
进行    *,*,*,*,jin4 xing2,進行,进行,to advance/to conduct/underway/in progress/to do/to carry out/to carry on/to execute/
中文    *,*,*,*,Zhong1 wen2,中文,中文,Chinese language/
形态学  *,*,*,*,xing2 tai4 xue2,形態學,形态学,morphology (in biology or linguistics)/
分析    *,*,*,*,fen1 xi1,分析,分析,to analyze/analysis/CL:個|个[ge4]/
。      *,*,*,*,*,*,*,*
EOS
```

NOTE: To include CC-CEDICT dictionary in the binary, you must build with the `--features=embed-cc-cedict` option.

#### Tokenize with embedded Jieba (Chinese dictionary)

```shell
% echo "可以进行中文形态学分析。" | lindera tokenize \
  --dict embedded://jieba
```

NOTE: To include Jieba dictionary in the binary, you must build with the `--features=embed-jieba` option.

### User dictionary examples

Lindera supports user dictionaries to add custom words alongside system dictionaries. User dictionaries can be in CSV or binary format.

#### Use user dictionary (CSV format)

```shell
% echo "東京スカイツリーの最寄り駅はとうきょうスカイツリー駅です" | lindera tokenize \
  --dict embedded://ipadic \
  --user-dict ./resources/user_dict/ipadic_simple_userdic.csv
```

```text
東京スカイツリー        カスタム名詞,*,*,*,*,*,東京スカイツリー,トウキョウスカイツリー,*
の      助詞,連体化,*,*,*,*,の,ノ,ノ
最寄り駅        名詞,一般,*,*,*,*,最寄り駅,モヨリエキ,モヨリエキ
は      助詞,係助詞,*,*,*,*,は,ハ,ワ
とうきょうスカイツリー駅        カスタム名詞,*,*,*,*,*,とうきょうスカイツリー駅,トウキョウスカイツリーエキ,*
です    助動詞,*,*,*,特殊・デス,基本形,です,デス,デス
EOS
```

#### Use user dictionary (Binary format)

```shell
% echo "東京スカイツリーの最寄り駅はとうきょうスカイツリー駅です" | lindera tokenize \
  --dict /tmp/lindera-ipadic-2.7.0-20250920 \
  --user-dict ./resources/user_dict/ipadic_simple_userdic.bin
```

```text
東京スカイツリー        カスタム名詞,*,*,*,*,*,東京スカイツリー,トウキョウスカイツリー,*
の      助詞,連体化,*,*,*,*,の,ノ,ノ
最寄り駅        名詞,一般,*,*,*,*,最寄り駅,モヨリエキ,モヨリエキ
は      助詞,係助詞,*,*,*,*,は,ハ,ワ
とうきょうスカイツリー駅        カスタム名詞,*,*,*,*,*,とうきょうスカイツリー駅,トウキョウスカイツリーエキ,*
です    助動詞,*,*,*,特殊・デス,基本形,です,デス,デス
EOS
```

### Tokenization modes

Lindera provides two tokenization modes: `normal` and `decompose`.

#### Normal mode (default)

Tokenizes faithfully based on words registered in the dictionary:

```shell
% echo "関西国際空港限定トートバッグ" | lindera tokenize \
  --dict embedded://ipadic \
  --mode normal
```

```text
関西国際空港    名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定    名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ    名詞,一般,*,*,*,*,*,*,*
EOS
```

#### Decompose mode

Tokenizes compound noun words additionally:

```shell
% echo "関西国際空港限定トートバッグ" | lindera tokenize \
  --dict embedded://ipadic \
  --mode decompose
```

```text
関西    名詞,固有名詞,地域,一般,*,*,関西,カンサイ,カンサイ
国際    名詞,一般,*,*,*,*,国際,コクサイ,コクサイ
空港    名詞,一般,*,*,*,*,空港,クウコウ,クーコー
限定    名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ    名詞,一般,*,*,*,*,*,*,*
EOS
```

### Output formats

Lindera provides three output formats: `mecab`, `wakati` and `json`.

#### MeCab format (default)

Outputs results in MeCab-compatible format with part-of-speech information:

```shell
% echo "お待ちしております。" | lindera tokenize \
  --dict embedded://ipadic \
  --output mecab
```

```text
お待ち  名詞,サ変接続,*,*,*,*,お待ち,オマチ,オマチ
し  動詞,自立,*,*,サ変・スル,連用形,する,シ,シ
て  助詞,接続助詞,*,*,*,*,て,テ,テ
おり  動詞,非自立,*,*,五段・ラ行,連用形,おる,オリ,オリ
ます  助動詞,*,*,*,特殊・マス,基本形,ます,マス,マス
。  記号,句点,*,*,*,*,。,。,。
EOS
```

#### Wakati format

Outputs only the token text separated by spaces, one line per input line (or per result with `-N`). A line without tokens, such as an empty line or a line of spaces, gives an empty line, as in MeCab:

```shell
% echo "お待ちしております。" | lindera tokenize \
  --dict embedded://ipadic \
  --output wakati
```

```text
お待ち し て おり ます 。
```

#### JSON format

Outputs detailed token information in JSON format:

```shell
% echo "お待ちしております。" | lindera tokenize \
  --dict embedded://ipadic \
  --output json
```

```json
[
  {
    "base_form": "お待ち",
    "byte_end": 9,
    "byte_start": 0,
    "conjugation_form": "*",
    "conjugation_type": "*",
    "part_of_speech": "名詞",
    "part_of_speech_subcategory_1": "サ変接続",
    "part_of_speech_subcategory_2": "*",
    "part_of_speech_subcategory_3": "*",
    "pronunciation": "オマチ",
    "reading": "オマチ",
    "surface": "お待ち",
    "word_id": 14698
  },
  ...
]
```

`byte_start`, `byte_end` and `word_id` are numbers. The fields of the dictionary's schema are strings, with the text the dictionary has, even when it looks like a number: UniDic CWJ's `lexicon_id`, for example, goes beyond what a reader that holds numbers as doubles, such as JavaScript's `JSON.parse`, reads exactly, and comes back as written. Convert a field where you need a number.

### N-Best tokenization

Lindera supports N-Best tokenization, which returns the top N tokenization candidates ordered by cost (lower cost = better). This is based on the Forward-DP Backward-A\* algorithm, compatible with MeCab's N-Best implementation.

A line is cut into sentences at `\t`, `。` and `、`, but the context is carried across `、` and `。`, so the candidates for a line without a tab are the N best segmentations of the whole line (for the few exceptions, see [Sentence Splitting](../lindera/segmenter.md#sentence-splitting)). A tab ends a segment: a line with tabs is searched segment by segment, and its candidates are the N cheapest combinations of one path per segment. Every candidate segments the whole line.

#### Basic N-Best example

```shell
% echo "すもももももももものうち" | lindera tokenize \
  --dict embedded://ipadic \
  -N 3
```

```text
NBEST 1 (cost=21245)
すもも  名詞,一般,*,*,*,*,すもも,スモモ,スモモ
も      助詞,係助詞,*,*,*,*,も,モ,モ
もも    名詞,一般,*,*,*,*,もも,モモ,モモ
も      助詞,係助詞,*,*,*,*,も,モ,モ
もも    名詞,一般,*,*,*,*,もも,モモ,モモ
の      助詞,連体化,*,*,*,*,の,ノ,ノ
うち    名詞,非自立,副詞可能,*,*,*,うち,ウチ,ウチ
EOS
NBEST 2 (cost=24541)
すもも  名詞,一般,*,*,*,*,すもも,スモモ,スモモ
もも    名詞,一般,*,*,*,*,もも,モモ,モモ
も      助詞,係助詞,*,*,*,*,も,モ,モ
もも    名詞,一般,*,*,*,*,もも,モモ,モモ
も      助詞,係助詞,*,*,*,*,も,モ,モ
の      助詞,連体化,*,*,*,*,の,ノ,ノ
うち    名詞,非自立,副詞可能,*,*,*,うち,ウチ,ウチ
EOS
NBEST 3 (cost=24541)
すもも  名詞,一般,*,*,*,*,すもも,スモモ,スモモ
も      助詞,係助詞,*,*,*,*,も,モ,モ
もも    名詞,一般,*,*,*,*,もも,モモ,モモ
もも    名詞,一般,*,*,*,*,もも,モモ,モモ
も      助詞,係助詞,*,*,*,*,も,モ,モ
の      助詞,連体化,*,*,*,*,の,ノ,ノ
うち    名詞,非自立,副詞可能,*,*,*,うち,ウチ,ウチ
EOS
```

Results 2 and 3 are different segmentations with the same cost (24541).

#### N-Best with unique results

When the same segmentation appears in multiple paths (differing only in the dictionary entries of their words, such as their parts of speech), use `--nbest-unique` to deduplicate. Each result is then the cheapest path of its word boundaries, and the search does not go through the other paths, which can be millions for a short line:

```shell
% echo "営業部長谷川です" | lindera tokenize \
  --dict embedded://ipadic \
  -N 5 --nbest-unique -o wakati
```

```text
NBEST 1 (cost=15760)
営業 部長 谷川 です
NBEST 2 (cost=17747)
営業 部 長谷川 です
NBEST 3 (cost=18365)
営業 部 長谷 川 です
NBEST 4 (cost=21125)
営業 部 長 谷川 です
NBEST 5 (cost=22259)
営業 部長 谷 川 です
```

#### N-Best with cost threshold

Use `--nbest-cost-threshold` to limit results to paths within a certain cost range of the best path:

```shell
% echo "営業部長谷川です" | lindera tokenize \
  --dict embedded://ipadic \
  -N 10 --nbest-unique --nbest-cost-threshold 5000 -o wakati
```

```text
NBEST 1 (cost=15760)
営業 部長 谷川 です
NBEST 2 (cost=17747)
営業 部 長谷川 です
NBEST 3 (cost=18365)
営業 部 長谷 川 です
```

Only 3 results are returned: the 4th result of the example above costs 21125, which exceeds `15760 + 5000 = 20760`.

### Tokenizing on several threads

`--max-threads N` with `N` of 2 or more tokenizes the lines of the input on `N` threads. Every line is still tokenized on its own, by a tokenizer with the same settings, and the output is written in input order, so it is the same, byte for byte, as on one thread, in every output format, with N-best and with filters:

```bash
lindera tokenize --dict embedded://ipadic --max-threads 8 large.txt > large.mecab
```

- One more thread reads the input, in chunks of whole lines, and the output of a chunk is written once the output of the chunks before it is. The chunks read but not yet written are bounded (2 per tokenizing thread), and so is the memory they take.
- Every tokenizing thread holds its own copy of the user dictionary, if any; the system dictionary is shared.
- As on one thread, the output is buffered: a line that cannot be read (not UTF-8) or tokenized ends the command with exit code 1 after the output of the lines before it, and a standard output without a reader ends it with exit code 0, without reading the rest of the input.
- A warning, such as the one of a [forced sentence cut](../lindera/segmenter.md#sentence-splitting), comes from the thread that tokenizes its line, so the warnings of several lines can reach stderr in another order than their lines.
- The default is 1, unlike the default of `lindera dictionary train --max-threads` (the number of CPU cores), so that the CPU use and the memory of existing scripts stay as they were. A short input gains nothing from more threads.

### Advanced tokenization with filters

Lindera provides an analytical framework that combines character filters, tokenizers, and token filters for advanced text processing. Filters are configured using JSON.

```shell
% echo "すもももももももものうち" | lindera tokenize \
  --dict embedded://ipadic \
  --char-filter 'unicode_normalize:{"kind":"nfkc"}' \
  --token-filter 'japanese_keep_tags:{"tags":["名詞,一般"]}'
```

```text
すもも  名詞,一般,*,*,*,*,すもも,スモモ,スモモ
もも    名詞,一般,*,*,*,*,もも,モモ,モモ
もも    名詞,一般,*,*,*,*,もも,モモ,モモ
EOS
```

A filter is written as `<name>:<JSON of its arguments>`. A filter that needs no argument is written by its name alone, which is the same as `<name>:{}`. Lindera 7.1 and earlier need the `:{}`.

```shell
% echo "走った" | lindera tokenize --dict embedded://ipadic --output wakati \
  --token-filter japanese_base_form
```

```text
走る た
```

A filter that requires an argument gives its own error for its name alone (`tags is required` for `japanese_keep_tags`). A flag that ends with its `:`, and arguments that are not JSON, are errors that name the flag:

```text
Error: LinderaError { kind: Args, source: token filter `japanese_base_form:`: nothing follows the `:` of the filter japanese_base_form; write `japanese_base_form` for no arguments, or `japanese_base_form:{"key": value}` }
Error: LinderaError { kind: Args, source: token filter `length:{min}`: the arguments of the filter length are not JSON (key must be a string at line 1 column 2); write `length` for no arguments, or `length:{"key": value}` }
```

## dictionary

Works with dictionaries. From 7.1.0 on, the operations on dictionaries are subcommands of one command:

```text
lindera dictionary <SUBCOMMAND>
```

| Subcommand | What it does |
| --- | --- |
| [`list`](#list) | Lists the dictionaries in place and those embedded in the binary |
| [`download`](#download) | Downloads a pre-built dictionary from the GitHub releases page |
| [`build`](#build) | Builds a dictionary from source CSV files |
| [`train`](#train) | Trains a CRF model from annotated corpus data |
| [`export`](#export) | Exports a trained model to dictionary format |

`list`, `download` and `build` are in every build, and `train` and `export` in a build with the `train` feature, which is in the default build.

### Deprecated names

Up to v7.0.0 the five were subcommands of `lindera` itself: `lindera list`, `lindera download`, `lindera build`, `lindera train` and `lindera export`. Those names still run: each does what the new command does, with the same options, the same standard output and the same exit code, after one line on stderr:

```text
Warning: `lindera build` is deprecated and will be removed in v8.0.0; use `lindera dictionary build` instead
```

`lindera --help` does not list them, and they are removed in v8.0.0. A command line with an argument that is rejected before the command runs, such as an unknown option, ends with that message alone, without the warning.

### list

List the dictionaries that `--dict` can take: those embedded in the binary (via the `embed-*` feature flags) and those in the dictionaries directory, where `lindera dictionary download` puts them, each with the version of Lindera that built it.

#### List parameters

This command takes no arguments. It looks for dictionaries in the directory named by `LINDERA_DICTIONARIES_DIR`, as `lindera dictionary download` does (see [Storage location](#storage-location)).

#### List usage

```shell
% lindera dictionary list
```

```text
Skipped /home/user/.local/share/lindera/dictionaries/6.2.0: not a dictionary (no metadata.json) and not a model (no model.json)
NAME    VERSION  STATUS  DICT
ipadic  7.4.0    ok      embedded://ipadic
ipadic  7.4.0    ok      /home/user/.local/share/lindera/dictionaries/ipadic
```

The table, on stdout, has one dictionary per line: the embedded dictionaries first, then the subdirectories of the dictionaries directory, by name.

- `NAME` is the kind of the embedded dictionary, or the name of the directory.
- `VERSION` is the version of Lindera that built the dictionary (`lindera_version` in its `metadata.json`), or `unknown` for a dictionary built before v7.0.0.
- `STATUS` is `ok`; `incomplete` when required files are missing (download it again with `lindera dictionary download <name> --force`); or `other version` when another version of Lindera built the dictionary, or one that does not say (for a downloadable dictionary, `lindera dictionary download <name>` replaces it).
- `DICT` is the value to pass to `--dict`.

The models of the dependency parser, which are installed in the same directory, are not in this table: [`lindera dependency list`](#models-of-the-dependency-parser) shows them.

Messages go to stderr: a subdirectory with neither `metadata.json` nor `model.json`, such as the `6.2.0/` above, where a CLI before v7.0.0 put its downloads, is skipped with a line, and a dictionaries directory without dictionaries is reported with a hint to run `lindera dictionary download`. Entries whose name starts with `.` are skipped silently.

### download

Download the pre-built dictionary archive matching the CLI version from the [GitHub releases page](https://github.com/lindera/lindera/releases) and install it in the dictionaries directory. The model of the dependency parser, which a release publishes next to the dictionaries, is downloaded with `lindera dependency download`: see [Downloading the model of the dependency parser](#downloading-the-model-of-the-dependency-parser).

#### Download parameters

- Name (required): a dictionary, one of `ipadic`, `ipadic-neologd`, `unidic`, `unidic-cwj`, `unidic-csj`, `sudachidict`, `jumandic`, `ko-dic`, `cc-cedict`, `jieba`
- `--force`: Re-download and replace the dictionary even when the CLI's version built it

#### Storage location

`lindera dictionary download <name>` installs the dictionary in `<dictionaries directory>/<name>/` and prints that path, the value to pass to `--dict`. The `LINDERA_DICTIONARIES_DIR` environment variable names the dictionaries directory, by default `lindera/dictionaries` in the OS's local data directory; see [LINDERA_DICTIONARIES_DIR](../getting_started/environment_variables.md#lindera_dictionaries_dir) for the default location on each OS and for `LINDERA_DATA_DIR`, the variable before v7.0.0.

A complete dictionary already in place is kept when the CLI's version built it, as the `lindera_version` of its `metadata.json` says. When another version of Lindera built it, or its `metadata.json` does not say, as for a dictionary built before v7.0.0, `lindera dictionary download` downloads it again without `--force`, and says so on stderr, for example `Downloaded dictionary 'ipadic', replacing the one built by an unknown version of Lindera`.

#### Download usage

```shell
% lindera dictionary download ipadic
```

```text
Downloading https://github.com/lindera/lindera/releases/download/v7.4.0/lindera-ipadic-7.4.0.zip
Downloaded dictionary 'ipadic'
/home/user/.local/share/lindera/dictionaries/ipadic
```

On a terminal, a progress line follows the first line. The installed path is printed to stdout (progress and notices go to stderr), also when the dictionary is already there, so it can be captured in scripts and passed to `tokenize`:

```shell
% DICT_DIR=$(lindera dictionary download ipadic)
% echo "日本語の形態素解析を行うことができます。" | lindera tokenize --dict "$DICT_DIR"
```

Notes:

- The archive version always matches the CLI version; running a development build whose version has no published release yet fails with HTTP 404.
- Integrity is verified via the HTTPS transport and the ZIP archive's built-in per-file CRC32 checksums.
- The largest dictionary (`ipadic-neologd`) is a ~305 MB download and requires roughly twice that amount of free disk space during extraction.

### build

Build (compile) a morphological analysis dictionary from source CSV files for use with Lindera.

#### Build parameters

- `--src` / `-s`: Source directory containing dictionary CSV files (or single CSV file for user dictionary)
- `--dest` / `-d`: Destination directory for compiled dictionary output
- `--metadata` / `-m`: Metadata configuration file (metadata.json) that defines dictionary structure
- `--user` / `-u`: Build user dictionary instead of system dictionary (optional flag)
- `--system-dict`: The system dictionary the user dictionary is for, as a URI or a directory path, the forms `tokenize --dict` accepts (optional; only with `--user`). The build then checks every row's context IDs against its connection matrix (see [Context ID check](#context-id-check))
- `--context-id-freq` / `-f`: Context-ID access-frequency file used to reorder connection-cost IDs (optional; only meaningful when the dictionary's `metadata.json` sets `connection_id_mapping: true`)

#### Dictionary types

##### System dictionary

A full morphological analysis dictionary containing:

- Lexicon entries (word definitions)
- Connection cost matrix
- Unknown word handling rules
- Character type definitions

##### User dictionary

A supplementary dictionary for custom words that works alongside a system dictionary.

#### Context ID check

When it builds a system dictionary, `lindera dictionary build` checks that every context ID lies inside the connection matrix, as MeCab's `mecab-dict-index` does. In every `lex.csv` row and `unk.def` line, the right context ID must be below the first value of the `matrix.def` header, and the left context ID below the second. A dictionary that breaks this fails to build, with an error that names the file, the line, the ID and the matrix size. For example, with a 2 x 2 `matrix.def` and a `lex.csv` whose second row has the right context ID 2:

```text
Error: LinderaError { kind: Content, source: ./dict-source/lex.csv: line 2: right context id 2 is out of range for the connection matrix (matrix.def size 2 2; right context ids must be below 2) }
```

- If the dictionary's `metadata.json` sets `skip_invalid_cost_or_id` to `true`, such a `lex.csv` row is dropped instead, with a warning on standard error (see [Warnings and log messages](#warnings-and-log-messages)). An `unk.def` line is always checked.
- A `matrix.def` row whose IDs fall outside its axes is an error too, and so is an `unk.def` line with fewer than four fields.
- A user dictionary (`--user`) is checked only when `--system-dict` names the system dictionary it is for, as described below.

With `--system-dict`, `lindera dictionary build --user` checks every row of the user dictionary against the connection matrix of that system dictionary, with the same bounds. A simple row is checked with the default context IDs of `metadata.json` (`default_left_context_id` and `default_right_context_id`). The first row outside the matrix fails the build, with an error that names its CSV line and surface, and no `.bin` file is written. For example, against IPADIC's 1316 x 1316 matrix, with a `userdic.csv` whose second row has the left context ID 60000:

```text
% lindera dictionary build --src ./userdic.csv --dest ./user_dict --metadata ./lindera-ipadic/metadata.json --user --system-dict embedded://ipadic
Error: LinderaError { kind: Content, source: user dictionary line 2 (surface: '東京スカイツリー'): left context id 60000 is out of range for the connection matrix (matrix.def size 1316 1316; left context ids must be below 1316) }
```

Without `--system-dict`, the build does not know the system dictionary, and the user dictionary builds. `lindera tokenize --user-dict` then checks it against the system dictionary and fails with an error that names the first entry outside the matrix by its word id (see [Context IDs](../concepts/user_dictionary.md#context-ids)). A `.csv` given to `lindera tokenize --user-dict` is built for the system dictionary of `--dict` as it is loaded, so its error names the CSV line and surface, as with `--system-dict`.

#### Cells missing from matrix.def

A `matrix.def` does not have to list every cell. `lindera dictionary build` gives a cell that it leaves out the cost 0, as MeCab's `mecab-dict-index` does. Up to v6.2.0, such a cell cost 32767 (`i16::MAX`), which made the connection very expensive. For example, with the following `matrix.def`, the connections from the right context ID 1 to the left context IDs 0 and 1 cost 10 and 20, and the other seven cells cost 0:

```text
3 3
1 0 10
1 1 20
```

The bundled dictionaries and the `matrix.def` that `lindera dictionary export` writes list every cell, so this rule does not change them.

#### char.def and unk.def check

When it builds a system dictionary, `lindera dictionary build` also checks `char.def` and `unk.def` against each other, as `mecab-dict-index` does:

- A range line of `char.def` names only categories defined on an earlier line.
- Each category is defined once.
- Every `unk.def` line names a category that `char.def` defines.
- Every `char.def` category has at least one `unk.def` line.

A dictionary that breaks one of these fails to build, with an error that names the file, the category and, except for a category without an `unk.def` line, the line. Such a dictionary used to build, and then `lindera tokenize` panicked on a character of an undefined category, gave some categories the settings of others, stopped its output before a character that no word or unknown word covers, or ignored the `unk.def` line. For example, with a `char.def` that defines the `SPACE` category and an `unk.def` that has no `SPACE` line:

```text
Error: LinderaError { kind: Content, source: ./dict-source/unk.def: no line for category SPACE, which char.def defines; every char.def category needs at least one unk.def line }
```

`lindera dictionary train` checks its `--char-def` and `--unk-def` in the same way before it trains (see [Training Pipeline](../development/training_pipeline.md#3-character-definition-chardef)).

#### char.def format

A dictionary's `metadata.json` selects the format of its `char.def` with `char_def_format` ([#1388](https://github.com/lindera/lindera/issues/1388)):

- `"mecab"`, the default when the field is omitted: MeCab's format. The last line that covers a code point decides its categories, and the first of them, its default category, alone creates unknown words.
- `"sudachi"`: Sudachi's format, which SudachiDict uses. A code point gets the categories of every line that covers it. Besides the categories that the file defines, a range line can name `ALL` (every category) and the flags `NOOOVBOW` (no unknown word starts at the character) and `NOOOVEOW` (no unknown word starts right after it), and a code point can be outside the BMP. The file must define `DEFAULT`, cannot define `ALL`, `NOOOVBOW` or `NOOOVEOW` as a category, and can define at most 64 categories. Every category of a character creates unknown words, over runs cut as Sudachi cuts them, and a position where nothing else starts gets a one-character unknown word of `DEFAULT`, as in Sudachi. A character is whitespace (for `--keep-whitespace`, `--disable-skip-whitespace` and the left-space penalty) only when `SPACE` is its only category, so that the characters that `ALL` puts in every category, such as combining marks and ZWJ, are not.

`lindera dictionary train` reads `--char-def` in MeCab's format only.

#### Lexicon format

A dictionary's `metadata.json` selects the format of its lexicon CSV files with `lexicon_format` ([#1389](https://github.com/lindera/lindera/issues/1389)):

- `"mecab"`, the default when the field is omitted: MeCab's format. Every field is taken as written.
- `"sudachi"`: Sudachi's format, which SudachiDict uses. A backslash, `u` and four hex digits, or a backslash, `u` and one to six hex digits in braces, stand for the code point that the digits name, and the builder decodes them in every field, as Sudachi's dictionary builder does: SudachiDict writes `http://` as `http:\u002f\u002f` and `1,2塁` as `1\u002c2塁`. The escapes are decoded left to right, the text that one stands for is not decoded again, and a backslash before an escape stays, since there is no escape for the backslash itself. An escape for a value that is not a Unicode scalar value (a surrogate, or above U+10FFFF), or for NUL, which separates the details of an entry in a built dictionary, fails the build with an error that names the file and the line. The user dictionaries built for the dictionary, with `lindera dictionary build --user` and its `metadata.json` or from a `.csv` file loaded with the dictionary, are decoded in the same way.

`unk.def` is read as written in both formats, as Sudachi reads it.

#### Rows that are not in the encoding

A row of a lexicon CSV file that is not UTF-8 fails the build of a dictionary whose `encoding` is UTF-8: it is how a wrong `encoding` is found. With `"skip_invalid_encoding": true` in the `metadata.json`, the builder skips such a row and warns of it, with the file and the line ([#1466](https://github.com/lindera/lindera/issues/1466)). The default is `false`. Of the official dictionaries, the JUMAN dictionary alone sets it: six rows of its source end in the middle of a character (see [Build](../lindera-jumandic/build.md#the-six-rows-that-are-skipped)).

For an encoding other than UTF-8, bytes that have no character in the encoding become U+FFFD, the replacement character, and the build goes on; with the setting, a row that has such bytes is skipped in the same way.

#### Examples

##### Build IPADIC (Japanese dictionary)

```shell
# Download and extract IPADIC source files
% curl -L -o /tmp/mecab-ipadic-2.7.0-20250920.tar.gz "https://Lindera.dev/mecab-ipadic-2.7.0-20250920.tar.gz"
% tar zxvf /tmp/mecab-ipadic-2.7.0-20250920.tar.gz -C /tmp

# Build the dictionary
% lindera dictionary build \
  --src /tmp/mecab-ipadic-2.7.0-20250920 \
  --dest /tmp/lindera-ipadic-2.7.0-20250920 \
  --metadata ./lindera-ipadic/metadata.json
```

##### Build IPADIC NEologd (Japanese dictionary)

```shell
% curl -L -o /tmp/mecab-ipadic-neologd-0.0.7-20200820.tar.gz "https://lindera.dev/mecab-ipadic-neologd-0.0.7-20200820.tar.gz"
% tar zxvf /tmp/mecab-ipadic-neologd-0.0.7-20200820.tar.gz -C /tmp

% lindera dictionary build \
  --src /tmp/mecab-ipadic-neologd-0.0.7-20200820 \
  --dest /tmp/lindera-ipadic-neologd-0.0.7-20200820 \
  --metadata ./lindera-ipadic-neologd/metadata.json
```

##### Build UniDic (Japanese dictionary)

```shell
% curl -L -o /tmp/unidic-mecab-2.1.2_src.zip "https://clrd.ninjal.ac.jp/unidic_archive/cwj/2.1.2/unidic-mecab-2.1.2_src.zip"
% unzip /tmp/unidic-mecab-2.1.2_src.zip -d /tmp

% lindera dictionary build \
  --src /tmp/unidic-mecab-2.1.2_src \
  --dest /tmp/lindera-unidic-2.1.2 \
  --metadata ./lindera-unidic/metadata.json \
  --context-id-freq ./lindera-unidic/context_id_freq.txt
```

##### Build CC-CEDICT (Chinese dictionary)

```shell
% curl -L -o /tmp/CC-CEDICT-MeCab-0.1.0-20261021.tar.gz "https://lindera.dev/CC-CEDICT-MeCab-0.1.0-20261021.tar.gz"
% tar zxvf /tmp/CC-CEDICT-MeCab-0.1.0-20261021.tar.gz -C /tmp

% lindera dictionary build \
  --src /tmp/CC-CEDICT-MeCab-0.1.0-20261021 \
  --dest /tmp/lindera-cc-cedict-0.1.0-20261021 \
  --metadata ./lindera-cc-cedict/metadata.json
```

##### Build Jieba (Chinese dictionary)

```shell
% curl -L -o /tmp/mecab-jieba-0.1.3.tar.gz "https://lindera.dev/mecab-jieba-0.1.3.tar.gz"
% tar zxvf /tmp/mecab-jieba-0.1.3.tar.gz -C /tmp

% lindera dictionary build \
  --src /tmp/mecab-jieba-0.1.3/dict-src \
  --dest /tmp/lindera-jieba-0.1.3 \
  --metadata ./lindera-jieba/metadata.json
```

##### Build ko-dic (Korean dictionary)

```shell
% curl -L -o /tmp/mecab-ko-dic-2.1.1-20180720.tar.gz "https://bitbucket.org/eunjeon/mecab-ko-dic/downloads/mecab-ko-dic-2.1.1-20180720.tar.gz"
% tar zxvf /tmp/mecab-ko-dic-2.1.1-20180720.tar.gz -C /tmp

% lindera dictionary build \
  --src /tmp/mecab-ko-dic-2.1.1-20180720 \
  --dest /tmp/lindera-ko-dic-2.1.1-20180720 \
  --metadata ./lindera-ko-dic/metadata.json \
  --context-id-freq ./lindera-ko-dic/context_id_freq.txt
```

#### Build user dictionaries

##### Build IPADIC user dictionary (Japanese)

For more details about user dictionary format please refer to the following URL:

- [Lindera IPADIC Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-ipadic#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/ipadic_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-ipadic/metadata.json \
  --user
```

Add `--system-dict embedded://ipadic`, or the path of a built IPADIC, to check the rows' context IDs against IPADIC's connection matrix (see [Context ID check](#context-id-check)).

##### Build UniDic user dictionary (Japanese)

For more details about user dictionary format please refer to the following URL:

- [Lindera UniDic Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-unidic#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/unidic_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-unidic/metadata.json \
  --user
```

##### Build SudachiDict user dictionary (Japanese)

For more details about user dictionary format please refer to the following URL:

- [Lindera SudachiDict Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-sudachidict#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/sudachidict_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-sudachidict/metadata.json \
  --user
```

##### Build CC-CEDICT user dictionary (Chinese)

For more details about user dictionary format please refer to the following URL:

- [Lindera CC-CEDICT Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-cc-cedict#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/cc-cedict_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-cc-cedict/metadata.json \
  --user
```

##### Build Jieba user dictionary (Chinese)

For more details about user dictionary format please refer to the following URL:

- [Lindera Jieba Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-jieba#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/jieba_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-jieba/metadata.json \
  --user
```

##### Build ko-dic user dictionary (Korean)

For more details about user dictionary format please refer to the following URL:

- [Lindera ko-dic Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-ko-dic#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/ko-dic_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-ko-dic/metadata.json \
  --user
```

### train

Train a new morphological analysis model from annotated corpus data. To use this feature, you must build with the `train` feature flag enabled. (The `train` feature flag is enabled by default.)

#### Train parameters

- `--seed` / `-s`: Seed lexicon file (CSV format) to be weighted
- `--corpus` / `-c`: Training corpus (annotated text)
- `--char-def` / `-C`: Character definition file (char.def)
- `--unk-def` / `-u`: Unknown word definition file (unk.def) to be weighted
- `--feature-def` / `-f`: Feature definition file (feature.def)
- `--rewrite-def` / `-r`: Rewrite rule definition file (rewrite.def)
- `--output` / `-o`: Output model file
- `--lambda` / `-l`: Regularization coefficient, finite and >= 0 (0 disables regularization); with `l2`, MeCab's learner's `-c C` is `1 / C` (default: 1.0, MeCab's `-c 1.0`)
- `--regularization` / `-R`: Regularization type: `l1`, `l2`, or `elasticnet`, in any case; `elastic_net` and `elastic-net` also select Elastic Net (default: `l2`)
- `--elastic-net-l1-ratio`: L1 ratio for Elastic Net regularization (0.0-1.0), only used with `--regularization elasticnet`; 0 uses only L2, 1 uses only L1 (default: 0.5)
- `--max-iterations` / `-i`: Maximum number of iterations for training, 1 or more (default: 100)
- `--eta` / `-e`: Tolerance of the convergence test: training stops before `--max-iterations` once the relative change of the objective stays below this value for 3 iterations in a row; `0` disables the test (default: 0.00005, the default of MeCab's learner)
- `--max-threads` / `-t`: Maximum number of threads, 1 or more (defaults to CPU core count; affects only speed, never the trained model)
- `--break-characters <CHARS>` / `--disable-break-characters`: The break characters of the unknown-word candidates, as for `lindera tokenize` (default: `・`). Train with the value the dictionary will be used with; the corpus's own tokens are kept whatever they span

#### Basic workflow

##### 1. Prepare training files

**Seed lexicon file (seed.csv):**

The seed lexicon file contains initial dictionary entries used for training the CRF model. Each line represents a word entry with comma-separated fields:

- Surface
- Left context ID
- Right context ID
- Word cost
- Part-of-speech tags (multiple fields)
- Base form
- Reading (katakana)
- Pronunciation

Note: The exact field definitions differ between dictionary formats (IPADIC, UniDic, ko-dic, CC-CEDICT). Please refer to each dictionary's format specification for details.

```csv
外国,0,0,0,名詞,一般,*,*,*,*,外国,ガイコク,ガイコク
人,0,0,0,名詞,接尾,一般,*,*,*,人,ジン,ジン
```

The file is read as CSV, as `lindera dictionary build` reads `lex.csv`: a field may be quoted (`",",0,0,0,...`), and a line that starts with `#` is an entry, not a comment. See [Seed Lexicon](../development/training_pipeline.md#1-seed-lexicon-seedcsv) for the details.

**Training corpus (corpus.txt):**

The training corpus file contains annotated text data used to train the CRF model. Each line consists of:

- A surface form (word) followed by a tab character
- Comma-separated morphological features (part-of-speech tags, base form, reading, pronunciation)
- Sentences are separated by "EOS" (End Of Sentence) markers

```text
外国	名詞,一般,*,*,*,*,外国,ガイコク,ガイコク
人	名詞,接尾,一般,*,*,*,人,ジン,ジン
参政	名詞,サ変接続,*,*,*,*,参政,サンセイ,サンセイ
権	名詞,接尾,一般,*,*,*,権,ケン,ケン
EOS
```

For detailed information about file formats and advanced features, see [Training Pipeline](../development/training_pipeline.md).

##### 2. Train model

```bash
lindera dictionary train \
  --seed ./resources/training/seed.csv \
  --corpus ./resources/training/corpus.txt \
  --unk-def ./resources/training/unk.def \
  --char-def ./resources/training/char.def \
  --feature-def ./resources/training/feature.def \
  --rewrite-def ./resources/training/rewrite.def \
  --output /tmp/lindera/training/model.dat \
  --max-iterations 100
```

##### 3. Training results

`lindera dictionary train` writes the model to the `--output` file. Once it has built the training lattices, it prints how the gold tokens of the corpus were labelled (see [How training works](../development/training_pipeline.md#how-training-works)). With the files in `./resources/training/`:

```text
Lattice statistics: gold_lexicon=14 gold_unknown=0 gold_virtual=0 virtual_labels=0 negative_lexicon=0 negative_unknown=17
```

When no gold token is a seed word, or fewer than half of the gold tokens whose surface has seed rows are, it then writes a warning on stderr, with the first gold token whose surface has seed rows but none with its feature string, next to those rows (see [How training works](../development/training_pipeline.md#how-training-works)).

Once training stops, it prints why, with the number of iterations and of evaluations of the loss and its gradient (see `--eta` above):

```text
L-BFGS stopped after 8 iterations and 9 evaluations of the loss and its gradient: converged
```

When an iteration left the objective unchanged or the line search failed far from the optimum, it then writes a warning on stderr (see [How training works](../development/training_pipeline.md#how-training-works)).

The trained model contains:

- **Seed words**: every seed lexicon row, with a learned weight and context IDs
- **Unknown words**: every `unk.def` entry, in file order, with a learned weight and context IDs

Corpus words that are not in the seed lexicon are not added as words. They are learned through the `unk.def` entries, or through virtual labels, which are trained but not exported.

### export

Export a trained model file to Lindera dictionary format files. This feature requires building with the `train` feature flag enabled.

#### Export parameters

- `--model` / `-m`: Path to the trained model file (.dat format)
- `--output` / `-o`: Directory to output the dictionary files
- `--metadata`: Optional metadata.json file to update with trained model information
- `--cost-factor`: Override cost factor for weight-to-cost conversion (default: value from trained model, typically 700)

#### Output files

The export command creates the following dictionary files in the output directory:

- `lex.csv`: Lexicon file with learned weights (MeCab-compatible cost via `tocost()`)
- `matrix.def`: Dense connection cost matrix covering all (right\_id, left\_id) pairs of the model's context IDs, plus 0 for BOS/EOS. A pair without a trained weight costs 0, as in training and in MeCab
- `unk.def`: Unknown word definitions, one line for each `unk.def` entry of the training input, in the same order
- `char.def`: Character type definitions
- `feature.def`: Feature template definitions (copied from trained model)
- `rewrite.def`: Feature rewrite rules (copied from trained model)
- `left-id.def`: Left context ID to feature string mapping
- `right-id.def`: Right context ID to feature string mapping
- `metadata.json`: Updated metadata file (if `--metadata` option is provided)

#### Model format version

`lindera dictionary export` reads a model of the current format version (3.0.0) only. A `model.dat` written by an earlier version, which includes every `model.dat` written before 7.0.0, is rejected, and has to be trained again with `lindera dictionary train`. For a model trained with the 6.1.0 CLI:

```text
Error: LinderaError { kind: Deserialize, source: failed to deserialize model: failed without error information; enable debug assertions and the `alloc` feature in rancor for error information. The file is not a legacy JSON model either, so it was most likely written by a different version of lindera-trainer; re-run `lindera dictionary train` to regenerate it. }
```

#### Complete workflow example

##### 1. Train model

```bash
lindera dictionary train \
  --seed ./resources/training/seed.csv \
  --corpus ./resources/training/corpus.txt \
  --unk-def ./resources/training/unk.def \
  --char-def ./resources/training/char.def \
  --feature-def ./resources/training/feature.def \
  --rewrite-def ./resources/training/rewrite.def \
  --output /tmp/lindera/training/model.dat \
  --max-iterations 100
```

##### 2. Export to dictionary format

```bash
lindera dictionary export \
  --model /tmp/lindera/training/model.dat \
  --metadata ./resources/training/metadata.json \
  --output /tmp/lindera/training/dictionary
```

##### 3. Build dictionary

```bash
lindera dictionary build \
  --src /tmp/lindera/training/dictionary \
  --dest /tmp/lindera/training/compiled_dictionary \
  --metadata /tmp/lindera/training/dictionary/metadata.json
```

##### 4. Use trained dictionary

```bash
echo "これは外国人参政権です。" | lindera tokenize -d /tmp/lindera/training/compiled_dictionary
```

```text
これ	名詞,代名詞,一般,*,*,*,これ,コレ,コレ
は	助詞,係助詞,*,*,*,*,は,ハ,ワ
外国	名詞,一般,*,*,*,*,外国,ガイコク,ガイコク
人	名詞,接尾,一般,*,*,*,人,ジン,ジン
参政	名詞,サ変接続,*,*,*,*,参政,サンセイ,サンセイ
権	名詞,接尾,一般,*,*,*,権,ケン,ケン
です	助動詞,*,*,*,特殊・デス,基本形,です,デス,デス
。	記号,句点,*,*,*,*,。,。,。
EOS
```

#### Metadata update feature

When the `--metadata` option is provided, the export command will:

1. **Read the base metadata.json file** to preserve existing configuration
2. **Update specific fields** with values from the trained model:
   - `default_word_cost`: Calculated from feature weight median
   - `model_info`: Training statistics including feature count, label count, matrix size (`connection_matrix_size`, the size of `matrix.def` as rows x columns), the number of training iterations that ran (`training_iterations`, at most `--max-iterations`), the regularization coefficient (`regularization`), its type (`regularization_type`: `l1`, `l2` or `elasticnet`) and, for Elastic Net only, its L1 ratio (`elastic_net_l1_ratio`), and the model format version. No timestamp is written, so exporting the same model twice produces identical output
3. **Preserve existing settings** such as dictionary name, character encoding, schema definitions, and other user-defined configuration

## dependency

Analyzes bunsetsu dependencies, with the library of [`lindera-dependency`](../lindera-dependency.md), from 7.1.0 on. The command has subcommands of its own:

```text
lindera dependency <SUBCOMMAND>
```

| Subcommand | What it does | Page |
| --- | --- | --- |
| `parse` | Parses plain text, or input that is tokenized or segmented already, and writes the lattice format | [Command Line](../lindera-dependency/command_line.md) |
| `chunk` | Segments the morphemes of a file again with a model file | [Chunking](../lindera-dependency/chunking.md) |
| `download` | Downloads the model for a dictionary | [Below](#downloading-the-model-of-the-dependency-parser) |
| `list` | Lists the models in place and those embedded in the binary | [Below](#models-of-the-dependency-parser) |
| `convert` | Makes training data from a CoNLL-U file with bunsetsu labels | [Training Data](../lindera-dependency/training_data.md) |
| `evaluate` | Compares an output with the answer | [Evaluation](../lindera-dependency/evaluation.md) |
| `split` | Writes the folds of a cross-validation | [Evaluation](../lindera-dependency/evaluation.md) |
| `train-chunker` | Trains the chunker and writes a model file | [Chunking](../lindera-dependency/chunking.md) |
| `instances` | Writes the training instances of the parser | [Parsing](../lindera-dependency/parsing.md) |
| `train-parser` | Trains the parser and writes a model file, with the chunker of another one | [Parsing](../lindera-dependency/parsing.md) |
| `convert-cabocha` | Converts the chunker and parser models of CaboCha into a model file | [CaboCha's Models](../lindera-dependency/cabocha_models.md) |

`parse`, `chunk`, `download` and `list` are in a build with the `dependency` feature, and the seven others in a build that has `train` as well. Both features are in the default build.

### Dependency usage

`parse` needs the model for the dictionary it tokenizes with, which `dependency download` gets:

```bash
DICT=$(lindera dictionary download ipadic)
MODEL=$(lindera dependency download ipadic)
echo "彼は赤い花を見た。" | lindera dependency parse --model "$MODEL" --dict "$DICT"
```

It cuts each line into sentences, and writes the bunsetsu of each sentence and their dependencies in the lattice format, which is what `cabocha -f1` writes; `--line-as-sentence` takes a line as a single sentence, as CaboCha does. [Quick Start](../lindera-dependency/quickstart.md) has the output, and [Reading and Using the Result](../lindera-dependency/reading_the_result.md) says how to read it.

`tokenize` gives the same analysis on the tokens of its output, with the token filter `japanese_dependency`: see [Token Filter](../lindera-dependency/token_filter.md).

### Downloading the model of the dependency parser

`lindera dependency download ipadic` gets the [model for IPADIC](../lindera-dependency/model_file.md#the-model-for-ipadic) of the token filter `japanese_dependency`, `lindera-dependency-ipadic-<version>.zip` on the page of the release of the CLI's version, from 7.1.0 on. It installs it in `<dictionaries directory>/dependency-ipadic/`, next to the dictionaries, and prints the path of the model file in it, which is what `lindera dependency parse` takes as `--model` and the filter as `model`. `unidic`, `unidic-cwj` and `unidic-csj` get the [models for UniDic](../lindera-dependency/model_file.md#the-models-for-unidic) the same way:

```shell
% MODEL=$(lindera dependency download ipadic)
% DICT_DIR=$(lindera dictionary download ipadic)
% echo "彼は赤い花を見た。" | lindera tokenize --dict "$DICT_DIR" --output json \
    --token-filter "japanese_dependency:{\"model\":\"$MODEL\"}"
```

The directory holds `dependency.model`, `model.json` and `NOTICE.txt`, which has the license of the model. A model in place is kept when the CLI's version built it, as the `lindera_version` of its `model.json` says, and replaced otherwise, as a dictionary is. With the model in place:

```shell
% lindera dependency download ipadic
```

```text
Model 'ipadic' is already downloaded; use --force to re-download it
/home/user/.local/share/lindera/dictionaries/dependency-ipadic/dependency.model
```

A version without a release, or with a release before 7.1.0, has no model to download:

```text
Error: LinderaError { kind: NotFound, source: model archive not found: https://github.com/lindera/lindera/releases/download/v7.0.0/lindera-dependency-ipadic-7.0.0.zip (HTTP 404). Version 7.0.0 may not have a published release yet; see https://github.com/lindera/lindera/releases }
```

The filter needs a build of the CLI with the `dependency` feature. The model belongs to IPADIC: use it with that dictionary.

### Models of the dependency parser

`lindera dependency list` writes a table of the models of the [dependency parser](../lindera-dependency/token_filter.md): the models embedded in the binary (the `embed-dependency-ipadic` feature flag, and `embed-dependency-unidic`, `embed-dependency-unidic-cwj` and `embed-dependency-unidic-csj`) and those that `lindera dependency download ipadic` and the like installed, which are the subdirectories with a `model.json`.

```shell
% lindera dependency list
```

```text
DICTIONARY  VERSION  STATUS  MODEL
ipadic      7.4.0    ok      /home/user/.local/share/lindera/dictionaries/dependency-ipadic/dependency.model
```

- `DICTIONARY` is the dictionary the model is for: the name `lindera dependency download` takes.

- `VERSION` is the version of Lindera that built the model (`lindera_version` in its `model.json`), or `unknown` for the embedded model, which does not say.
- `STATUS` is as for a dictionary: `ok`, `incomplete`, or `other version`, which `lindera dependency download ipadic` replaces.
- `MODEL` is the value to pass as `--model` to `lindera dependency parse` and as `model` to the token filter `japanese_dependency`: the model file, or `embedded://ipadic`.

Without a model, the table has its header alone, and a line on stderr says how to download one.

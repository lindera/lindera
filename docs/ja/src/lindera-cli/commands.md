# コマンド

Lindera CLI は3つのメインコマンドを提供します：

- **tokenize** - テキストに対して形態素解析を実行
- **dictionary** - 辞書を扱う。操作ごとにサブコマンドがあります：
  - **list** - 形態素解析辞書の一覧と状態を表示
  - **download** - GitHub リリースページから学習済み辞書をダウンロード
  - **build** - ソースCSVファイルから辞書をビルド
  - **train** - 注釈付きコーパスデータからCRFモデルを学習
  - **export** - 学習済みモデルを辞書フォーマットにエクスポート
- **dependency** - 文節の係り受けを解析し、解析のモデルを学習・評価

## 警告とログメッセージ

どのコマンドも、結果を標準出力に、Lindera のライブラリが出す警告を標準エラー出力に書きます。たとえば `tokenize` は、文の区切り文字のないテキストが 32 KiB を超えると、そこで文を区切り（[文分割](../lindera/segmenter.md#文分割)を参照）、警告を出します：

```shell
% head -c 40000 /dev/zero | tr '\0' a | lindera tokenize --dict embedded://ipadic -o wakati > /dev/null
[WARN  lindera_segmenter::segmenter] no sentence delimiter (\n, \t, 。, 、) found within 32768 bytes from offset 0; forcing a sentence boundary to bound lattice size (see https://github.com/lindera/lindera/issues/871)
```

環境変数 `RUST_LOG` で出すメッセージを選べ（たとえば `RUST_LOG=error` ならエラーだけ）、`RUST_LOG_STYLE=never` で色を消せます。[RUST_LOG](../getting_started/environment_variables.md#rust_log) を参照してください。

## エラー

失敗したコマンドは、エラーを標準エラー出力に書き、終了コード 1 で終わります。1 行目は `Error: LinderaError { kind: <種類>, source: <メッセージ> }` で、エラーの種類と、その下のエラーのメッセージも含むメッセージです。たとえば、辞書のパスが存在しないときは次のとおりです：

```shell
% echo 東京 | lindera tokenize --dict /no/such/dictionary
Error: LinderaError { kind: Parse, source: failed to build tokenizer: LinderaError(kind=Io, source=Dictionary path does not exist: /no/such/dictionary) }
```

`Caused by:` の下には、メッセージに含まれない原因（Lindera のメッセージの下のシステムのエラーなど）を書き、複数あれば番号を付けます。メッセージにすでに含まれる原因は、もう一度は書きません。

## 標準出力に読み手がいないとき

コマンドの標準出力を読むプログラムが先に終わると（`head` は欲しい行を読むと終わります）、コマンドは終了コード 0 で、メッセージを出さずに終わります。

- `tokenize`・`dictionary list`・`dictionary download` は結果を標準出力に書くので、読み手のいない最初の書き込みで止まります。`tokenize` は入力の残りを読みません。書き込みのそれ以外のエラー（ディスクが一杯など）は標準エラー出力に書き、終了コードは 1 です。
- `dictionary train`・`dictionary export` は、書いたファイルについて標準出力に報告するだけなので、学習の進捗と同じく書けない行を捨て、モデルや辞書のファイルを最後まで書きます。標準出力が原因で失敗することはありません。
- `dependency parse`・`dependency evaluate`・`dependency list`・`dependency download` は結果を標準出力に書き、`tokenize` と同じく、読み手のいない最初の書き込みで止まります。`dependency` のほかのサブコマンドは、ファイルを書き、その報告を標準エラー出力に書きます。

標準エラー出力に読み手がいないときも、コマンドは自身のメッセージ（`dictionary download` の進捗や通知、`dictionary list` の通知など）を同じく捨て、続けて結果を書きます。標準エラー出力が非ブロッキングで一杯のとき（読むのが遅い親プロセスのもとで起こります）は、学習の進捗と同じく、メッセージを受け取るまで待ちます。

v6.2.0 までは、コマンドは失敗していました。[移行ガイド](../migration_v6_to_v7.md#コマンドは標準出力に読み手がいないとき静かに終わる)を参照してください。

## tokenize

様々な辞書を使用して、日本語、中国語、または韓国語のテキストに対して形態素解析（トークナイズ）を行います。

### パラメータ

- `--dict` / `-d`: 辞書の URI またはパス（必須）
  - ファイルパス: `/path/to/dictionary`（`lindera dictionary download` が表示するパスなど）、または `file:///path/to/dictionary`
  - 埋め込み: `embedded://ipadic`, `embedded://unidic`, etc.
  - `ipadic` のような辞書名だけの指定は、同名のディレクトリがない限り受け付けません。エラーは、埋め込みの辞書の指定と、ダウンロードした辞書のディレクトリを案内します：

    ```text
    Error: LinderaError { kind: Args, source: --dict takes a URI or a path, and 'ipadic' names a dictionary: pass embedded://ipadic for the dictionary embedded in the CLI, or the path of a downloaded one, /home/user/.local/share/lindera/dictionaries/ipadic }
    ```

- `--output` / `-o`: 出力形式 (デフォルト: mecab)
  - `mecab`: 品詞情報を含むMeCab互換形式
  - `wakati`: スペース区切りのトークンのみ。入力 1 行につき 1 行（トークンのない行は空行）
  - `json`: すべてのトークン情報を含む詳細なJSON形式
- `--user-dict` / `-u`: ユーザー辞書のパス（オプション）。文脈 ID がシステム辞書の接続コスト行列の範囲外にある見出し語はエラーになります（[文脈 ID](../concepts/user_dictionary.md#文脈-id) を参照）。
- `--mode` / `-m`: トークナイズモード (デフォルト: normal)
  - `normal`: 標準的なトークナイズ
  - `decompose`: 複合語を分解する
- `--char-filter` / `-c`: 文字フィルタ。`<name>` か `<name>:<JSON of its arguments>` で書きます。複数回指定できます（[フィルタを使用した高度なトークナイズ](#フィルタを使用した高度なトークナイズ)を参照）
- `--token-filter` / `-t`: トークンフィルタ。同じ 2 つの形で書きます。複数回指定できます
- `--keep-whitespace`: 空白文字のトークンを出力に含める。このとき空白はラティスにも残るため、他のトークンもデフォルトの出力と変わることがある（デフォルトでは空白は出力から除去され、辞書の `metadata.json` で無効にしていない限り（SudachiDict は無効）、MeCab と同様にラティス上で読み飛ばされる）
- `--disable-skip-whitespace`: 空白を読み飛ばさず、独立したノード（空白の見出し語か `SPACE` の未知語）としてラティスに残す（出力からは引き続き除去する。v7 より前の動作）。そのノードの連接コストがすべて 0 の ko-dic では、空白のたびに連接の文脈が途切れる。読み飛ばしは、`metadata.json` で無効にしていない辞書（SudachiDict は無効）ではデフォルトで有効。`--keep-whitespace` と併用した場合は効果がない。[Segmenter](../lindera/segmenter.md#空白文字の扱い) のドキュメントを参照
- `--max-grouping-len`: 未知語グルーピングの上限（先頭を除いた文字数。MeCab の `max-grouping-size` に相当し、MeCab のデフォルトは 24）。上限は各位置で判定され、ラン（MeCab と同じく、どの文字も直前の文字と `char.def` の文字種を共有する連続）が上限を超える位置ではグルーピング候補を出さず、1 文字候補（および候補ラダーと辞書語）が残ります。残りの末尾は上限に収まった時点で再びグルーピングされるため、未知語トークンは最長で上限 + 1 文字になります。`0` または省略: 無制限。例は [Segmenter](../lindera/segmenter.md) のドキュメントを参照
- `--disable-unknown-word-ladder`: MeCab/Vibrato 由来の未知語候補ラダー（`char.def` の `LENGTH` フィールド）を無効化する。デフォルトで有効。無効にすると、v6 より前と同じくこれらの候補を作らない。ただし、グルーピングした未知語の内側から始まる未知語など、その後の変更による出力の違いは残る。[Segmenter](../lindera/segmenter.md#未知語のグルーピング) のドキュメントを参照
- `--break-characters <CHARS>`: 区切り文字（`CHARS` の各文字。デフォルト: `・`）。どのモードでも未知語は区切り文字と他の文字の境目をまたがず、decompose モードではシステム辞書の語もまたぎません。ユーザー辞書の語と、区切り文字だけからなる語は残ります。[Segmenter](../lindera/segmenter.md#区切り文字) のドキュメントを参照
- `--disable-break-characters`: 区切り文字を使わず、MeCab と同じ分割にします。`char.def` で `・` をカタカナのカテゴリに入れている辞書（IPADIC と UniDic は入れている。SudachiDict は入れていない。JUMAN 辞書は数字のカテゴリに入れていて、`66・0` のような数がそれをまたぐ）では、カタカナの未知語は `・` をまたぎ（`レノン・ジョン` は 1 語のまま）、その前が辞書語ならそこで区切ります（`ジョン・レノン` は区切る）。`--break-characters` とは同時に指定できません
- `--disable-space-penalty`: 辞書の `metadata.json` に同梱されたルールでデフォルト有効になる左側空白ペナルティ（mecab-ko の `left-space-penalty-factor`。ko-dic は mecab-ko-dic のルールを同梱）を無効にする。直前に空白があり、先頭品詞タグが一覧にある候補にコストを加算する機能で、`--disable-skip-whitespace` と併せて無効にすると、空白まわりの韓国語の解析について v6.0 以降に入った 2 つの変更（このペナルティと空白の読み飛ばし）がどちらもオフになる。ただし、`."` のような記号の連続が分かれるなど、それ以外の出力の変化は残る。[Segmenter](../lindera/segmenter.md#左側空白ペナルティ韓国語) のドキュメントを参照
- `--space-penalty-rules`: 辞書のルールの代わりに、明示的な左側空白ペナルティのルールを JSON で指定する。例: `'{"rules":[{"pos":["JKS","JX"],"cost":6000}]}'`。`--disable-space-penalty` とは同時に指定できない
- `--mmap`: 辞書ディレクトリの単語リストにメモリマップドファイル読み込みを使用する。`embedded://` 辞書、および `mmap` feature が無効な場合は無視される。プロセスがマップを保持している間に辞書ディレクトリを再ビルド・切り詰めると、次回のルックアップで SIGBUS を引き起こす可能性がある。
- `--nbest` / `-N`: 返す N-best 結果の数（デフォルト: 1）。2以上に設定すると N-best 出力が有効になります。
- `--nbest-unique`: 同じ分割を生成するパスの重複を排除します。各結果は、その単語境界のパスのうち最もコストの低いものです。
- `--nbest-cost-threshold`: 最良の結果からの最大コスト差。`best_cost + threshold` 以内のコストを持つ結果のみが返されます。どちらのコストも入力行全体の合計です。
- `--max-threads`: トークナイズするスレッドの数。1 以上 (デフォルト: 1)。出力はスレッドの数によらず同じです。[複数のスレッドでのトークナイズ](#複数のスレッドでのトークナイズ)を参照してください
- 入力ファイル: オプションのファイルパス (デフォルト: 標準入力)。入力は 1 行ずつ読み込まれ、行ごとに解析されます。取り除くのは行末の改行コード（`\n` または `\r\n`）だけで、行頭・行末の空白も行の途中と同じに扱います（`SPACE` の文字である半角空白とタブは読み飛ばして出力から除き、U+3000 は IPADIC・IPADIC-NEologd・UniDic ではトークンになります）。JSON 出力のバイトオフセットは入力行の中の位置を指します。MeCab は CRLF の行の `\r` も未知語として出力しますが、Lindera は取り除きます

### 基本的な使用方法

```bash
# 辞書ディレクトリを指定してトークナイズ
echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict /path/to/dictionary

# 埋め込み辞書を指定してトークナイズ
echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict embedded://ipadic

# 出力形式を指定してトークナイズ
echo "日本語の形態素解析を行うことができます。" | lindera tokenize \
  --dict embedded://ipadic \
  --output json

# ファイルからテキストを読み込んでトークナイズ
lindera tokenize \
  --dict /path/to/dictionary \
  --output wakati \
  input.txt
```

### 外部辞書を使用した例

#### 外部IPADIC（日本語辞書）を使用したトークナイズ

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

#### 外部IPADIC NEologd（日本語辞書）を使用したトークナイズ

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

#### 外部UniDic（日本語辞書）を使用したトークナイズ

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

#### 外部ko-dic（韓国語辞書）を使用したトークナイズ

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

#### 外部CC-CEDICT（中国語辞書）を使用したトークナイズ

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

#### 外部Jieba（中国語辞書）を使用したトークナイズ

```shell
% echo "可以进行中文形态学分析。" | lindera tokenize \
  --dict /tmp/lindera-jieba-0.1.3
```

### 埋め込み辞書を使用した例

Linderaは、特定の機能フラグを指定してビルドすることで、バイナリに辞書を直接含めることができます。これにより、外部辞書ファイルなしでトークナイズが可能になります。

#### 埋め込みIPADIC（日本語辞書）を使用したトークナイズ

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

注意: IPADIC辞書をバイナリに含めるには、`--features=embed-ipadic` オプションを使用してビルドする必要があります。

#### 埋め込みUniDic（日本語辞書）を使用したトークナイズ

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

注意: UniDic辞書をバイナリに含めるには、`--features=embed-unidic` オプションを使用してビルドする必要があります。

#### 埋め込みIPADIC NEologd（日本語辞書）を使用したトークナイズ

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

注意: IPADIC NEologd辞書をバイナリに含めるには、`--features=embed-ipadic-neologd` オプションを使用してビルドする必要があります。

#### 埋め込みko-dic（韓国語辞書）を使用したトークナイズ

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

注意: ko-dic辞書をバイナリに含めるには、`--features=embed-ko-dic` オプションを使用してビルドする必要があります。

#### 埋め込みCC-CEDICT（中国語辞書）を使用したトークナイズ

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

注意: CC-CEDICT辞書をバイナリに含めるには、`--features=embed-cc-cedict` オプションを使用してビルドする必要があります。

#### 埋め込みJieba（中国語辞書）を使用したトークナイズ

```shell
% echo "可以进行中文形态学分析。" | lindera tokenize \
  --dict embedded://jieba
```

注意: Jieba辞書をバイナリに含めるには、`--features=embed-jieba` オプションを使用してビルドする必要があります。

### ユーザー辞書の例

Linderaは、システム辞書と一緒にカスタム単語を追加するためのユーザー辞書をサポートしています。ユーザー辞書はCSVまたはバイナリ形式にすることができます。

#### ユーザー辞書の使用（CSV形式）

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

#### ユーザー辞書の使用（バイナリ形式）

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

### トークナイズモード

Linderaは2つのトークナイズモードを提供します：`normal` と `decompose` です。

#### Normal モード（デフォルト）

辞書に登録された単語に基づいて忠実にトークナイズします：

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

#### Decompose モード

複合語をさらに分解してトークナイズします：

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

### 出力形式

Linderaは3つの出力形式を提供します：`mecab`, `wakati`, `json`。

#### MeCab 形式（デフォルト）

品詞情報を含むMeCab互換形式で結果を出力します：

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

#### Wakati 形式

トークンテキストのみをスペース区切りで、入力 1 行につき 1 行（`-N` では結果 1 件につき 1 行）出力します。空行や空白だけの行のようにトークンのない行は、MeCab と同じく空行になります：

```shell
% echo "お待ちしております。" | lindera tokenize \
  --dict embedded://ipadic \
  --output wakati
```

```text
お待ち し て おり ます 。
```

#### JSON 形式

すべてのトークン情報を含む詳細なJSON形式で出力します：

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

`byte_start`・`byte_end`・`word_id` は数値です。辞書のスキーマの欄は、数字に見えても、辞書にある文字のまま文字列で書きます。たとえば UniDic CWJ の `lexicon_id` は、数値を倍精度で持つ読み手（JavaScript の `JSON.parse` など）では正確に読めない大きさになりますが、書いたとおりの値で読めます。数値が要る欄は、読む側で変換してください。

### N-Best トークナイズ

Linderaは N-Best トークナイズをサポートしており、コスト順（低コスト＝高精度）に上位 N 件のトークナイズ候補を返します。これは MeCab の N-Best 実装と互換性のある Forward-DP Backward-A\* アルゴリズムに基づいています。

行は `\t`・`。`・`、` で文に区切られますが、`、` と `。` をまたいで文脈を引き継ぐため、タブを含まない行の候補は、行全体の分割のうちコストの小さい N 件です（わずかな例外は[文分割](../lindera/segmenter.md#文分割)を参照）。タブは区間の終わりになります。タブを含む行は区間ごとに探索され、候補は区間ごとに 1 つのパスを選んだ組み合わせのうちコストの小さい N 件です。どの候補も行全体の分割です。

#### 基本的な N-Best の例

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

2 位と 3 位は、分割は異なりますがコストは同じ（24541）です。

#### ユニーク結果を使用した N-Best

同じ分割が複数のパスに現れる場合（各単語の品詞など、辞書エントリだけが異なる場合）、`--nbest-unique` を使用して重複を排除します。各結果は、その単語境界のパスのうち最もコストの低いものになります。探索は他のパスをたどりません（短い行でも数百万本になることがあります）:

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

#### コスト閾値を使用した N-Best

`--nbest-cost-threshold` を使用して、最良パスから一定のコスト範囲内の結果に制限します:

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

上の例の 4 位のコスト 21125 が `15760 + 5000 = 20760` を超えるため、3 件の結果のみが返されます。

### 複数のスレッドでのトークナイズ

`--max-threads N` に 2 以上の `N` を指定すると、入力の行を `N` 個のスレッドでトークナイズします。各行はこれまでどおり同じ設定のトークナイザーで 1 行ずつトークナイズされ、出力は入力の順に書かれます。そのため、どの出力形式でも、N-best やフィルタを使っても、出力は 1 スレッドのときとバイト単位で同じです:

```bash
lindera tokenize --dict embedded://ipadic --max-threads 8 large.txt > large.mecab
```

- 入力は、もう 1 つのスレッドが行の区切りでまとめて（チャンクとして）読みます。チャンクの出力は、それより前のチャンクの出力を書いた後に書きます。読んだがまだ書いていないチャンクの数には上限（トークナイズするスレッド 1 つあたり 2 つ）があり、それらが使うメモリにも上限があります。
- トークナイズする各スレッドは、ユーザー辞書があればそれぞれ複製を持ちます。システム辞書は共有します。
- 1 スレッドのときと同じく出力はバッファしてから書きます。読めない行（UTF-8 でない行）やトークナイズに失敗した行があると、その前の行の出力を書いてから終了コード 1 で終わります。標準出力を読む側がいなくなると、残りの入力を読まずに終了コード 0 で終わります。
- [強制的な文の区切り](../lindera/segmenter.md#文分割)などの警告は、その行をトークナイズしたスレッドから出ます。そのため、複数の行の警告が、行とは違う順で標準エラー出力に出ることがあります。
- 既定値が 1 なのは、既存のスクリプトの CPU の使い方とメモリを変えないためです（`lindera dictionary train --max-threads` の既定値は CPU のコア数です）。短い入力では、スレッドを増やしても速くなりません。

### フィルタを使用した高度なトークナイズ

Linderaは、文字フィルタ、トークナイザー、トークンフィルタを組み合わせた分析フレームワークを提供します。フィルタはJSONを使用して構成します。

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

フィルタは `<name>:<JSON of its arguments>` で書きます。引数の要らないフィルタは、名前だけで書けます。`<name>:{}` と同じ意味です。Lindera 7.1 以前では、`:{}` が必要です。

```shell
% echo "走った" | lindera tokenize --dict embedded://ipadic --output wakati \
  --token-filter japanese_base_form
```

```text
走る た
```

引数が必須のフィルタを名前だけで書くと、そのフィルタ自身のエラーになります（`japanese_keep_tags` なら `tags is required`）。`:` で終わるフラグと、JSON として読めない引数は、フラグを示すエラーになります。

```text
Error: LinderaError { kind: Args, source: token filter `japanese_base_form:`: nothing follows the `:` of the filter japanese_base_form; write `japanese_base_form` for no arguments, or `japanese_base_form:{"key": value}` }
Error: LinderaError { kind: Args, source: token filter `length:{min}`: the arguments of the filter length are not JSON (key must be a string at line 1 column 2); write `length` for no arguments, or `length:{"key": value}` }
```

## dictionary

辞書を扱います。7.1.0 から、辞書の操作は 1 つのコマンドのサブコマンドです。

```text
lindera dictionary <SUBCOMMAND>
```

| サブコマンド | すること |
| --- | --- |
| [`list`](#list) | 置いてある辞書と、バイナリに埋め込まれた辞書の一覧を表示する |
| [`download`](#download) | GitHub リリースページからビルド済みの辞書をダウンロードする |
| [`build`](#build) | ソースの CSV ファイルから辞書をビルドする |
| [`train`](#train) | 注釈付きコーパスから CRF モデルを学習する |
| [`export`](#export) | 学習済みモデルを辞書フォーマットにエクスポートする |

`list`・`download`・`build` はどのビルドにも入り、`train`・`export` は `train` feature のあるビルドに入ります。この feature は、既定のビルドに入っています。

### 非推奨の名前

v7.0.0 までは、この 5 つは `lindera` 自身のサブコマンドでした（`lindera list`・`lindera download`・`lindera build`・`lindera train`・`lindera export`）。これらの名前は今も動きます。オプション・標準出力・終了コードは新しいコマンドと同じで、実行の前に標準エラー出力へ 1 行を書きます。

```text
Warning: `lindera build` is deprecated and will be removed in v8.0.0; use `lindera dictionary build` instead
```

`lindera --help` の一覧には出ません。v8.0.0 で削除します。未知のオプションのように、コマンドが動く前に断られる引数を付けたときは、そのメッセージだけが出て、この警告は出ません。

### list

`--dict` に渡せる辞書の一覧を表示します。（`embed-*` feature フラグ経由で）バイナリに埋め込まれた辞書と、`lindera dictionary download` が辞書を置く辞書ディレクトリにある辞書を、それぞれをビルドした Lindera のバージョンとともに表示します。

#### list パラメータ

このコマンドは引数を取りません。`lindera dictionary download` と同じく、環境変数 `LINDERA_DICTIONARIES_DIR` が指すディレクトリから辞書を探します（[保存場所](#保存場所) を参照）。

#### list の使用方法

```shell
% lindera dictionary list
```

```text
Skipped /home/user/.local/share/lindera/dictionaries/6.2.0: not a dictionary (no metadata.json) and not a model (no model.json)
NAME    VERSION  STATUS  DICT
ipadic  7.4.0    ok      embedded://ipadic
ipadic  7.4.0    ok      /home/user/.local/share/lindera/dictionaries/ipadic
```

標準出力の表は 1 行につき 1 辞書です。埋め込みの辞書を先に、続けて辞書ディレクトリのサブディレクトリを名前順に並べます。

- `NAME` は、埋め込みの辞書の種類、またはディレクトリの名前です。
- `VERSION` は、その辞書をビルドした Lindera のバージョン（`metadata.json` の `lindera_version`）です。v7.0.0 より前にビルドした辞書では `unknown` になります。
- `STATUS` は `ok`、必要なファイルが欠けている場合は `incomplete`（`lindera dictionary download <name> --force` で再ダウンロードしてください）、別のバージョンの Lindera がビルドした辞書や、バージョンの記録がない辞書では `other version`（ダウンロードできる辞書なら `lindera dictionary download <name>` で置き換わります）になります。
- `DICT` は `--dict` に渡す値です。

同じディレクトリにインストールされる係り受け解析のモデルは、この表には出ません。[`lindera dependency list`](#係り受け解析のモデル) が表示します。

メッセージは標準エラー出力に出ます。上の例の `6.2.0/`（v7.0.0 より前の CLI がダウンロードした辞書を置いたディレクトリ）のように `metadata.json` も `model.json` もないサブディレクトリは、1 行のメッセージとともに飛ばします。辞書ディレクトリに辞書が 1 つもない場合は、`lindera dictionary download` の案内を出します。名前が `.` で始まる項目は、メッセージなしで飛ばします。

### download

CLI と同じバージョンの学習済み辞書アーカイブを [GitHub リリースページ](https://github.com/lindera/lindera/releases)からダウンロードし、辞書ディレクトリにインストールします。リリースが辞書と並べて公開する、係り受け解析のモデルは、`lindera dependency download` で取得します。[係り受け解析のモデルのダウンロード](#係り受け解析のモデルのダウンロード)を見てください。

#### download パラメータ

- 名前（必須）: 辞書の名前。`ipadic`, `ipadic-neologd`, `unidic`, `unidic-cwj`, `unidic-csj`, `sudachidict`, `jumandic`, `ko-dic`, `cc-cedict`, `jieba` のいずれか
- `--force`: CLI のバージョンがビルドした辞書でも、再ダウンロードして置き換える

#### 保存場所

`lindera dictionary download <辞書名>` は辞書を `<辞書ディレクトリ>/<辞書名>/` にインストールし、そのパス（`--dict` に渡す値）を表示します。辞書ディレクトリは環境変数 `LINDERA_DICTIONARIES_DIR` で指定し、デフォルトは OS のローカルデータディレクトリの `lindera/dictionaries` です。OS ごとのデフォルトの場所と、v7.0.0 より前の変数 `LINDERA_DATA_DIR` については [LINDERA_DICTIONARIES_DIR](../getting_started/environment_variables.md#lindera_dictionaries_dir) を参照してください。

すでに置いてある完全な辞書は、`metadata.json` の `lindera_version` が CLI のバージョンと同じなら、そのまま使います。別のバージョンの Lindera がビルドした辞書や、v7.0.0 より前にビルドした辞書のように `metadata.json` にバージョンの記録がない辞書は、`--force` がなくても再ダウンロードし、標準エラー出力にそう表示します（例: `Downloaded dictionary 'ipadic', replacing the one built by an unknown version of Lindera`）。

#### download の使用方法

```shell
% lindera dictionary download ipadic
```

```text
Downloading https://github.com/lindera/lindera/releases/download/v7.4.0/lindera-ipadic-7.4.0.zip
Downloaded dictionary 'ipadic'
/home/user/.local/share/lindera/dictionaries/ipadic
```

端末では、1 行目の後に進捗の行が出ます。インストール先のパスは、辞書がすでにある場合も標準出力に出力されるため（進捗や通知は標準エラー出力）、スクリプトで受け取って `tokenize` に渡せます：

```shell
% DICT_DIR=$(lindera dictionary download ipadic)
% echo "日本語の形態素解析を行うことができます。" | lindera tokenize --dict "$DICT_DIR"
```

注意事項：

- アーカイブのバージョンは常に CLI のバージョンと一致します。リリースが公開されていない開発版のバージョンで実行すると HTTP 404 で失敗します。
- 整合性は HTTPS トランスポートと ZIP アーカイブ内蔵のファイルごとの CRC32 チェックサムで検証されます。
- 最大の辞書（`ipadic-neologd`）は約 305 MB のダウンロードで、展開時にはその約 2 倍の空きディスク容量が必要です。

### build

Linderaで使用するための形態素解析辞書をCSVソースファイルからビルド（コンパイル）します。

#### ビルドパラメータ

- `--src` / `-s`: 辞書CSVファイルを含むソースディレクトリ（ユーザー辞書の場合は単一CSVファイル）
- `--dest` / `-d`: コンパイルされた辞書の出力先ディレクトリ
- `--metadata` / `-m`: 辞書構造を定義するメタデータ設定ファイル (metadata.json)
- `--user` / `-u`: システム辞書の代わりにユーザー辞書をビルドする（オプションフラグ）
- `--system-dict`: ユーザー辞書を組み合わせるシステム辞書。URI かディレクトリのパスで、`tokenize --dict` と同じ形で指定する（オプション。`--user` のときだけ）。指定すると、各行の文脈 ID をそのシステム辞書の接続コスト行列と照らし合わせて確認します（[文脈 ID の確認](#文脈-id-の確認) を参照）
- `--context-id-freq` / `-f`: 接続コストIDの並び替えに使用するコンテキストID アクセス頻度ファイル（オプション。辞書の `metadata.json` で `connection_id_mapping: true` が設定されている場合にのみ意味を持ちます）

#### 辞書の種類

##### システム辞書 (System dictionary)

以下を含む完全な形態素解析辞書です：

- 語彙エントリ（単語定義）
- 接続コスト行列
- 未知語処理ルール
- 文字種定義

##### ユーザー辞書 (User dictionary)

システム辞書と一緒に動作する、カスタム単語のための補助辞書です。

#### 文脈 ID の確認

システム辞書をビルドするとき、`lindera dictionary build` は MeCab の `mecab-dict-index` と同じく、すべての文脈 ID が接続コスト行列の範囲内にあることを確認します。`lex.csv` の各行と `unk.def` の各行で、右文脈 ID は `matrix.def` のヘッダの 1 つ目の値より小さく、左文脈 ID は 2 つ目の値より小さくなければなりません。これに反する辞書はビルドに失敗し、エラーはファイル・行・ID・行列の大きさを示します。たとえば 2 x 2 の `matrix.def` で、`lex.csv` の 2 行目の右文脈 ID が 2 の場合は次のとおりです：

```text
Error: LinderaError { kind: Content, source: ./dict-source/lex.csv: line 2: right context id 2 is out of range for the connection matrix (matrix.def size 2 2; right context ids must be below 2) }
```

- 辞書の `metadata.json` で `skip_invalid_cost_or_id` が `true` の場合は、そうした `lex.csv` の行を取り除き、標準エラー出力に警告を出します（[警告とログメッセージ](#警告とログメッセージ)を参照）。`unk.def` の行は常に確認します。
- ID が軸の範囲外にある `matrix.def` の行もエラーになり、フィールドが 4 つ未満の `unk.def` の行もエラーになります。
- ユーザー辞書（`--user`）を確認するのは、組み合わせるシステム辞書を `--system-dict` で指定したときだけです（次の段落を参照）。

`--system-dict` を指定すると、`lindera dictionary build --user` はユーザー辞書の各行を、そのシステム辞書の接続コスト行列と同じ範囲で照らし合わせて確認します。簡易形式の行は、`metadata.json` の既定の文脈 ID（`default_left_context_id` と `default_right_context_id`）で確認します。行列の範囲外にある最初の行でビルドは失敗し、エラーはその行の CSV の行番号と表層形を示します。`.bin` ファイルは書き出しません。たとえば IPADIC の 1316 x 1316 の行列に対して、`userdic.csv` の 2 行目の左文脈 ID が 60000 の場合は次のとおりです：

```text
% lindera dictionary build --src ./userdic.csv --dest ./user_dict --metadata ./lindera-ipadic/metadata.json --user --system-dict embedded://ipadic
Error: LinderaError { kind: Content, source: user dictionary line 2 (surface: '東京スカイツリー'): left context id 60000 is out of range for the connection matrix (matrix.def size 1316 1316; left context ids must be below 1316) }
```

`--system-dict` を指定しないと、ビルドの時点では組み合わせるシステム辞書が分からないため、ユーザー辞書はそのままビルドされます。その後 `lindera tokenize --user-dict` がシステム辞書と照らし合わせて確認し、行列の範囲外にある最初の見出し語を単語 ID で示すエラーで失敗します（[文脈 ID](../concepts/user_dictionary.md#文脈-id) を参照）。`lindera tokenize --user-dict` に `.csv` を渡すと、読み込むときに `--dict` のシステム辞書に合わせてビルドするため、`--system-dict` と同じく CSV の行番号と表層形を示すエラーになります。

#### matrix.def にないセル

`matrix.def` は、すべてのセルを列挙しなくてもかまいません。`lindera dictionary build` は、`matrix.def` が列挙していないセルのコストを、MeCab の `mecab-dict-index` と同じく 0 にします。v6.2.0 までは、そうしたセルのコストは 32767（`i16::MAX`）で、その接続は非常に高いコストになっていました。たとえば次の `matrix.def` では、右文脈 ID 1 から左文脈 ID 0 と 1 への接続のコストが 10 と 20 になり、残りの 7 つのセルのコストは 0 になります。

```text
3 3
1 0 10
1 1 20
```

同梱の辞書と、`lindera dictionary export` が書き出す `matrix.def` は、すべてのセルを列挙しているため、この規則で変わることはありません。

#### char.def と unk.def の確認

システム辞書をビルドするとき、`lindera dictionary build` は `mecab-dict-index` と同じく、`char.def` と `unk.def` を互いに照らし合わせて確認します：

- `char.def` の範囲行が指すカテゴリは、それより前の行で定義されていること
- 各カテゴリの定義は 1 回だけであること
- `unk.def` の各行が、`char.def` で定義したカテゴリを指すこと
- `char.def` の各カテゴリに、`unk.def` の行が 1 行以上あること

どれかに反する辞書はビルドに失敗し、エラーはファイルとカテゴリを示します。`unk.def` の行がないカテゴリ以外では、行も示します。以前はこうした辞書もビルドでき、その後の `lindera tokenize` は、未定義のカテゴリの文字で panic したり、一部のカテゴリに別のカテゴリの設定を使ったり、どの単語にも未知語にも覆われない文字の手前で出力を打ち切ったり、`unk.def` の行を無視したりしていました。たとえば、`char.def` が `SPACE` カテゴリを定義し、`unk.def` に `SPACE` の行がない場合は、次のようになります：

```text
Error: LinderaError { kind: Content, source: ./dict-source/unk.def: no line for category SPACE, which char.def defines; every char.def category needs at least one unk.def line }
```

`lindera dictionary train` も、学習の前に `--char-def` と `--unk-def` を同じように確認します（[学習パイプライン](../development/training_pipeline.md#3-文字定義-chardef)を参照）。

#### char.def の形式

辞書の `metadata.json` は、`char_def_format` で `char.def` の形式を選びます（[#1388](https://github.com/lindera/lindera/issues/1388)）：

- `"mecab"`（省略したときの既定）: MeCab の形式です。コードポイントのカテゴリは、それを覆う最後の行が決めます。その先頭のカテゴリ（既定のカテゴリ）だけが未知語を作ります。
- `"sudachi"`: Sudachi の形式で、SudachiDict が使います。コードポイントは、それを覆うすべての行のカテゴリを持ちます。範囲行には、ファイルが定義したカテゴリのほかに、`ALL`（すべてのカテゴリ）と、フラグ `NOOOVBOW`（その文字から未知語を始めない）・`NOOOVEOW`（その文字の直後から未知語を始めない）を書けます。BMP の外のコードポイントも書けます。ファイルは `DEFAULT` を定義する必要があり、`ALL`・`NOOOVBOW`・`NOOOVEOW` をカテゴリとして定義することはできず、定義できるカテゴリは 64 個までです。未知語は、文字のすべてのカテゴリから、Sudachi と同じ規則で区切ったまとまりの上に作ります。ほかに何も始まらない位置には、Sudachi と同じく `DEFAULT` の 1 文字の未知語を置きます。空白（`--keep-whitespace`・`--disable-skip-whitespace`・左空白ペナルティが扱うもの）とみなすのは、カテゴリが `SPACE` だけの文字です。`ALL` がすべてのカテゴリに入れる結合文字や ZWJ などは、空白とみなしません。

`lindera dictionary train` は、`--char-def` を MeCab の形式でだけ読みます。

#### 語彙の形式

辞書の `metadata.json` は、`lexicon_format` で語彙の CSV ファイルの形式を選びます（[#1389](https://github.com/lindera/lindera/issues/1389)）：

- `"mecab"`（省略したときの既定）: MeCab の形式です。すべての欄を、書かれたとおりに読みます。
- `"sudachi"`: Sudachi の形式で、SudachiDict が使います。バックスラッシュ・`u`・16 進数 4 桁、またはバックスラッシュ・`u`・波括弧で囲んだ 16 進数 1〜6 桁は、その数が表すコードポイントを表します。ビルダーは、Sudachi の辞書ビルダーと同じく、これをすべての欄で復号します。たとえば SudachiDict は、`http://` を `http:\u002f\u002f`、`1,2塁` を `1\u002c2塁` と書いています。エスケープは左から順に復号し、復号してできた文字列をもう一度復号することはしません。バックスラッシュ自体のエスケープはないので、エスケープの前のバックスラッシュはそのまま残ります。Unicode のスカラー値でない値（サロゲート、または U+10FFFF より大きい値）や、組んだ辞書でエントリの詳細を区切る NUL を表すエスケープがあると、ファイルと行を示すエラーでビルドが止まります。その辞書に対して組む user dictionary（`lindera dictionary build --user` にその `metadata.json` を渡したもの、またはその辞書と一緒に読み込む `.csv` ファイル）も、同じように復号します。

`unk.def` は、どちらの形式でも書かれたとおりに読みます。Sudachi も同じです。

#### 文字コードとして読めない行

`encoding` が UTF-8 の辞書では、語彙の CSV ファイルの行が UTF-8 として読めないと、ビルドは失敗します。`encoding` の誤りには、これで気づけます。`metadata.json` に `"skip_invalid_encoding": true` があると、ビルダーはそういう行を飛ばし、ファイルと行番号を添えて警告します（[#1466](https://github.com/lindera/lindera/issues/1466)）。既定は `false` です。公式の辞書でこれを指定しているのは、JUMAN 辞書だけです。ソースの 6 行が、文字の途中で切れています（[ビルド](../lindera-jumandic/build.md#飛ばされる-6-行)を参照）。

UTF-8 以外の文字コードでは、その文字コードの文字にならないバイト列は、置き換えの文字 U+FFFD になり、ビルドは続きます。この設定があると、そういうバイト列のある行も、同じように飛ばします。

#### 例

##### IPADIC（日本語辞書）のビルド

```shell
# IPADICソースファイルのダウンロードと展開
% curl -L -o /tmp/mecab-ipadic-2.7.0-20250920.tar.gz "https://Lindera.dev/mecab-ipadic-2.7.0-20250920.tar.gz"
% tar zxvf /tmp/mecab-ipadic-2.7.0-20250920.tar.gz -C /tmp

# 辞書のビルド
% lindera dictionary build \
  --src /tmp/mecab-ipadic-2.7.0-20250920 \
  --dest /tmp/lindera-ipadic-2.7.0-20250920 \
  --metadata ./lindera-ipadic/metadata.json
```

##### IPADIC NEologd（日本語辞書）のビルド

```shell
% curl -L -o /tmp/mecab-ipadic-neologd-0.0.7-20200820.tar.gz "https://lindera.dev/mecab-ipadic-neologd-0.0.7-20200820.tar.gz"
% tar zxvf /tmp/mecab-ipadic-neologd-0.0.7-20200820.tar.gz -C /tmp

% lindera dictionary build \
  --src /tmp/mecab-ipadic-neologd-0.0.7-20200820 \
  --dest /tmp/lindera-ipadic-neologd-0.0.7-20200820 \
  --metadata ./lindera-ipadic-neologd/metadata.json
```

##### UniDic（日本語辞書）のビルド

```shell
% curl -L -o /tmp/unidic-mecab-2.1.2_src.zip "https://clrd.ninjal.ac.jp/unidic_archive/cwj/2.1.2/unidic-mecab-2.1.2_src.zip"
% unzip /tmp/unidic-mecab-2.1.2_src.zip -d /tmp

% lindera dictionary build \
  --src /tmp/unidic-mecab-2.1.2_src \
  --dest /tmp/lindera-unidic-2.1.2 \
  --metadata ./lindera-unidic/metadata.json \
  --context-id-freq ./lindera-unidic/context_id_freq.txt
```

##### CC-CEDICT（中国語辞書）のビルド

```shell
% curl -L -o /tmp/CC-CEDICT-MeCab-0.1.0-20261021.tar.gz "https://lindera.dev/CC-CEDICT-MeCab-0.1.0-20261021.tar.gz"
% tar zxvf /tmp/CC-CEDICT-MeCab-0.1.0-20261021.tar.gz -C /tmp

% lindera dictionary build \
  --src /tmp/CC-CEDICT-MeCab-0.1.0-20261021 \
  --dest /tmp/lindera-cc-cedict-0.1.0-20261021 \
  --metadata ./lindera-cc-cedict/metadata.json
```

##### Jieba（中国語辞書）のビルド

```shell
% curl -L -o /tmp/mecab-jieba-0.1.3.tar.gz "https://lindera.dev/mecab-jieba-0.1.3.tar.gz"
% tar zxvf /tmp/mecab-jieba-0.1.3.tar.gz -C /tmp

% lindera dictionary build \
  --src /tmp/mecab-jieba-0.1.3/dict-src \
  --dest /tmp/lindera-jieba-0.1.3 \
  --metadata ./lindera-jieba/metadata.json
```

##### ko-dic（韓国語辞書）のビルド

```shell
% curl -L -o /tmp/mecab-ko-dic-2.1.1-20180720.tar.gz "https://bitbucket.org/eunjeon/mecab-ko-dic/downloads/mecab-ko-dic-2.1.1-20180720.tar.gz"
% tar zxvf /tmp/mecab-ko-dic-2.1.1-20180720.tar.gz -C /tmp

% lindera dictionary build \
  --src /tmp/mecab-ko-dic-2.1.1-20180720 \
  --dest /tmp/lindera-ko-dic-2.1.1-20180720 \
  --metadata ./lindera-ko-dic/metadata.json \
  --context-id-freq ./lindera-ko-dic/context_id_freq.txt
```

#### ユーザー辞書のビルド

##### IPADICユーザー辞書（日本語）のビルド

ユーザー辞書フォーマットの詳細については、以下のURLを参照してください：

- [Lindera IPADIC Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-ipadic#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/ipadic_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-ipadic/metadata.json \
  --user
```

`--system-dict embedded://ipadic`（またはビルド済みの IPADIC のパス）を加えると、各行の文脈 ID を IPADIC の接続コスト行列と照らし合わせて確認します（[文脈 ID の確認](#文脈-id-の確認) を参照）。

##### UniDicユーザー辞書（日本語）のビルド

ユーザー辞書フォーマットの詳細については、以下のURLを参照してください：

- [Lindera UniDic Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-unidic#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/unidic_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-unidic/metadata.json \
  --user
```

##### SudachiDictユーザー辞書（日本語）のビルド

ユーザー辞書フォーマットの詳細については、以下のURLを参照してください：

- [Lindera SudachiDict Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-sudachidict#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/sudachidict_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-sudachidict/metadata.json \
  --user
```

##### CC-CEDICTユーザー辞書（中国語）のビルド

ユーザー辞書フォーマットの詳細については、以下のURLを参照してください：

- [Lindera CC-CEDICT Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-cc-cedict#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/cc-cedict_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-cc-cedict/metadata.json \
  --user
```

##### Jiebaユーザー辞書（中国語）のビルド

ユーザー辞書フォーマットの詳細については、以下のURLを参照してください：

- [Lindera Jieba Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-jieba#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/jieba_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-jieba/metadata.json \
  --user
```

##### ko-dicユーザー辞書（韓国語）のビルド

ユーザー辞書フォーマットの詳細については、以下のURLを参照してください：

- [Lindera ko-dic Builder/User Dictionary Format](https://github.com/lindera/lindera/tree/main/lindera-ko-dic#user-dictionary-format-csv)

```shell
% lindera dictionary build \
  --src ./resources/user_dict/ko-dic_simple_userdic.csv \
  --dest ./resources/user_dict \
  --metadata ./lindera-ko-dic/metadata.json \
  --user
```

### train

注釈付きコーパスデータから新しい形態素解析モデルを学習します。この機能を使用するには、`train` 機能フラグを有効にしてビルドする必要があります。（`train` 機能フラグはデフォルトで有効になっています。）

#### 学習パラメータ

- `--seed` / `-s`: 重み付けを行うシード語彙ファイル（CSV形式）
- `--corpus` / `-c`: 学習用コーパス（注釈付きテキスト）
- `--char-def` / `-C`: 文字定義ファイル (char.def)
- `--unk-def` / `-u`: 未知語定義ファイル (unk.def) - 重み付けの対象
- `--feature-def` / `-f`: 素性定義ファイル (feature.def)
- `--rewrite-def` / `-r`: 書換えルール定義ファイル (rewrite.def)
- `--output` / `-o`: 出力モデルファイル
- `--lambda` / `-l`: 正則化係数。有限の 0 以上の値。0 で正則化を無効にします。`l2` では MeCab の学習器の `-c C` が `1 / C` に当たります (デフォルト: 1.0。MeCab の `-c 1.0`)
- `--regularization` / `-R`: 正則化の種類: `l1`, `l2`, または `elasticnet`。大文字・小文字は区別せず、`elastic_net` と `elastic-net` も Elastic Net を選びます (デフォルト: `l2`)
- `--elastic-net-l1-ratio`: Elastic Net 正則化時のL1比率 (0.0-1.0)。0 は L2 のみ、1 は L1 のみを使用します。`--regularization elasticnet` を指定した場合のみ使用されます (デフォルト: 0.5)
- `--max-iterations` / `-i`: 学習の最大反復回数。1 以上 (デフォルト: 100)
- `--eta` / `-e`: 収束判定の許容値。目的関数の相対変化がこの値を 3 回続けて下回ると、`--max-iterations` より前に学習を止めます。`0` で判定を切ります (デフォルト: 0.00005。MeCab の学習器のデフォルトと同じ)
- `--max-threads` / `-t`: 最大スレッド数。1 以上 (デフォルトはCPUコア数。速度のみに影響し、学習結果は変わりません)
- `--break-characters <CHARS>` / `--disable-break-characters`: 未知語候補の区切り文字。`lindera tokenize` と同じ意味です（デフォルト: `・`）。辞書を使うときと同じ値で学習してください。コーパス自身のトークンは、境目をまたいでもそのまま使います

#### 基本的なワークフロー

##### 1. 学習用ファイルの準備

**シード語彙ファイル (seed.csv):**

シード語彙ファイルは、CRFモデルの学習に使用される初期辞書エントリを含みます。各行はカンマ区切りのフィールドを持つ単語エントリを表します：

- 表層形
- 左文脈ID
- 右文脈ID
- 単語コスト
- 品詞タグ（複数のフィールド）
- 原形
- 読み（カタカナ）
- 発音

注意: 正確なフィールド定義は辞書フォーマット（IPADIC, UniDic, ko-dic, CC-CEDICT）によって異なります。詳細は各辞書のフォーマット仕様を参照してください。

```csv
外国,0,0,0,名詞,一般,*,*,*,*,外国,ガイコク,ガイコク
人,0,0,0,名詞,接尾,一般,*,*,*,人,ジン,ジン
```

このファイルは、`lindera dictionary build` が `lex.csv` を読むのと同じく CSV として読みます。フィールドは引用符で囲め（`",",0,0,0,...`）、`#` で始まる行はコメントではなくエントリです。詳しくは[種辞書](../development/training_pipeline.md#1-種辞書-seedcsv)を参照してください。

**学習用コーパス (corpus.txt):**

学習用コーパスファイルは、CRFモデルの学習に使用される注釈付きテキストデータを含みます。各行は以下で構成されます：

- 表層形（単語）とそれに続くタブ文字
- カンマ区切りの形態素素性（品詞タグ、原形、読み、発音）
- 文は "EOS" (End Of Sentence) マーカーで区切られます

```text
外国	名詞,一般,*,*,*,*,外国,ガイコク,ガイコク
人	名詞,接尾,一般,*,*,*,人,ジン,ジン
参政	名詞,サ変接続,*,*,*,*,参政,サンセイ,サンセイ
権	名詞,接尾,一般,*,*,*,権,ケン,ケン
EOS
```

ファイルフォーマットや高度な機能の詳細については、[学習パイプライン](../development/training_pipeline.md) を参照してください。

##### 2. モデルの学習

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

##### 3. 学習結果

`lindera dictionary train` はモデルを `--output` のファイルに書き出します。学習用のラティスを作り終えると、コーパスの正解トークンのラベルの付き方を出力します（[学習のしくみ](../development/training_pipeline.md#学習のしくみ)を参照）。`./resources/training/` のファイルでは次のとおりです：

```text
Lattice statistics: gold_lexicon=14 gold_unknown=0 gold_virtual=0 virtual_labels=0 negative_lexicon=0 negative_unknown=17
```

種辞書の語である正解トークンが 1 つもないとき、または表層を持つ種辞書の行がある正解トークンのうち種辞書の語であるものが半分に満たないときは、続けて標準エラーに警告を書きます。警告には、表層を持つ種辞書の行はあるものの素性文字列が一致する行がない最初の正解トークンと、その表層を持つ種辞書の行が並びます（[学習のしくみ](../development/training_pipeline.md#学習のしくみ)を参照）。

学習が止まると、止まった理由を、イテレーション数と損失・勾配の評価回数とともに出力します（上の `--eta` を参照）：

```text
L-BFGS stopped after 8 iterations and 9 evaluations of the loss and its gradient: converged
```

最適点から遠いところで、あるイテレーションで目的関数が変わらなかったとき、またはライン探索が失敗したときは、続けて標準エラーに警告を書きます（[学習のしくみ](../development/training_pipeline.md#学習のしくみ)を参照）。

学習済みモデルには以下が含まれます：

- **シード辞書の語**: シード辞書のすべてのレコード（学習された重みと文脈 ID 付き）
- **未知語**: `unk.def` のすべてのエントリをファイル順に（学習された重みと文脈 ID 付き）

シード辞書にないコーパスの語は、語として追加されません。それらは `unk.def` のエントリか、学習されるもののエクスポートされない仮想ラベルを通じて学習されます。

### export

学習済みモデルファイルをLindera辞書フォーマットのファイルにエクスポートします。この機能を使用するには、`train` 機能フラグを有効にしてビルドする必要があります。

#### エクスポートパラメータ

- `--model` / `-m`: 学習済みモデルファイル（.dat形式）のパス
- `--output` / `-o`: 辞書ファイルの出力先ディレクトリ
- `--metadata`: オプションの metadata.json ファイル（学習済みモデル情報で更新されます）
- `--cost-factor`: 重みからコストへの変換係数を上書き（デフォルト: 学習済みモデルの値、通常は700）

#### 出力ファイル

エクスポートコマンドは出力ディレクトリに以下の辞書ファイルを作成します：

- `lex.csv`: 学習された重みを持つ語彙ファイル（MeCab互換の `tocost()` によるコスト変換）
- `matrix.def`: モデルの文脈 ID と BOS/EOS 用の 0 の全 (right\_id, left\_id) ペアを網羅する密な接続コスト行列。学習した重みがないペアのコストは、学習中や MeCab と同じく 0
- `unk.def`: 未知語定義。学習の入力の `unk.def` のエントリごとに 1 行を、同じ順序で書き出す
- `char.def`: 文字種定義
- `feature.def`: 素性テンプレート定義（学習済みモデルからコピー）
- `rewrite.def`: 素性リライトルール（学習済みモデルからコピー）
- `left-id.def`: 左文脈IDから素性文字列へのマッピング
- `right-id.def`: 右文脈IDから素性文字列へのマッピング
- `metadata.json`: 更新されたメタデータファイル（`--metadata` オプションが指定された場合）

#### モデルの形式バージョン

`lindera dictionary export` が読み込めるのは、現在の形式バージョン（3.0.0）のモデルだけです。それより前のバージョンで書かれた `model.dat`（7.0.0 より前に書かれたものはすべて該当）は拒否されるため、`lindera dictionary train` で学習し直す必要があります。6.1.0 の CLI で学習したモデルでは次のとおりです：

```text
Error: LinderaError { kind: Deserialize, source: failed to deserialize model: failed without error information; enable debug assertions and the `alloc` feature in rancor for error information. The file is not a legacy JSON model either, so it was most likely written by a different version of lindera-trainer; re-run `lindera dictionary train` to regenerate it. }
```

#### 完全なワークフロー例

##### 1. モデルの学習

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

##### 2. 辞書フォーマットへのエクスポート

```bash
lindera dictionary export \
  --model /tmp/lindera/training/model.dat \
  --metadata ./resources/training/metadata.json \
  --output /tmp/lindera/training/dictionary
```

##### 3. 辞書のビルド

```bash
lindera dictionary build \
  --src /tmp/lindera/training/dictionary \
  --dest /tmp/lindera/training/compiled_dictionary \
  --metadata /tmp/lindera/training/dictionary/metadata.json
```

##### 4. 学習済み辞書の使用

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

#### メタデータ更新機能

`--metadata` オプションが指定されると、エクスポートコマンドは以下の処理を行います：

1. **ベースとなる metadata.json ファイルを読み込み**、既存の設定を保持します
2. **特定のフィールドを学習済みモデルの値で更新**します：
   - `default_word_cost`: 素性重みの中央値から計算された値
   - `model_info`: 素性数、ラベル数、行列サイズ（`connection_matrix_size`。`matrix.def` の大きさを行数 x 列数で表す）、実際に回った学習の反復回数（`training_iterations`。`--max-iterations` 以下）、正則化の係数（`regularization`）とその種類（`regularization_type`。`l1`・`l2`・`elasticnet` のいずれか）、Elastic Net のときだけその L1 の比率（`elastic_net_l1_ratio`）、モデルの形式バージョンを含む学習統計情報。タイムスタンプは書き込まれないため、同じモデルを 2 回エクスポートすると同一の出力になります
3. **既存の設定を保持**します（辞書名、文字エンコード設定、スキーマ定義、その他のユーザー定義設定など）

## dependency

[`lindera-dependency`](../lindera-dependency.md) のライブラリで、文節の係り受けを解析します。7.1.0 からのコマンドです。このコマンドは、さらにサブコマンドを持ちます。

```text
lindera dependency <SUBCOMMAND>
```

| サブコマンド | 内容 | ページ |
| --- | --- | --- |
| `parse` | テキストか、分かち書き済み・文節つきの入力を解析し、ラティス形式で書く | [コマンドライン](../lindera-dependency/command_line.md) |
| `chunk` | モデルファイルで、ファイルの形態素を区切り直す | [文節の区切り](../lindera-dependency/chunking.md) |
| `download` | 辞書に合ったモデルをダウンロードする | [下の節](#係り受け解析のモデルのダウンロード) |
| `list` | インストール済みのモデルと、バイナリに埋め込んだモデルを一覧にする | [下の節](#係り受け解析のモデル) |
| `convert` | 文節のラベルを持つ CoNLL-U のファイルから、学習データを作る | [学習データ](../lindera-dependency/training_data.md) |
| `evaluate` | 出力を正解と比べる | [評価](../lindera-dependency/evaluation.md) |
| `split` | 交差検証の分割を書き出す | [評価](../lindera-dependency/evaluation.md) |
| `train-chunker` | 文節の区切りを学習し、モデルファイルを書く | [文節の区切り](../lindera-dependency/chunking.md) |
| `instances` | 解析器の学習事例を書き出す | [係り受けの解析](../lindera-dependency/parsing.md) |
| `train-parser` | 解析器を学習し、モデルファイルを書く。ほかのファイルの区切りを入れられる | [係り受けの解析](../lindera-dependency/parsing.md) |
| `convert-cabocha` | CaboCha の区切りと解析器のモデルを、モデルファイルに変換する | [CaboCha のモデル](../lindera-dependency/cabocha_models.md) |

`parse`・`chunk`・`download`・`list` は `dependency` feature のあるビルドに、ほかの 7 つは、さらに `train` もあるビルドに入ります。どちらの feature も、既定のビルドに入っています。

### dependency の使用例

`parse` には、分かち書きに使う辞書に合ったモデルが要ります。モデルは `dependency download` で取得します。

```bash
DICT=$(lindera dictionary download ipadic)
MODEL=$(lindera dependency download ipadic)
echo "彼は赤い花を見た。" | lindera dependency parse --model "$MODEL" --dict "$DICT"
```

行を文に分け、各文の文節とその係り受けを、ラティス形式で書き出します。`cabocha -f1` が書く形式です。`--line-as-sentence` を付けると、CaboCha と同じく、行をそのままひとつの文として解析します。出力は[クイックスタート](../lindera-dependency/quickstart.md)に、読み方は[結果の読み方と使い方](../lindera-dependency/reading_the_result.md)にあります。

`tokenize` は、トークンフィルター `japanese_dependency` で、同じ解析の結果を出力のトークンに書きます。[トークンフィルター](../lindera-dependency/token_filter.md)を参照してください。

### 係り受け解析のモデルのダウンロード

`lindera dependency download ipadic` は、トークンフィルター `japanese_dependency` の [IPADIC のモデル](../lindera-dependency/model_file.md#ipadic-のモデル)を取得します。CLI のバージョンのリリースのページにある `lindera-dependency-ipadic-<version>.zip` で、7.1.0 以降のリリースにあります。辞書と並べて `<辞書ディレクトリ>/dependency-ipadic/` にインストールし、その中のモデルファイルのパスを表示します。`lindera dependency parse` の `--model` と、フィルターの `model` に渡す値です。`unidic`・`unidic-cwj`・`unidic-csj` は、同じやり方で [UniDic のモデル](../lindera-dependency/model_file.md#unidic-のモデル)を取得します。

```shell
% MODEL=$(lindera dependency download ipadic)
% DICT_DIR=$(lindera dictionary download ipadic)
% echo "彼は赤い花を見た。" | lindera tokenize --dict "$DICT_DIR" --output json \
    --token-filter "japanese_dependency:{\"model\":\"$MODEL\"}"
```

ディレクトリには、`dependency.model`、`model.json`、モデルのライセンスを書いた `NOTICE.txt` が入ります。すでに置いてあるモデルは、`model.json` の `lindera_version` が CLI のバージョンと同じならそのまま使い、違えば置き換えます。辞書と同じ扱いです。モデルがすでにある場合は、次のようになります。

```shell
% lindera dependency download ipadic
```

```text
Model 'ipadic' is already downloaded; use --force to re-download it
/home/user/.local/share/lindera/dictionaries/dependency-ipadic/dependency.model
```

リリースが無いバージョンや、7.1.0 より前のリリースには、ダウンロードできるモデルがありません。

```text
Error: LinderaError { kind: NotFound, source: model archive not found: https://github.com/lindera/lindera/releases/download/v7.0.0/lindera-dependency-ipadic-7.0.0.zip (HTTP 404). Version 7.0.0 may not have a published release yet; see https://github.com/lindera/lindera/releases }
```

フィルターを使うには、`dependency` feature を付けてビルドした CLI が必要です。モデルは IPADIC 用なので、IPADIC と一緒に使います。

### 係り受け解析のモデル

`lindera dependency list` は、[係り受け解析](../lindera-dependency/token_filter.md)のモデルの表を書き出します。バイナリに埋め込んだモデル（feature フラグ `embed-dependency-ipadic` と、`embed-dependency-unidic`・`embed-dependency-unidic-cwj`・`embed-dependency-unidic-csj`）と、`lindera dependency download ipadic` などがインストールしたモデル（`model.json` のあるサブディレクトリ）です。

```shell
% lindera dependency list
```

```text
DICTIONARY  VERSION  STATUS  MODEL
ipadic      7.4.0    ok      /home/user/.local/share/lindera/dictionaries/dependency-ipadic/dependency.model
```

- `DICTIONARY` は、そのモデルが対応する辞書です。`lindera dependency download` に渡す名前です。

- `VERSION` は、そのモデルをビルドした Lindera のバージョン（`model.json` の `lindera_version`）です。埋め込みのモデルはバージョンの記録を持たないので、`unknown` になります。
- `STATUS` は辞書と同じで、`ok`、`incomplete`、`other version` のどれかです。`other version` のモデルは、`lindera dependency download ipadic` で置き換わります。
- `MODEL` は、`lindera dependency parse` の `--model` と、トークンフィルター `japanese_dependency` の `model` に渡す値です。モデルファイルか、`embedded://ipadic` になります。

モデルが 1 つもないときは、表は見出しだけになり、ダウンロードの方法を標準エラー出力に 1 行で案内します。

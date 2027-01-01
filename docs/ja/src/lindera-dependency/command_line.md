# コマンドライン

`lindera dependency parse` は、テキストを受け取り、Lindera の辞書で分かち書きし、各文の文節とその係り受けを[ラティス形式](./architecture.md#ラティス形式)で書き出します。`cabocha -f1` が書くのと同じ形式です。

区切りと解析器の入った[モデルファイル](./model_file.md)が必要です。7.1.0 から Lindera のリリースが公開する [IPADIC のモデル](./model_file.md#ipadic-のモデル)か [UniDic のモデル](./model_file.md#unidic-のモデル)、または自分で[学習した](./parsing.md#モデルを学習する)モデルを使います。

## ビルド

`lindera dependency` は、[`lindera` コマンド](../lindera-cli/installation.md)の一部で、既定のビルドに入っています。リリースのバイナリにも、`cargo install lindera-cli` で入れたコマンドにもあります。`lindera-cli` の `dependency` feature の裏にあります。`embed-ipadic` を付けると、IPADIC を埋め込みます。`embed-dependency-ipadic` を付けると、[IPADIC のモデル](./model_file.md#埋め込む)を埋め込み、`--model embedded://ipadic` で指せます。UniDic CWJ なら、`embed-dependency-unidic-cwj` と `--model embedded://unidic-cwj` です。`unidic` と `unidic-csj` も同じで、辞書はディレクトリで渡します。

```shell
cargo build --release -p lindera-cli --features embed-ipadic
```

バイナリは `target/release/lindera` です。`lindera dependency` の利用者向けのサブコマンドは、`parse`、[`chunk`](./chunking.md)、モデルを扱う [`download` と `list`](../lindera-cli/commands.md#係り受け解析のモデルのダウンロード) の 4 つです。`train` feature（これも既定のビルドに入っています）を付けると、学習データを作る、学習する、評価するサブコマンドが加わります。クレート `lindera-dependency` 自体はライブラリで、コマンドを持ちません。

## テキストを解析する

入力の行は文に分けられ、文ごとに解析されます。文が 1 つだけの行の例です。

```shell
echo "彼は赤い花を見た。" | lindera dependency parse \
    --model ipadic.model --dict embedded://ipadic
```

```text
* 0 3D 0/1 0.000000
彼	名詞,代名詞,一般,*,*,*,彼,カレ,カレ
は	助詞,係助詞,*,*,*,*,は,ハ,ワ
* 1 2D 0/0 0.699567
赤い	形容詞,自立,*,*,形容詞・アウオ段,基本形,赤い,アカイ,アカイ
* 2 3D 0/1 0.000000
花	名詞,一般,*,*,*,*,花,ハナ,ハナ
を	助詞,格助詞,一般,*,*,*,を,ヲ,ヲ
* 3 -1D 0/1 0.000000
見	動詞,自立,*,*,一段,連用形,見る,ミ,ミ
た	助動詞,*,*,*,特殊・タ,基本形,た,タ,タ
。	記号,句点,*,*,*,*,。,。,。
EOS
```

`*` で始まる行が、文節の始まりです。文節の番号、係り先の文節の番号（最後の文節は `-1`）と文字 `D`、[主辞と機能語](./head_and_function_word.md)の位置、その係りを決めた判定の点数が並びます。解析器が決めることの無かった文節の点数は 0 です。続く行は形態素で、辞書の素性が付きます。`EOS` が文の終わりです。

- テキストは、[学習データ](./training_data.md)と同じく、Lindera の既定の設定で分かち書きします。空白は形態素になりません。
- 空行のように形態素の無い行は、CaboCha と同じく、`EOS` だけになります。
- 行は、括弧の外の文の終わりで文に分かれます。[トークンフィルター](./token_filter.md#文)と同じ規則です。モデルが、文を単位に学習しているためです。[複数の文を含む行](#複数の文を含む行)を参照してください。
- 1 文ずつ読んで、解析して、書きます。そのため、パイプの中で使えます。ある文で失敗すると、そこまでに書いた出力は残り、メッセージがその行を示します。

### 複数の文を含む行

行の中の文は、文ごとに `EOS` を付けて書き出されます。それぞれの文の最後の文節は、どこにも係りません。

```shell
echo "雨が降った。試合は中止になった。" | lindera dependency parse \
    --model ipadic.model --dict embedded://ipadic
```

```text
* 0 1D 0/1 0.000000
雨	名詞,一般,*,*,*,*,雨,アメ,アメ
が	助詞,格助詞,一般,*,*,*,が,ガ,ガ
* 1 -1D 0/1 0.000000
降っ	動詞,自立,*,*,五段・ラ行,連用タ接続,降る,フッ,フッ
た	助動詞,*,*,*,特殊・タ,基本形,た,タ,タ
。	記号,句点,*,*,*,*,。,。,。
EOS
* 0 2D 0/1 0.000000
試合	名詞,サ変接続,*,*,*,*,試合,シアイ,シアイ
は	助詞,係助詞,*,*,*,*,は,ハ,ワ
* 1 2D 0/1 0.000000
中止	名詞,サ変接続,*,*,*,*,中止,チュウシ,チューシ
に	助詞,格助詞,一般,*,*,*,に,ニ,ニ
* 2 -1D 0/1 0.000000
なっ	動詞,自立,*,*,五段・ラ行,連用タ接続,なる,ナッ,ナッ
た	助動詞,*,*,*,特殊・タ,基本形,た,タ,タ
。	記号,句点,*,*,*,*,。,。,。
EOS
```

文の分け方は、同じテキストにトークンフィルター `japanese_dependency` を使ったときと同じで、文節と係り先も同じになります。括弧の中の文の終わりでは、文は終わりません。彼は「駅に着いた。誰もいない！」と言った。 は、ひとつの文です。

`--line-as-sentence` を付けると、行をそのままひとつの文として解析します。CaboCha が行をそう扱い、Lindera 7.2.0 もそうしていました。解析器は、渡されたものから木をひとつ作ります。そのため、文の最後の文節が、次の文の文節に係ります。このオプションを付けると、上の 降った。 は 試合は に係り、行の終わりに `EOS` がひとつだけ出ます。UD Japanese-GSD の dev と test の文とその次の文をつないだ 501 行では、先の文の文節の 24.32%（4,161 のうち 1,012）で、係り先が、その文だけを解析したときと違いました。行がすでに文になっていて、出力の文を入力の行と対応させたいときに、このオプションを使います。

## オプション

| オプション | 既定 | 意味 |
| --- | --- | --- |
| `-m`、`--model` | 必須 | モデルファイル |
| `-d`、`--dict` | テキストでは必須 | テキストを分かち書きする辞書。ディレクトリか、`embed-ipadic` のビルドでは `embedded://ipadic` |
| `-I`、`--input-layer` | `text` | 入力がすでに持っているもの。`text`、`morphemes`、`bunsetsu` |
| `--line-as-sentence` | 無効 | テキストで、行をそのままひとつの文とし、文に分けない |
| `-i`、`--input` | 標準入力 | 解析するファイル |
| `-o`、`--output` | 標準出力 | 書き出すファイル |

## 辞書とモデル

モデルは 1 つの辞書の形態素で学習したもので、ほかの辞書の形態素を渡しても、失敗せずに誤った答えを返します。そこでコマンドは、読み込んだ辞書の名前をモデルファイルの中の名前と比べ、違えば止まります。

```text
Error: LinderaError { kind: Content, source: embedded://ipadic: the model is for the dictionary "unidic", and the morphemes are of "ipadic" }
```

## 分かち書き済みの入力

`--input-layer` は、入力が何を持っているかを指定します。`morphemes` と `bunsetsu` では、入力はラティス形式で、辞書は読み込みません。`--dict` を付けるとエラーになります。

| 層 | 入力 | コマンドがすること | CaboCha では |
| --- | --- | --- | --- |
| `text` | テキスト | 分かち書きし、行を文に分け、文節に区切り、解析する | `-I0`。文には分けない |
| `morphemes` | ラティス形式の形態素。文節の行は読まない | 文節に区切り、解析する | `-I1` |
| `bunsetsu` | ラティス形式の形態素と文節 | 入力の文節を解析する | `-I2` |

```shell
lindera dependency parse --model ipadic.model --input-layer morphemes \
    --input tokens.lattice --output output.lattice
lindera dependency parse --model ipadic.model --input-layer bunsetsu \
    --input dev.lattice --output output.lattice
```

形態素と文節がコマンドの作るものと同じであれば、3 つの層は、1 つの文に同じ出力を返します。コーパスの正解に `bunsetsu` を使うと解析器だけを、`morphemes` を使うと区切りと解析器の両方を測れます。[評価](./evaluation.md)を見てください。ラティス形式の入力では、比べる辞書が無いので、各形態素が、モデルのスキーマの読む素性の列を持つことだけを検査します。

## CaboCha のオプションのうち残したもの

| CaboCha | このコマンド |
| --- | --- |
| `-f1`、ラティス形式 | 唯一の出力形式 |
| `-f0` 木、`-f2`、`-f3` XML、`-f4` CoNLL | 無い |
| `-I0`、`-I1`、`-I2`、入力の層 | `--input-layer` |
| `-I0` の行は、ひとつの文 | `--line-as-sentence`。既定では、行を文に分ける |
| `-O1`、`-O2`、`-O4`、出力の層 | 無い。形態素は `lindera tokenize` が、文節は `chunk` が書く |
| `-n`、固有表現 | 無い |

出力は、CaboCha の道具で読めます（[#1433](https://github.com/lindera/lindera/issues/1433)）。`cabocha-system-eval` は、この出力で [`evaluate`](./evaluation.md) と同じ数を数えます。`cabocha -I 2` は、文節つきの入力として受け取ります。

## 速度

UD Japanese-GSD の test のテキスト（543 文）で、Lindera 7.2 の既定のモデルと埋め込んだ IPADIC を使うと、コマンドは、テキストからラティス形式まで、毎秒約 6,800 文を書き出します。辞書とモデルの読み込みは約 6 ミリ秒です。数字はマシンによって変わります。`scripts/dependency/parse_speed.sh` で測れます。

## `lindera tokenize`

`lindera tokenize` は、解析器をトークンフィルターとして動かします。[トークンフィルター](./token_filter.md)を見てください。結果は、ラティス形式ではなく、JSON の出力のトークンに書かれます。`lindera` コマンドは、7.1.0 から、`lindera dependency` と同じく、既定のビルドにフィルターを持ちます。

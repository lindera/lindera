# 文節の区切り

文節の区切り（チャンキング）は、文の形態素を文節にまとめます。形態素ごとに、文節を始める（`B`）か、続ける（`I`）かを決めます。CaboCha と同じく、この 2 つのラベルの条件付き確率場を使います。

区切りは既定のビルドに入っていて、ほかのクレートを必要としません。モデルは、素性の文字列から `B` と `I` の重みへの表と、遷移の重みで、ラベルは Viterbi で求めます。表は、[モデルファイル](./model_file.md)の中の位置のまま読みます。学習は `train` feature の裏にあります。

## 文を区切る

```rust
use lindera_dependency::lattice::{self, LatticeMorpheme};
use lindera_dependency::model::Model;
use lindera_dependency::{Bunsetsu, Morpheme, Sentence};

let model = Model::new(std::fs::read("chunker.model")?)?;
let chunker = model.chunker().expect("the file has a chunker");

// The morphemes of 彼は本を読んだ。 as IPADIC gives them. Any type that
// implements `Morpheme` will do.
let morphemes = vec![
    LatticeMorpheme::new("彼", "名詞,代名詞,一般,*,*,*,彼,カレ,カレ"),
    LatticeMorpheme::new("は", "助詞,係助詞,*,*,*,*,は,ハ,ワ"),
    LatticeMorpheme::new("本", "名詞,一般,*,*,*,*,本,ホン,ホン"),
    LatticeMorpheme::new("を", "助詞,格助詞,一般,*,*,*,を,ヲ,ヲ"),
    LatticeMorpheme::new("読ん", "動詞,自立,*,*,五段・マ行,連用タ接続,読む,ヨン,ヨン"),
    LatticeMorpheme::new("だ", "助動詞,*,*,*,特殊・タ,基本形,だ,ダ,ダ"),
    LatticeMorpheme::new("。", "記号,句点,*,*,*,*,。,。,。"),
];

// The ranges of the bunsetsu, as indices into the morphemes.
let ranges = chunker.chunk(&morphemes)?;
assert_eq!(ranges, [0..2, 2..4, 4..7]);
```

`Chunker::chunk` は `&self` を取り、chunker は `Send + Sync` なので、1 つの chunker を複数のスレッドで使えます。先頭の形態素は必ず文節を始め、空の文には文節がありません。

空白（表層が空白文字だけの形態素。形態素解析がトークンとして返す全角空白など）は、モデルに渡しません。文節は、空白を除いた文の文節です。空白は、後ろの語の文節に入ります。文の最後の空白は、最後の文節に入ります。空白だけの文は、1 つの文節です。学習も、文の空白を同じように除きます。係り受けの解析の素性は、空白を除いた文節から作ります。

形態素は、モデルを学習した辞書のもので、同じ設定で分かち書きしたものでなければなりません。モデルは 1 つの辞書に属します。モデルのスキーマが読む列より少ない列しか持たない形態素は、エラーで断ります。[辞書の照合](./model_file.md#辞書の照合)を参照してください。

### 主辞と機能語を付ける

モデルファイルは、辞書の[スキーマ](./head_and_function_word.md)を持っていて、そこから各文節の主辞と機能語が決まります。次の例は、結果をラティス形式で書き出します。ここでの係り先は仮のもので、どの文節も次の文節に係るとしています。係り先は[解析器](./parsing.md)が求めます。

```rust
let schema = model.schema();
let count = ranges.len();
let bunsetsu = ranges
    .into_iter()
    .enumerate()
    .map(|(index, range)| {
        let positions = schema.positions(&morphemes[range.clone()]);
        let mut bunsetsu = Bunsetsu::new(range, (index + 1 < count).then_some(index + 1));
        bunsetsu.positions = positions;
        bunsetsu
    })
    .collect();
let sentence = Sentence::new(morphemes, bunsetsu)?;
let mut output = Vec::new();
lattice::write(&mut output, &sentence)?;
print!("{}", String::from_utf8(output)?);
```

```text
* 0 1D 0/1
彼	名詞,代名詞,一般,*,*,*,彼,カレ,カレ
は	助詞,係助詞,*,*,*,*,は,ハ,ワ
* 1 2D 0/1
本	名詞,一般,*,*,*,*,本,ホン,ホン
を	助詞,格助詞,一般,*,*,*,を,ヲ,ヲ
* 2 -1D 0/1
読ん	動詞,自立,*,*,五段・マ行,連用タ接続,読む,ヨン,ヨン
だ	助動詞,*,*,*,特殊・タ,基本形,だ,ダ,ダ
。	記号,句点,*,*,*,*,。,。,。
EOS
```

## モデルを学習する

Lindera が公開する [IPADIC のモデル](./model_file.md#ipadic-のモデル)には、区切りが入っています。[UniDic のモデル](./model_file.md#unidic-のモデル)も同じです。自分のモデルは、[学習データ](./training_data.md)から学習します。

```shell
cargo run --release -p lindera-cli -- dependency train-chunker \
    --input train.lattice --output chunker.model
```

モデルは IPADIC のものになります。`--dictionary-name` でほかの辞書（`unidic`・`unidic-cwj`・`unidic-csj`）を指定すると、その辞書の名前と[スキーマ](./head_and_function_word.md)がモデルに入り、列・テンプレート・係数は[その辞書の設定](#unidic-の場合)になります。

IPADIC で変換した UD Japanese-GSD の train では、数秒で終わり、最後に次を出力します。

```text
train.lattice: 7024 sentences
iterations: 167
feature strings: 5408
weights: 10822
bytes: 309775
```

出力は、辞書 `ipadic` の[モデルファイル](./model_file.md)で、部分は区切りだけです。同じデータで学習し直すと、同じバイト列になります。重みは `f64` です。形式は、最初のリリースまでに変わることがあります。

| オプション | 既定 | 意味 |
| --- | --- | --- |
| `--regularization` | `l1` | `l1` か `l2` |
| `--lambda` | `0.5` | 正則化の係数 |
| `--columns` | `surface,pos,cform` | テンプレートが読む列。`surface`（表層）、`pos`（品詞の階層を `-` でつないだもの）、`ctype`（活用型）、`cform`（活用形）、`base`（原形） |
| `--template` | CaboCha の区切りのテンプレートに、3 列目の 5 行を足したもの | CRF++ の形式のファイル |
| `--max-iterations` | `1000` | 反復の上限 |
| `--threads` | CPU の数 | スレッドの数 |
| `--sentences-only` | 無効 | 文だけで学習する。[文から作るテキスト](#文で終わらないテキスト)を足さない |

`chunk` は、モデルでファイルの形態素を区切り直します。[`evaluate`](./evaluation.md) で正解と比べるためのものです。

```shell
cargo run --release -p lindera-cli -- dependency chunk \
    --model chunker.model --input dev.lattice --output output.lattice
```

どの文節も次の文節に係るとして書き出します。区切りだけを測るためです。区切ってから解析するのは [`parse --input-layer morphemes`](./command_line.md#分かち書き済みの入力) です。

## 複数の文を含むテキスト

区切りは文を単位に学習しています。学習データの文は、句点の後に続きません。UD Japanese-GSD の train では、`。` は文の最後の形態素にしか現れません。そのため、テキストの途中の `。` の後の語をどう扱うかを、モデルは学習していません。そこで文節を始めないことが、よくありました（[#1512](https://github.com/lindera/lindera/issues/1512)）。Lindera 7.1 のモデルでは、雨が降った。試合は中止になった。 は 雨が / 降った / 。試合は / 中止に / なった。 になり、。 が後ろの語の文節に入ります。

そこで `Chunker::chunk` は、テキストの語を文に分け、文ごとにモデルに渡します。

- 文は、表層が `。`、`！`、`？`、`!`、`?` だけの形態素の後で終わります。`．` の後でも、数字が続かなければ終わります（`lindera_dependency::morpheme::is_sentence_end`）。半角の `.` では終わりません。UniDic は、`1.060` や `L.E.D.` の中の点にも句点の品詞を付けます。
- 文の終わりに続く文の終わりと閉じ括弧は、その文に入ります。その次の語が、文を始めます。つまり、文節を始めます。
- **切らない場合が 2 つあります**。どちらも、文の終わりの後の語が、引用の文節の一部になる場合です。1 つは、閉じ括弧の後にスキーマの機能語が続くときです（`…要請している。」と言った。` の と）。もう 1 つは、引用の助詞の と か って が続くときで、括弧が無くても切りません（`…同業者なのか？と、…`）。閉じ括弧が無ければ、ほかの機能語は、ほかの語と同じく文を始めます（`…なりました。だが、…`）。

括弧の中でも外でも同じです。[トークンフィルター](./token_filter.md#文)は、係り受けの解析のためにも、括弧の外の文の終わりでテキストを分けます。引用の中の文は、外の文と一緒に解析され、文節はここで分かれます。

区切りが文に分けるかどうかは、モデルのスキーマの設定 `Schema::sentence_split` で決まります。`Schema::ipadic()` と `Schema::unidic()` は分けます（`SentenceSplit::AfterEnds`）。[CaboCha のモデル](./cabocha_models.md)を変換したモデルは分けません（`SentenceSplit::None`）。CaboCha は、テキスト全体をそのまま区切りに渡すためです。版 3 のモデルファイル（Lindera 7.1）も分けません。`train-chunker` も、学習データの文を同じ位置で分けます。

UD Japanese-GSD の dev・test と UD Japanese-PUD の各文を、次の文とつないで測りました。そのままの形と、括弧に入れて と言った。 を続けた形です（IPADIC は 953 件、UniDic は 1,000 件）。形態素から区切った結果を、この規則の前と後で比べます。

| 辞書 | テキスト | 途中の句点の後で文節が始まる（前） | 規則あり | 文節の F（前） | 規則あり |
| --- | --- | --- | --- | --- | --- |
| IPADIC | つないだ形 | 70.04%, 61.90%, 67.84% | 100%, 100%, 100% | 94.42, 93.84, 95.59 | 97.07, 97.15, 98.05 |
| IPADIC | 括弧の形 | 70.04%, 61.90%, 67.84% | 100%, 100%, 100% | 94.78, 94.11, 95.79 | 97.27, 97.24, 98.13 |
| UniDic | つないだ形 | 30.56%, 35.83%, 36.03% | 100%, 100%, 100% | 90.65, 91.18, 93.08 | 97.09, 97.06, 98.03 |
| UniDic | 括弧の形 | 30.56%, 35.83%, 36.03% | 100%, 100%, 100% | 91.13, 91.54, 93.40 | 97.19, 97.13, 98.11 |

モデルの重みは、規則の有無で変わりません。コーパスのファイルをそのまま使うと、train では 1 文も変わらず、dev と PUD で 1 文ずつ変わります。どちらも、正解の文節になります。規則の代わりに、文をつないだテキストで学習する方法も試しました。その方法は `…。」と言った。` の と の前でも切ってしまい、括弧の形の F が 89〜91 に下がります。助詞すべてを例外にする形も試しました。その形では、でも や にもかかわらず で始まる文が切れなくなります。UniDic は、これらを助詞として返すためです。

## 文で終わらないテキスト

コーパスの文は句点で終わります。文だけで学習した区切りは、テキストの終わりを句点からしか学習しません。そのため、題、名詞句、検索のクエリでは、最後の文節の切れ目を誤ります（[#1499](https://github.com/lindera/lindera/issues/1499)）。人を噛んだ犬 は 人を / 噛んだ犬 になっていました。正しくは 人を / 噛んだ / 犬 です。そこで `train-chunker` は、入力の各文からテキストを 2 つ作り、それも学習に使います。

- 最後の句点を除いた文。
- 句。2 つ目から最後の 1 つ前までの文節のうち、ほかの語の後に助詞が続いて終わる最初の文節までを取り、その助詞を除いたもの（人を噛んだ犬が… から 人を噛んだ犬）。

どちらも文の先頭からの一部で、文節はその部分での文の文節です。`--sentences-only` を付けると、文だけで学習します。ライブラリでは `TrainOptions::unfinished_texts` がこの設定です。係り受けの解析器は、文をそのまま使って学習します。

テキストの最後の文節が正しい位置で始まる割合は、次のとおりです。区切りの学習に使っていないファイルから、同じ 2 つの方法でテキストを作り、形態素から区切りました。

| 辞書 | テキスト | 学習 | GSD dev | GSD test | PUD |
| --- | --- | --- | --- | --- | --- |
| IPADIC | 句点を除いた文 | 文だけ | 86.71% (424 / 489) | 83.33% (415 / 498) | 93.58% (918 / 981) |
| IPADIC | 句点を除いた文 | テキストを足す | 98.16% (480 / 489) | 96.79% (482 / 498) | 98.47% (966 / 981) |
| IPADIC | 句 | 文だけ | 69.69% (315 / 452) | 65.83% (314 / 477) | 75.82% (743 / 980) |
| IPADIC | 句 | テキストを足す | 97.12% (439 / 452) | 97.27% (464 / 477) | 99.18% (972 / 980) |
| UniDic | 句点を除いた文 | 文だけ | 97.42% (491 / 504) | 95.42% (500 / 524) | 98.49% (976 / 991) |
| UniDic | 句点を除いた文 | テキストを足す | 98.21% (495 / 504) | 96.95% (508 / 524) | 98.49% (976 / 991) |
| UniDic | 句 | 文だけ | 90.73% (411 / 453) | 90.27% (427 / 473) | 94.27% (922 / 978) |
| UniDic | 句 | テキストを足す | 96.25% (436 / 453) | 97.25% (460 / 473) | 99.18% (970 / 978) |

ファイルをそのまま使うと、2 つの学習に差はありません。区切りの F は、IPADIC ではテキストを足して 96.93・96.89・98.03、文だけで 96.85・96.92・98.04 です。UniDic では 97.07・97.11・98.03 と 97.03・97.24・98.00 です（区切りがすべて正しい文についての McNemar 検定で、6 通りとも p = 0.17 以上）。IPADIC の区切りは、261,858 バイトから 309,774 バイトになります。名詞で終わる句だけを足す形も測りましたが、結果は同じでした。その形は、辞書が名詞に付ける品詞の名前を必要とします。

## 精度

既定の設定で、UD Japanese-GSD（commit c662dc9）の train を IPADIC で学習したときの値です。

| | F | 精度 | 再現率 | すべての文節が合った文 |
| --- | --- | --- | --- | --- |
| UD Japanese-GSD dev | 96.97 | 97.12% (4,015 / 4,134) | 96.82% (4,015 / 4,147) | 436 / 506 |
| UD Japanese-GSD test | 96.89 | 96.83% (4,371 / 4,514) | 96.94% (4,371 / 4,509) | 457 / 542 |
| UD Japanese-PUD | 98.04 | 98.07% (9,648 / 9,838) | 98.02% (9,648 / 9,843) | 883 / 994 |

既定の設定は、train の 10 分割の交差検証で選びました。活用形は効き、活用型は効かず、L1 は L2 より良く、モデルは約 50 分の 1 になります。交差検証の表は[クレートの README](https://github.com/lindera/lindera/blob/main/lindera-dependency/README.md#how-the-defaults-were-chosen) にあり、[`scripts/dependency`](https://github.com/lindera/lindera/tree/main/scripts/dependency) で流し直せます。

## UniDic の場合

この節の 2 つの表の数字は、実験を行ったときの値で、Lindera 7.1 の区切りとスキーマによるものです。主辞が見つからない文節の主辞を変える前（[#1507](https://github.com/lindera/lindera/issues/1507)）、文で終わらないテキストで区切りを学習する前（[#1499](https://github.com/lindera/lindera/issues/1499)）の値です。実験は流し直していません。7.2 のモデルは、これらのファイルで 7.1 のモデルと差がありません（McNemar 検定で、4 つの辞書とも p は 0.09 以上）。

`train-chunker --dictionary-name unidic`（または `unidic-cwj`・`unidic-csj`）は、IPADIC とは別の設定で学習します。列は、表層・品詞・活用形・原形の 4 つで、テンプレートは `Template::unidic()`、正則化は L1 の係数 0.25 です。辞書の設定は `TrainOptions::for_dictionary` が返します。IPADIC の場合と同じく、コマンドのオプションで、どれも置き換えられます。

設定は、train の交差検証で UniDic CWJ を使って選び直しました。残りの 2 つの辞書でも同じ結論です。UniDic の原形は語彙素で、表記が違っても同じ値になります。IPADIC では効かなかった原形が、ここでは効きます。10 分割の F、片方の設定だけが正しく区切った文の数、McNemar の検定の結果です。

| 辞書 | IPADIC の設定 | UniDic の設定 | 前者だけ / 後者だけ | p |
| --- | --- | --- | --- | --- |
| `unidic` | 97.02 | 97.15 | 75 / 122 | 0.0010 |
| `unidic-cwj` | 97.02 | 97.22 | 59 / 131 | < 0.0001 |
| `unidic-csj` | 96.94 | 97.08 | 74 / 131 | 0.0001 |

学習に使っていないファイルでは、2 つの設定を見分けられません。ファイルが小さいためです（506・542・994 文）。IPADIC の設定での F と、UniDic の設定での F です。

| 辞書 | UD Japanese-GSD dev | UD Japanese-GSD test | UD Japanese-PUD |
| --- | --- | --- | --- |
| `unidic` | 96.89 と 97.03 (p 0.09) | 97.08 と 97.24 (p 0.82) | 98.02 と 98.00 (p 1.00) |
| `unidic-cwj` | 96.63 と 96.63 (p 1.00) | 96.85 と 97.02 (p 0.50) | 97.96 と 97.89 (p 0.70) |
| `unidic-csj` | 96.60 と 96.60 (p 0.69) | 96.79 と 96.95 (p 0.48) | 97.94 と 97.78 (p 0.34) |

UD Japanese-PUD は、UniDic の設定のほうが低く出ます。有意な差ではありません。設定は、IPADIC と同じく、交差検証が選んだものにしています。交差検証の表は、[クレートの README](https://github.com/lindera/lindera/blob/main/lindera-dependency/README.md#the-settings-for-unidic) にあります。

## 素性の作り方

素性の文字列は 2 段階で作り、どちらも差し替えられます。

1. **列。** 形態素ごとに、モデルの列をスキーマを通して読みます。表層、品詞、活用形です。
2. **テンプレート。** CRF++ の形式のテンプレートが、その形態素と前後の形態素の列を、素性の文字列に展開します。`U02:%x[0,0]` はその形態素の 1 列目、`U11:%x[-1,1]` は 1 つ前の形態素の 2 列目です。文の外の位置は `_B-1`、`_B+1` などになります。

復号は、素性の文字列と重みの表だけを見ます。`Chunker::features` が文字列を作り、`Chunker::labels` がそれを復号するので、自分で書いた取り出し方から同じ復号を使えます。

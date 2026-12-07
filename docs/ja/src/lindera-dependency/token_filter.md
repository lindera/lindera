# トークンフィルター

トークンフィルター `japanese_dependency` は、Lindera のトークナイザーの中で係り受けを解析します。テキストのトークンを文節にまとめ、各文節の係り先の文節を求めて、結果をすべてのトークンに書き込みます。`lindera` コマンド、設定ファイル、Lindera の `Tokenizer` を使うプログラムから呼ぶのは、このフィルターです。テキストを CaboCha のラティス形式に解析するには、[コマンドライン](./command_line.md)を見てください。

フィルターは、トークンを足しも消しも書き換えもしません。MeCab 形式と分かち書きの出力はフィルターなしのときと同じで、JSON の出力には、トークンごとにキーが 1 つ増えます。

## フィルターの入ったビルド

フィルターは `lindera-analysis` の `dependency` feature の裏にあり、`lindera`、`lindera-cli`、各バインディングがその feature を引き継ぎます。`lindera` コマンドと 5 つのバインディングは、7.1.0 から、既定のビルドにこの feature を持つので、インストールしたパッケージにフィルターが入っています。ライブラリの `lindera` と `lindera-analysis` は、既定では持ちません。

```toml
[dependencies]
lindera = { version = "7.1", features = ["dependency"] }
```

feature を付けていないビルドも、フィルターの名前は知っていて、何が足りないかを伝えます。

```text
the token filter japanese_dependency needs a build with the feature `dependency`
```

フィルターにはモデルが必要で、モデルはパッケージに入っていません。[モデル](#モデル)を見てください。

## バインディングから

Python、Node.js、Ruby、PHP では、ほかのフィルターと同じく、`kind` とモデルのパスでフィルターを足します。トークンには `dependency` が入ります。下の 5 つのフィールドを持つオブジェクトで、フィルターを使わなければ何も入りません（`None`、`nil`、`null`、プロパティなし）。WebAssembly ではパスを読めないので、`appendDependencyFilter` にモデルのバイト列を渡します。7.1.0 から、配布しているパッケージにフィルターが入っています。各バインディングの API のページに例があります: [Python](../lindera-python/tokenizer_api.md#tokendependency)、[Node.js](../lindera-nodejs/tokenizer_api.md#tokendependency)、[Ruby](../lindera-ruby/tokenizer_api.md#tokendependency)、[PHP](../lindera-php/tokenizer_api.md#tokendependency)、[WebAssembly](../lindera-wasm/tokenizer_api.md#tokendependency)。

## モデル

フィルターの引数は `model` の 1 つです。文節の区切りと解析器の両方を持ち、トークナイザーの辞書に合ったモデルファイルのパスを渡します。`embedded://ipadic` を渡すと、feature `embed-dependency-ipadic` を付けたビルドが持つモデルを使います。[IPADIC のモデル](./model_file.md#ipadic-のモデル)は、7.1.0 から、Lindera のリリースが公開します。[`lindera dependency download ipadic`](../lindera-cli/commands.md#係り受け解析のモデルのダウンロード) でインストールでき、そのパスが表示されます。3 つの UniDic の辞書でも同じで、`ipadic` のところが `unidic`・`unidic-cwj`・`unidic-csj` になります（[UniDic のモデル](./model_file.md#unidic-のモデル)）。学習の方法は[係り受けの解析](./parsing.md)に、ファイルの中身は[モデルファイル](./model_file.md)にあります。

モデルは、フィルターを作るときに 1 回だけ読み、トークナイザーの複製の間で共有します。読めないファイル、モデルファイルでないファイル、区切りか解析器の無いファイルは、テキストを読む前の、この時点でエラーになります。

## コマンドラインから

```shell
echo '彼は赤い花を見た。' | lindera tokenize --dict embedded://ipadic --output json \
    --token-filter 'japanese_dependency:{"model":"ipadic.model"}'
```

出力の各トークンに `dependency` が付きます。最初のトークンは、次のとおりです。

```json
{
  "base_form": "彼",
  "byte_end": 3,
  "byte_start": 0,
  "conjugation_form": "*",
  "conjugation_type": "*",
  "dependency": {
    "bunsetsu": 0,
    "head": 3,
    "role": "head",
    "score": 0.0,
    "sentence": 0
  },
  "part_of_speech": "名詞",
  "part_of_speech_subcategory_1": "代名詞",
  "part_of_speech_subcategory_2": "一般",
  "part_of_speech_subcategory_3": "*",
  "pronunciation": "カレ",
  "reading": "カレ",
  "surface": "彼",
  "word_id": 211398
}
```

8 つのトークンすべてを、表層と `dependency` だけで並べると、次のようになります。

```text
彼    {"bunsetsu": 0, "head": 3, "role": "head", "score": 0.0, "sentence": 0}
は    {"bunsetsu": 0, "head": 3, "role": "function", "score": 0.0, "sentence": 0}
赤い  {"bunsetsu": 1, "head": 2, "role": "head_function", "score": 0.6995669465539138, "sentence": 0}
花    {"bunsetsu": 2, "head": 3, "role": "head", "score": 0.0, "sentence": 0}
を    {"bunsetsu": 2, "head": 3, "role": "function", "score": 0.0, "sentence": 0}
見    {"bunsetsu": 3, "head": null, "role": "head", "score": 0.0, "sentence": 0}
た    {"bunsetsu": 3, "head": null, "role": "function", "score": 0.0, "sentence": 0}
。    {"bunsetsu": 3, "head": null, "role": "other", "score": 0.0, "sentence": 0}
```

彼は → 見た。、赤い → 花を、花を → 見た。 という解析で、同じ文に `lindera dependency parse` が書き出すものと同じです。

## 設定ファイルから

```yaml
segmenter:
  mode: "normal"
  dictionary: "embedded://ipadic"

token_filters:
  - kind: "japanese_dependency"
    args:
      model: "ipadic.model"
  - kind: "japanese_stop_tags"
    args:
      tags:
        - "助詞"
        - "助動詞"
        - "記号"
```

絶対パスでないパスは、設定ファイルのあるディレクトリからではなく、プログラムを動かしているディレクトリから読みます。

## Rust から

```rust
use std::path::Path;

use lindera::analysis::token_filter::BoxTokenFilter;
use lindera::analysis::token_filter::japanese_dependency::JapaneseDependencyTokenFilter;
use lindera::analysis::tokenizer::Tokenizer;
use lindera::dictionary::load_dictionary;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;

fn main() -> lindera::LinderaResult<()> {
    let dictionary = load_dictionary("embedded://ipadic")?;
    let mut tokenizer = Tokenizer::new(Segmenter::new(Mode::Normal, dictionary, None));
    let filter = JapaneseDependencyTokenFilter::from_path(Path::new("ipadic.model"))?;
    tokenizer.append_token_filter(BoxTokenFilter::from(filter));

    for token in tokenizer.tokenize("彼は赤い花を見た。")? {
        if let Some(dependency) = token.dependency() {
            println!(
                "{}\t{}\t{:?}\t{}",
                token.surface,
                dependency.bunsetsu,
                dependency.head,
                dependency.role.as_str()
            );
        }
    }
    Ok(())
}
```

```text
彼      0       Some(3) head
は      0       Some(3) function
赤い    1       Some(2) head_function
花      2       Some(3) head
を      2       Some(3) function
見      3       None    head
た      3       None    function
。      3       None    other
```

`JapaneseDependencyTokenFilter::from_bytes` は、モデルのバイト列からフィルターを作ります。プログラムに埋め込んだモデルや、ファイル以外から得たモデルに使います。どのフィルターも書き込んでいないトークンでは、`Token::dependency` は `None` です。

## トークンに書かれるもの

| フィールド | 内容 |
| --- | --- |
| `sentence` | テキストの中での文の番号。0 から |
| `bunsetsu` | 文の中での、そのトークンの文節の番号。0 から |
| `head` | その文節の係り先の文節の番号。同じ文の中の番号で、文の最後の文節では `null`（`None`） |
| `role` | 文節の中でのトークンの役割。`head`、`function`、`head_function`、`other` のどれか |
| `score` | その文節を係り先に付けた判定のスコア。判定の無いところは 0（最後の文節に係る文節など） |

`sentence` と `bunsetsu` が同じトークンが、1 つの文節です。`head` は文節の主辞、`function` は機能語です。`head_function` は両方を兼ねるトークンで、上の例の 赤い がそうです。`other` は、記号のように、どちらでもないものです。規則は[主辞と機能語](./head_and_function_word.md)にあります。

## 文

モデルは文を単位に学習しているので、フィルターはテキストを文に分け、文ごとに解析します。文節の番号は、文ごとに 0 から振ります。[`lindera dependency parse`](./command_line.md#複数の文を含む行) も、テキストの行を同じ規則（`lindera-dependency` の `Schema::sentence_ends`）で分けるので、同じテキストは、どちらから入れても同じ解析になります。

- 文は、括弧の外にある `。`、`！`、`？`（と `!`、`?`）のトークンの後で終わります。その後に続く同じ種類のトークン、閉じ括弧、空白（全角空白はトークンです）は、同じ文に入ります。
- 全角のピリオド `．` は、`３．１４` のように直後が数字のときを除いて、文を終えます。
- 半角のピリオド `.` は、文を終えません。数（`4.20`）や `...`、名前の中に現れるためです。
- 最後の終わりの後に残ったものも、1 つの文です。
- 括弧の中の文の終わりでは、ここでは文を終えません。引用は、外の文と一緒に解析します。文節は、区切りが分けます（[複数の文を含むテキスト](./chunking.md#複数の文を含むテキスト)）。
- 辞書がまとめた記号だけのトークンは、文の終わりも括弧も、記号ごとに読みます。IPADIC では、`(笑)。` は `(`、笑、`)。` になり、その `)` が括弧を閉じ、`。` が文を終えます。`「` の後の `?」` は、文を終えずに括弧を閉じます。Lindera 7.2.0 は、どちらも括弧として読まず、その後のテキストでは文を切りませんでした。
- 改行はトークンではないので、文を終えません。`lindera tokenize` は入力を 1 行ずつ読むので、そこでは改行で分かれます。

```text
彼は「駅に着いた。誰もいない！」と言った。本当？
```

```text
彼    0  0  5     head
は    0  0  5     function
「    0  1  2     other
駅    0  1  2     head
に    0  1  2     function
着い  0  2  4     head
た    0  2  4     function
。    0  2  4     other
誰    0  3  4     head
も    0  3  4     function
い    0  4  5     head
ない  0  4  5     other
！    0  4  5     other
」    0  4  5     other
と    0  4  5     function
言っ  0  5  None  head
た    0  5  None  function
。    0  5  None  other
本当  1  0  None  head_function
？    1  0  None  other
```

列は、表層、文、文節、係り先、役割です。括弧の中の句点と `！` では文が終わりません。2 つ目の文は 本当 から始まり、その文節の番号はまた 0 です。

テキストの中で閉じられない開き括弧は、括弧として数えません。`:(` や、`）` の無い `（` の後の文も、その前の文と同じように分かれます。Lindera 7.2.0 では、そうした `（` の後と、`(` を別の語にする UniDic での `:(` の後は、テキストの残りが 1 つの文になっていました。IPADIC は `:(` を 1 語にし、7.2.0 はそれを括弧として読みませんでした。

## フィルターを置く位置

このフィルターは、トークンフィルターの最初に置きます。モデルは、辞書が返したままのトークンを読みます。後ろのフィルターは、このフィルターが書き込んだトークンを受け取ります。上の設定では、`japanese_stop_tags` が助詞を消し、残ったトークンは `dependency` を持ったままです。

前のフィルターが消したりつないだりしたトークンは、断ります。

```text
japanese_dependency: token 1 ("赤い") is at position 2 with a length of 1: an earlier token filter removed or joined tokens; put this filter before it
```

これは、トークンの位置から見分けています。見分けられず、エラーなしに誤った解析になるものもあります。前のフィルターが書き換えた表層や素性（`japanese_base_form`、`lowercase`）と、テキストの末尾から消されたトークンです。文字フィルターは、辞書が読む前のテキストを変えます。これも、モデルが学習したテキストではなくなります。

トークンをつなぐフィルターは、このフィルターの後に置きます。後に置いた `japanese_compound_word` は、1 つの文節のトークンをつなぎ、このフィルターが書き込んだものを残します。[ペアに複合名詞を入れる](#ペアに複合名詞を入れる)を参照してください。

## 係り受けペア

トークンフィルター `japanese_dependency_pair` は、7.2.0 から使えます。`japanese_dependency` が書き込んだ結果を、検索エンジンの term に変えます。`japanese_dependency` の後に置くと、テキストのトークンを、ほかの文節に係る文節ごとのトークン 1 つに置き換えます。これが**係り受けペア**で、文節の主辞と、係り先の文節の主辞の組です。ペアの使いみちは、[検索で使う: 係り受けペア](./reading_the_result.md#検索で使う-係り受けペア)にあります。

```shell
echo '頭痛を治す薬。' | lindera tokenize --dict embedded://ipadic --output wakati \
    --token-filter 'japanese_dependency:{"model":"ipadic.model"}' \
    --token-filter japanese_dependency_pair
```

```text
頭痛>治す 治す>薬
```

引数 `form` で、2 つの形のどちらかを選びます。

| `form` | ペア | 頭痛を治す薬。 の結果 |
| --- | --- | --- |
| `word`（既定） | `<word>><head word>` | `頭痛>治す` と `治す>薬` |
| `word_particle` | `<word>/<particle>><head word>` | `頭痛/を>治す` |

- 文節の**語**は、主辞の基本形です。トークンフィルター `japanese_base_form` と同じ読み方をするので、治す と 治さ は同じペアになります。
- **助詞**は、文節の機能語が助詞のときの、その語です。`word_particle` では、助詞の無い文節からペアは出ません。表の 治す がそうです。
- 助詞なしのペアは役割を区別せず、助詞つきのペアは区別します。犬が人を噛んだ。人が犬を噛んだ。 は、`word` では `犬>噛む`、`人>噛む`、`人>噛む`、`犬>噛む` になり、`word_particle` では `犬/が>噛む`、`人/を>噛む`、`人/が>噛む`、`犬/を>噛む` になります。形ごとにトークナイザーを 1 つずつ用意して 2 つのフィールドに入れ、検索では 2 つ目の重みを大きくします。
- 文の最後の文節はどこにも係らないので、ペアになりません。主辞の無い文節と、係り先に主辞が無い文節も同じです。同じペアがテキストに 2 回あれば、犬の例のように 2 回出します。
- 区切りの `>` と `/` は、語がそれを含むときも、そのまま書きます。

ペアのトークンは、係る側の文節の主辞のトークンを、4 つの点で変えたものです。`surface` はペアです。バイト位置は、その文節の先頭から、係り先の文節の終わりまでです。位置は、ペアの中での順番で、0 から数えます。位置の長さは 1 です。トークンの詳細と `dependency` はそのまま残るので、JSON の出力には、その語の品詞と、係り受けの点数があります。`頭痛/を>治す` のトークンは、次のとおりです。

```json
{
  "base_form": "頭痛",
  "byte_end": 15,
  "byte_start": 0,
  "conjugation_form": "*",
  "conjugation_type": "*",
  "dependency": {
    "bunsetsu": 0,
    "head": 1,
    "role": "head",
    "score": 1.819070260889429,
    "sentence": 0
  },
  "part_of_speech": "名詞",
  "part_of_speech_subcategory_1": "一般",
  "part_of_speech_subcategory_2": "*",
  "part_of_speech_subcategory_3": "*",
  "pronunciation": "ズツー",
  "reading": "ズツウ",
  "surface": "頭痛/を>治す",
  "word_id": 379590
}
```

このフィルターは、トークンを読むだけでモデルが要らないので、どのビルドにも入ります。前に `japanese_dependency` が無いと読むものが無く、最初のテキストでエラーになります。

```text
Error: LinderaError { kind: Args, source: japanese_dependency_pair: token 0 ("頭痛") has no dependency; put the token filter japanese_dependency before this one }
```

クエリのように、名詞で終わり句点の無いテキストも、句点を付けたときと同じペアになります。人を噛んだ犬 も 人を噛んだ犬。 も `人>噛む` と `噛む>犬` で、。 を足す必要はありません。Lindera 7.1 の区切りは文だけで学習していたので、人を噛んだ犬 を 人を / 噛んだ犬 と区切り、。 を足す必要がありました。7.2 からは、句点の無いテキストも使って区切りを学習しています（[#1499](https://github.com/lindera/lindera/issues/1499)。[検索で使う: 係り受けペア](./reading_the_result.md#検索で使う-係り受けペア)を参照）。

設定ファイルでは、`japanese_dependency` の後に 1 つ足すだけです。

```yaml
token_filters:
  - kind: "japanese_dependency"
    args:
      model: "/path/to/ipadic.model"
  - kind: "japanese_dependency_pair"
    args:
      form: "word_particle"
```

### ペアに複合名詞を入れる

文節の主辞は 1 つの語で、複合名詞では末尾の語です。台風5号が からは 号 が得られ、東西銀行 と 南北銀行 からは、どちらも 銀行 が得られます。

```shell
echo '台風5号が発生した。東西銀行が南北銀行を買収した。' | lindera tokenize --dict embedded://ipadic --output wakati \
    --token-filter 'japanese_dependency:{"model":"ipadic.model"}' \
    --token-filter 'japanese_dependency_pair:{"form":"word_particle"}'
```

```text
号/が>発生 銀行/が>買収 銀行/を>買収
```

2 つのフィルターの間にトークンフィルター `japanese_compound_word` を置くと、複合名詞の名詞が 1 つのトークンにつながり、ペアに複合名詞の全体が入ります。

```shell
echo '台風5号が発生した。東西銀行が南北銀行を買収した。' | lindera tokenize --dict embedded://ipadic --output wakati \
    --token-filter 'japanese_dependency:{"model":"ipadic.model"}' \
    --token-filter 'japanese_compound_word:{"tags":["名詞,一般","名詞,数","名詞,接尾,一般"],"new_tag":"名詞,一般"}' \
    --token-filter 'japanese_dependency_pair:{"form":"word_particle"}'
```

```text
台風5号/が>発生 東西銀行/が>買収 南北銀行/を>買収
```

- `japanese_dependency` の後では、`japanese_compound_word` は 1 つの文節のトークンだけをつなぎます。つないだトークンは、つないだトークンの中に主辞があれば主辞になります（機能語も同じです）。Lindera 7.3.0 までは、つないだトークンが先頭のトークンの役割のままで、文節に主辞が無くなり、ペアができませんでした。
- 順序を守ります。`japanese_compound_word` を `japanese_dependency` の前に置くと、最初のテキストで、[フィルターを置く位置](#フィルターを置く位置)のエラーになります。
- つないだトークンの語は、その表層です。基本形はありません。
- 何をつなぐかは `tags` で決まり、ペアは同じ語どうしでしか一致しません。する を付けて動詞になる名詞のタグ（`名詞,サ変接続`）を入れると、経営統合を発表した は `統合/を>発表` ではなく `経営統合/を>発表` になり、男を現行犯逮捕した は `男/を>逮捕` ではなく `男/を>現行犯逮捕` になります。数のタグ（`名詞,数`）を入れると、7議席を獲得した は `議席/を>獲得` ではなく `7議席/を>獲得` になります。文書とクエリには、同じフィルターを使います。
- 括弧があると、つなぐ並びはそこで切れます。山田太郎容疑者（35歳）を の主辞は括弧の中の 歳 で、つないでも変わりません。

## 辞書

モデルは、別の辞書のトークンに対して、失敗せずに誤った答えを返します。フィルターは、トークンの辞書の名前をモデルファイルの中の名前と比べ、違えば止まります。

```text
the model is for the dictionary "unidic", and the morphemes are of "ipadic"
```

モデルが読む数より素性の少ないトークンも、断ります。

## 速度

UD Japanese-GSD の test のテキスト（543 文、12,644 トークン）で、Lindera 7.2 の既定のモデルと埋め込んだ IPADIC を使うと、フィルターは `lindera tokenize` に 1 トークンあたり約 5.2 マイクロ秒を足します。フィルター付きで毎秒約 180,000 トークン（約 7,700 文）、フィルターなしでは毎秒約 2,900,000 トークンです。モデルを読むフィルターの作成には、約 5 ミリ秒かかります。数字はマシンによって変わります。

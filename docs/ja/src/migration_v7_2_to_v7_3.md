# v7.2 から v7.3 への移行

このガイドは、v7.3.0 で、既存のコードとファイルに影響する変更をまとめたものです。どれも文節の係り受け解析（[Lindera Dependency](./lindera-dependency.md)）の変更です。破壊的変更は 1 つで、`lindera-dependency` の Rust の API にあります。マイナーの版に入れたのは、v7.2 のときと同じく、メンテナーの決定です（[#1529](https://github.com/lindera/lindera/issues/1529)）。

## 概要

| 変更 | 影響を受けるもの | すること |
| --- | --- | --- |
| **`chunker::TrainOptions` に欄 `eta` が増えた** | 全部の欄を書いた構造体式で `lindera_dependency::chunker::TrainOptions` を組み立てる Rust のコード | `eta: 0.00005` を足すか、式の最後に `..Default::default()` を書く |
| **`lindera dependency parse` が、テキストの行を文に分ける** | テキストの 1 行ごとに `EOS` を 1 つ読むコード | 何もしなくてよい。1 行を 1 文にするなら `--line-as-sentence` を付ける |
| **記号の語を 1 文字ずつ読む** | 辞書が記号を 1 語にまとめるテキストの、文節や文に頼るコード。IPADIC の `!?` や `)。` がそうです | 何もしなくてよい。文の終わりから文節が始まらず、そうした語が文を終える |
| **閉じられない開き括弧は、括弧ではない** | そうした括弧を含むテキストの文に頼るコード | 何もしなくてよい。その後ろの文も分ける |
| **素性の群 `agree` で学習したモデルを、v7.2 は読めない** | そうしたモデルファイルを渡された v7.2 のプログラム | `agree` なしで学習したモデルを渡す |

このクレートのモデルで、`lindera dependency parse` やトークンフィルター `japanese_dependency` を使ってテキストを解析するコードは、変更が要りません。モデルファイルは版 4 のままで、公開するモデルは v7.2 と同じ設定で学習します。

## 区切りの `TrainOptions` に欄が増えた

`lindera_dependency::chunker::TrainOptions` に、欄 `eta: f64` が増えました（[#1529](https://github.com/lindera/lindera/issues/1529)）。学習の収束判定の許容値です（[モデルを学習する](./lindera-dependency/chunking.md#モデルを学習する)を参照）。`TrainOptions` は `#[non_exhaustive]` ではないので、全部の欄を書いた構造体式は、コンパイルできなくなります。

```text
error[E0063]: missing field `eta` in initializer of `lindera_dependency::chunker::TrainOptions`
```

`eta: 0.00005` を足してください。これまでのすべての学習の許容値で、v7.3 からの既定です。または、式の最後に `..Default::default()` か `..TrainOptions::for_dictionary(name)?` を書いてください。こう書くと、今後に欄が増えても影響を受けません。`lindera dependency train-chunker` では `--eta` で指定します。

## `lindera dependency parse` が、テキストの行を文に分ける

`lindera dependency parse` は、テキストの各行を、トークンフィルター `japanese_dependency` と同じ規則で文に分け、文ごとに `EOS` を書きます（[#1521](https://github.com/lindera/lindera/issues/1521)。[複数の文を含む行](./lindera-dependency/command_line.md#複数の文を含む行)を参照）。v7.2 は、CaboCha と同じく 1 行を 1 文として扱っていました。解析器は、渡されたものから 1 つの木を作ります。v7.2 では、雨が降った。試合は中止になった。 は 1 つの文で、降った。 が 試合は に係り、`EOS` は 1 つでした。v7.3 では、雨が / 降った。 と 試合は / 中止に / なった。 の 2 文になり、それぞれに `EOS` が付きます。

- `--line-as-sentence` を付けると、v7.2 と同じく 1 行を 1 文として扱います。
- 1 文だけの行は、今までどおり 1 文です。
- 入力の層 `morphemes` と `bunsetsu` は分けません。今までどおり、各文は `EOS` で終わります。これらの層と `--line-as-sentence` を一緒に使うとエラーになります。

## 記号の語を 1 文字ずつ読む

辞書は、記号を 1 語にまとめることがあります。IPADIC には半角の記号の語が 1 つも無く、行くの!? を 行く、の、`!?` に、面白い(笑)。 を 面白い、`(`、笑、`)。` に分けます。v7.3 は、こうした語を、文の終わりと括弧について 1 文字ずつ読みます（[#1520](https://github.com/lindera/lindera/issues/1520)。[複数の文を含むテキスト](./lindera-dependency/chunking.md#複数の文を含むテキスト)と[文](./lindera-dependency/token_filter.md#文)を参照）。

- **文の終わりから文節は始まらない。** 文の終わりと、その後に続く文の終わりや閉じ括弧は、モデルの判定に関わらず、前の文節に入ります。v7.2 では、行くの!? は 行くの / !? に、彼は「すごい!」と言った。 は 彼は / 「すごい / !」と / 言った。 になっていました。v7.3 では 行くの!? と 彼は / 「すごい!」と / 言った。 になります。
- **文を終える記号の語は、文を終える。** v7.2 のトークンフィルターは、`)。` を閉じ括弧として読まなかったので、その前の `(` が開いたままになり、面白い(笑)。次も見る。 は 1 つの文でした。v7.3 では、次も見る。 が別の文になります。`lindera dependency parse` も、同じところで行を分けます。
- UD Japanese-GSD の test では、IPADIC のモデルの区切りの F が 97.02 になり（v7.2 は 96.89）、形態素から解析した係り受け 3,967 のうち 3,361 が正しくなりました（v7.2 は 3,355）（[精度](./lindera-dependency/parsing.md#精度)）。3 つの UniDic の辞書は、こうした記号を別々の語にするので、数字は変わりません。

## 閉じられない開き括弧は、括弧ではない

トークンフィルター `japanese_dependency` は、括弧の中では文を分けません。v7.2 では、テキストの中で閉じられない開き括弧があると、テキストの残りが 1 つの文になりました。彼は（注を見よ。次へ進む。 は 1 つの文でした。v7.3 では、そうした括弧は括弧ではなく、次へ進む。 が別の文になります（[#1520](https://github.com/lindera/lindera/issues/1520)）。`lindera dependency parse` も、同じところで行を分けます。

## 群 `agree` で学習したモデル

解析器に、素性の群 `agree` が増えました。既定の集合には入っていません（[#1528](https://github.com/lindera/lindera/issues/1528)。[素性の集合](./lindera-dependency/parsing.md#素性の集合)を参照）。v7.2 と v7.3 は、互いのモデルファイルを読めます。ただし、v7.2 は、解析器を `agree` で学習したモデルを断ります。

```text
the model has a feature set that is not one: "agree" is not a group of features
```

公開するモデルと、`--features` を付けない `train-parser` は、この群を使いません。

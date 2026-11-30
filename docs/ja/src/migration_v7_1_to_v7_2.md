# v7.1 から v7.2 への移行

このガイドは、v7.2.0 で、既存のコードとファイルに影響する変更をまとめたものです。どれも文節の係り受け解析（[Lindera Dependency](./lindera-dependency.md)）の変更です。破壊的変更は 2 つで、`lindera-dependency` の Rust の API にあります。マイナーの版に入れたのは、メンテナーの決定です（[#1507](https://github.com/lindera/lindera/issues/1507)、[#1499](https://github.com/lindera/lindera/issues/1499)）。

## 概要

| 変更 | 影響を受けるもの | すること |
| --- | --- | --- |
| **`Schema` に欄 `head_fallback` と `sentence_split` が増えた** | 全部の欄を書いた構造体式で `lindera_dependency::Schema` を組み立てる Rust のコード | 2 つの欄を足すか、式の最後に `..Schema::default()` を書く |
| **`chunker::TrainOptions` に欄 `unfinished_texts` が増えた** | 全部の欄を書いた構造体式で `lindera_dependency::chunker::TrainOptions` を組み立てる Rust のコード | `unfinished_texts` を足すか、式の最後に `..Default::default()` を書く |
| **`train-chunker` が、文から作ったテキストも学習に使う** | 自分で学習する区切り。同じデータから、v7.1 とは別のモデルができる | 何もしなくてよい。v7.1 と同じモデルが要るなら `--sentences-only` を付ける |
| **モデルファイルが版 4 になった** | v7.2 で作ったモデルファイルを渡された v7.1 のプログラム | プログラムと同じ版のモデルを使う。v7.2 は v7.1 のモデルファイルを読める |
| **公開するモデルを作り直した** | スコアを比べるコード、句点の無いテキストに 。 を足しているコード | 何もしなくてよい。。 は要らなくなった |
| **複数の文を含むテキストを、文に分けて区切る** | 途中に `。` があるテキストの文節に頼るコード | 何もしなくてよい。`。` の後で文節が始まる |
| **空白は語ではなくなった** | 全角空白を含むテキストの文節に頼るコード | 何もしなくてよい。空白は、単独の文節にも主辞にもならなくなった |

このクレートのモデルで、`lindera dependency parse` やトークンフィルター `japanese_dependency` を使ってテキストを解析するコードは、変更が要りません。

## `Schema` に欄が 2 つ増えた

`lindera_dependency::Schema` に、欄 `head_fallback: HeadFallback` が増えました（[#1507](https://github.com/lindera/lindera/issues/1507)）。規則で主辞が見つからない文節で、どの形態素を主辞にするかを決めます。括弧の中に する だけがある文節がそうです（[主辞が見つからない文節](./lindera-dependency/head_and_function_word.md#主辞が見つからない文節)を参照）。欄 `sentence_split: SentenceSplit` も増えました（[#1512](https://github.com/lindera/lindera/issues/1512)）。区切りが、テキストを文に分けてからモデルに渡すかどうかを決めます（[複数の文を含むテキスト](./lindera-dependency/chunking.md#複数の文を含むテキスト)を参照）。`Schema` は `#[non_exhaustive]` ではないので、全部の欄を書いた構造体式は、コンパイルできなくなります。

```text
error[E0063]: missing fields `head_fallback` and `sentence_split` in initializer of `lindera_dependency::Schema`
```

`head_fallback: HeadFallback::FirstMorpheme` と `sentence_split: SentenceSplit::None` を足してください。これまでのスキーマと同じ動きです。`HeadFallback::FirstWord` と `SentenceSplit::AfterEnds` にすると、v7.2 からの `Schema::ipadic()` と `Schema::unidic()` と同じ動きになります。または、式の最後に `..Schema::default()` を書いてください。こう書くと、今後に欄が増えても影響を受けません。`Schema::ipadic()` や `Schema::unidic()` をそのまま使うコード、それらで式を終えるコード（`..Schema::ipadic()`）、モデルファイルのスキーマを使うコードは、影響を受けません。

## 区切りの `TrainOptions` に欄が増えた

`lindera_dependency::chunker::TrainOptions` に、欄 `unfinished_texts: bool` が増えました（[#1499](https://github.com/lindera/lindera/issues/1499)）。`TrainOptions` は `#[non_exhaustive]` ではないので、全部の欄を書いた構造体式は、コンパイルできなくなります。

```text
error[E0063]: missing field `unfinished_texts` in initializer of `lindera_dependency::chunker::TrainOptions`
```

`unfinished_texts: false` を足してください。これまでの学習と同じ動きです。`true` にすると、v7.2 からの既定と同じ動きになります。または、式の最後に `..Default::default()` か `..TrainOptions::for_dictionary(name)?` を書いてください。こう書くと、今後に欄が増えても影響を受けません。

## `train-chunker` が、文から作ったテキストも学習に使う

`lindera dependency train-chunker` と `chunker::train` は、学習データの各文からテキストを 2 つ作り、それも学習に使います。最後の句点を除いた文と、文から切り出した句です（[文で終わらないテキスト](./lindera-dependency/chunking.md#文で終わらないテキスト)を参照）。文だけで学習した区切りは、句点だけをテキストの終わりとみなし、句点の無いテキストの最後の文節の切れ目を誤っていました。

同じデータから、v7.1 とは別の、より大きいモデルができます。`--sentences-only` か `unfinished_texts: false` で、v7.1 と同じ学習になります。

## モデルファイルが版 4 になった

モデルファイルのスキーマが新しい設定を持つので、形式は版 4 になりました（[形式](./lindera-dependency/model_file.md#形式)を参照）。

- **v7.2 は、v7.1 のモデルファイル（版 3）を読めます。** 公開されているモデルも、自分で学習したモデルも読めます。版 3 のスキーマにはこの設定が無いので、主辞が見つからない文節の主辞は、v7.1 と同じく先頭の形態素です。
- **v7.1 は、v7.2 のモデルファイルを断ります。** エラーは `the model has the version 4, and this crate reads 3` です。`lindera dependency download` は、コマンドと同じ版のモデルを取得します。モデルを埋め込むビルドも、同じ版のモデルを使います。したがって、これが起きるのは、ファイルを手で別の版に持っていったときだけです。

## 公開するモデルを作り直した

IPADIC と 3 つの UniDic の辞書のモデルは、上の変更を入れて学習し直しました。`lindera dependency download` と、モデルを埋め込むビルドは、v7.1 とは別のファイルを取得します。スコアも変わります。

- 句点で終わらないテキストも、句点で終わるテキストと同じように区切ります。人を噛んだ犬 は 人を / 噛んだ / 犬 です。v7.1 では 人を / 噛んだ犬 でした。解析のためにクエリや題に足していた 。 は要らなくなりました。足したままでも害はありません。
- 「する」と のような文節で、括弧が主辞になることは無くなりました。
- UD Japanese-GSD の dev・test と UD Japanese-PUD での精度は、v7.1 と差がありません（[精度](./lindera-dependency/parsing.md#精度)）。

## 複数の文を含むテキストを、文に分けて区切る

v7.2 のモデルの区切りは、文の終わり（`。`、`！`、`？`）の後でテキストを分け、部分ごとにモデルに渡します。括弧の中でも外でも同じです（[#1512](https://github.com/lindera/lindera/issues/1512)。[複数の文を含むテキスト](./lindera-dependency/chunking.md#複数の文を含むテキスト)を参照）。v7.1 では、テキストの途中の `。` の後の語が、文節を始めないことがよくありました。雨が降った。試合は中止になった。 は 雨が / 降った / 。試合は / 中止に / なった。 になり、。 が後ろの語の文節に入っていました。v7.2 では 雨が / 降った。 / 試合は / 中止に / なった。 になります。

- 1 つの文のテキストは、今までどおりに区切ります。変わるのは、2 文の引用のように、途中に文の終わりがある文だけです。
- v7.1 のモデルファイルと、CaboCha のモデルを変換したモデルでは、v7.1 と同じく、テキスト全体をモデルに渡します。

## 空白は語ではなくなった

表層が空白文字だけのトークンは、文節の区切りと係り受けの解析が読まなくなりました（[#1507](https://github.com/lindera/lindera/issues/1507)）。全角空白（U+3000）と、形態素解析が空白を残す設定のときの半角空白が、これに当たります。v7.1 のモデルファイルを使うときも同じです。

- 空白は、後ろの語の文節に入ります。文の最後の空白は、最後の文節に入ります。v7.1 では、空白が単独の文節になることがあり、その後ろの文節の番号がずれました。
- 空白は、文節の主辞にも機能語にもなりません。v7.1 では、空白で始まる文節の主辞になることがありました。
- トークンフィルター `japanese_dependency` は、文の終わりの後の空白を、その文に入れます。v7.1 では、次の文の先頭になりました。

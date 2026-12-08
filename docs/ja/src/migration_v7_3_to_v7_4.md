# v7.3 から v7.4 への移行

このガイドは、v7.4.0 で、既存のコードと設定に影響する変更をまとめたものです。破壊的変更は 1 つで、バインディングが共有するクレート `lindera-binding` の Rust の API にあります。マイナーの版に入れたのは、v7.3 のときと同じく、メンテナーの決定です（[#1605](https://github.com/lindera/lindera/issues/1605)）。v7.4 は、C の API と、Go・C#・Java のバインディングも足します。これらは新しく、既存のものを何も変えません。

## 概要

| 変更 | 影響を受けるもの | すること |
| --- | --- | --- |
| **`TokenView` の表層と詳細が、メソッドになった** | `lindera_binding::TokenView` の欄 `surface` や `details` を読む Rust のコードや、構造体式でそれを組み立てるコード | `surface()`・`details()`・`detail(index)`・`details_len()` を呼ぶ。組み立てには `TokenView::from_token` か `TokenView::from_strings` を使う |
| **`japanese_dependency` の後の `japanese_compound_word` が、文節と役割を保つ** | 解析の後で `japanese_compound_word` がまとめたトークンの係り受けや、その後で作るペアを読むコード | 何もしなくてよい。まとめたトークンは 1 つの文節に収まり、まとめたトークンの役割を持つ |
| **v7.3 は、`japanese_dependency_pair` の引数 `compound` と `compound_number` を無視する** | これらの引数を含む設定を渡された v7.3 のプログラム | そうした設定は v7.4 に渡す |

Python・Node.js・Ruby・PHP・WASM のバインディングを使うコードは、変更が要りません。トークンのプロパティとメソッドは同じです。モデルファイルは版 4 のままで、公開するモデルは v7.3 と同じ設定で学習します。

## `TokenView` の表層と詳細が、メソッドになった

`lindera_binding::TokenView` は、トークンの表層と詳細を 1 つの文字列に持つようになりました。これで、バインディングのトークンを速く作れます（[#1582](https://github.com/lindera/lindera/issues/1582)）。欄 `surface: String` と `details: Vec<String>` は無くなり、メソッドがビューから借りて返します。

| v7.3 | v7.4 |
| --- | --- |
| `view.surface`（`String`） | `view.surface()`（`&str`） |
| `view.details`（`Vec<String>`） | `view.details()`。`&str` の `ExactSizeIterator`（`Details`） |
| `view.details[i]`、`view.details.get(i)` | `view.detail(i)`（`Option<&str>`） |
| `view.details.len()` | `view.details_len()` |

欄を読む v7.3 のコードは、コンパイルできなくなります。

```text
error[E0615]: attempted to take value of method `surface` on type `&TokenView`
```

コンパイラーは `view.surface()` を提案しますが、これは借用です。v7.3 のコードが `String` を受け取っていたところは `view.surface().to_string()` に、詳細の `Vec<String>` は `view.details().map(str::to_string).collect::<Vec<_>>()` に書き換えてください。

ビューには、クレートの外のコードが名前を書けない欄があるので、構造体式では組み立てられなくなりました。`lindera` のトークンからは、これまでどおり `TokenView::from_token` で作ります。新しい `TokenView::from_strings(surface, details)` は、文字列からビューを作ります。テキストの先頭にあり、語の ID は 0 で、係り受けの無いビューです。ビューには、公開の欄 `position_length` も増えました（[#1542](https://github.com/lindera/lindera/issues/1542)）。トークンがまたぐ位置の数で、フィルターが複数のトークンから作ったトークンでは 1 より大きくなります。

## `japanese_dependency` の後の `japanese_compound_word`

トークンフィルター `japanese_compound_word` は `japanese_dependency` の後に、`japanese_dependency_pair` はその両方の後に置けます（[#1592](https://github.com/lindera/lindera/issues/1592)。[フィルターを置く位置](./lindera-dependency/token_filter.md#フィルターを置く位置)を参照）。v7.3 では、まとめたトークンは先頭のトークンの役割のままで、まとめるトークンの並びが次の文節まで続くこともありました。v7.4 では、並びは文節の終わりで切れ、まとめたトークンは、まとめたトークンの役割を持ちます。どれかが主辞なら主辞で、どれかが機能語なら機能語です。

IPADIC とそのモデルで、`japanese_dependency`、数と助数詞（`名詞,数` と `名詞,接尾,助数詞`）をまとめる `japanese_compound_word`、形 `word_particle` の `japanese_dependency_pair` の順に置いた結果です。

| テキスト | v7.3 | v7.4 |
| --- | --- | --- |
| 10個の荷物を運んだ。 | 10個 は `other`。`荷物/を>運ぶ` | 10個 は `head`。`10個/の>荷物` と `荷物/を>運ぶ` |
| 彼は3冊を読んだ。 | 3冊 は `other`。`彼/は>読む` | 3冊 は `head`。`彼/は>読む` と `3冊/を>読む` |

v7.3 では、10（`other`）と 個（`head`）が、役割 `other` の 10個 になりました。その文節には主辞が無くなり、`japanese_dependency_pair` はそこからペアを作りませんでした。区切りが数と助数詞を別の文節に分けたところでは、v7.4 は 2 つをまとめません。ペアに複合名詞を入れるには、`japanese_dependency_pair` の引数 `compound` を使ってください。文節のトークンをまとめずに、名詞をつないで語にします。

## v7.3 での引数 `compound` と `compound_number`

`japanese_dependency_pair` に、引数 `compound` と `compound_number` が増えました（[#1595](https://github.com/lindera/lindera/issues/1595)。[複合名詞](./lindera-dependency/token_filter.md#複合名詞)を参照）。これらを指定しないか、`none` と `keep` を指定すると、v7.3 と同じペアを作ります。v7.3 は、これらの引数を断らずに無視し、主辞のペアを作ります。`{"form": "word", "compound": "dependent"}` で、東西銀行の新宿支店が開業した。 は、v7.4 では `東西銀行>支店` と `新宿支店>開業` に、v7.3 ではエラーなしで `銀行>支店` と `支店>開業` になります。

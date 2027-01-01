# フィルタ

文字フィルタ（Character Filter）とトークンフィルタ（Token Filter）は、`lindera-analysis`の`Tokenizer`パイプラインにおける前処理・後処理の2つの段階です。

- **文字フィルタ**はセグメンテーションの*前に*入力テキストを変換します。バイトオフセットは自動的に補正されるため、変換後のテキストに対して生成されたトークンでも、元のフィルタ前のテキストにおける位置が正しく報告されます。フィルタがトークンの前後で消した文字は、トークンの範囲に入りません。
- **トークンフィルタ**はSegmenterが生成したトークンのリストをセグメンテーションの*後に*変換します。

どちらのフィルタも設定方法は共通で、`kind`文字列（CLIの`--char-filter` / `--token-filter`フラグでも`kind:{"json": "args"}`という形式で使用されます。引数の無いフィルタは`kind`だけで書けます）と、フィルタ固有のパラメータを持つJSONの`args`オブジェクトで構成されます。

## 文字フィルタ

文字フィルタはYAML設定ファイルの`character_filters`キーで設定します。各エントリは順番に適用され、あるフィルタの出力が次のフィルタの入力になります。

### unicode_normalize

4種類の標準的なUnicode正規化形式のいずれかを使って入力テキストを正規化します。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `kind` | string | はい | `nfc`、`nfd`、`nfkc`、`nfkd`のいずれか |

**例:**

```json
{
  "kind": "unicode_normalize",
  "args": {
    "kind": "nfkc"
  }
}
```

### japanese_iteration_mark

日本語の踊り字（繰り返し記号）である`々`、`ゝ`、`ゞ`、`ヽ`、`ヾ`を、それぞれが繰り返す文字に置き換えて正規化します。ひらがな・カタカナの繰り返し記号については、必要に応じて濁点の付与・除去も行います。

**パラメータ:**

| パラメータ | 型 | 必須 | デフォルト | 説明 |
| --- | --- | --- | --- | --- |
| `normalize_kanji` | bool | いいえ | `false` | 漢字の踊り字`々`を正規化する |
| `normalize_kana` | bool | いいえ | `false` | ひらがな・カタカナの踊り字`ゝ`、`ゞ`、`ヽ`、`ヾ`を正規化する |

**例:**

```json
{
  "kind": "japanese_iteration_mark",
  "args": {
    "normalize_kanji": true,
    "normalize_kana": true
  }
}
```

### mapping（文字フィルタ）

`mapping`のキーに一致する部分を対応する値に置き換えます。入力テキスト全体に対して、Aho-Corasickオートマトンによる最長一致検索を行います。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `mapping` | object（string to string） | はい | 置換対象の部分文字列と、その置換先の対応表 |

**例:**

```json
{
  "kind": "mapping",
  "args": {
    "mapping": {
      "リンデラ": "Lindera"
    }
  }
}
```

### regex

正規表現にマッチした箇所をすべて、リテラルな置換文字列で置き換えます。キャプチャグループの内容は置換文字列に展開されません。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `pattern` | string | はい | 正規表現（[`regex`](https://docs.rs/regex)クレートの構文） |
| `replacement` | string | はい | `pattern`にマッチした箇所すべてを置き換えるリテラル文字列 |

**例:**

```json
{
  "kind": "regex",
  "args": {
    "pattern": "\\s{2,}",
    "replacement": " "
  }
}
```

## トークンフィルタ

トークンフィルタはYAML設定ファイルの`token_filters`キーで設定します。各フィルタは、Segmenterが生成したトークンリストに対して順番に適用されます。

### japanese_base_form

トークンの表層形を、辞書の`base_form`（または`orthographic_base_form`）フィールドに登録された原形（辞書形）に置き換えます。動詞・形容詞のレンマ化（見出し語化）として機能します。未知語処理によって生成されたトークン（`token.word_id.is_unknown()`）は変更されません。

このフィルタに設定パラメータはありません。

**例:**

```json
{
  "kind": "japanese_base_form"
}
```

### japanese_compound_word

品詞タグが`tags`のいずれかに一致する連続したトークンを、1つの複合語トークンに結合します。

結合後のトークンの詳細には、辞書スキーマから解決した品詞の位置に `new_tag` が入ります。それより前の品詞以外のフィールド（SudachiDict の `display_surface`）と残りのフィールドはすべて `*` になります。

`japanese_dependency` の後に置くと、結合するトークンの並びは文節の終わりでも切れ、結合後のトークンは、結合したトークンの役割を引き継ぎます。10 と 個（個 が 10個の の主辞）は、主辞の 10個 になります。Lindera 7.3.0 までは、結合後のトークンが先頭のトークンの役割のままで、その文節の係り受けペアが失われ、2 つの文節にまたがることもありました。係り受けペアに複合名詞を入れるには、このフィルタではなく、`japanese_dependency_pair` の引数 `compound` を使います。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `tags` | array\<string\> | はい | 結合対象となるトークンを示す品詞タグ（カンマ区切りで最大4階層） |
| `new_tag` | string | いいえ | 結合後のトークンに付与する品詞タグ。省略した場合は`複合語`が付与される |

**例:**

```json
{
  "kind": "japanese_compound_word",
  "args": {
    "tags": [
      "名詞,数",
      "名詞,接尾,助数詞"
    ],
    "new_tag": "名詞,数"
  }
}
```

### japanese_dependency

テキストの係り受けを解析します。トークンを文節にまとめ、各文節の係り先の文節を求めて、結果をすべてのトークンに書き込みます。トークンを足したり、消したり、書き換えたりはしないので、MeCab 形式と分かち書きの出力は変わりません。JSON の出力では、各トークンに `dependency` というキーが加わります。

このフィルタは、`dependency` feature を付けたビルドにだけ入ります。`lindera` コマンドとバインディングは、7.1.0 から既定で持ち、ライブラリの `lindera` と `lindera-analysis` は既定では持ちません。付けていないビルドは、この `kind` を、feature の名前を示すエラーで断ります。トークナイザーの辞書に合った `lindera-dependency` のモデルファイルが必要です。Lindera は IPADIC 用のモデルを公開していて、`lindera dependency download ipadic` でインストールできます。`unidic`・`unidic-cwj`・`unidic-csj` 用のモデルもあり、`lindera dependency download unidic` などでインストールできます。トークンに何が書かれるか、テキストがどう文に分けられるか、モデルの入手と作り方は、[トークンフィルター](../lindera-dependency/token_filter.md)を参照してください。

このフィルタは、トークンを消す・つなぐ・書き換えるトークンフィルタより前に置きます。モデルは、辞書が返したままのトークンを読むためです。前のフィルタが消したりつないだりしたトークンは、エラーで断ります。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `model` | string | はい | `lindera-dependency` のモデルファイルのパス。文節の区切りと解析器の両方を持ち、トークナイザーの辞書に合ったもの。モデルを埋め込んだビルド（`embed-dependency-*`）では、`embedded://ipadic` のような `embedded://<辞書>` も使える |

**例:**

```json
{
  "kind": "japanese_dependency",
  "args": {
    "model": "/path/to/ipadic.model"
  }
}
```

### japanese_dependency_pair

テキストのトークンを、係り受けペアに置き換えます。ほかの文節に係る文節ごとにトークンを 1 つ作り、その表層を、文節の主辞と係り先の文節の主辞の組にします。頭痛を治す なら `頭痛>治す` です。ペアを索引に入れると、検索で、クエリの語を含むだけの文書より、クエリと同じ関係を述べた文書を上位にできます。語は基本形で、`japanese_base_form` と同じ読み方をします。

このフィルタは、`japanese_dependency` の後に置きます。その結果を読むためで、係り受けの無いトークンは、そのことを示すエラーで断ります。テキストそのもののトークンは残らないので、ペアは、専用のトークナイザーを付けた専用のフィールドに入れます。このフィルタは、7.2.0 から、どのビルドにも入ります。`japanese_dependency` には `dependency` feature が必要です。ペアのトークンが持つものと、ペアから分からないことは、[係り受けペア](../lindera-dependency/token_filter.md#係り受けペア)を参照してください。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `form` | string | いいえ | ペアの形。既定の `word` は `<word>><head word>` で、たとえば `頭痛>治す` です。`word_particle` は `<word>/<particle>><head word>` で、たとえば `頭痛/を>治す` です。助詞の無い文節からは何も出しません |
| `compound` | string | いいえ | ペアの語を、主辞の代わりに、文節の複合名詞（主辞を含んで並ぶ名詞）にする場所。既定の `none` は、どこもしません。`dependent` は、係る側（`>` の左）で、たとえば 東西銀行の支店 は `銀行>支店` ではなく `東西銀行>支店` です。`both` は、両側です。[複合名詞](../lindera-dependency/token_filter.md#複合名詞)を参照してください |
| `compound_number` | string | いいえ | 複合名詞の先頭の数の扱い。既定の `keep` は残します（7議席）。`drop_leading` は、数で始まる複合名詞から、最後の数までと、その直後の助数詞を除きます（議席） |

**例:**

```json
{
  "kind": "japanese_dependency_pair",
  "args": {
    "form": "word_particle",
    "compound": "dependent",
    "compound_number": "drop_leading"
  }
}
```

### japanese_kana

トークンテキストをひらがなとカタカナの間で相互変換します。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `kind` | string | はい | `"hiragana"`はカタカナをひらがなに、`"katakana"`はひらがなをカタカナに変換する |

**例:**

```json
{
  "kind": "japanese_kana",
  "args": {
    "kind": "hiragana"
  }
}
```

### japanese_katakana_stem

カタカナのトークンの末尾にある長音記号（`ー`、U+30FC）を除去します。ただし、トークンの文字数が`min`より大きい場合のみ除去されます。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `min` | 正の整数 | はい | この数より文字数の多いカタカナトークンだけ、末尾の長音記号を除去する |

**例:**

```json
{
  "kind": "japanese_katakana_stem",
  "args": {
    "min": 3
  }
}
```

### japanese_keep_tags

品詞タグが`tags`のいずれかに一致するトークンのみを保持し、それ以外を除去します。

タグは 4 階層のカンマ区切りに正規化され（不足分は `*` で補完）、各トークンの詳細 4 つ（辞書スキーマで `part_of_speech` という名前のフィールドから始まる 4 つ。スキーマにそのフィールドが無い場合は先頭の詳細から）と完全一致で比較されます。IPADIC の助詞トークンは必ず `助詞,係助詞` のようにサブカテゴリを持つため、`助詞` 単独では一致しません。一方、助動詞はサブカテゴリを持たないため（`助動詞,*,*,*`）、`助動詞` 単独で一致します。この動作は `japanese_stop_tags`、`japanese_compound_word`、および `japanese_number` の `tags` も同様です。位置はスキーマ経由で解決されるため、SudachiDict の `display_surface` のように品詞の前に列があるスキーマでも同じ規則で一致します。JUMAN 辞書のスキーマには品詞細分類が 1 つしかないので、4 つの詳細は品詞・品詞細分類・活用型・活用形です。`食べた` は `動詞,*,母音動詞,タ形` なので、`動詞` 単独では一致しません。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `tags` | array\<string\> | はい | 保持する品詞タグ（カンマ区切りで最大4階層） |

**例:**

```json
{
  "kind": "japanese_keep_tags",
  "args": {
    "tags": [
      "名詞,一般",
      "名詞,固有名詞,一般"
    ]
  }
}
```

### japanese_number

トークンの表層テキストに含まれる日本語の数値表現（漢数字、大字、全角数字）をアラビア数字に変換します。

トークンは、その全ての文字が数詞である場合にのみ変換されます（Lucene の `JapaneseNumberFilter` と同じ規則）。そのため、数詞で始まるだけの通常の語は変換されません。`一部`は`1部`にならず`一部`のままです。

`japanese_compound_word`の後段で使う場合は、`名詞,数`のトークンだけを結合してください。助数詞（`名詞,接尾,助数詞`）を数値トークンに結合すると、そのトークンは数詞ではなくなるため、`一万円`は変換されずそのまま残ります。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `tags` | array\<string\>または`null` | いいえ | 変換対象を限定する品詞タグ（カンマ区切りで最大4階層）。`japanese_keep_tags` と同じ規則で一致判定される。省略または`null`の場合はすべてのトークンが変換対象になる |

**例:**

```json
{
  "kind": "japanese_number",
  "args": {
    "tags": [
      "名詞,数"
    ]
  }
}
```

### japanese_reading_form

トークンの表層テキストを、辞書の`reading`フィールドに登録された読み（カタカナ。JUMAN 辞書ではひらがな）に置き換えます。未知語処理によって生成されたトークン（`token.word_id.is_unknown()`）は変更されません。

このフィルタに設定パラメータはありません。

**例:**

```json
{
  "kind": "japanese_reading_form"
}
```

### japanese_stop_tags

品詞タグが`tags`のいずれかに一致するトークンを除去します。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `tags` | array\<string\> | はい | 除去する品詞タグ（カンマ区切りで最大4階層） |

**例:**

```json
{
  "kind": "japanese_stop_tags",
  "args": {
    "tags": [
      "助詞,格助詞,一般",
      "助詞,係助詞",
      "助詞,連体化",
      "助動詞"
    ]
  }
}
```

### keep_words

表層テキストが`words`のいずれかに完全一致するトークンのみを保持します。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `words` | array\<string\> | はい | 保持する表層形の一覧 |

**例:**

```json
{
  "kind": "keep_words",
  "args": {
    "words": [
      "すもも",
      "もも"
    ]
  }
}
```

### korean_compound_word

最初の品詞タグが`tags`のいずれかに一致する連続した韓国語トークンを、1つの複合語トークンに結合します。結合後のトークンは先頭トークンの`byte_start`と`position`、末尾トークンの`byte_end`を持ち、`position_length`は結合したトークン数になります。隣接トークンが一致しない単独のトークンはそのままです。

ko-dicは漢数詞を形態素単位に分割するため、`이/NR 천/NR 이/NR 십/NR 육/NR`を`korean_number`で変換する前に1トークンへ戻すのがこのフィルタの役割です。

| 入力 | ko-dicのトークン | `korean_compound_word`適用後（`tags: ["SN", "NR"]`、`new_tag: "NR"`） | `korean_number`適用後 |
| --- | --- | --- | --- |
| `이천이십육년` | `이/NR 천/NR 이/NR 십/NR 육/NR 년/NNBC` | `이천이십육/NR 년/NNBC` | `2026 년` |
| `10만` | `10/SN 만/NR` | `10만/NR` | `100000` |
| `2천26` | `2/SN 천/NR 26/SN` | `2천26/NR` | `2026` |

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `tags` | array\<string\> | はい | 結合対象となるトークンを示す品詞タグ（`NR`や`SN`などko-dicの単一タグ） |
| `new_tag` | string | いいえ | 結合後のトークンに付与する品詞タグ。他のdetailは`*`になる。省略した場合は`복합어`が付与されるが、これはko-dicのタグではないため、後続の`korean_number`や`korean_keep_tags`に結合後のトークンを渡す場合は`NR`などのタグを指定する |

**例:**

```json
{
  "kind": "korean_compound_word",
  "args": {
    "tags": [
      "SN",
      "NR"
    ],
    "new_tag": "NR"
  }
}
```

既定の設定では、ko-dicは`만 원`や`십만 원`の`만`を数詞`NR`と判定するため、`십만 원`は`십만/NR 원/NNBC`になります。空白の読み飛ばしを無効にする（`skip_whitespace: false`）と、`만`の後ろの語は空白のノードに接続するため、ko-dicはそこでの`만`を助詞`JX`と判定し（`만/JX 원/NNG`）、`["SN", "NR"]`では結合されません。

### korean_decompound

ko-dicの複合語・活用形・事前解析済み（`Preanalysis`）トークンを、`expression`フィールドが示す形態素に分割します。Lucene noriの`DecompoundMode`と同じ動作で、隣接トークンを結合する`korean_compound_word`の逆操作にあたります。Linderaの`Mode::Decompose`は日本語の漢字向けに調整された長さペナルティであり、これらのフィールドを読まないため、このフィルタなしでは`무궁화`はどのモードでも分割されません。

| 入力 | ko-dicのトークン | `mode: "discard"` | `mode: "mixed"` |
| --- | --- | --- | --- |
| `무궁화꽃이` | `무궁화/NNG 꽃/NNG 이/JKS` | `무궁 화 꽃 이` | `무궁화 무궁 화 꽃 이` |
| `가곡역` | `가곡역/NNP` | `가곡 역` | `가곡역 가곡 역` |

断片のオフセットはnoriに合わせています。自身のバイト範囲を持つのは`Compound`の断片だけで、各断片は自身が表すテキストの範囲を持ちます。`Inflect`と`Preanalysis`の断片はトークン全体の範囲を共有します。活用形の断片は元の表層形の部分文字列とは限らないためです（`갔`は`가` + `았`に分解されます）。

`Compound`トークンを分割するのは、断片をつなげると表層形とちょうど一致する場合だけで、それ以外は範囲を共有します。これには、断片が表層形そのものの文字列ではない同梱ko-dicの12項目（`안지랑역` = `안지` + `역`、`고춧값` = `고추` + `값`）が含まれます。これらではnoriのオフセットが一部の断片を別の文字列に向けてしまいます。`프린터3D` = `프린터` + `쓰리디`のようなユーザー辞書の項目や、先行フィルタが表層形を書き換えた場合も同様です。同梱辞書のそれ以外の項目ではオフセットはnoriと一致し、どのオフセットでテキストを切り出しても安全です。

`discard`では断片が複合語自身の位置から連番で並び、`mixed`では複合語がその位置に`position_length`を断片数として残り、断片が同じ位置から続きます。展開後のトークンは増えた位置の分だけ後ろにずれ、それ以外はずれないため、`korean_stop_tags`など先行フィルタが残した位置の隙間は保たれます。

展開するのは位置を1つだけ占めるトークンに限るため、`mixed`が残した複合語が再び分割されることはありません。それでもフィルタはチェーンに一度だけ入れてください。`mixed`が残した断片1つの項目は位置を1つしか占めないためです。`korean_compound_word`と組み合わせる場合は結合を先に置いてください。結合はバイト範囲の重なるトークンを繋がないため逆順でも壊れませんが、結合を先にするとセグメンターが出したトークンそのものを対象にできます。

断片は自身の品詞タグと意味分類を持ち、複合語自体を説明するフィールド（`type`、`expression`、`first_part_of_speech`、`last_part_of_speech`、`reading`、`presence_absence`）は空になります。読みを空にするのはnoriと同じ挙動で、noriの`DecompoundToken.getReading()`は`null`を返します。`korean_reading_form`は`*`をスキップするため、断片は自身の表層形を保ちます。

スキーマに`type`/`expression`フィールドがない辞書に適用した場合、フィルタは設定されたフィルタごとに一度だけ警告を出し、すべてのトークンをそのまま通過させます。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `mode` | string | いいえ | `"discard"`（デフォルト、noriと同じ）は複合語を断片で置き換え、`"mixed"`は複合語を残したうえで断片も出力します |
| `types` | array\<string\> | いいえ | 分解対象の`type`値（大文字と小文字を区別）。デフォルトは`["Compound", "Inflect", "Preanalysis"]`。空のリストやそれ以外の値はエラーになります |

**例:**

```json
{
  "kind": "korean_decompound",
  "args": {
    "mode": "discard",
    "types": [
      "Compound",
      "Inflect",
      "Preanalysis"
    ]
  }
}
```

### korean_keep_tags

最初の品詞タグが`tags`のいずれかに一致する韓国語トークンのみを保持します。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `tags` | array\<string\> | はい | 保持する品詞タグ |

**例:**

```json
{
  "kind": "korean_keep_tags",
  "args": {
    "tags": [
      "NNG"
    ]
  }
}
```

### korean_number

トークンの表層テキストに含まれる漢数詞由来の韓国語の数値表現（ハングル数字、漢数字、全角数字）をアラビア数字に変換します。固有語数詞（`하나`、`둘`、`열`、`스물`など）は位取りの構造を持たないため変換しません。

変換はトークンごとに独立して行われます。ko-dicは漢数詞を形態素単位に分割するため、1つの数を構成するトークン群が1つのアラビア数字にまとまるわけではありません。

| 入力 | ko-dicのトークン | `korean_number`適用後 |
| --- | --- | --- |
| `이천이십육년` | `이/NR 천/NR 이/NR 십/NR 육/NR 년/NNBC` | `2 1000 2 10 6 년` |
| `10만` | `10/SN 만/NR` | `10 10000` |

IPADICに対する`japanese_compound_word`のように、変換前にトークンを結合するには`korean_compound_word`をこのフィルタの前に置きます。結合後のトークンを変換対象にするため、`new_tag`にはこのフィルタの`tags`に含まれるタグを指定します。

```json
[
  {"kind": "korean_compound_word", "args": {"tags": ["SN", "NR"], "new_tag": "NR"}},
  {"kind": "korean_number", "args": {"tags": ["SN", "NR"]}}
]
```

このチェーンで`이천이십육년`は`2026 년`、`10만`は`100000`、`2천26`は`2026`になります。漢字表記の`二千二十六/SH`のように数値全体が1トークンの場合は、このフィルタ単体でそのまま変換されます。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `tags` | array\<string\>または`null` | いいえ | 変換対象を限定する品詞タグ。省略した場合は`["SN", "NR"]`、`null`の場合はすべてのトークンが変換対象になる |

トークンは、その全ての文字が数詞である場合にのみ変換されます（Lucene の `KoreanNumberFilter` と同じ規則）。これにより固有語数詞が保護されます。`일곱`（7）は漢数詞の`일`で始まるため、1文字ずつ変換すると`1곱`になってしまいます。

ハングルの数詞は他の形態素とも同形で（`이`は主格助詞、`만`は補助詞）、これらは1文字なので全文字一致の規則では区別できません。そのため既定では数詞の品詞タグに限定しています。

漢数字も変換する場合は`SH`を追加してください。対応は2つの意味で部分的です。ko-dicは、辞書にある漢字語を`NNG`と判定するため、`參加`や`萬歲`は変換されません。辞書にない漢字の連なりは 1 つの`SH`のトークンになり、すべての文字が数字のときだけ変換されます。`二千二十六`は`2026`になり、`十字架`と`百貨店`はそのままです。

**例:**

```json
{
  "kind": "korean_number",
  "args": {
    "tags": [
      "SN",
      "NR"
    ]
  }
}
```

### korean_reading_form

トークンの表層テキストを、辞書の`reading`フィールドに登録された読みに置き換えます。未知語処理によって生成されたトークン（`token.word_id.is_unknown()`）は変更されません。

このフィルタに設定パラメータはありません。

**例:**

```json
{
  "kind": "korean_reading_form"
}
```

### korean_stop_tags

最初の品詞タグが`tags`のいずれかに一致する韓国語トークンを除去します。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `tags` | array\<string\> | はい | 除去する品詞タグ |

**例:**

```json
{
  "kind": "korean_stop_tags",
  "args": {
    "tags": [
      "EP",
      "EF",
      "JKG"
    ]
  }
}
```

### length

表層テキストの文字数が`[min, max]`の範囲に収まるトークンのみを保持します。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `min` | 符号なし整数 | いいえ | 最小文字数（この値を含む） |
| `max` | 符号なし整数 | いいえ | 最大文字数（この値を含む） |

**例:**

```json
{
  "kind": "length",
  "args": {
    "min": 2,
    "max": 3
  }
}
```

### lowercase

トークンの表層テキストを小文字に変換します。

このフィルタに設定パラメータはありません。

**例:**

```json
{
  "kind": "lowercase"
}
```

### mapping（トークンフィルタ）

`mapping`のキーに一致する部分を、各トークンの表層テキスト内で対応する値に置き換えます。Aho-Corasickオートマトンによる最長一致検索を使用します。文字フィルタの`mapping`のトークン版に相当します。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `mapping` | object（string to string） | はい | 置換対象の部分文字列と、その置換先の対応表 |

**例:**

```json
{
  "kind": "mapping",
  "args": {
    "mapping": {
      "籠": "篭"
    }
  }
}
```

### remove_diacritical_mark

トークンの表層テキストからダイアクリティカルマーク（発音区別符号）を除去し、その後テキストの元のUnicode正規化形式を再適用します。

**パラメータ:**

| パラメータ | 型 | 必須 | デフォルト | 説明 |
| --- | --- | --- | --- | --- |
| `japanese` | bool | いいえ | `false` | 日本語の濁点・半濁点の結合文字（分解済みの濁音・半濁音仮名に含まれるものなど）も除去する |

**例:**

```json
{
  "kind": "remove_diacritical_mark",
  "args": {
    "japanese": false
  }
}
```

### stop_words

表層テキストが`words`のいずれかに完全一致するトークンを除去します。

**パラメータ:**

| パラメータ | 型 | 必須 | 説明 |
| --- | --- | --- | --- |
| `words` | array\<string\> | はい | 除去する表層形の一覧 |

**例:**

```json
{
  "kind": "stop_words",
  "args": {
    "words": [
      "も",
      "の"
    ]
  }
}
```

### uppercase

トークンの表層テキストを大文字に変換します。

このフィルタに設定パラメータはありません。

**例:**

```json
{
  "kind": "uppercase"
}
```

## YAML設定

文字フィルタとトークンフィルタは、Segmenterと一緒に1つのYAMLファイルで設定します。ファイル全体の形式は[設定](./configuration.md)を参照してください。関連する部分だけを抜粋すると次のようになります。

```yaml
character_filters:
  - kind: "unicode_normalize"
    args:
      kind: "nfkc"
  - kind: "japanese_iteration_mark"
    args:
      normalize_kanji: true
      normalize_kana: true

token_filters:
  - kind: "japanese_stop_tags"
    args:
      tags:
        - "助詞,格助詞,一般"
        - "助詞,係助詞"
        - "助詞,連体化"
        - "助動詞"
  - kind: "japanese_katakana_stem"
    args:
      min: 3
  - kind: "lowercase"
  - kind: "length"
    args:
      min: 2
```

## Rust API

文字フィルタとトークンフィルタは、プログラムから作成・適用することもできます。

```rust
use lindera::dictionary::load_dictionary;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;
use lindera::analysis::character_filter::BoxCharacterFilter;
use lindera::analysis::character_filter::unicode_normalize::{
    UnicodeNormalizeCharacterFilter, UnicodeNormalizeKind,
};
use lindera::analysis::token_filter::BoxTokenFilter;
use lindera::analysis::token_filter::japanese_stop_tags::JapaneseStopTagsTokenFilter;
use lindera::analysis::token_filter::japanese_katakana_stem::JapaneseKatakanaStemTokenFilter;
use lindera::analysis::tokenizer::Tokenizer;
use lindera::LinderaResult;

fn main() -> LinderaResult<()> {
    let dictionary = load_dictionary("embedded://ipadic")?;
    let segmenter = Segmenter::new(Mode::Normal, dictionary, None);

    let mut tokenizer = Tokenizer::new(segmenter);

    // 文字フィルタを追加
    let normalize_filter = UnicodeNormalizeCharacterFilter::new(UnicodeNormalizeKind::NFKC);
    tokenizer.append_character_filter(BoxCharacterFilter::from(normalize_filter));

    // トークンフィルタを追加
    let stop_tags_filter = JapaneseStopTagsTokenFilter::new(
        vec![
            "助詞,格助詞,一般".to_string(),
            "助詞,係助詞".to_string(),
            "助詞,連体化".to_string(),
            "助動詞".to_string(),
        ]
        .into_iter()
        .collect(),
    );
    tokenizer.append_token_filter(BoxTokenFilter::from(stop_tags_filter));

    let katakana_stem_filter =
        JapaneseKatakanaStemTokenFilter::new(std::num::NonZeroUsize::new(3).unwrap());
    tokenizer.append_token_filter(BoxTokenFilter::from(katakana_stem_filter));

    // フィルタを適用してトークナイズ
    let tokens = tokenizer.tokenize("Linderaは形態素解析エンジンです。")?;

    for mut token in tokens {
        let details = token.details().join(",");
        println!("token: {:?}, details: {details}", token.surface);
    }

    Ok(())
}
```

`append_character_filter`と`append_token_filter`メソッドは、フィルタを追加した順番で登録します。文字フィルタはセグメンテーション前のテキストに対して順次適用され、トークンフィルタはセグメンテーション後のトークンリストに対して順次適用されます。

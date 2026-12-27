# SudachiDict（カスタムビルド）

このページでは、[SudachiDict](https://github.com/WorksApplications/SudachiDict)
— Sudachi が使用する、活発にメンテナンスされている日本語辞書 — を、上流の raw
配布物から、汎用辞書ビルダーとメタデータファイルのみを使って Lindera 辞書として
直接ビルドする方法を説明します。エンジン側の変更は不要です。

> [!TIP]
> SudachiDict は公式辞書クレート
> [`lindera-sudachidict`](./lindera-sudachidict.md) としても利用できます。通常の用途では
> クレートの利用を推奨します（`--features embed-sudachidict`、`lindera dictionary download sudachidict`、
> またはビルド済みリリースアーカイブ）。同梱バージョンより新しい上流リリースを取り込みたい
> 場合や、カスタムバリアント（例: small + core のみ）をビルドしたい場合に、このページを
> 利用してください。

関連 Issue: [lindera/lindera#487](https://github.com/lindera/lindera/issues/487)

> [!NOTE]
> このレシピで生成される辞書は**語彙・文字種定義・未知語**が Sudachi と一致しますが、
> Sudachi のエンジンプラグインと、いくつかのエンジンの規則は再現しません。利用する前に、下記の
> [Sudachi との挙動の違い](#sudachi-との挙動の違い) を確認してください。

## なぜ SudachiDict か

従来の MeCab フォーマットの辞書（IPADIC、UniDic 2.1.2）は、語彙の更新が
何年も前に止まっています。SudachiDict は年に数回更新されており、MeCab 互換の raw CSV
フォーマットで配布されているため、汎用ビルダーでそのままコンパイルできます。
公式の `lindera-sudachidict` クレートは `20261015` リリースを同梱しています。この
レシピを使って上流の raw 配布物からビルドすれば、より新しいリリースを自分で
取り込むことができます。`20261015` リリースでは:

- `令和` が単一の固有名詞になります（IPADIC と UniDic 2.1.2 は `令|和` に分割します）
- `スマホ`、`テレワーク`、`推し活`、`コロナ禍` が語彙に含まれます
- 1905 年の小説『吾輩は猫である』（318K 文字）では、未知語トークンの割合が
  1.08%（IPADIC）から 0.34% に下がります

## ソースファイル

SudachiDict の raw 辞書ファイル（最新の日付は
[一覧](http://sudachi.s3-website-ap-northeast-1.amazonaws.com/sudachidict-raw/)
を確認してください）:

```shell
% mkdir -p /tmp/sudachidict-src
% cd /tmp/sudachidict-src
% for f in small_lex core_lex notcore_lex; do
    curl -LO "http://sudachi.s3-website-ap-northeast-1.amazonaws.com/sudachidict-raw/20261015/${f}.zip"
    unzip -o "${f}.zip" && rm "${f}.zip"
  done
```

連接コスト行列。SudachiDict 自身のビルドがダウンロードするファイルで、UniDic 2.1.2 の
行列と同一です（SudachiDict のエントリは UniDic の文脈 ID を使用しています）:

```shell
% curl -LO "https://d2ej7fkh96fzlu.cloudfront.net/sudachidict-raw/matrix.def.zip"
% unzip -o matrix.def.zip && rm matrix.def.zip
```

文字種定義と未知語定義は、Sudachi 自身のものを sudachi.rs の `v0.7.0` タグから
取得します（Sudachi `v0.8.2` も同じ 2 ファイルを同梱しています）。`unk.def` は
UniDic 2.1.2 のものと同じファイルです。`char.def` は UniDic のものに Sudachi が修正と
Sudachi だけが読む書き方を加えたもので、下の[メタデータ](#メタデータ)でその形式を
選びます:

```shell
% curl -LO "https://raw.githubusercontent.com/WorksApplications/sudachi.rs/v0.7.0/resources/char.def"
% curl -LO "https://raw.githubusercontent.com/WorksApplications/sudachi.rs/v0.7.0/resources/unk.def"
```

## unk.def を SudachiDict のカラムレイアウトに揃える

SudachiDict の辞書行は 19 カラムで、カラム 4（0 始まり）は表示用の表層形（display
surface）です。そのため形態素の詳細情報はカラム 5 から始まります。一方 Sudachi の
`unk.def` は、UniDic のものと同じく品詞がカラム 4 にあります。プレースホルダの表示カラムを挿入して、
未知語の詳細情報が辞書語と同じインデックスに来るようにします:

```shell
% awk -F, 'BEGIN{OFS=","} {out=$1 OFS $2 OFS $3 OFS $4 OFS "*"; for(i=5;i<=NF;i++) out=out OFS $i; print out}' unk.def > unk.def.tmp && mv unk.def.tmp unk.def
```

## メタデータ

`sudachidict-metadata.json` として保存します。先頭 4 フィールドはビルダーの予約
カラムで、残りは SudachiDict のカラムを順に列挙したものです:

```json
{
  "name": "sudachidict",
  "encoding": "UTF-8",
  "default_word_cost": -10000,
  "default_left_context_id": 0,
  "default_right_context_id": 0,
  "default_field_value": "*",
  "flexible_csv": true,
  "skip_invalid_cost_or_id": true,
  "dictionary_schema": {
    "fields": [
      "surface",
      "left_context_id",
      "right_context_id",
      "cost",
      "display_surface",
      "part_of_speech",
      "part_of_speech_subcategory_1",
      "part_of_speech_subcategory_2",
      "part_of_speech_subcategory_3",
      "conjugation_type",
      "conjugation_form",
      "reading",
      "normalized_form",
      "dictionary_form_id",
      "split_mode",
      "split_a",
      "split_b",
      "word_structure",
      "synonym_group_ids"
    ]
  },
  "user_dictionary_schema": { "fields": ["surface", "part_of_speech", "reading"] },
  "skip_whitespace": false,
  "char_def_format": "sudachi",
  "lexicon_format": "sudachi"
}
```

`skip_whitespace: false` は、Sudachi と同様に、また SudachiDict のコストが前提と
しているとおりに、空白をラティスに残します。指定しないと Lindera は MeCab と
同様に空白を読み飛ばします（[Segmenter](./lindera/segmenter.md#空白文字の扱い) を参照）。

`char_def_format: "sudachi"` は、`char.def` を Sudachi と同じ規則で読みます。
コードポイントは、それを覆うすべての行のカテゴリを持ちます。`ALL` はすべての
カテゴリを表し、フラグ `NOOOVBOW` と `NOOOVEOW` は、その文字から、またはその文字の
直後から未知語を始めないようにします。未知語は、文字のすべてのカテゴリから、
Sudachi と同じ規則で区切ったまとまりの上に作ります。ほかに何も始まらない位置には、
Sudachi と同じく `DEFAULT` の 1 文字の未知語を置きます。指定しないと、ビルダーは
`char.def` を MeCab の形式で読み、Sudachi のファイルの最初の `NOOOVBOW` で止まります
（[`lindera dictionary build`](./lindera-cli/commands.md#build) を参照）。

`lexicon_format: "sudachi"` は、SudachiDict の語彙が `(`・`)`・`/`・`,`・`|`・`"`
を書くのに使うエスケープを、Sudachi の辞書ビルダーと同じく復号します。たとえば語彙は、
語 `http://` を `http:\u002f\u002f`、`1,2塁` を `1\u002c2塁` と書いて
います。すべての欄を復号するので、詳細も復号され、この辞書に対して組む user
dictionary の行も同じく復号されます。指定しないと、2026-10-15 の語彙の 3,678 件の
エントリはエスケープを残したままになり、本文に一致しません（[`lindera dictionary build`](./lindera-cli/commands.md#語彙の形式)
と [#1389](https://github.com/lindera/lindera/issues/1389) を参照）。

## ビルドと確認

```shell
% lindera dictionary build \
  --src /tmp/sudachidict-src \
  --dest /tmp/lindera-sudachidict \
  --metadata ./sudachidict-metadata.json
```

small + core + notcore（2026-10-15）のビルドは Lindera v7 で約 10 秒、生成される辞書は
約 570MB です。なお、Lindera のリリース間でオンディスク辞書フォーマットのバージョンが
変わった場合、ビルド済み辞書は再ビルドが必要です
（[v5 から v6 への移行](./migration_v5_to_v6.md) を参照）。

```shell
% echo "令和五年に始まった。推し活が楽しい。" | lindera tokenize --dict /tmp/lindera-sudachidict
令和	令和,名詞,固有名詞,一般,*,*,*,レイワ,令和,*,A,*,*,*,*
五	五,名詞,数詞,*,*,*,*,ゴ,五,*,A,*,*,*,017040
年	年,名詞,普通名詞,助数詞可能,*,*,*,ネン,年,*,A,*,*,*,*
...
推し活	推し活,名詞,普通名詞,一般,*,*,*,オシカツ,推し活,*,A,*,*,*,*
```

詳細情報には SudachiDict の追加カラム（正規化形、分割参照、同義語グループ ID）が
含まれるため、後段の処理から利用できます。

> [!NOTE]
> `display_surface` が品詞カラムの前にあるため、`details[0]` は IPADIC や UniDic の
> ような品詞ではなく表示用表層形になります。details を位置ベースで読むコードはこの点を
> 考慮してください。`token.get("part_of_speech")` のようなスキーマ経由のアクセスは
> 品詞を直接返します。品詞ベースのトークンフィルタ（`japanese_stop_tags`、
> `japanese_keep_tags`、`japanese_compound_word`、および `tags` を指定した
> `japanese_number`）は辞書スキーマ経由で品詞カラムを解決するため、IPADIC や UniDic
> と同様にこの辞書でも一致します。

## Sudachi との挙動の違い

辞書のデータは Sudachi のものです。行列ファイルは SudachiDict の公式ビルドが使う
ものと byte 単位で同一（sha256）で、`char.def` と `unk.def` は Sudachi 自身のもの
です。`char_def_format: "sudachi"` により、Lindera は `char.def` の読み方と未知語の
作り方を Sudachi に合わせます（[#1388](https://github.com/lindera/lindera/issues/1388)）。
`lexicon_format: "sudachi"` により、語彙のエスケープも Sudachi と同じく復号します
（[#1389](https://github.com/lindera/lindera/issues/1389)）。
同じ語彙から組んだ sudachi.rs `v0.7.0` と、Sudachi の入力テキストと経路書き換えの
プラグインを外して（未知語のプラグインだけ、C 単位、文に分けない）比べると、
『坊っちゃん』（`resources/bocchan.txt`）の 505 行のうち 503 行で、品詞まで同じ
トークンになります。残る 2 行はコストの等しい経路が 2 つあり、Sudachi が他方を
選ぶ行です（Lindera の `大学卒業 / 生` に対し Sudachi は `大学 / 卒業生`）。
残る違いはエンジンにあります:

| Sudachi の機能 | 効果 | Lindera での状況 |
| --- | --- | --- |
| ラテン・ギリシャ・キリル文字（`ALPHA`・`GREEK`・`CYRILLIC`。結合文字・異体字セレクタ・ZWJ のように `ALL` のものも含む）で、直前の文字とカテゴリを共有する文字からは、語を始めない（`can_bow`） | そのような文字の直前で辞書語が終わることもない。結合アクセントの付いた `cafe` は 1 つの未知語 `café` になり、異体字セレクタの付いた `♥` は 1 語になる | 未対応 |
| コストの等しい経路の選び方 | MeCab の規則とは別の経路を選ぶ | Lindera は MeCab と同じ規則で選ぶ |
| ほかに何も始まらない位置の代わりの語（`SimpleOovPlugin`） | 語を始められる次の文字（`can_bow`）まで伸びる | 1 文字 |
| `JoinKatakanaOovPlugin` | カタカナ連続を結合するパス書き換え（例: よりコストの低い `サブ`+`スク` のパスではなく `サブスク`） | 未対応 |
| `JoinNumericPlugin` | 数値列の結合 | 未対応 |
| `DefaultInputTextPlugin` | 検索前の NFKC + 小文字化による正規化（例: 半角の `AI` が正規化済みエントリにヒット） | Lindera の character filter（`unicode_normalize`）で部分的に代替可能 |
| A/B/C 分割モード | `split_a` / `split_b` 参照による辞書エントリの分割 | 未適用。エントリは分割せずそのまま使用されます。分割参照は詳細情報に保持されるため、後処理で適用できます |

## ライセンス

SudachiDict は Apache-2.0 です。`matrix.def` は UniDic の一部です
（BSD/GPL/LGPL のトリプルライセンス —
[SudachiDict の LEGAL notice](https://github.com/WorksApplications/SudachiDict/blob/develop/LEGAL)
を参照）。`char.def` と `unk.def` は sudachi.rs（Apache-2.0）から取ります。`unk.def` は
UniDic のものと同じファイルで、`char.def` は UniDic のものに Sudachi が手を加えたものです。
このレシピでビルドした辞書はこれらを含みます。再配布の前にライセンスを確認してください。

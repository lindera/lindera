# Lindera SudachiDict

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT) [![Crates.io](https://img.shields.io/crates/v/lindera-sudachidict.svg)](https://crates.io/crates/lindera-sudachidict)

## 辞書バージョン

このリポジトリには [SudachiDict](https://github.com/lindera/sudachidict) 20261015（small + core + notcore）が含まれています。

## 辞書フォーマット

SudachiDict の辞書フォーマットと品詞タグの詳細については [SudachiDict のドキュメント](https://github.com/WorksApplications/SudachiDict)を参照してください。

| インデックス | 名前（日本語） | 名前（英語） | 備考 |
| --- | --- | --- | --- |
| 0 | 表層形 | Surface | |
| 1 | 左文脈ID | Left context ID | |
| 2 | 右文脈ID | Right context ID | |
| 3 | コスト | Cost | |
| 4 | 見出し（解析結果表示用） | Display surface | |
| 5 | 品詞大分類 | Part-of-speech | |
| 6 | 品詞中分類 | Part-of-speech subcategory 1 | |
| 7 | 品詞小分類 | Part-of-speech subcategory 2 | |
| 8 | 品詞細分類 | Part-of-speech subcategory 3 | |
| 9 | 活用型 | Conjugation type | |
| 10 | 活用形 | Conjugation form | |
| 11 | 読み | Reading | |
| 12 | 正規化表記 | Normalized form | |
| 13 | 辞書形ID | Dictionary form word ID | |
| 14 | 分割タイプ | Split mode | A/B/C |
| 15 | A単位分割情報 | Split references (A) | |
| 16 | B単位分割情報 | Split references (B) | |
| 17 | 語構成 | Word structure | |
| 18 | 同義語グループID | Synonym group IDs | |

> **注意:** 見出し（display surface）がインデックス 4（品詞カラムの前）に
> あるため、トークン詳細の先頭は IPADIC や UniDic のような品詞ではなく
> 見出しになります。詳細を位置ベースで読むコードはこの点を考慮してください。
> `token.get("part_of_speech")` のようなスキーマベースのアクセスは品詞を
> 直接返します。品詞ベースのトークンフィルター（`japanese_stop_tags`、
> `japanese_keep_tags`、`japanese_compound_word`、および `tags` を指定した
> `japanese_number`）は辞書スキーマ経由で品詞カラムを解決するため、IPADIC や
> UniDic と同様にこの辞書でも一致します。詳細は
> [lindera/lindera#997](https://github.com/lindera/lindera/issues/997) を
> 参照してください。

## ユーザー辞書フォーマット (CSV)

### シンプル版

| インデックス | 名前（日本語） | 名前（英語） | 備考 |
| --- | --- | --- | --- |
| 0 | 表層形 | Surface | |
| 1 | 品詞大分類 | Part-of-speech | |
| 2 | 読み | Reading | |

### 詳細版

詳細版は上記の辞書フォーマット（19 カラム）に従います。

| インデックス | 名前（日本語） | 名前（英語） | 備考 |
| --- | --- | --- | --- |
| 0-18 | - | 辞書フォーマットと同じ | |
| 19 | - | - | 19 以降は自由に拡張できます。 |

どちらの版も、レキシコンと同じく読みます。バックスラッシュ・`u`・16 進数 4 桁、
またはバックスラッシュ・`u`・波括弧で囲んだ 16 進数 1〜6 桁は、Sudachi の
ユーザー辞書と同じく、その数が表す文字を表します（`metadata.json` の
`"lexicon_format": "sudachi"`）。

## Sudachi との挙動の違い

この辞書は SudachiDict の語彙とラティスの挙動を再現し、Sudachi 自身の
`char.def` を Sudachi と同じ規則で読みます（`metadata.json` の
`"char_def_format": "sudachi"`）。レキシコンのエスケープも Sudachi と同じく
復号します（`"lexicon_format": "sudachi"`）。ただし、Sudachi エンジンのプラグイン
（カタカナ・数値の結合、入力正規化、A/B/C 分割モード）と、ラテン・ギリシャ・
キリル文字の並びの途中から語を始めない Sudachi の規則は再現しません。
詳細は Lindera ドキュメントの
[SudachiDict ページ](https://lindera.github.io/lindera/ja/sudachidict.html)を
参照してください。

## API リファレンス

API リファレンスは以下の URL を参照してください:

- [lindera-sudachidict](https://docs.rs/lindera-sudachidict)

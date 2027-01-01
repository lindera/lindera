# Lindera SudachiDict

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT) [![Crates.io](https://img.shields.io/crates/v/lindera-sudachidict.svg)](https://crates.io/crates/lindera-sudachidict)

## Dictionary version

This repository contains [SudachiDict](https://github.com/lindera/sudachidict) 20261015 (small + core + notcore lexicons).

## Dictionary format

Refer to the [SudachiDict documentation](https://github.com/WorksApplications/SudachiDict) for details on the dictionary format and part-of-speech tags.

| Index | Name (Japanese) | Name (English) | Notes |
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

> **Note:** Because the display surface sits at index 4 (before the
> part-of-speech columns), the first token detail is the display surface —
> not the part-of-speech as in IPADIC or UniDic. Code that reads the details
> positionally must account for this; schema-aware access such as
> `token.get("part_of_speech")` returns the part-of-speech directly. The
> part-of-speech token filters (`japanese_stop_tags`, `japanese_keep_tags`,
> `japanese_compound_word`, and `japanese_number` with `tags`) resolve the
> part-of-speech columns through the dictionary schema, so they match this
> dictionary the same way they match IPADIC or UniDic (see
> [lindera/lindera#997](https://github.com/lindera/lindera/issues/997)).

## User dictionary format (CSV)

### Simple version

| Index | Name (Japanese) | Name (English) | Notes |
| --- | --- | --- | --- |
| 0 | 表層形 | Surface | |
| 1 | 品詞大分類 | Part-of-speech | |
| 2 | 読み | Reading | |

### Detailed version

The detailed version follows the dictionary format above (19 columns).

| Index | Name (Japanese) | Name (English) | Notes |
| --- | --- | --- | --- |
| 0-18 | - | Same as the dictionary format | |
| 19 | - | - | After 19, it can be freely expanded. |

Both versions are read as the lexicons are: a backslash, `u` and four hex
digits, or a backslash, `u` and one to six hex digits in braces, stand for
the character that the digits name, as in Sudachi's user dictionaries
(`"lexicon_format": "sudachi"` in `metadata.json`).

## Behavioral differences from Sudachi

This dictionary reproduces SudachiDict's vocabulary and lattice behavior,
reads Sudachi's own `char.def` as Sudachi does (`"char_def_format":
"sudachi"` in `metadata.json`) and decodes the escapes of its lexicons as
Sudachi does (`"lexicon_format": "sudachi"`), but not the Sudachi engine plugins
(katakana/numeric joining, input normalization, A/B/C split modes) or
Sudachi's rule that no word starts inside a run of Latin, Greek or Cyrillic
letters. See the
[SudachiDict page](https://lindera.github.io/lindera/sudachidict.html) in the
Lindera documentation for details.

## API reference

The API reference is available. Please see following URL:

- [lindera-sudachidict](https://docs.rs/lindera-sudachidict)

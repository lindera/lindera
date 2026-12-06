# 辞書

Linderaは、日本語・韓国語・中国語の形態素解析のための様々な辞書をサポートしています。各辞書は個別のクレートとして提供されます。

| 辞書 | 言語 | クレート | 説明 |
| --- | --- | --- | --- |
| [IPADIC](../lindera-ipadic.md) | 日本語 | `lindera-ipadic` | 日本語で最も一般的な辞書 |
| [IPADIC NEologd](../lindera-ipadic-neologd.md) | 日本語 | `lindera-ipadic-neologd` | 新語に対応したIPADIC |
| [UniDic](../lindera-unidic.md) | 日本語 | `lindera-unidic` | 均一な単語単位定義を持つ辞書 |
| [UniDic CWJ](../lindera-unidic-cwj.md) | 日本語 | `lindera-unidic-cwj` | 国立国語研究所の UniDic ver.2025.12。アクセントと仮名形を持つ。1.2 GB |
| [UniDic CSJ](../lindera-unidic-csj.md) | 日本語 | `lindera-unidic-csj` | 国立国語研究所の現代話し言葉UniDic ver.2025.12。UniDic CWJ と同じ見出し語に、会話で学習したコストを付けたもの。1.2 GB |
| [SudachiDict](../lindera-sudachidict.md) | 日本語 | `lindera-sudachidict` | 活発にメンテナンスされている語彙（上流で年数回更新） |
| [JUMAN 辞書](../lindera-jumandic.md) | 日本語 | `lindera-jumandic` | mecab-jumandic。品詞は JUMAN のもので、意味情報のフィールドを持つ |
| [ko-dic](../lindera-ko-dic.md) | 韓国語 | `lindera-ko-dic` | 韓国語の形態素解析 |
| [CC-CEDICT](../lindera-cc-cedict.md) | 中国語 | `lindera-cc-cedict` | 中英辞書 |
| [Jieba](../lindera-jieba.md) | 中国語 | `lindera-jieba` | Jiebaベースの中国語辞書 |

## 辞書の入手方法

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) からダウンロードできます。対象言語の辞書アーカイブをダウンロードし、ローカルディレクトリに展開してください。

```rust
// ローカルパスから外部辞書を読み込む
let dictionary = load_dictionary("/path/to/lindera-ipadic")?;
```

> [!TIP]
> 外部辞書ファイルなしの自己完結型バイナリが必要な場合は、`embed-*` feature フラグを使って辞書を埋め込み、`embedded://` スキームでロードできます：
>
> ```rust
> let dictionary = load_dictionary("embedded://ipadic")?;
> ```
>
> 詳細は [Feature フラグ](../development/feature_flags.md) を参照してください。

各辞書クレートのドキュメントで、フォーマット詳細、ビルド手順、使用例を参照してください。

# クイックスタート

このガイドでは、lindera-python を使用してテキストをトークナイズする方法を紹介します。

## 基本的なトークナイズ

トークナイザーの作成には `TokenizerBuilder` の使用を推奨します：

```python
from lindera import Mode, TokenizerBuilder

builder = TokenizerBuilder()
builder.set_mode(Mode.normal())
builder.set_dictionary("/path/to/lindera-ipadic")
tokenizer = builder.build()

tokens = tokenizer.tokenize("関西国際空港限定トートバッグ")
for token in tokens:
    print(f"{token.surface}\t{','.join(token.details)}")
```

> **注意:** ビルド済み辞書を [GitHub Releases](https://github.com/lindera/lindera/releases) からダウンロードし、展開したディレクトリのパスを指定してください。

期待される出力：

```text
関西国際空港    名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定    名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ    名詞,一般,*,*,*,*,*,*,*
```

## メソッドチェーン

`TokenizerBuilder` は簡潔な設定のためにメソッドチェーンをサポートしています：

```python
from lindera import Mode, TokenizerBuilder

tokenizer = (
    TokenizerBuilder()
    .set_mode(Mode.normal())
    .set_dictionary("/path/to/lindera-ipadic")
    .build()
)

tokens = tokenizer.tokenize("すもももももももものうち")
for token in tokens:
    print(f"{token.surface}\t{token.get_detail(0)}")
```

## トークンプロパティへのアクセス

各トークンは以下のプロパティを公開しています：

```python
from lindera import TokenizerBuilder

tokenizer = TokenizerBuilder().set_dictionary("/path/to/lindera-ipadic").build()
tokens = tokenizer.tokenize("東京タワー")

for token in tokens:
    print(f"Surface: {token.surface}")
    print(f"Byte range: {token.byte_start}..{token.byte_end}")
    print(f"Position: {token.position}")
    print(f"Word ID: {token.word_id}")
    print(f"Unknown: {token.is_unknown}")
    print(f"Details: {token.details}")
    print()
```

## N-best トークナイズ

コスト順にランク付けされた複数のトークナイズ候補を取得します：

```python
from lindera import TokenizerBuilder

tokenizer = TokenizerBuilder().set_dictionary("/path/to/lindera-ipadic").build()
results = tokenizer.tokenize_nbest("すもももももももものうち", n=3)

for tokens, cost in results:
    surfaces = [t.surface for t in tokens]
    print(f"Cost {cost}: {' / '.join(surfaces)}")
```

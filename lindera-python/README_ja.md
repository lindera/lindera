# lindera-python

[Lindera](https://github.com/lindera/lindera) の Python バインディング。日本語形態素解析エンジン。

## 概要

lindera-python は、Lindera 形態素解析エンジンへの包括的な Python インターフェースを提供し、日本語・韓国語・中国語のテキスト解析に対応しています。主な機能は以下の通りです:

- **多言語対応**: 日本語（IPADIC、IPADIC-NEologd、UniDic、JUMAN、SudachiDict）、韓国語（ko-dic）、中国語（CC-CEDICT、Jieba）
- **文字フィルタ**: マッピング、正規表現、Unicode 正規化、日本語踊り字処理によるテキスト前処理
- **トークンフィルタ**: 小文字化、長さフィルタリング、ストップワード、日本語固有フィルタなどの後処理フィルタ
- **柔軟な設定**: トークナイズモードやペナルティ設定のカスタマイズ
- **メタデータ対応**: 辞書スキーマとメタデータの完全な管理

## 機能

### コアコンポーネント

- **TokenizerBuilder**: カスタマイズされたトークナイザを構築するための Fluent API
- **Tokenizer**: フィルタリング機能を統合した高性能テキストトークナイズ
- **CharacterFilter**: テキスト正規化のための前処理フィルタ
- **TokenFilter**: トークン精緻化のための後処理フィルタ
- **Metadata & Schema**: 辞書構造と設定の管理
- **Training & Export**（オプション）: コーパスデータからカスタム形態素解析モデルを学習

### 対応辞書

- **日本語**: IPADIC、IPADIC-NEologd、UniDic、UniDic CWJ、UniDic CSJ、SudachiDict、JUMAN
- **韓国語**: ko-dic
- **中国語**: CC-CEDICT、Jieba
- **カスタム**: ユーザー辞書対応

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) から入手できます。
辞書アーカイブ（例: `lindera-ipadic-*.zip`）をダウンロードし、展開したパスを指定して読み込みます。

### フィルタの種類

**文字フィルタ:**

- マッピングフィルタ（文字置換）
- 正規表現フィルタ（パターンベースの置換）
- Unicode 正規化（NFKC など）
- 日本語踊り字の正規化

**トークンフィルタ:**

- テキストの大文字・小文字変換
- 長さフィルタリング（最小/最大文字数）
- ストップワードフィルタリング
- 日本語固有フィルタ（基本形、読みなど）
- 韓国語固有フィルタ

## プロジェクト依存関係のインストール

- pyenv : <https://github.com/pyenv/pyenv?tab=readme-ov-file#installation>
- Rust : <https://www.rust-lang.org/tools/install>

## Python のインストール

```shell
# Install Python
% pyenv install 3.13.5
```

## リポジトリのセットアップと仮想環境の有効化

```shell
# Clone lindera project repository
% git clone git@github.com:lindera/lindera.git
% cd lindera

# Create the Python virtual environment lindera-python/.venv with maturin and pytest
% make setup-venv

# Activate Python virtual environment
% source lindera-python/.venv/bin/activate
```

## 仮想環境への lindera-python のインストール

このコマンドは開発設定（デバッグビルド）でライブラリをビルドします。

```shell
(.venv) % cd lindera-python
(.venv) % maturin develop
```

## クイックスタート

### 基本的なトークナイズ

```python
from lindera import Mode, Tokenizer, load_dictionary

# Load dictionary from a local path (download from GitHub Releases)
dictionary = load_dictionary("/path/to/lindera-ipadic")

# Create a tokenizer
tokenizer = Tokenizer(dictionary, mode=Mode.normal())

# Tokenize Japanese text
text = "すもももももももものうち"
tokens = tokenizer.tokenize(text)

for token in tokens:
    print(f"Text: {token.surface}, Position: {token.byte_start}-{token.byte_end}")
```

### トークンをプレーンデータへ変換

`to_dict()` はトークンをプレーンな `dict` として返します。各フィールドは
Python の自然な型を保つため、独自のエンコーダなしでシリアライズできます:

```python
import json

data = tokens[0].to_dict()
# {'surface': ..., 'byte_start': 0, 'byte_end': 9, 'position': 0,
#  'position_length': 1, 'word_id': 12345, 'is_unknown': False,
#  'details': [...], 'dependency': None}

json.dumps([token.to_dict() for token in tokens])
```

### 文字フィルタの使用

```python
from lindera import Mode, TokenizerBuilder

# Create tokenizer builder
builder = TokenizerBuilder()
builder.set_mode(Mode.normal())
builder.set_dictionary("/path/to/lindera-ipadic")

# Add character filters
builder.append_character_filter("mapping", {"mapping": {"ー": "-"}})
builder.append_character_filter("unicode_normalize", {"kind": "nfkc"})

# Build tokenizer with filters
tokenizer = builder.build()
text = "テストー１２３"
tokens = tokenizer.tokenize(text)  # Will apply filters automatically
```

### トークンフィルタの使用

```python
from lindera import Mode, TokenizerBuilder

# Create tokenizer builder
builder = TokenizerBuilder()
builder.set_mode(Mode.normal())
builder.set_dictionary("/path/to/lindera-ipadic")

# Add token filters
builder.append_token_filter("lowercase")
builder.append_token_filter("length", {"min": 2, "max": 10})
builder.append_token_filter("japanese_stop_tags", {
    "tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"]
})

# Build tokenizer with filters
tokenizer = builder.build()
tokens = tokenizer.tokenize("テキストの解析")
```

### 統合パイプライン

```python
from lindera import Mode, TokenizerBuilder

# Build tokenizer with integrated filters
builder = TokenizerBuilder()
builder.set_mode(Mode.normal())
builder.set_dictionary("/path/to/lindera-ipadic")

# Add character filters
builder.append_character_filter("mapping", {"mapping": {"ー": "-"}})
builder.append_character_filter("unicode_normalize", {"kind": "nfkc"})

# Add token filters  
builder.append_token_filter("lowercase")
builder.append_token_filter("japanese_base_form")

# Build and use
tokenizer = builder.build()
tokens = tokenizer.tokenize("コーヒーショップ")
```

### フィルタを単独で使う

フィルタはオブジェクトとしても作れます。トークナイザを使わずに適用することも、ビルダーに追加することもできます:

```python
from lindera import CharacterFilter, TokenFilter, Tokenizer, TokenizerBuilder, load_dictionary

dictionary = load_dictionary("/path/to/lindera-ipadic")
normalize = CharacterFilter("unicode_normalize", {"kind": "nfkc"})
stop_tags = TokenFilter("japanese_stop_tags", {"tags": ["助詞,係助詞"]})

# 1 つずつ適用する
filtered = normalize.apply("㍿は本を読んだ。")
tokens = Tokenizer(dictionary).tokenize(filtered.text)
tokens = stop_tags.apply(tokens, dictionary)
print(filtered.correct_end_offset(tokens[0].byte_end))  # 3。適用する前のテキストでの ㍿ の終わり

# トークナイザーに組み込む
builder = TokenizerBuilder()
builder.set_dictionary(dictionary)
builder.append_character_filter(normalize)
builder.append_token_filter(stop_tags)
tokenizer = builder.build()
```

### メモリからの辞書の読み込み

辞書は、ファイルの中身からも読み込めます。パッケージのデータに入れた辞書などに使います（7.5.0 より後のリリースが必要です）。

```python
from importlib.resources import files

from lindera import Tokenizer, load_dictionary_from_bytes

directory = files("my_package") / "lindera-ipadic"
dictionary = load_dictionary_from_bytes(
    {file.name: file.read_bytes() for file in directory.iterdir() if file.is_file()}
)
tokenizer = Tokenizer(dictionary)
```

ユーザー辞書には、`load_user_dictionary_from_bytes_for`、`load_user_dictionary_from_bytes`、`load_user_dictionary_bin_from_bytes` があります。ディレクトリがある場合は、使うメモリが少ない `load_dictionary` を使ってください。[メモリ上の辞書](https://lindera.github.io/lindera/ja/lindera-python/dictionary_management.html#メモリ上の辞書)を参照してください。

### メタデータの操作

```python
from lindera import load_dictionary

# Get metadata for a specific dictionary
metadata = load_dictionary("/path/to/lindera-ipadic").metadata()
print(f"Dictionary: {metadata.name}")
print(f"Encoding: {metadata.encoding}")

# Access schema information
schema = metadata.dictionary_schema
print(f"Schema has {len(schema.fields)} fields")
print(f"Fields: {schema.fields[:5]}")  # First 5 fields
```

## 応用的な使い方

### フィルタ設定の例

文字フィルタとトークンフィルタは、辞書型の引数で設定を受け取ります:

```python
from lindera import TokenizerBuilder

builder = TokenizerBuilder()
builder.set_dictionary("/path/to/lindera-ipadic")

# Character filters with dict configuration
builder.append_character_filter("unicode_normalize", {"kind": "nfkc"})
builder.append_character_filter("japanese_iteration_mark", {
    "normalize_kanji": True,
    "normalize_kana": True
})
builder.append_character_filter("mapping", {
    "mapping": {"リンデラ": "lindera", "トウキョウ": "東京"}
})

# Token filters with dict configuration  
builder.append_token_filter("japanese_katakana_stem", {"min": 3})
builder.append_token_filter("length", {"min": 2, "max": 10})
builder.append_token_filter("japanese_stop_tags", {
    "tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"]
})

# Filters without configuration can omit the dict
builder.append_token_filter("lowercase")
builder.append_token_filter("japanese_base_form")

tokenizer = builder.build()
```

`examples/` ディレクトリに包括的な使用例があります:

- `tokenize.py`: 基本的なトークナイズ
- `tokenize_with_filters.py`: 文字フィルタとトークンフィルタの使用
- `tokenize_with_filter_objects.py`: フィルタを単独で使う例と、トークナイザに組み込む例
- `tokenize_with_userdict.py`: カスタムユーザー辞書
- `embed/`: プログラムのパッケージに入れた辞書を、ファイルの中身から読み込む
- `train_and_export.py`: カスタム辞書の学習とエクスポート（`train` feature が必要）
- `tokenize_with_decompose.py`: decompose モード
- `build_ipadic.py`: ソースからの辞書のビルド

## 辞書サポート

### 日本語

- **IPADIC**: 標準的な日本語辞書。一般的なテキストに適しています
- **IPADIC-NEologd**: 新語に対応した IPADIC
- **UniDic**: 詳細な形態素情報を持つ学術辞書
- **UniDic CWJ**、**UniDic CSJ**: 現代書き言葉と現代話し言葉の、新しい UniDic（それぞれ 1.2 GB）
- **SudachiDict**: 活発にメンテナンスされている語彙（上流で年数回更新）
- **JUMAN**: JUMAN の品詞を持つ辞書

### 韓国語

- **ko-dic**: 形態素解析のための標準韓国語辞書

### 中国語

- **CC-CEDICT**: コミュニティが管理する中国語-英語辞書
- **Jieba**: Jieba ベースの中国語辞書

### カスタム辞書

- ドメイン固有の用語に対応するユーザー辞書サポート
- CSV 形式で簡単にカスタマイズ可能

## 辞書の学習（実験的）

lindera-python は、`train` feature（デフォルトで有効）で、アノテーション済みコーパスデータからカスタム形態素解析モデルの学習をサポートします。

### 学習サポート付きでビルド

```shell
# Install with training support
(.venv) % maturin develop --features train
```

### モデルの学習

```python
import lindera

# Train a model from corpus
lindera.trainer.train(
    seed="path/to/seed.csv",           # Seed lexicon
    corpus="path/to/corpus.txt",       # Training corpus
    char_def="path/to/char.def",       # Character definitions
    unk_def="path/to/unk.def",         # Unknown word definitions
    feature_def="path/to/feature.def", # Feature templates
    rewrite_def="path/to/rewrite.def", # Rewrite rules
    output="model.dat",                # Output model file
    lambda_=1.0,                       # L2 regularization coefficient (the default)
    max_iter=100,                      # Max iterations
    max_threads=None                   # Auto-detect CPU cores
)
```

### 辞書ファイルのエクスポート

```python
# Export trained model to dictionary files
lindera.trainer.export(
    model="model.dat",              # Trained model
    output="exported_dict/",        # Output directory
    metadata="metadata.json"        # Optional metadata file
)
```

以下のファイルが生成されます:

- `lex.csv`: 語彙ファイル
- `matrix.def`: 連接コスト行列
- `unk.def`: 未知語定義
- `char.def`: 文字定義
- `feature.def`: 素性テンプレート
- `rewrite.def`: 書き換えルール
- `left-id.def`: 左文脈 ID
- `right-id.def`: 右文脈 ID
- `metadata.json`: 辞書メタデータ（指定した場合）

完全な使用例は `examples/train_and_export.py` を参照してください。

## API リファレンス

### コアクラス

- `TokenizerBuilder`: トークナイザ設定のための Fluent ビルダー
- `Tokenizer`: メインのトークナイズエンジン
- `Mode`: トークナイズモード（normal、または `Penalty` を持つ decompose）
- `Token`: テキスト、位置、言語的特徴を持つ個々のトークン
- `CharacterFilter`: テキスト前処理フィルタ
- `FilteredText`: 文字フィルタを適用したテキスト。位置を元のテキストでの位置に直せる
- `TokenFilter`: トークン後処理フィルタ
- `Metadata`: 辞書メタデータと設定
- `Schema`: 辞書スキーマ定義

### 学習関数（`train` feature が必要）

- `train()`: コーパスから形態素解析モデルを学習
- `export()`: 学習済みモデルを辞書ファイルにエクスポート
- `train_chunker()`: 係り受けのモデルのうち、文の形態素を文節に区切る部分を学習
- `train_parser()`: 係り受けのモデルのうち、各文節の係り先を求める部分を学習

API の使用例は、ほかに `tests/` のファイルにもあります。

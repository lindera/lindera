# 辞書管理

Lindera Python は、形態素解析で使用する辞書の読み込み、ビルド、管理のための関数を提供します。

## 辞書の読み込み

### システム辞書

`load_dictionary(uri)` を使用してシステム辞書を読み込みます。[GitHub Releases](https://github.com/lindera/lindera/releases) からビルド済み辞書をダウンロードし、展開したディレクトリのパスを指定してください：

```python
from lindera import load_dictionary

dictionary = load_dictionary("/path/to/lindera-ipadic")
```

**埋め込み辞書（上級者向け）** -- `embed-*` feature フラグ付きでビルドした場合、埋め込み辞書を使用できます：

```python
dictionary = load_dictionary("embedded://ipadic")
```

読み込んだ `Dictionary` は、自身のメタデータも公開しています：

```python
print(dictionary.metadata_name())      # 例: "ipadic"
print(dictionary.metadata_encoding())  # 例: "UTF-8"
metadata = dictionary.metadata()       # Metadata オブジェクト全体
```

ユーザー辞書は、組み合わせるシステム辞書と同じメタデータ（スキーマ、
エンコーディングなど）を共有する必要があります。`load_user_dictionary_for` は
システム辞書を受け取り、そのメタデータを使います。
[`lindera-python/examples/tokenize_with_userdict.py`](https://github.com/lindera/lindera/blob/main/lindera-python/examples/tokenize_with_userdict.py)
と[ユーザー辞書](#ユーザー辞書)を参照してください。

### ユーザー辞書

ユーザー辞書はシステム辞書にカスタム語彙を追加します。組み合わせるシステム辞書に
合わせて読み込みます：

```python
from lindera import load_dictionary, load_user_dictionary_for

dictionary = load_dictionary("/path/to/lindera-ipadic")
user_dict = load_user_dictionary_for("/path/to/user_dictionary.csv", dictionary)
```

`.csv` はシステム辞書のメタデータでビルドし、ビルドしながら接続コスト行列と
照らして確認します。文脈 ID が行列の範囲外にある行は、その CSV の行番号と表層形を
示す `ValueError` になります（[文脈 ID](../concepts/user_dictionary.md#文脈-id)
を参照）。`.bin` はビルドされたとおりに読み込みます。

`load_user_dictionary(uri, metadata)` は、メタデータだけでユーザー辞書を
読み込みます。この方法で読み込んだ `.csv` はシステム辞書と組み合わせるときに
確認し、エラーは見出し語をその単語 ID で示します：

```python
from lindera import load_user_dictionary, Metadata

metadata = Metadata()
user_dict = load_user_dictionary("/path/to/user_dictionary.csv", metadata)
```

トークナイザーのビルド時にユーザー辞書を渡します：

```python
from lindera import Mode, Tokenizer, load_dictionary, load_user_dictionary_for

dictionary = load_dictionary("/path/to/lindera-ipadic")
user_dict = load_user_dictionary_for("/path/to/user_dictionary.csv", dictionary)

tokenizer = Tokenizer(dictionary, mode=Mode.normal(), user_dictionary=user_dict)
```

または、ビルダー経由で設定します：

```python
from lindera import TokenizerBuilder

tokenizer = (
    TokenizerBuilder()
    .set_dictionary("/path/to/lindera-ipadic")
    .set_user_dictionary("/path/to/user_dictionary.csv")
    .build()
)
```

## 辞書のビルド

### システム辞書のビルド

ソースファイルからシステム辞書をビルドします：

```python
from lindera import build_dictionary, Metadata

metadata = Metadata(name="custom", encoding="UTF-8")
build_dictionary("/path/to/input_dir", "/path/to/output_dir", metadata)
```

入力ディレクトリには辞書のソースファイル（CSV レキシコン、matrix.def など）が含まれている必要があります。

`Metadata.from_json_file` で読み込んだメタデータは `metadata.json` の `space_penalty` ルールを保持し、ビルドした辞書にもそのルールが同梱されます。そのため ko-dic をビルドした場合も、左側空白ペナルティはデフォルトでオンのままです。トークナイザーごとにオフにするには `TokenizerBuilder.set_space_penalty(False)` を使います（[Tokenizer API](./tokenizer_api.md#set_space_penaltyvalue) を参照）。コンストラクタで作成した `Metadata` はルールを持ちません。

`Metadata.from_json_file` で読み込んだメタデータは、ko-dic・UniDic・UniDic CWJ・UniDic CSJ の `metadata.json` が有効にしている `connection_id_mapping` も保持します。このときビルドは、`lindera dictionary build` と同じく連接コスト行列の文脈 ID を参照頻度の順に付け替え、連接コストを引くときのキャッシュ局所性を高めます。トークナイズの結果は変わりません。`context_id_freq` に文脈 ID の頻度表（辞書クレートの `context_id_freq.txt` など）を渡すと、`lindera dictionary build --context-id-freq` と同じく、コーパスでの頻度で ID を並べます。渡さなければ、辞書の項目の数で並べます。これは頻度の代わりとしてはずっと弱いものです。`connection_id_mapping` のない辞書は頻度表を読みません。

```python
metadata = Metadata.from_json_file("/path/to/lindera-ko-dic/metadata.json")
build_dictionary(
    "/path/to/mecab-ko-dic",
    "/path/to/output_dir",
    metadata,
    context_id_freq="/path/to/lindera-ko-dic/context_id_freq.txt",
)
```

### ユーザー辞書のビルド

組み合わせるシステム辞書に合わせて、CSV ファイルからユーザー辞書をビルドします：

```python
from lindera import build_user_dictionary_for, load_dictionary, load_user_dictionary_for

dictionary = load_dictionary("/path/to/lindera-ipadic")
build_user_dictionary_for("user_words.csv", "/path/to/user_dictionary.bin", dictionary)
user_dict = load_user_dictionary_for("/path/to/user_dictionary.bin", dictionary)
```

CSV はシステム辞書のメタデータでビルドし、接続コスト行列と照らして確認します。
文脈 ID が行列の範囲外にある行は、その CSV の行番号と表層形を示す `ValueError`
になり、ファイルは書き出しません（[文脈 ID](../concepts/user_dictionary.md#文脈-id)
を参照）。2 番目の引数は書き出すファイルのパスです。ローダーは拡張子で
ユーザー辞書の読み込み方を決めるので、`.bin` で終えてください。

`build_user_dictionary(kind, input_file, output_dir, metadata)` は、メタデータ
だけでユーザー辞書をビルドします。`output_dir` も、名前に反してディレクトリでは
なく、書き出すファイルのパスです。各行はシステム辞書と組み合わせるときに確認し、
エラーは見出し語をその単語 ID で示します：

```python
from lindera import build_user_dictionary, Metadata

metadata = Metadata()
build_user_dictionary("ipadic", "user_words.csv", "/path/to/user_dictionary.bin", metadata)
```

`metadata` パラメータは省略可能です。省略した場合はデフォルトのメタデータ値が使用されます：

```python
build_user_dictionary("ipadic", "user_words.csv", "/path/to/user_dictionary.bin")
```

**注意:** 最初の引数（上記の `"ipadic"`）は現在未使用で、将来のために予約されて
いるものです -- ビルドの選択や設定には一切影響しません。ビルドの挙動は
`metadata`（特に `metadata.user_dictionary_schema`）によってのみ制御されます。
現時点では任意の文字列を渡すことができます。システム辞書に合わせてビルドするには
`build_user_dictionary_for` を使います。

## メモリ上の辞書

この節の関数を使うには、7.5.0 より後のリリースが必要です。

| 関数 | すること |
| --- | --- |
| `load_dictionary_from_bytes(files)` | 辞書を、ファイルの中身から読み込む |
| `load_user_dictionary_from_bytes_for(csv, dictionary)` | CSV ファイルの中身から、辞書に合わせてユーザー辞書を読み込む |
| `load_user_dictionary_from_bytes(csv, metadata)` | 同じことを、メタデータだけでする |
| `load_user_dictionary_bin_from_bytes(bin)` | `.bin` ファイルの中身から、ユーザー辞書を読み込む |

辞書のファイルはあっても、それを置いたディレクトリが無いプログラムがあります。ファイルがパッケージのデータ、アーカイブ、オブジェクトストレージ、データベースの中にある場合です。`load_dictionary_from_bytes` は、ビルド済みの辞書のディレクトリでの名前をキーにして、各ファイルの中身を受け取ります。名前は `metadata.json`、`char_def.bin`、`matrix.mtx`、`dict.trie`、`dict.valsidx`、`dict.vals`、`dict.wordsidx`、`dict.words`、`unk.bin` です。`NOTICE.txt` などのほかのファイルは無視されるので、ディレクトリのファイルをすべて渡せます。

`files` は、`dict` などのマッピングです。中身は、`bytes` か、`bytearray` や `memoryview` などの bytes-like オブジェクトです。

次のプログラムは `lindera-python/examples/embed/__main__.py` です。自分のパッケージからファイルを読み、辞書を読み込んで、テキストをトークナイズします。

```python
"""Tokenizes a text with a dictionary that is in this package.

    python -m embed [<text>]

The files of a built dictionary are in the directory lindera-ipadic of the
package. They are read with importlib.resources, so the package can also be in
a zip archive, where the files have no path.
"""

import sys
from importlib.resources import files

from lindera import Tokenizer, load_dictionary_from_bytes


def main():
    text = sys.argv[1] if len(sys.argv) > 1 else "関西国際空港限定トートバッグ"

    directory = files(__package__) / "lindera-ipadic"
    dictionary = load_dictionary_from_bytes(
        {file.name: file.read_bytes() for file in directory.iterdir() if file.is_file()}
    )

    # The dictionary is one like any other.
    for token in Tokenizer(dictionary).tokenize(text):
        print(f"{token.surface}\t{','.join(token.details)}")
    print("EOS")


if __name__ == "__main__":
    main()
```

このパッケージをディレクトリに置き、パッケージの中に辞書のディレクトリを置いて、パッケージを実行します。リポジトリのルートで、次のようにします。

```bash
mkdir -p /path/to/app
cp -r lindera-python/examples/embed /path/to/app/
cp -r /path/to/lindera-ipadic /path/to/app/embed/
PYTHONPATH=/path/to/app python -m embed
```

期待される出力:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

このパッケージは、ファイルにパスが無い zip アーカイブからも動きます。アーカイブは、Python の `zipapp` モジュールで作れます。

```bash
python -m zipapp /path/to/app -m embed.__main__:main -o embed.pyz
python embed.pyz
```

アーカイブには辞書も入るので、実行するときに辞書のファイルは要りません。Lindera 自体はインストールしておく必要があります。Python は、拡張モジュールをアーカイブから読み込めません。

ライブラリは中身をコピーします。関数が返ったら、プログラムは中身を書き換えることも、手放すこともできます。

ディレクトリがある場合は `load_dictionary` を使ってください。大きなファイルをメモリマップするので、使う部分だけが読み込まれます。バイト列から読み込んだ辞書は、全体がメモリに載ります。v7.5.0 の IPADIC の辞書では 47.5 MB です。呼び出しの間は、プログラムが渡す中身もメモリにあります。Linux（x86_64）の Python 3.14 でこの辞書を使って測ると、使うメモリの最大値は、上のプログラムで約 116 MB、ディレクトリから辞書を読み込む[クイックスタート](./quickstart.md)のプログラムで約 18 MB でした。

ユーザー辞書は 1 つのファイルで、形式ごとに関数があります。

| 関数 | 読み込むもの | 行の文脈 ID |
| --- | --- | --- |
| `load_user_dictionary_from_bytes_for` | CSV ファイルの中身。`dictionary` のメタデータでビルドする | 辞書の接続表と照らし合わせる。例外の文言に、行と表層形が入る |
| `load_user_dictionary_from_bytes` | CSV ファイルの中身。`metadata` でビルドする | ここでは照らし合わせない。そのユーザー辞書でトークナイザーを作るときに照らし合わせる |
| `load_user_dictionary_bin_from_bytes` | `build_user_dictionary_for` か `build_user_dictionary` が書き出した `.bin` ファイルの中身 | ここでは照らし合わせない。そのユーザー辞書でトークナイザーを作るときに照らし合わせる |

```python
from lindera import load_dictionary, load_user_dictionary_from_bytes_for

dictionary = load_dictionary("/path/to/lindera-ipadic")
csv = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n".encode()
user_dict = load_user_dictionary_from_bytes_for(csv, dictionary)
```

| 例外 | どんなとき |
| --- | --- |
| `ValueError` | 辞書のファイルが足りない、または途中で切れている。文言に、その名前が入る。または、辞書の[フォーマットバージョン](../lindera-dictionary/architecture.md#辞書フォーマットバージョン)が、ライブラリの読めるものと違う。または、中身を読めない（ユーザー辞書の CSV でない、など） |
| `UnicodeEncodeError`（`ValueError` の一種） | ファイルの名前に、対になっていないサロゲートがある（UTF-8 にできない） |
| `TypeError` | `files` がマッピングでない、ファイルの名前が `str` でない、または中身が bytes-like オブジェクトでない。ファイルの中身のときは、文言にファイルの名前が入る |

ライブラリのエラーの文言は、`Failed to load dictionary from bytes:` か `Failed to load user dictionary from bytes:` で始まります。

## Metadata

`Metadata` クラスは辞書のパラメータを設定します。

### Metadata の作成

```python
from lindera import Metadata

# デフォルトのメタデータ
metadata = Metadata()

# カスタムメタデータ
metadata = Metadata(
    name="my_dictionary",
    encoding="UTF-8",
    default_word_cost=-10000,
)
```

`Metadata.create_default()` は `Metadata()` と同じです。

### JSON からの読み込み

```python
metadata = Metadata.from_json_file("metadata.json")
```

### プロパティ

| プロパティ | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `name` | `str` | `"default"` | 辞書名 |
| `encoding` | `str` | `"UTF-8"` | 文字エンコーディング |
| `default_word_cost` | `int` | `-10000` | コストを持たない、ユーザー辞書の簡易形式のエントリのコスト |
| `default_left_context_id` | `int` | `1288` | デフォルトの左文脈 ID |
| `default_right_context_id` | `int` | `1288` | デフォルトの右文脈 ID |
| `default_field_value` | `str` | `"*"` | 欠損フィールドのデフォルト値 |
| `flexible_csv` | `bool` | `False` | 柔軟な CSV パースを許可 |
| `skip_invalid_cost_or_id` | `bool` | `False` | 無効なコストまたは ID のエントリーをスキップ |
| `dictionary_schema` | `Schema` | `Schema.create_default()` | メイン辞書のスキーマ |
| `user_dictionary_schema` | `Schema` | 最小スキーマ | ユーザー辞書のスキーマ |

すべてのプロパティは取得と設定の両方をサポートしています：

```python
metadata = Metadata()
metadata.name = "custom_dict"
metadata.encoding = "EUC-JP"
print(metadata.name)  # "custom_dict"
```

### `to_dict()`

メタデータを文字列の `dict` として返します。上記のプロパティを含み、2 つのスキーマは `dictionary_schema_fields` と `user_dictionary_schema_fields`（カンマ区切りのフィールド名）として格納されます：

```python
metadata = Metadata(name="test")
print(metadata.to_dict())
```

ko-dic のようにメタデータが左側空白ペナルティのルールを持つ場合、`dict` にはそのルールを JSON 文字列で保持する `space_penalty` エントリも含まれます。ルールがない場合、このキーはありません：

```python
metadata = Metadata.from_json_file("/path/to/ko-dic/metadata.json")
metadata.to_dict()["space_penalty"]
# '{"rules":[{"pos":["EC","EF",...],"cost":3000},{"pos":["JC","JKB",...],"cost":6000}]}'
```

## Schema

`Schema`、`FieldDefinition`、`FieldType` は、辞書エントリーのフィールド構成を
表します。スキーマは `Metadata.dictionary_schema` と
`Metadata.user_dictionary_schema`（上記の表を参照）で使用されます。

### FieldType

`FieldType` は単一フィールドの種別を列挙します：

- `FieldType.Surface` -- 表層形（単語のテキスト）
- `FieldType.LeftContextId` -- 左文脈 ID
- `FieldType.RightContextId` -- 右文脈 ID
- `FieldType.Cost` -- 単語コスト
- `FieldType.Custom` -- その他の辞書固有フィールド

### FieldDefinition

`FieldDefinition` はスキーマ内の単一フィールドを表します。

#### `FieldDefinition(index, name, field_type, description=None)`

```python
from lindera import FieldDefinition, FieldType

field = FieldDefinition(0, "surface", FieldType.Surface, "Surface form")
```

`description` を省略するには、7.5.0 より後のリリースが必要です。7.5.0 では、説明文が無いときは `None` を渡してください。

**プロパティ**（読み取り専用）：

| プロパティ | 型 | 説明 |
| --- | --- | --- |
| `index` | `int` | スキーマ内でのフィールドの位置（0 始まり） |
| `name` | `str` | フィールド名 |
| `field_type` | `FieldType` | フィールドの種別 |
| `description` | `str` または `None` | 任意の説明文 |

### Schema の作成

`Schema` はフィールド名の順序付きリストを保持し、フィールド名とインデックス間の
相互参照を提供します。

#### `Schema(fields)`

フィールド名のリストからスキーマを作成します。

```python
from lindera import Schema

schema = Schema([
    "surface",
    "left_context_id",
    "right_context_id",
    "cost",
    "major_pos",
    "reading",
])
```

#### `Schema.create_default()`

組み込みのデフォルトスキーマを返す静的メソッドです。13 個のフィールドから成り、
IPADIC 形式のレイアウトに対応します（`surface`, `left_context_id`,
`right_context_id`, `cost`, `major_pos`, `pos_detail_1`, `pos_detail_2`,
`pos_detail_3`, `conjugation_type`, `conjugation_form`, `base_form`, `reading`,
`pronunciation`）。

```python
schema = Schema.create_default()
```

### Schema のメソッドとプロパティ

| メンバー | 戻り値 | 説明 |
| --- | --- | --- |
| `fields`（プロパティ） | `list[str]` | すべてのフィールド名（順序どおり） |
| `get_all_fields()` | `list[str]` | `fields` と同じ |
| `field_count()` | `int` | フィールドの総数 |
| `get_field_index(name)` | `int` または `None` | `name` という名前のフィールドのインデックス |
| `get_field_name(index)` | `str` または `None` | `index` のフィールド名 |
| `get_custom_fields()` | `list[str]` | 4 つの固定フィールド（`surface`, `left_context_id`, `right_context_id`, `cost`）以降のフィールド名 |
| `get_field_by_name(name)` | `FieldDefinition` または `None` | `name` の完全なフィールド定義 |
| `validate_record(record)` | `None` | `record` がスキーマと一致しない場合 `ValueError` を送出 |
| `__len__()` | `int` | `field_count()` と同じ |

```python
schema = Schema.create_default()

schema.field_count()               # 13
schema.get_field_index("cost")     # 3
schema.get_field_name(0)           # "surface"
schema.get_custom_fields()         # ["major_pos", "pos_detail_1", ..., "pronunciation"]
len(schema)                        # 13

field = schema.get_field_by_name("surface")
print(field.index, field.name, field.field_type)  # 0 surface FieldType.Surface

schema.validate_record([
    "東京", "1288", "1288", "100",
    "名詞", "固有名詞", "地域", "一般", "*", "*",
    "東京", "トウキョウ", "トーキョー",
])
```

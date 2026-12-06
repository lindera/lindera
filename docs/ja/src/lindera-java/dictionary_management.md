# 辞書管理

辞書そのものを扱う、パッケージ `dev.lindera` のクラスです。辞書とユーザー辞書のビルド、辞書のメタデータ、スキーマを扱います。トークナイザーのための辞書の読み込みは[トークナイザー API](./tokenizer_api.md#dictionary)にあります。クラスに共通すること（寿命、エラー、スレッド）は [Lindera Java](../lindera-java.md#バインディングの仕組み) にあります。

## 辞書のビルド

| メンバー | すること |
| --- | --- |
| `DictionaryBuilder.build(Path inputDir, Path outputDir, Metadata metadata)` | ソースファイルから辞書をビルドする |
| `DictionaryBuilder.build(Path inputDir, Path outputDir, Metadata metadata, BuildOptions options)` | 同じく、文脈 ID の頻度表のパス（`BuildOptions.builder().contextIdFreqFile(Path)`）を付けて |

`DictionaryBuilder.build` は、`lindera dictionary build` と同じく、ソースファイルから辞書をビルドします。`inputDir` はソースファイル（語彙の CSV、`matrix.def`、`char.def`、`unk.def`）のディレクトリで、`outputDir` は辞書を書き込むディレクトリです。`metadata` はソースファイルの読み方を決めます。ふつうは、辞書の `metadata.json` から `Metadata.load` で読みます。

文脈 ID の頻度表（辞書のクレートの `context_id_freq.txt` など）は、ko-dic や UniDic の `metadata.json` のように、メタデータが `connection_id_mapping` を有効にしているときだけ読みます。そのとき、ビルドは接続表の文脈 ID を読まれる頻度の順に付け直します。これはトークナイズの速さを変えますが、結果は変えません。

ソースのディレクトリや頻度表を読めないときは、`Failed to build dictionary:` で始まる文言の、種類 `IO` の `LinderaException` を投げます。

次の例は、メタデータを読み、辞書をビルドし、それを読み込んでテキストをトークナイズします。`source` はリポジトリの `resources/connection_id_mapping` で、語が 1 つ（`東京`）の小さな辞書のソースです。テストが使っています。

```java
// The metadata says how the source files are read: their encoding and the fields of their rows.
try (Metadata metadata = Metadata.load(source.resolve("metadata.json"))) {
  try (Schema schema = metadata.dictionarySchema()) {
    System.out.println(metadata.name() + " " + metadata.encoding() + " " + schema.fieldCount());
  }
  DictionaryBuilder.build(source.resolve("source"), output, metadata);
}
// The directory that was written is a dictionary like any other.
try (Dictionary dictionary = Dictionary.load(output.toString());
    Tokenizer tokenizer = Tokenizer.create(dictionary)) {
  for (Token token : tokenizer.tokenize("東京都")) {
    System.out.println(token.surface() + "\t" + String.join(",", token.details()));
  }
  System.out.println("EOS");
}
```

期待される出力:

```text
connection_id_mapping UTF-8 13
東京    名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
都    名詞,一般,*,*,*,*,*,*,*
EOS
```

## ユーザー辞書のビルド

| メンバー | すること |
| --- | --- |
| `DictionaryBuilder.buildUserDictionaryFor(Path inputFile, Path outputFile, Dictionary dictionary)` | 辞書のために、CSV ファイルからユーザー辞書をビルドしてファイルに書く |
| `DictionaryBuilder.buildUserDictionary(Path inputFile, Path outputFile, Metadata metadata)` | 同じく、メタデータで |
| `UserDictionary.load(String uri, Metadata metadata)` | ユーザー辞書（`.csv` か `.bin` のファイル）をメタデータで読み込む |

`buildUserDictionaryFor` は辞書のメタデータでビルドし、CSV をビルドするときに各行の文脈 ID を辞書の接続表と照らします。`buildUserDictionary` はメタデータだけでビルドし、文脈 ID を照らしません。そのユーザー辞書でトークナイザーを作るときに照らします。どちらも、CSV を読めないときは、`Failed to build user dictionary:` で始まる文言の、種類 `IO` の `LinderaException` を投げます。ユーザー辞書を読み込むメソッドは拡張子でファイルの読み方を選ぶので、`outputFile` は `.bin` で終わるようにします。

読み込んだ辞書があるなら、`For` で終わる 2 つのメソッドを使います。

```java
// The file that is written ends with .bin: a user dictionary is loaded by what its name ends with.
Path bin = directory.resolve("userdic.bin");
DictionaryBuilder.buildUserDictionaryFor(csv, bin, dictionary);
try (UserDictionary user = UserDictionary.loadFor(bin.toString(), dictionary)) {
  // ...
}
```

## Metadata

辞書のメタデータで、辞書の `metadata.json` が持つものです。

| メンバー | すること |
| --- | --- |
| `new Metadata()` | 既定の値のメタデータを作る |
| `static Metadata load(Path path)` | 辞書の `metadata.json` などの JSON ファイルからメタデータを読む |
| `Dictionary.metadata()` | 読み込んだ辞書のメタデータの写し |
| `close()` | メタデータを解放する |

`Metadata.load` は、ファイルを読めないときは種類 `IO` の、メタデータの JSON でないときは種類 `PARSE` の `LinderaException` を投げます。辞書のメタデータは写しなので、辞書はそれを必要とせず、先に閉じられます。

各値にゲッターとセッターがあります。

| ゲッター | 型 | 既定 | 中身 |
| --- | --- | --- | --- |
| `name()` | `String` | `default` | 辞書の名前 |
| `encoding()` | `String` | `UTF-8` | ソースファイルの文字の符号化方式 |
| `defaultWordCost()` | `short` | -10000 | コストを持たない、ユーザー辞書の簡単な形の語のコスト |
| `defaultLeftContextId()` | `int`（0〜65535） | 1288 | ユーザー辞書の簡単な形の語の左文脈 ID |
| `defaultRightContextId()` | `int`（0〜65535） | 1288 | ユーザー辞書の簡単な形の語の右文脈 ID |
| `defaultFieldValue()` | `String` | `*` | ユーザー辞書の簡単な形の語が持たない欄の値 |
| `flexibleCsv()` | `boolean` | `false` | CSV ファイルの行の列の数が変わってよいか |
| `skipInvalidCostOrId()` | `boolean` | `false` | コストや文脈 ID が正しくない行を、失敗せずに飛ばすか |

0〜65535 の外の文脈 ID は、種類 `INVALID_ARGUMENT` の `LinderaException` になります。

```java
try (Metadata metadata = new Metadata()) {
  System.out.println(metadata.name() + " " + metadata.encoding() + " " + metadata.defaultWordCost());
  metadata.setName("my-dictionary");
  metadata.setDefaultWordCost((short) -5000);
  System.out.println(metadata.name() + " " + metadata.defaultWordCost());
  // The schema of the user dictionaries: the fields of a simple entry.
  try (Schema schema = metadata.userDictionarySchema()) {
    System.out.println(String.join(" ", schema.fields()));
  }
}
```

```text
default UTF-8 -10000
my-dictionary -5000
surface reading pronunciation
```

メタデータの 2 つのスキーマと、持っている左の空白のペナルティの規則です。

| メンバー | すること |
| --- | --- |
| `dictionarySchema()` | 辞書のスキーマ（語彙の行の欄）の写し |
| `setDictionarySchema(Schema schema)` | 辞書のスキーマを設定する。メタデータは写しを持つ |
| `userDictionarySchema()` | ユーザー辞書のスキーマ（簡単な形の語の欄。既定は `surface`、`reading`、`pronunciation`）の写し |
| `setUserDictionarySchema(Schema schema)` | ユーザー辞書のスキーマを設定する。メタデータは写しを持つ |
| `spacePenaltyJson()` | メタデータが持つ左の空白のペナルティの規則の JSON、または空 |

読み出したスキーマは新しい `Schema` で、呼び出し側が閉じます。メタデータは自分の写しを持つので、設定したスキーマはすぐに閉じられます。`spacePenaltyJson()` は、[`setSpacePenaltyJson`](./tokenizer_api.md#設定) と `TokenizerOptions.builder().spacePenaltyJson` が受け取るものです。規則のないメタデータ（ko-dic のもの以外すべて）では空です。

複数のスレッドが 1 つのメタデータを共有できます。呼び出しは順番に動きます。

## Schema

辞書のスキーマで、語の欄の名前を、CSV の列の順に持ちます。スキーマは作った後に変わらず、複数のスレッドが同時に使えます。

| メンバー | すること |
| --- | --- |
| `new Schema(List<String> fields)` | 欄の名前からスキーマを作る。写しを持つ |
| `static Schema defaults()` | 既定のスキーマを作る |
| `close()` | スキーマを解放する |

既定のスキーマは 13 の欄を持ちます。`surface`、`left_context_id`、`right_context_id`、`cost`、`major_pos`、`pos_detail_1`、`pos_detail_2`、`pos_detail_3`、`conjugation_type`、`conjugation_form`、`base_form`、`reading`、`pronunciation` です。

スキーマの最初の 4 つの欄は、名前によらず、表層、左文脈 ID、右文脈 ID、コストです。その後の欄が辞書に固有の欄（カスタムの欄）で、トークンが詳細として返すものです。

| メンバー | 返すもの |
| --- | --- |
| `fieldCount()` | 欄の数 |
| `fields()` | 欄の名前 |
| `customFields()` | 最初の 4 つの後の欄の名前 |
| `nameAt(int index)` | 添字の欄の名前、または空 |
| `indexOf(String name)` | 名前の欄の添字、または空 |
| `field(String name)` | 名前の欄の定義（`FieldDefinition`）、または空 |
| `validateRecord(List<String> record)` | 1 つの語（CSV の 1 行）の値をスキーマと照らす |

```java
try (Schema schema = new Schema(
    List.of("surface", "left_context_id", "right_context_id", "cost", "pos", "reading"))) {
  // The fields after the first four are what a token gives as its details.
  System.out.println(String.join(" ", schema.customFields()));
  System.out.println(schema.indexOf("reading").orElseThrow());
  FieldDefinition field = schema.field("cost").orElseThrow();
  System.out.println(field.index() + " " + field.name() + " " + field.type());
  // A row of a CSV is checked against the schema.
  try {
    schema.validateRecord(List.of("東京", "1", "2"));
  } catch (LinderaException e) {
    System.out.println(e.kind() + ": " + e.getMessage());
  }
}
```

```text
pos reading
5
3 cost COST
VALIDATION: CSV row has 3 fields but schema requires 6 fields
```

`validateRecord` は、値の数がスキーマの欄の数より少ないときや、スキーマの欄の値が空のとき（`Field reading is missing or empty`）に、種類 `VALIDATION` の `LinderaException` を投げます。スキーマの欄より後の値は照らしません。

## FieldDefinition と FieldType

`FieldDefinition` はスキーマの 1 つの欄のレコードで、`index()`（0 から）、`name()`、`type()`（`FieldType`）、`description()` を持ちます。スキーマが返す定義は説明を持ちません（null）。

| `FieldType` | 欄 |
| --- | --- |
| `SURFACE` | 1 つ目。語の表層 |
| `LEFT_CONTEXT_ID` | 2 つ目。左文脈 ID |
| `RIGHT_CONTEXT_ID` | 3 つ目。右文脈 ID |
| `COST` | 4 つ目。語のコスト |
| `CUSTOM` | 4 つ目より後のすべての欄 |

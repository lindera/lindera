# 辞書管理

辞書そのものを扱う、パッケージ `dev.lindera` のクラスです。辞書とユーザー辞書のビルド、メモリからの読み込み、辞書のメタデータ、スキーマを扱います。トークナイザーのための辞書の読み込みは[トークナイザー API](./tokenizer_api.md#dictionary)にあります。クラスに共通すること（寿命、エラー、スレッド）は [Lindera Java](../lindera-java.md#バインディングの仕組み) にあります。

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
東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
都	名詞,一般,*,*,*,*,*,*,*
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

## メモリ上の辞書

この節のメソッドを使うには、7.5.0 より後のリリースが必要です。

| メンバー | すること |
| --- | --- |
| `Dictionary.loadFromBytes(Map<String, byte[]> files)` | 辞書を、ファイルの中身から読み込む |
| `UserDictionary.loadFromBytesFor(byte[] csv, Dictionary dictionary)` | CSV ファイルの中身から、辞書に合わせてユーザー辞書を読み込む |
| `UserDictionary.loadFromBytes(byte[] csv, Metadata metadata)` | 同じことを、メタデータでする |
| `UserDictionary.loadBinFromBytes(byte[] bin)` | `.bin` ファイルの中身から、ユーザー辞書を読み込む |

辞書のファイルはあっても、それを置いたディレクトリが無いプログラムがあります。ファイルが jar のリソース、アーカイブ、オブジェクトストレージの中にある場合です。`Dictionary.loadFromBytes` は、ビルド済みの辞書のディレクトリでの名前をキーにして、各ファイルの中身を受け取ります。名前は `metadata.json`、`char_def.bin`、`matrix.mtx`、`dict.trie`、`dict.valsidx`、`dict.vals`、`dict.wordsidx`、`dict.words`、`unk.bin` です。`NOTICE.txt` などのほかのファイルは無視されるので、ディレクトリのファイルをすべて渡せます。

次のプログラムは `lindera-java/examples/embed/Embed.java` です。リソースからファイルを読み、辞書を読み込んで、テキストをトークナイズします。

```java
// Tokenizes a text with a dictionary that is in the resources of the program,
// and prints each token with its details, one per line.
//
//     java --enable-native-access=ALL-UNNAMED Embed [<text>]
//
// The files of a built dictionary are in the directory lindera-ipadic of the
// resources (src/main/resources/lindera-ipadic in a project), and so in the
// jar of the program, which then needs no directory for the dictionary.

import dev.lindera.Dictionary;
import dev.lindera.LinderaException;
import dev.lindera.Token;
import dev.lindera.Tokenizer;
import java.io.IOException;
import java.io.InputStream;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

public final class Embed {
  // The files a dictionary is loaded from. A program cannot list its
  // resources, so it has their names.
  private static final List<String> FILES =
      List.of(
          "metadata.json",
          "char_def.bin",
          "matrix.mtx",
          "dict.trie",
          "dict.valsidx",
          "dict.vals",
          "dict.wordsidx",
          "dict.words",
          "unk.bin");

  public static void main(String[] args) throws IOException {
    String text = args.length > 0 ? args[0] : "関西国際空港限定トートバッグ";

    // The dictionary is one like any other.
    try (Dictionary dictionary = Dictionary.loadFromBytes(resources("/lindera-ipadic"));
        Tokenizer tokenizer = Tokenizer.create(dictionary)) {
      for (Token token : tokenizer.tokenize(text)) {
        System.out.println(token.surface() + "\t" + String.join(",", token.details()));
      }
      System.out.println("EOS");
    } catch (LinderaException e) {
      System.err.println(e.kind() + ": " + e.getMessage());
      System.exit(1);
    }
  }

  // The content of each file of a dictionary by its name, from a directory of
  // the resources. A file that is not there is left out: loadFromBytes names
  // it.
  private static Map<String, byte[]> resources(String directory) throws IOException {
    Map<String, byte[]> files = new HashMap<>();
    for (String name : FILES) {
      try (InputStream content = Embed.class.getResourceAsStream(directory + "/" + name)) {
        if (content != null) {
          files.put(name, content.readAllBytes());
        }
      }
    }
    return files;
  }
}
```

jar を持つ Maven のプロジェクト（[インストール](./installation.md)を参照）の `src/main/java` にこのプログラムを、`src/main/resources` に辞書のディレクトリを置き、ネイティブアクセスを有効にして実行します。

```bash
cd embed
mkdir -p src/main/resources
cp -r /path/to/lindera-ipadic src/main/resources/
mvn -q package dependency:copy-dependencies
java --enable-native-access=ALL-UNNAMED -cp "target/classes:target/dependency/*" Embed
```

期待される出力:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

プロジェクトの jar にも辞書が入るので、実行するときに辞書のファイルは要りません。

Maven がリソースを写し直すのは、ファイルが前の写しより新しいときだけです。`unzip` で展開したファイルの日時はアーカイブの中の日時なので、前の写しより古いことがあります。辞書のファイルを置き換えたら、プロジェクト全体をビルドし直してください。

```bash
mvn -q clean package dependency:copy-dependencies
```

ライブラリは中身をコピーします。メソッドが返ったら、プログラムは配列を書き換えることも、手放すこともできます。

ディレクトリがある場合は [`Dictionary.load`](./tokenizer_api.md#dictionary) を使ってください。大きなファイルをメモリマップするので、使う部分だけが読み込まれます。バイト列から読み込んだ辞書は、全体が Java のヒープの外のメモリに載ります。v7.5.0 の IPADIC の辞書では 47.5 MB です。呼び出しの間は、プログラムが渡す中身も Java のヒープにあります。この辞書を使うと、上のプログラムは `-Xmx96m` で動き、`-Xmx80m` では `OutOfMemoryError` で終わります。Linux（x86_64）の Java 25 で測ると、使うメモリの最大値は、上のプログラムで約 237 MB、ディレクトリから辞書を読み込む[クイックスタート](./quickstart.md)のプログラムで約 98 MB でした。

ユーザー辞書は 1 つのファイルで、形式ごとにメソッドがあります。

| メソッド | 読み込むもの | 行の文脈 ID |
| --- | --- | --- |
| `UserDictionary.loadFromBytesFor` | CSV ファイルの中身。`dictionary` のメタデータでビルドする | 辞書の接続表と照らし合わせる。例外の文言に、行と表層形が入る |
| `UserDictionary.loadFromBytes` | CSV ファイルの中身。`metadata` でビルドする | ここでは照らし合わせない。そのユーザー辞書でトークナイザーを作るときに照らし合わせる |
| `UserDictionary.loadBinFromBytes` | `buildUserDictionaryFor` か `buildUserDictionary` が書き出した `.bin` ファイルの中身 | ここでは照らし合わせない。そのユーザー辞書でトークナイザーを作るときに照らし合わせる |

```java
byte[] csv = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n".getBytes(StandardCharsets.UTF_8);
try (UserDictionary user = UserDictionary.loadFromBytesFor(csv, dictionary)) {
  // ...
}
```

ライブラリは、これらの中身も、必要な分をコピーします。

| 例外 | どんなとき |
| --- | --- |
| `NullPointerException` | 引数か、ファイルの名前か中身が null。中身のときは、文言にファイルの名前が入る |
| `IllegalArgumentException` | ファイルの名前に、対になっていないサロゲートがある（UTF-8 にできない） |
| `IllegalStateException` | `dictionary` か `metadata` が閉じられている |
| 種類が `DICTIONARY` の `LinderaException` | 辞書のファイルが足りない。文言に、その名前が入る |
| 種類が `PARSE` の `LinderaException` | 辞書の[フォーマットバージョン](../lindera-dictionary/architecture.md#辞書フォーマットバージョン)が、ライブラリの読めるものと違う。または、中身を読めない（辞書のファイルが途中で切れている、ユーザー辞書の CSV でない、など）。辞書のファイルのときは、文言にその名前が入る |
| 種類が `BUILD` の `LinderaException` | ユーザー辞書の CSV に、同じ表層形の行が 255 行を超えてある |

これらの `LinderaException` の文言は、`Failed to load dictionary from bytes:` か `Failed to load user dictionary from bytes:` で始まります。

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

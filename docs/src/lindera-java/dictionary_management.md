# Dictionary Management

The classes of the package `dev.lindera` for the dictionaries themselves: building a dictionary and a user dictionary, loading them from memory, the metadata of a dictionary, and its schema. Loading a dictionary for a tokenizer is in [Tokenizer API](./tokenizer_api.md#dictionary). What the classes share (lifetimes, errors and threads) is in [Lindera Java](../lindera-java.md#how-the-binding-works).

## Building a dictionary

| Member | What it does |
| --- | --- |
| `DictionaryBuilder.build(Path inputDir, Path outputDir, Metadata metadata)` | Builds a dictionary from its source files |
| `DictionaryBuilder.build(Path inputDir, Path outputDir, Metadata metadata, BuildOptions options)` | The same, with the path of a histogram of the context IDs (`BuildOptions.builder().contextIdFreqFile(Path)`) |

`DictionaryBuilder.build` builds a dictionary from its source files, as `lindera dictionary build` does. `inputDir` is the directory of the source files (the lexicons as CSV, `matrix.def`, `char.def`, `unk.def`), and `outputDir` the directory the dictionary is written to. `metadata` says how the source files are read; it is normally read from the `metadata.json` of the dictionary, with `Metadata.load`.

The histogram of the context IDs, such as the `context_id_freq.txt` of a dictionary crate, is read only when the metadata turns `connection_id_mapping` on, as the `metadata.json` of ko-dic and of UniDic does: the build then relabels the context IDs of the connection matrix by how often they are read, which changes the speed of tokenizing, not its result.

The call throws a `LinderaException` of the kind `IO` when the source directory or the histogram cannot be read, with a message that starts with `Failed to build dictionary:`.

The example below reads a metadata, builds a dictionary, loads it, and tokenizes a text with it. `source` is `resources/connection_id_mapping` of the repository, the source of a small dictionary with one entry (`東京`), which the tests use:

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

Expected output:

```text
connection_id_mapping UTF-8 13
東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
都	名詞,一般,*,*,*,*,*,*,*
EOS
```

## Building a user dictionary

| Member | What it does |
| --- | --- |
| `DictionaryBuilder.buildUserDictionaryFor(Path inputFile, Path outputFile, Dictionary dictionary)` | Builds a user dictionary from a CSV file for a dictionary, and writes it to a file |
| `DictionaryBuilder.buildUserDictionary(Path inputFile, Path outputFile, Metadata metadata)` | The same, with a metadata |
| `UserDictionary.load(String uri, Metadata metadata)` | Loads a user dictionary (a `.csv` or a `.bin` file) with a metadata |

`buildUserDictionaryFor` builds with the metadata of the dictionary, and checks the context IDs of the rows against its connection matrix as the CSV is built. `buildUserDictionary` builds with a metadata alone, and does not check them; a tokenizer checks them when it is made with the user dictionary. Both throw a `LinderaException` of the kind `IO` when the CSV cannot be read, with a message that starts with `Failed to build user dictionary:`. The methods that load a user dictionary choose how to read a file by its extension, so `outputFile` should end with `.bin`.

With a dictionary that is loaded, the two methods that end in `For` are the ones to use:

```java
// The file that is written ends with .bin: a user dictionary is loaded by what its name ends with.
Path bin = directory.resolve("userdic.bin");
DictionaryBuilder.buildUserDictionaryFor(csv, bin, dictionary);
try (UserDictionary user = UserDictionary.loadFor(bin.toString(), dictionary)) {
  // ...
}
```

## Dictionaries in memory

The methods of this section need a release after 7.5.0.

| Member | What it does |
| --- | --- |
| `Dictionary.loadFromBytes(Map<String, byte[]> files)` | Loads a dictionary from the contents of its files |
| `UserDictionary.loadFromBytesFor(byte[] csv, Dictionary dictionary)` | Loads a user dictionary for a dictionary from the content of a CSV file |
| `UserDictionary.loadFromBytes(byte[] csv, Metadata metadata)` | The same, with a metadata |
| `UserDictionary.loadBinFromBytes(byte[] bin)` | Loads a user dictionary from the content of a `.bin` file |

A program can have the files of a dictionary but no directory with them: in the resources of its jar, in an archive, or in an object storage. `Dictionary.loadFromBytes` takes the content of each file by its name in the directory of a built dictionary: `metadata.json`, `char_def.bin`, `matrix.mtx`, `dict.trie`, `dict.valsidx`, `dict.vals`, `dict.wordsidx`, `dict.words` and `unk.bin`. Other files, such as `NOTICE.txt`, are ignored, so all the files of the directory can be given.

The program below is `lindera-java/examples/embed/Embed.java`. It reads the files from its resources, loads the dictionary, and tokenizes a text:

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

Put it in `src/main/java` of a Maven project that has the jar (see [Installation](./installation.md)), and the directory of a dictionary in `src/main/resources`. Then run it with the native access enabled:

```bash
cd embed
mkdir -p src/main/resources
cp -r /path/to/lindera-ipadic src/main/resources/
mvn -q package dependency:copy-dependencies
java --enable-native-access=ALL-UNNAMED -cp "target/classes:target/dependency/*" Embed
```

Expected output:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

The jar of the project has the dictionary too, so the program needs no other file for it when it runs.

Maven copies a resource again only when the file is newer than the copy. The files that `unzip` extracts have the dates of the archive, which can be older. After replacing the files of a dictionary, build the whole project again:

```bash
mvn -q clean package dependency:copy-dependencies
```

The library copies the contents, so the program can change the arrays, or let go of them, as soon as the method returns.

Where there is a directory, prefer [`Dictionary.load`](./tokenizer_api.md#dictionary). It maps the large files into memory, so that only the parts that are used are read. A dictionary loaded from bytes stays in memory as a whole, outside the Java heap: 47.5 MB for the IPADIC dictionary of v7.5.0. During the call the contents the program gives are in the Java heap as well: the program above runs with that dictionary with `-Xmx96m`, and ends with an `OutOfMemoryError` with `-Xmx80m`. Measured on Linux (x86_64) with Java 25, it takes about 237 MB at its peak, and that of the [Quick Start](./quickstart.md), which loads the dictionary from its directory, about 98 MB.

A user dictionary is one file, and has a method for each form of it:

| Method | Loads | The context IDs of a row |
| --- | --- | --- |
| `UserDictionary.loadFromBytesFor` | The content of a CSV file, built with the metadata of `dictionary` | Checked against the connection matrix of the dictionary. The message of the exception names the line and the surface |
| `UserDictionary.loadFromBytes` | The content of a CSV file, built with `metadata` | Not checked here, but when a tokenizer is made with the user dictionary |
| `UserDictionary.loadBinFromBytes` | The content of a `.bin` file that `buildUserDictionaryFor` or `buildUserDictionary` wrote | Not checked here, but when a tokenizer is made with the user dictionary |

```java
byte[] csv = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n".getBytes(StandardCharsets.UTF_8);
try (UserDictionary user = UserDictionary.loadFromBytesFor(csv, dictionary)) {
  // ...
}
```

The library copies what it keeps of these contents too.

| Exception | When |
| --- | --- |
| `NullPointerException` | An argument is null, or the name or the content of a file. For a content, the message names the file |
| `IllegalArgumentException` | The name of a file has a lone surrogate, which has no UTF-8 |
| `IllegalStateException` | `dictionary` or `metadata` is closed |
| `LinderaException` of the kind `DICTIONARY` | A file of the dictionary is missing. The message names it |
| `LinderaException` of the kind `PARSE` | The dictionary has another [format version](../lindera-dictionary/architecture.md#dictionary-format-version) than the library reads, or a content cannot be read: a file of the dictionary that is cut, which the message names, or a CSV that is not one of a user dictionary, for example |
| `LinderaException` of the kind `BUILD` | More than 255 rows of the CSV of a user dictionary have the same surface |

The message of a `LinderaException` of these starts with `Failed to load dictionary from bytes:` or `Failed to load user dictionary from bytes:`.

## Metadata

The metadata of a dictionary: what its `metadata.json` holds.

| Member | What it does |
| --- | --- |
| `new Metadata()` | Makes a metadata with the default values |
| `static Metadata load(Path path)` | Reads a metadata from a JSON file, such as the `metadata.json` of a dictionary |
| `Dictionary.metadata()` | A copy of the metadata of a dictionary that is loaded |
| `close()` | Frees the metadata |

`Metadata.load` throws a `LinderaException` of the kind `IO` when the file cannot be read, and of the kind `PARSE` when it is not the JSON of a metadata. The metadata of a dictionary is a copy: the dictionary does not need it, and can be closed before it.

Each value has a getter and a setter:

| Getter | Type | Default | What it is |
| --- | --- | --- | --- |
| `name()` | `String` | `default` | The name of the dictionary |
| `encoding()` | `String` | `UTF-8` | The character encoding of the source files |
| `defaultWordCost()` | `short` | -10000 | The cost of a simple entry of a user dictionary, which gives none |
| `defaultLeftContextId()` | `int` (0 to 65535) | 1288 | The left context ID of a simple entry of a user dictionary |
| `defaultRightContextId()` | `int` (0 to 65535) | 1288 | The right context ID of a simple entry of a user dictionary |
| `defaultFieldValue()` | `String` | `*` | The value of the fields a simple entry of a user dictionary lacks |
| `flexibleCsv()` | `boolean` | `false` | Whether the rows of the CSV files may have a varying number of columns |
| `skipInvalidCostOrId()` | `boolean` | `false` | Whether a build skips the rows with an invalid cost or context ID, instead of failing |

A context ID out of 0 to 65535 is a `LinderaException` of the kind `INVALID_ARGUMENT`.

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

The two schemas of a metadata, and the left-space penalty rules it ships:

| Member | What it does |
| --- | --- |
| `dictionarySchema()` | A copy of the schema of the dictionary: the fields of the rows of its lexicons |
| `setDictionarySchema(Schema schema)` | Sets the schema of the dictionary, of which the metadata takes a copy |
| `userDictionarySchema()` | A copy of the schema of the user dictionaries: the fields of a simple entry (`surface`, `reading` and `pronunciation` by default) |
| `setUserDictionarySchema(Schema schema)` | Sets the schema of the user dictionaries, of which the metadata takes a copy |
| `spacePenaltyJson()` | The left-space penalty rules the metadata ships, as JSON text, or empty |

A schema that is read is a new `Schema`, which the caller closes; the metadata keeps its own copy, so a schema that was set can be closed at once. `spacePenaltyJson()` is what [`setSpacePenaltyJson`](./tokenizer_api.md#settings) and `TokenizerOptions.builder().spacePenaltyJson` take; it is empty for a metadata without rules, as all but that of ko-dic are.

Threads may share a metadata: its calls take turns.

## Schema

The schema of a dictionary: the names of the fields of its entries, in the order of the columns of its CSV. A schema does not change once it is made, and threads may use one at the same time.

| Member | What it does |
| --- | --- |
| `new Schema(List<String> fields)` | Makes a schema from the names of its fields, of which it takes a copy |
| `static Schema defaults()` | Makes the default schema |
| `close()` | Frees the schema |

The default schema has 13 fields: `surface`, `left_context_id`, `right_context_id`, `cost`, `major_pos`, `pos_detail_1`, `pos_detail_2`, `pos_detail_3`, `conjugation_type`, `conjugation_form`, `base_form`, `reading` and `pronunciation`.

The first four fields of a schema are the surface, the left context ID, the right context ID and the cost, whatever their names. The fields after them are the dictionary's own, the custom fields: they are what a token gives as its details.

| Member | Returns |
| --- | --- |
| `fieldCount()` | The number of fields |
| `fields()` | The names of the fields |
| `customFields()` | The names of the fields after the first four |
| `nameAt(int index)` | The name of the field at an index, or empty |
| `indexOf(String name)` | The index of the field of a name, or empty |
| `field(String name)` | The definition of the field of a name (`FieldDefinition`), or empty |
| `validateRecord(List<String> record)` | Checks the values of one entry (a row of a CSV) against the schema |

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

`validateRecord` throws a `LinderaException` of the kind `VALIDATION` when the record has fewer values than the schema has fields, or when a value of a field of the schema is empty (`Field reading is missing or empty`). Values after the fields of the schema are not checked.

## FieldDefinition and FieldType

`FieldDefinition` is a record of one field of a schema: `index()` (from 0), `name()`, `type()` (`FieldType`) and `description()`, which the definitions a schema gives do not have (null).

| `FieldType` | The field |
| --- | --- |
| `SURFACE` | The first: the surface of the word |
| `LEFT_CONTEXT_ID` | The second: the left context ID |
| `RIGHT_CONTEXT_ID` | The third: the right context ID |
| `COST` | The fourth: the cost of the word |
| `CUSTOM` | Every field after the fourth |

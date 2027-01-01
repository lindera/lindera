# Dictionary Management

The functions and the types of the package `lindera` for the dictionaries themselves: building a dictionary and a user dictionary, loading them from memory, the metadata of a dictionary, and its schema. Loading a dictionary for a tokenizer is in [Tokenizer API](./tokenizer_api.md#dictionary). What the types share (who closes an object, how an error is returned, what goroutines may do) is in [Lindera Go](../lindera-go.md#how-the-package-works).

## Building a dictionary

| Function | What it does |
| --- | --- |
| `BuildDictionary(inputDir, outputDir string, metadata *Metadata, opts ...BuildOption) error` | Builds a dictionary from its source files |
| `WithContextIDFreq(path string)` | The option of `BuildDictionary`: the path of a histogram of the context IDs |

`BuildDictionary` builds a dictionary from its source files, as `lindera dictionary build` does. `inputDir` is the directory of the source files (the lexicons as CSV, `matrix.def`, `char.def`, `unk.def`), and `outputDir` the directory the dictionary is written to, which is made if it is not there. `metadata` says how the source files are read. It is normally read from the `metadata.json` of the dictionary, with `LoadMetadata`.

`WithContextIDFreq` gives the build a histogram of the context IDs, such as the `context_id_freq.txt` of a dictionary crate. It is read only when the metadata turns `connection_id_mapping` on, as the `metadata.json` of ko-dic and of UniDic does. The build then relabels the context IDs of the connection matrix by how often they are read: by the counts of the histogram or, without one, by the count of the entries. The relabelling changes the speed of tokenizing, never its result.

The call fails with an error of the kind `KindInvalidArgument` when `metadata` is `nil`, and of the kind `KindIO` when the source directory or the histogram cannot be read. The message starts with `Failed to build dictionary:`.

The example below reads a metadata, builds a dictionary, loads it, and tokenizes a text with it. The repository has the source of a small dictionary, with one entry (`東京`), for its tests:

```go
source := filepath.Join("..", "resources", "connection_id_mapping")
output, err := os.MkdirTemp("", "lindera")
if err != nil {
	log.Fatal(err)
}
defer os.RemoveAll(output)

// The metadata says how the source files are read: their encoding and
// the fields of their rows.
metadata, err := lindera.LoadMetadata(filepath.Join(source, "metadata.json"))
if err != nil {
	log.Fatal(err)
}
schema, err := metadata.DictionarySchema()
if err != nil {
	log.Fatal(err)
}
fmt.Println(metadata.Name(), metadata.Encoding(), schema.FieldCount())

if err := lindera.BuildDictionary(filepath.Join(source, "source"), output, metadata); err != nil {
	log.Fatal(err)
}

// The directory that was written is a dictionary like any other.
dictionary, err := lindera.LoadDictionary(output)
if err != nil {
	log.Fatal(err)
}
defer dictionary.Close()
tokenizer, err := lindera.NewTokenizer(dictionary)
if err != nil {
	log.Fatal(err)
}
defer tokenizer.Close()

tokens, err := tokenizer.Tokenize("東京都")
if err != nil {
	log.Fatal(err)
}
for _, token := range tokens {
	fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
}
fmt.Println("EOS")
```

Expected output:

```text
connection_id_mapping UTF-8 13
東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
都	名詞,一般,*,*,*,*,*,*,*
EOS
```

The code is an example of the package (`ExampleBuildDictionary` in `lindera-go/example_test.go`), which `go test` runs from the directory `lindera-go` and whose output it compares.

## Building a user dictionary

| Function | What it does |
| --- | --- |
| `BuildUserDictionaryFor(inputFile, outputFile string, dictionary *Dictionary) error` | Builds a user dictionary from a CSV file for a dictionary, and writes it to a file |
| `BuildUserDictionary(inputFile, outputFile string, metadata *Metadata) error` | The same, with a metadata |
| `LoadUserDictionary(uri string, metadata *Metadata) (*UserDictionary, error)` | Loads a user dictionary with a metadata |

`BuildUserDictionaryFor` and `BuildUserDictionary` build a user dictionary from the CSV file `inputFile` and write it to `outputFile`. The functions that load a user dictionary choose how to read a file by its extension, so `outputFile` should end with `.bin`. Its directory is made if it is not there.

| Function | Builds with | The context IDs of a row |
| --- | --- | --- |
| `BuildUserDictionaryFor` | The metadata of `dictionary` | Checked against the connection matrix of the dictionary as the CSV is built. A row outside the matrix fails the call with an error of the kind `KindParse`, the message names its line and its surface (`line 2 (surface: '東武スカイツリーライン')`), and no file is written |
| `BuildUserDictionary` | `metadata`; `nil` is the default metadata | Not checked here. A tokenizer checks them when it is made with the user dictionary, and names an entry outside the matrix by its word ID |

Both fail with an error of the kind `KindIO` when the CSV cannot be read. The message starts with `Failed to build user dictionary:`.

`LoadUserDictionary` loads a user dictionary (a `.csv` or a `.bin` file) with a metadata, as [`LoadUserDictionaryFor`](./tokenizer_api.md#userdictionary) loads one for a dictionary. As `BuildUserDictionary`, it does not check the context IDs of a CSV, and it fails with an error of the kind `KindInvalidArgument` when `metadata` is `nil`. With a dictionary that is loaded, the two functions that end in `For` are the ones to use:

```go
// The file that is written ends with .bin: a user dictionary is
// loaded by what its name ends with.
bin := filepath.Join(directory, "userdic.bin")
if err := lindera.BuildUserDictionaryFor(csv, bin, dictionary); err != nil {
	log.Fatal(err)
}
userDictionary, err := lindera.LoadUserDictionaryFor(bin, dictionary)
if err != nil {
	log.Fatal(err)
}
defer userDictionary.Close()
```

## Dictionaries in memory

The functions of this section need a release after 7.5.0.

| Function | What it does |
| --- | --- |
| `LoadDictionaryFromBytes(files map[string][]byte) (*Dictionary, error)` | Loads a dictionary from the contents of its files |
| `LoadUserDictionaryFromBytesFor(csv []byte, dictionary *Dictionary) (*UserDictionary, error)` | Loads a user dictionary for a dictionary from the content of a CSV file |
| `LoadUserDictionaryFromBytes(csv []byte, metadata *Metadata) (*UserDictionary, error)` | The same, with a metadata |
| `LoadUserDictionaryBinFromBytes(bin []byte) (*UserDictionary, error)` | Loads a user dictionary from the content of a `.bin` file |

A program can have the files of a dictionary but no directory with them: embedded in the program (`go:embed`), in an archive, or in an object storage. `LoadDictionaryFromBytes` takes the content of each file by its name in the directory of a built dictionary: `metadata.json`, `char_def.bin`, `matrix.mtx`, `dict.trie`, `dict.valsidx`, `dict.vals`, `dict.wordsidx`, `dict.words` and `unk.bin`. Other files, such as `NOTICE.txt`, are ignored, so all the files of the directory can be given.

The program below is `lindera-go/examples/embed/main.go`. It embeds the directory `dictionary`, fills the map from the `embed.FS`, loads the dictionary, and tokenizes a text:

```go
// Tokenizes a text with a dictionary that is embedded in the program, and
// prints each token with its details, one per line.
//
//	embed [<text>]
//
// The directory dictionary has the files of a built dictionary when the
// program is compiled: the program then needs no file when it runs. In the
// repository of Lindera the directory has only a README.md, so the files are
// put there first. <text> is UTF-8.
package main

import (
	"embed"
	"fmt"
	"io/fs"
	"os"
	"path"
	"strings"

	"github.com/lindera/lindera/lindera-go/v7"
)

//go:embed dictionary
var embedded embed.FS

func main() {
	text := "関西国際空港限定トートバッグ"
	if len(os.Args) > 1 {
		text = os.Args[1]
	}
	if err := tokenize(text); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

// loadDictionary loads a dictionary from the files of a directory of fsys.
func loadDictionary(fsys fs.FS, directory string) (*lindera.Dictionary, error) {
	entries, err := fs.ReadDir(fsys, directory)
	if err != nil {
		return nil, err
	}
	// The content of each file by its name, without the directory. The
	// files a dictionary does not have, such as README.md, are ignored.
	files := make(map[string][]byte, len(entries))
	for _, entry := range entries {
		content, err := fs.ReadFile(fsys, path.Join(directory, entry.Name()))
		if err != nil {
			return nil, err
		}
		files[entry.Name()] = content
	}
	return lindera.LoadDictionaryFromBytes(files)
}

func tokenize(text string) error {
	dictionary, err := loadDictionary(embedded, "dictionary")
	if err != nil {
		return err
	}
	defer dictionary.Close()

	// The dictionary is one like any other.
	tokenizer, err := lindera.NewTokenizer(dictionary)
	if err != nil {
		return err
	}
	defer tokenizer.Close()

	tokens, err := tokenizer.Tokenize(text)
	if err != nil {
		return err
	}
	for _, token := range tokens {
		fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
	}
	fmt.Println("EOS")
	return nil
}
```

Copy it into a module that requires `github.com/lindera/lindera/lindera-go/v7`, with the library installed (see [Installation](./installation.md)). Put the files of a dictionary in the directory `dictionary` next to it, and build it:

```bash
mkdir -p dictionary
cp /path/to/lindera-ipadic/* dictionary/
go build -o embed .
./embed
```

Expected output:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

The dictionary is in the program, which needs no other file for it when it runs.

The library copies the contents, so the program can change them, or let go of them, as soon as the call returns.

Where there is a directory, prefer [`LoadDictionary`](./tokenizer_api.md#dictionary). It maps the large files into memory, so that only the parts that are used are read. A dictionary loaded from bytes stays in memory as a whole: 47.5 MB for the IPADIC dictionary of v7.5.0. During the call there are also the contents in the map, which are a copy when they are read from an `embed.FS`. Measured on Linux (x86_64) with that dictionary, the program above takes about 157 MB at its peak, and that of the [Quick Start](./quickstart.md), which loads the dictionary from its directory, about 17 MB.

A user dictionary is one file, and has a function for each form of it:

| Function | Loads | The context IDs of a row |
| --- | --- | --- |
| `LoadUserDictionaryFromBytesFor` | The content of a CSV file, built with the metadata of `dictionary` | Checked against the connection matrix of the dictionary. The message of the error names the line and the surface |
| `LoadUserDictionaryFromBytes` | The content of a CSV file, built with `metadata`, which cannot be `nil` | Not checked here, but when a tokenizer is made with the user dictionary |
| `LoadUserDictionaryBinFromBytes` | The content of a `.bin` file that `BuildUserDictionaryFor` or `BuildUserDictionary` wrote | Not checked here, but when a tokenizer is made with the user dictionary |

```go
csv := []byte("東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n")
userDictionary, err := lindera.LoadUserDictionaryFromBytesFor(csv, dictionary)
if err != nil {
	log.Fatal(err)
}
defer userDictionary.Close()
```

The library copies what it keeps of these contents too.

| Kind | When |
| --- | --- |
| `KindInvalidArgument` | `metadata` or `dictionary` is `nil`, or the name of a file is not UTF-8 |
| `KindDictionary` | A file of the dictionary is missing. The message names it |
| `KindParse` | The dictionary has another [format version](../lindera-dictionary/architecture.md#dictionary-format-version) than the library reads, or a content cannot be read: a file of the dictionary that is cut, which the message names, or a CSV that is not one of a user dictionary, for example |
| `KindBuild` | More than 255 rows of the CSV of a user dictionary have the same surface |

The message of the last three starts with `Failed to load dictionary from bytes:` or `Failed to load user dictionary from bytes:`.

## Metadata

The metadata of a dictionary: what its `metadata.json` holds.

| Function or method | What it does |
| --- | --- |
| `NewMetadata() (*Metadata, error)` | Makes a metadata with the default values |
| `LoadMetadata(path string) (*Metadata, error)` | Reads a metadata from a JSON file, such as the `metadata.json` of a dictionary |
| `(*Dictionary).Metadata() (*Metadata, error)` | A copy of the metadata of a dictionary that is loaded |

`LoadMetadata` fails with an error of the kind `KindIO` when the file cannot be read, and of the kind `KindParse` when it is not the JSON of a metadata. The metadata of a dictionary is a copy: the dictionary does not need it, and can be closed before it.

A `Metadata` has no `Close`: it is freed when it is no longer reachable. It is for one goroutine at a time.

Each value has a method that reads it and one that sets it, `Set<Value>`, which returns an `error`:

| Value | Type | Default | What it is |
| --- | --- | --- | --- |
| `Name` | `string` | `default` | The name of the dictionary |
| `Encoding` | `string` | `UTF-8` | The character encoding of the source files |
| `DefaultWordCost` | `int16` | -10000 | The cost of a simple entry of a user dictionary, which gives none |
| `DefaultLeftContextID` | `uint16` | 1288 | The left context ID of a simple entry of a user dictionary |
| `DefaultRightContextID` | `uint16` | 1288 | The right context ID of a simple entry of a user dictionary |
| `DefaultFieldValue` | `string` | `*` | The value of the fields a simple entry of a user dictionary lacks |
| `FlexibleCSV` | `bool` | `false` | Whether the rows of the CSV files may have a varying number of columns |
| `SkipInvalidCostOrID` | `bool` | `false` | Whether a build skips the rows with an invalid cost or context ID, instead of failing |

```go
metadata, err := lindera.NewMetadata()
if err != nil {
	log.Fatal(err)
}
fmt.Println(metadata.Name(), metadata.Encoding(), metadata.DefaultWordCost())

if err := metadata.SetName("my-dictionary"); err != nil {
	log.Fatal(err)
}
if err := metadata.SetDefaultWordCost(-5000); err != nil {
	log.Fatal(err)
}
fmt.Println(metadata.Name(), metadata.DefaultWordCost())

// The schema of the user dictionaries: the fields of a simple entry.
schema, err := metadata.UserDictionarySchema()
if err != nil {
	log.Fatal(err)
}
fmt.Println(schema.Fields())
```

```text
default UTF-8 -10000
my-dictionary -5000
[surface reading pronunciation]
```

The two schemas of a metadata, and the left-space penalty rules it ships:

| Method | What it does |
| --- | --- |
| `DictionarySchema() (*Schema, error)` | A copy of the schema of the dictionary: the fields of the rows of its lexicons |
| `SetDictionarySchema(schema *Schema) error` | Sets the schema of the dictionary, of which the metadata takes a copy |
| `UserDictionarySchema() (*Schema, error)` | A copy of the schema of the user dictionaries: the fields of a simple entry (`surface`, `reading` and `pronunciation` by default) |
| `SetUserDictionarySchema(schema *Schema) error` | Sets the schema of the user dictionaries, of which the metadata takes a copy |
| `SpacePenaltyJSON() string` | The left-space penalty rules the metadata ships, as JSON text |

The two methods that set a schema fail with an error of the kind `KindInvalidArgument` for no schema (`nil`).

`SpacePenaltyJSON` returns the rules as JSON text (`{"rules":[{"pos":["JKS"],"cost":6000}]}`): what [`SetSpacePenaltyJSON`](./tokenizer_api.md#settings) and `WithSpacePenaltyJSON` take. A metadata without rules, as all but that of ko-dic are, gives an empty string.

A metadata that is read from a file also keeps the settings of the file that cannot be set here: the left-space penalty rules, `skip_whitespace`, `connection_id_mapping`, `skip_invalid_encoding`, and the formats of the source files. A dictionary built with it is built as `lindera dictionary build` builds it.

## Schema

The schema of a dictionary: the names of the fields of its entries, in the order of the columns of its CSV. A schema does not change once it is made, and goroutines may use one at the same time. As a `Metadata`, it has no `Close`.

| Function | What it does |
| --- | --- |
| `NewSchema(fields []string) (*Schema, error)` | Makes a schema from the names of its fields |
| `DefaultSchema() (*Schema, error)` | Makes the default schema |

The default schema has 13 fields: `surface`, `left_context_id`, `right_context_id`, `cost`, `major_pos`, `pos_detail_1`, `pos_detail_2`, `pos_detail_3`, `conjugation_type`, `conjugation_form`, `base_form`, `reading` and `pronunciation`.

The first four fields of a schema are the surface, the left context ID, the right context ID and the cost, whatever their names. The fields after them are the dictionary's own, the custom fields: they are what a token gives as its details.

| Method | Returns |
| --- | --- |
| `FieldCount() int` | The number of fields |
| `Fields() []string` | The names of the fields |
| `CustomFields() []string` | The names of the fields after the first four |
| `FieldName(index int) (string, bool)` | The name of the field at an index; `false` for an index the schema does not have |
| `FieldIndex(name string) (int, bool)` | The index of the field of a name; `false` when the schema has no such field |
| `Field(name string) (FieldDefinition, bool)` | The definition of the field of a name; `false` when the schema has no such field |
| `ValidateRecord(record []string) error` | Checks the values of one entry (a row of a CSV) against the schema |

```go
schema, err := lindera.NewSchema([]string{"surface", "left_context_id", "right_context_id", "cost", "pos", "reading"})
if err != nil {
	log.Fatal(err)
}
// The fields after the first four are what a token gives as its
// details.
fmt.Println(schema.CustomFields())

index, ok := schema.FieldIndex("reading")
fmt.Println(index, ok)

field, ok := schema.Field("cost")
fmt.Println(field.Index, field.Name, field.Type, ok)

// A row of a CSV is checked against the schema.
err = schema.ValidateRecord([]string{"東京", "1", "2"})
fmt.Println(errors.Is(err, lindera.ErrValidation), err)
```

```text
[pos reading]
5 true
3 cost cost true
true lindera: validation: CSV row has 3 fields but schema requires 6 fields
```

`ValidateRecord` fails with an error of the kind `KindValidation` when the record has fewer values than the schema has fields, or when a value of a field of the schema is empty (`Field reading is missing or empty`). The context IDs and the cost may not be blank either. Values after the fields of the schema are not checked.

## FieldDefinition and FieldType

`FieldDefinition` is the definition of one field of a schema, a struct:

| Field | Type | What it is |
| --- | --- | --- |
| `Index` | `int` | The index of the field in its schema, from 0 |
| `Name` | `string` | The name of the field |
| `Type` | `FieldType` | What the field holds |
| `Description` | `string` | A description of the field. The definitions a schema gives have none |

A `FieldType` is one of these constants, and its `String` method returns the name:

| Constant | Name | The field |
| --- | --- | --- |
| `FieldTypeSurface` | `surface` | The first: the surface of the word |
| `FieldTypeLeftContextID` | `left_context_id` | The second: the left context ID |
| `FieldTypeRightContextID` | `right_context_id` | The third: the right context ID |
| `FieldTypeCost` | `cost` | The fourth: the cost of the word |
| `FieldTypeCustom` | `custom` | Every field after the fourth |

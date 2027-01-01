# Dictionary Management

Lindera Node.js provides functions for loading, building, and managing dictionaries used in morphological analysis.

## Loading Dictionaries

### System Dictionaries

Use `loadDictionary(uri)` to load a system dictionary. Download a pre-built dictionary from [GitHub Releases](https://github.com/lindera/lindera/releases) and specify the path to the extracted directory:

```javascript
const { loadDictionary } = require("lindera");

const dictionary = loadDictionary("/path/to/lindera-ipadic");
```

**Embedded dictionaries (advanced)** -- if you built with an `embed-*` feature flag, you can load an embedded dictionary:

```javascript
const dictionary = loadDictionary("embedded://ipadic");
```

`Dictionary` exposes a few read-only accessors for inspecting the loaded dictionary's metadata:

```javascript
console.log(dictionary.metadataName());     // e.g. "ipadic"
console.log(dictionary.metadataEncoding()); // e.g. "UTF-8"

const metadata = dictionary.metadata(); // full Metadata object
console.log(metadata.defaultWordCost);
```

### User Dictionaries

User dictionaries add custom vocabulary on top of a system dictionary. Load
one for the system dictionary it is used with:

```javascript
const { loadDictionary, loadUserDictionaryFor } = require("lindera");

const dictionary = loadDictionary("/path/to/lindera-ipadic");
const userDict = loadUserDictionaryFor("/path/to/user_dictionary.csv", dictionary);
```

A `.csv` is built with the system dictionary's metadata and checked against
its connection matrix as it is built: a row whose context ID lies outside the
matrix throws an error that names its CSV line and surface (see
[Context IDs](../concepts/user_dictionary.md#context-ids)). A `.bin` is loaded
as it was built.

`loadUserDictionary(uri, metadata)` loads a user dictionary with metadata
only. A `.csv` loaded this way is checked when it is combined with the system
dictionary, and the error names the entry by its word id:

```javascript
const { loadUserDictionary, Metadata } = require("lindera");

const metadata = new Metadata();
const userDict = loadUserDictionary("/path/to/user_dictionary.csv", metadata);
```

Pass the user dictionary when building a tokenizer:

```javascript
const { Mode, Tokenizer, loadDictionary, loadUserDictionaryFor } = require("lindera");

const dictionary = loadDictionary("/path/to/lindera-ipadic");
const userDict = loadUserDictionaryFor("/path/to/user_dictionary.csv", dictionary);

const tokenizer = new Tokenizer(dictionary, Mode.normal(), userDict);
```

Or via the builder:

```javascript
const { TokenizerBuilder } = require("lindera");

const builder = new TokenizerBuilder();
builder.setDictionary("/path/to/lindera-ipadic");
builder.setUserDictionary("/path/to/user_dictionary.csv");
const tokenizer = builder.build();
```

## Dictionaries in Memory

The functions of this section need a release after 7.5.0.

| Function | What it does |
| --- | --- |
| `loadDictionaryFromBytes(files)` | Loads a dictionary from the contents of its files |
| `loadUserDictionaryFromBytesFor(csv, dictionary)` | Loads a user dictionary for a dictionary from the content of a CSV file |
| `loadUserDictionaryFromBytes(csv, metadata)` | The same, with metadata only |
| `loadUserDictionaryBinFromBytes(bytes)` | Loads a user dictionary from the content of a `.bin` file |

A program can have the files of a dictionary but no directory with them: in the assets of a single executable application, in an archive, in an object storage, or in a database. `loadDictionaryFromBytes` takes the content of each file by its name in the directory of a built dictionary: `metadata.json`, `char_def.bin`, `matrix.mtx`, `dict.trie`, `dict.valsidx`, `dict.vals`, `dict.wordsidx`, `dict.words` and `unk.bin`. Other files, such as `NOTICE.txt`, are ignored, so all the files of the directory can be given.

`files` is an object with a property for each file. A `Map` is not taken; `Object.fromEntries(map)` makes the object. A content is a `Uint8Array`, such as a `Buffer`, or an `ArrayBuffer`, such as the one the `arrayBuffer()` of a `fetch` response gives.

The program below is `lindera-nodejs/examples/embed/main.js`. It is the main script of a [single executable application](https://nodejs.org/api/single-executable-applications.html), which is one file with Node.js, the program and its assets. It loads the dictionary from the assets and tokenizes a text:

```javascript
// Tokenizes a text with a dictionary that is in the executable.
//
//     ./tokenize [<text>]
//
// This is the main script of a single executable application of Node.js. The
// assets of the executable are the addon of Lindera and the files of a built
// dictionary, which sea-config.json lists.

const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const sea = require("node:sea");

// Loads the addon. The operating system takes one only from a file, so the
// asset is written to a temporary file.
function loadLindera() {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), "lindera-"));
  const addon = path.join(directory, "lindera.node");
  fs.writeFileSync(addon, new Uint8Array(sea.getRawAsset("lindera.node")));
  const lindera = { exports: {} };
  process.dlopen(lindera, addon);
  try {
    fs.rmSync(directory, { recursive: true });
  } catch {
    // Windows keeps the file of an addon that is loaded.
  }
  return lindera.exports;
}

function main() {
  const text = process.argv[2] ?? "関西国際空港限定トートバッグ";
  const { Tokenizer, loadDictionaryFromBytes } = loadLindera();

  // The dictionary needs no file: it is loaded from the contents of the
  // assets, each by the name of its file.
  const files = {};
  for (const key of sea.getAssetKeys()) {
    if (path.posix.dirname(key) === "lindera-ipadic") {
      files[path.posix.basename(key)] = sea.getRawAsset(key);
    }
  }
  const dictionary = loadDictionaryFromBytes(files);

  // The dictionary is one like any other.
  for (const token of new Tokenizer(dictionary).tokenize(text)) {
    console.log(`${token.surface}\t${token.details.join(",")}`);
  }
  console.log("EOS");
}

main();
```

`sea-config.json`, which is next to it, lists the assets: the addon of Lindera and the nine files of the dictionary. The addon is for Linux on x86_64. For another platform, change the path of `lindera.node` to the addon that `npm install` puts in `node_modules` there. Only the addon is written to a file when the program runs, since the operating system loads it from nothing else.

Put the two files and the directory of a dictionary in a new directory, and make the executable there. It needs Node.js `^22.20.0 || >= 24.8.0`, for `sea.getAssetKeys()`. On Linux, from the root of the repository:

```bash
mkdir -p /path/to/app
cp lindera-nodejs/examples/embed/* /path/to/app/
cp -r /path/to/lindera-ipadic /path/to/app/
cd /path/to/app
npm init -y
npm install lindera postject
node --experimental-sea-config sea-config.json
cp "$(command -v node)" tokenize
npx postject tokenize NODE_SEA_BLOB sea-prep.blob \
  --sentinel-fuse NODE_SEA_FUSE_fce680ab2cc467b6e072b8b5df1996b2
./tokenize
```

Expected output:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

The executable needs no Node.js and no other file when it runs. From Node.js 25.5, `node --build-sea sea-config.json` does the three steps after `npm install` at once, without `postject`; change `output` in `sea-config.json` to `tokenize` for it. On macOS and Windows the steps differ, and macOS needs the executable to be signed again: see the documentation of Node.js.

The library copies the contents, so the program can change them, or let go of them, as soon as the function returns.

Where there is a directory, prefer `loadDictionary`. It maps the large files into memory, so that only the parts that are used are read. A dictionary loaded from bytes stays in memory as a whole: 47.5 MB for the IPADIC dictionary of v7.5.0. During the call the contents the program gives are in memory as well. Measured on Linux (x86_64) with Node.js 24 and that dictionary, the executable above takes about 172 MB at its peak, and the program of the [Quick Start](./quickstart.md), which loads the dictionary from its directory, about 55 MB.

A dictionary that the program has let go of is freed after the garbage collector has found it and the program has returned to the event loop. A loop that loads dictionaries and never awaits anything keeps them all.

A user dictionary is one file, and has a function for each form of it:

| Function | Loads | The context IDs of a row |
| --- | --- | --- |
| `loadUserDictionaryFromBytesFor` | The content of a CSV file, built with the metadata of `dictionary` | Checked against the connection matrix of the dictionary. The message of the error names the line and the surface |
| `loadUserDictionaryFromBytes` | The content of a CSV file, built with `metadata` | Not checked here, but when a tokenizer is made with the user dictionary |
| `loadUserDictionaryBinFromBytes` | The content of a `.bin` file that `buildUserDictionaryFor` or `buildUserDictionary` wrote | Not checked here, but when a tokenizer is made with the user dictionary |

```javascript
const { loadDictionary, loadUserDictionaryFromBytesFor } = require("lindera");

const dictionary = loadDictionary("/path/to/lindera-ipadic");
const csv = Buffer.from("東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n");
const userDict = loadUserDictionaryFromBytesFor(csv, dictionary);
```

| `code` of the error | When |
| --- | --- |
| `GenericFailure` | A file of the dictionary is missing or cut, which the message names. The [format version](../lindera-dictionary/architecture.md#dictionary-format-version) of the dictionary is not the one the library reads. A content cannot be read, such as a CSV that is not one of a user dictionary |
| `InvalidArg` | A content is neither a `Uint8Array` nor an `ArrayBuffer`. Or its buffer is detached, as it is after it was transferred to a worker. For the content of a file, the message has the name of the file. Or `files` has no properties, as a `Map` and a `Promise` have none, or is itself a typed array |
| `ObjectExpected` | `files` is not an object |

The messages of `GenericFailure` start with `Failed to load dictionary from bytes:` or `Failed to load user dictionary from bytes:`.

## Building Dictionaries

### System Dictionary

Build a system dictionary from source files:

```javascript
const { buildDictionary, Metadata } = require("lindera");

const metadata = new Metadata({ name: "custom", encoding: "UTF-8" });
buildDictionary("/path/to/input_dir", "/path/to/output_dir", metadata);
```

The input directory should contain the dictionary source files (CSV lexicon, matrix.def, etc.).

To build a dictionary with the settings its `metadata.json` ships, load the file with `Metadata.fromJsonFile()` and pass the result. The file's `space_penalty` rules are kept, so a ko-dic built this way applies the left-space penalty by default (see [`setSpacePenalty`](tokenizer_api.md#setspacepenaltyvalue)). A `Metadata` created with `new Metadata(...)` carries no rules.

```javascript
const metadata = Metadata.fromJsonFile("/path/to/lindera-ko-dic/metadata.json");
buildDictionary("/path/to/mecab-ko-dic", "/path/to/output_dir", metadata);
```

`Metadata.fromJsonFile()` also keeps `connection_id_mapping`, which the `metadata.json` of ko-dic, UniDic, UniDic CWJ and UniDic CSJ enables. The build then relabels the context IDs of the connection matrix by access frequency, as `lindera dictionary build` does, to improve the cache locality of connection-cost lookups; the results of tokenization do not change. Pass a context-ID frequency histogram as the fourth argument, `contextIdFreq`, such as the `context_id_freq.txt` of the dictionary crate, to rank the IDs by their frequency in a corpus, as `lindera dictionary build --context-id-freq` does. Without one, the IDs are ranked by the count of dictionary entries, a much weaker proxy. A dictionary without `connection_id_mapping` does not read the histogram.

```javascript
buildDictionary(
  "/path/to/mecab-ko-dic",
  "/path/to/output_dir",
  metadata,
  "/path/to/lindera-ko-dic/context_id_freq.txt",
);
```

### User Dictionary

Build a user dictionary from a CSV file for the system dictionary it is used
with:

```javascript
const { buildUserDictionaryFor, loadDictionary, loadUserDictionaryFor } = require("lindera");

const dictionary = loadDictionary("/path/to/lindera-ipadic");
buildUserDictionaryFor("user_words.csv", "/path/to/user_dictionary.bin", dictionary);
const userDict = loadUserDictionaryFor("/path/to/user_dictionary.bin", dictionary);
```

The CSV is built with the system dictionary's metadata and checked against
its connection matrix: a row whose context ID lies outside the matrix throws
an error that names its CSV line and surface, and no file is written (see
[Context IDs](../concepts/user_dictionary.md#context-ids)). The second
argument is the path of the file to write. End it with `.bin`, since the
loaders choose how to load a user dictionary by its extension.

`buildUserDictionary(kind, inputFile, outputDir, metadata)` builds a user
dictionary with metadata only. Despite its name, `outputDir` is the path of
the file to write too, not a directory. The rows are checked when the user
dictionary is combined with the system dictionary, and the error names the
entry by its word id:

```javascript
const { buildUserDictionary, Metadata } = require("lindera");

const metadata = new Metadata();
buildUserDictionary("ipadic", "user_words.csv", "/path/to/user_dictionary.bin", metadata);
```

The `metadata` parameter is optional. When omitted, default metadata values are used:

```javascript
buildUserDictionary("ipadic", "user_words.csv", "/path/to/user_dictionary.bin");
```

> [!NOTE]
> The first argument (`kind`) is currently unused -- it is reserved for future use and has no
> effect on the build. Any string value can be passed for it today. To build for a system
> dictionary, use `buildUserDictionaryFor`.

## Metadata

The `Metadata` class configures dictionary parameters.

### Creating Metadata

```javascript
const { Metadata } = require("lindera");

// Default metadata
const metadata = new Metadata();

// Custom metadata
const metadata = new Metadata({
  name: "my_dictionary",
  encoding: "UTF-8",
  defaultWordCost: -10000,
});
```

`Metadata.createDefault()` is the same as `new Metadata()`.

### Loading from JSON

```javascript
const metadata = Metadata.fromJsonFile("metadata.json");
```

### Properties

| Property | Type | Default | Description |
| --- | --- | --- | --- |
| `name` | `string` | `"default"` | Dictionary name |
| `encoding` | `string` | `"UTF-8"` | Character encoding |
| `defaultWordCost` | `number` | `-10000` | The cost of a simple entry of a user dictionary, which gives none. An integer from -32768 to 32767 |
| `defaultLeftContextId` | `number` | `1288` | Default left context ID, an integer from 0 to 65535 |
| `defaultRightContextId` | `number` | `1288` | Default right context ID, an integer from 0 to 65535 |
| `defaultFieldValue` | `string` | `"*"` | Default value for missing fields |
| `flexibleCsv` | `boolean` | `false` | Allow flexible CSV parsing |
| `skipInvalidCostOrId` | `boolean` | `false` | Skip entries with invalid cost or ID |

> [!NOTE]
> Schema information (dictionary/user-dictionary field layout) is not exposed on this binding's
> `Metadata` object -- there are no `dictionarySchema` / `userDictionarySchema` properties. Use the
> standalone [`Schema`](#schema) class instead.

All properties support both getting and setting:

```javascript
const metadata = new Metadata();
metadata.name = "custom_dict";
metadata.encoding = "EUC-JP";
console.log(metadata.name); // "custom_dict"
```

### `toObject()`

Returns a plain object representation of the metadata, with every value as a string:

```javascript
const metadata = new Metadata({ name: "test" });
console.log(metadata.toObject());
```

When the metadata carries left-space penalty rules (for example, when it was loaded from ko-dic's `metadata.json`), the object also has a `spacePenalty` entry holding the rules as a JSON string. Otherwise the key is absent.

```javascript
const koDic = Metadata.fromJsonFile("/path/to/lindera-ko-dic/metadata.json");
const { rules } = JSON.parse(koDic.toObject().spacePenalty);
console.log(rules[1].pos); // ["JC", "JKB", "JKC", "JKG", "JKO", "JKQ", "JKS", "JKV", "JX"]
```

## Schema

The `Schema` class defines the field structure of dictionary entries.

### Creating a Schema

```javascript
const { Schema } = require("lindera");

// Default IPADIC-compatible schema
const schema = Schema.createDefault();

// Custom schema
const custom = new Schema(["surface", "left_id", "right_id", "cost", "pos", "reading"]);
```

### Schema Methods and Properties

| Member | Returns | Description |
| --- | --- | --- |
| `getFieldIndex(name)` | `number \| null` | Get field index by name |
| `fieldCount()` | `number` | Total number of fields |
| `getFieldName(index)` | `string \| null` | Get field name by index |
| `getCustomFields()` | `string[]` | Fields from index 4 onward (morphological features) |
| `getAllFields()` | `string[]` | All field names |
| `fields` (property) | `string[]` | Same as `getAllFields()` |
| `getFieldByName(name)` | `FieldDefinition \| null` | Get full field definition |
| `validateRecord(record)` | `void` | Validate a CSV record against the schema |

```javascript
const schema = Schema.createDefault();

console.log(schema.fieldCount());           // 13 (IPADIC format)
console.log(schema.getFieldIndex("major_pos"));  // 4
console.log(schema.getAllFields());         // ["surface", "left_context_id", ...]
console.log(schema.getCustomFields());      // Fields from index 4 onward
```

### FieldDefinition

| Property | Type | Description |
| --- | --- | --- |
| `index` | `number` | Field position index |
| `name` | `string` | Field name |
| `fieldType` | `FieldType` | Field type enum |
| `description` | `string \| undefined` | Optional description |

### FieldType

Each value is a string, such as `"Surface"` for `FieldType.Surface`.

> [!NOTE]
> The names `FieldType` and `FieldDefinition` need a release after 7.5.0. Up to 7.5.0, they are `JsFieldType` and `JsFieldDefinition`. The old names are deprecated and will be removed in v8.0.0.

| Value | Description |
| --- | --- |
| `FieldType.Surface` | Word surface text |
| `FieldType.LeftContextId` | Left context ID |
| `FieldType.RightContextId` | Right context ID |
| `FieldType.Cost` | Word cost |
| `FieldType.Custom` | Morphological feature field |

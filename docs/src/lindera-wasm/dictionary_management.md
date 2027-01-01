# Dictionary Management

## Loading Dictionaries from OPFS

The recommended way to use dictionaries in WASM is to download them from [GitHub Releases](https://github.com/lindera/lindera/releases) and load them via OPFS. This avoids embedding large dictionaries in the WASM binary.

### Loading from Bytes

`loadDictionaryFromBytes(files)` loads a dictionary from the contents of its files, which a program reads from OPFS or another storage of the browser, or downloads with `fetch`.

This form needs a release after 7.5.0. With 7.5.0, [give each file as an argument](#an-argument-for-each-file).

#### `loadDictionaryFromBytes(files)`

- **Parameters**: `files` (`Record<string, Uint8Array | ArrayBuffer>`) -- An object with the content of each file by its name in the directory of a built dictionary. The [nine files](./opfs.md#required-dictionary-files) are required. Others, such as `NOTICE.txt`, are ignored. A `Map` is not taken; `Object.fromEntries(map)` makes the object.
- **Returns**: `Dictionary`

```javascript
import { loadDictionaryFromBytes, Mode, TokenizerBuilder } from 'lindera-wasm';
import { loadDictionaryFiles } from 'lindera-wasm/opfs';

// Load dictionary files from OPFS
const files = await loadDictionaryFiles("ipadic");

// Create a Dictionary from bytes
const dictionary = loadDictionaryFromBytes(files);

// Use with TokenizerBuilder
const builder = new TokenizerBuilder();
builder.setDictionaryInstance(dictionary);
builder.setMode(Mode.normal());
const tokenizer = builder.build();
```

The files can also come from a server, with no OPFS:

```javascript
const names = [
    "metadata.json", "dict.trie", "dict.valsidx", "dict.vals", "dict.wordsidx",
    "dict.words", "matrix.mtx", "char_def.bin", "unk.bin",
];
const files = {};
for (const name of names) {
    const response = await fetch(`/dictionaries/ipadic/${name}`);
    if (!response.ok) {
        throw new Error(`${name}: HTTP ${response.status}`);
    }
    files[name] = await response.arrayBuffer();
}
const dictionary = loadDictionaryFromBytes(files);
```

The contents are copied into the memory of WebAssembly, so the program can drop them once the function returns.

#### An Argument for Each File

Up to 7.5.0, `loadDictionaryFromBytes` takes the contents of the nine files as nine arguments, each a `Uint8Array`:

```javascript
const dictionary = loadDictionaryFromBytes(
    files.metadata,     // metadata.json
    files.dictTrie,     // dict.trie
    files.dictValsIdx,  // dict.valsidx
    files.dictVals,     // dict.vals
    files.dictWordsIdx, // dict.wordsidx
    files.dictWords,    // dict.words
    files.matrixMtx,    // matrix.mtx
    files.charDef,      // char_def.bin
    files.unk,          // unk.bin
);
```

Later releases take this form too, with a warning on the console. It will be removed in v8.0.0.

See [OPFS Dictionary Storage](./opfs.md) for the full OPFS workflow including downloading and caching.

## Embedded Dictionaries (Advanced)

If you built with an `embed-*` feature flag, you can load embedded dictionaries via the `embedded://` URI scheme. This increases the WASM binary size significantly.

> [!NOTE]
> `@your-scope/lindera-wasm-ipadic` in the examples below is a package of one's own: a local build with the `embed-ipadic` feature, named as [NPM Package Naming Convention](./installation.md#npm-package-naming-convention) says. Only `lindera-wasm` is published by this project, with no dictionary; the unscoped names such as `lindera-wasm-ipadic` on npm are old 2.x builds, not this package.

### Loading an Embedded Dictionary

```javascript
import { loadDictionary } from '@your-scope/lindera-wasm-ipadic';

const dictionary = loadDictionary("embedded://ipadic");
```

Available embedded dictionary URIs (depending on which features were enabled at build time):

| URI | Feature Flag |
| --- | --- |
| `embedded://ipadic` | `embed-ipadic` |
| `embedded://unidic` | `embed-unidic` |
| `embedded://sudachidict` | `embed-sudachidict` |
| `embedded://jumandic` | `embed-jumandic` |
| `embedded://ko-dic` | `embed-ko-dic` |
| `embedded://cc-cedict` | `embed-cc-cedict` |
| `embedded://jieba` | `embed-jieba` |

### Using with TokenizerBuilder

```javascript
const builder = new TokenizerBuilder();
builder.setDictionary("embedded://ipadic");
builder.setMode(Mode.normal());
const tokenizer = builder.build();
```

### Using with Tokenizer Constructor

```javascript
import { loadDictionary, Mode, Tokenizer } from '@your-scope/lindera-wasm-ipadic';

const dictionary = loadDictionary("embedded://ipadic");
const tokenizer = new Tokenizer(dictionary, Mode.normal());
```

## Dictionary Class

The `Dictionary` class represents a loaded morphological analysis dictionary.

### Properties

| Property | Type | Description |
| --- | --- | --- |
| `name` | `string` | Dictionary name (e.g., `"ipadic"`) |
| `encoding` | `string` | Character encoding of the dictionary |
| `metadata` | `Metadata` | Full metadata object |

```javascript
console.log(dictionary.name);     // "ipadic"
console.log(dictionary.encoding); // "UTF-8"
```

## User Dictionaries

User dictionaries allow you to add custom words that are not in the system dictionary.

There is no filesystem on WebAssembly, so user dictionaries are loaded from
**bytes** obtained in JavaScript — from `fetch`, an `<input type="file">`
element, or OPFS.

### Loading a User Dictionary from CSV Bytes

Pass the system dictionary the user dictionary will be used with, so the CSV
is interpreted with its schema and checked against its connection matrix. The
CSV content must be UTF-8.

```javascript
import { loadUserDictionaryFromBytesFor } from 'lindera-wasm';

const response = await fetch('/dictionaries/user_dict.csv');
const csvBytes = new Uint8Array(await response.arrayBuffer());
const userDict = loadUserDictionaryFromBytesFor(csvBytes, dictionary);
```

After 7.5.0, the functions that load a user dictionary take an `ArrayBuffer`
too, so what `response.arrayBuffer()` gives can be passed as it is. 7.5.0 reads
an `ArrayBuffer` as an empty file.

A row whose context ID lies outside the matrix fails with an error that names
its CSV line and surface (see
[Context IDs](../concepts/user_dictionary.md#context-ids)). The dictionary is
only borrowed, so it can still be passed to `Tokenizer` afterwards.

`loadUserDictionaryFromBytes(csv, metadata)` builds the CSV with metadata only
(e.g. `dictionary.metadata`). Its context IDs are checked when it is combined
with the system dictionary, and the error names the entry by its word id.

Bytes from OPFS work the same way:

```javascript
const root = await navigator.storage.getDirectory();
const handle = await root.getFileHandle('user_dict.csv');
const csvBytes = new Uint8Array(await (await handle.getFile()).arrayBuffer());
const userDict = loadUserDictionaryFromBytesFor(csvBytes, dictionary);
```

### Loading a Prebuilt User Dictionary (`.bin`)

A user dictionary compiled with `lindera dictionary build --user` loads directly:

```javascript
import { loadUserDictionaryBinFromBytes } from 'lindera-wasm';

const response = await fetch('/dictionaries/user_dict.bin');
const binBytes = new Uint8Array(await response.arrayBuffer());
const userDict = loadUserDictionaryBinFromBytes(binBytes);
```

### Using a User Dictionary with Tokenizer

```javascript
import { loadDictionaryFromBytes, loadUserDictionaryFromBytesFor, Mode, Tokenizer } from 'lindera-wasm';
import { loadDictionaryFiles } from 'lindera-wasm/opfs';

const files = await loadDictionaryFiles("ipadic");
const dictionary = loadDictionaryFromBytes(files);
const response = await fetch('/dictionaries/user_dict.csv');
const csvBytes = new Uint8Array(await response.arrayBuffer());
const userDict = loadUserDictionaryFromBytesFor(csvBytes, dictionary);
const tokenizer = new Tokenizer(dictionary, Mode.normal(), userDict);
```

The dictionary and the user dictionary stay usable after they are passed to
the `Tokenizer` constructor, `setDictionaryInstance()` or
`setUserDictionaryInstance()`, so one loaded dictionary can serve several
tokenizers and builders.

### User Dictionary CSV Format

The user dictionary CSV follows the same format as the Lindera user dictionary.
For IPADIC the simple format is:

```csv
東京スカイツリー,カスタム名詞,トウキョウスカイツリー
東武スカイツリーライン,カスタム名詞,トウブスカイツリーライン
```

Each line contains: `surface,part_of_speech,reading`. Rows in the full
dictionary format (13+ fields for IPADIC) are also accepted. The content must
be UTF-8.

## Building Dictionaries

Dictionaries cannot be built in WebAssembly: building reads a source directory
and writes an output directory, and there is no filesystem on
`wasm32-unknown-unknown`. Build dictionaries with the `lindera` CLI (or a
native binding) and load the result here as bytes — see
[OPFS Dictionary Management](opfs.md) for downloading prebuilt dictionaries.

A dictionary built from a `metadata.json` that ships `space_penalty` rules
keeps them, and `loadDictionaryFromBytes()` loads them with the rest of the
metadata. ko-dic's `metadata.json` ships mecab-ko-dic's rules, so a tokenizer
built on a ko-dic applies the left-space penalty by default; see
[`setSpacePenalty()`](./tokenizer_api.md#setspacepenaltyvalue) for turning it
off.

## Metadata

The `Metadata` class configures dictionary parameters.

### Constructor

```javascript
const metadata = new Metadata(name?, encoding?);
```

- **Parameters**:
  - `name` (string, optional) -- Dictionary name (default: `"default"`)
  - `encoding` (string, optional) -- Character encoding (default: `"UTF-8"`)

### Static Methods

#### `Metadata.createDefault()`

Creates a `Metadata` instance with default values.

```javascript
const metadata = Metadata.createDefault();
```

### Metadata Properties

| Property | Type | Default | Description |
| --- | --- | --- | --- |
| `name` | `string` | `"default"` | Dictionary name |
| `encoding` | `string` | `"UTF-8"` | Character encoding |
| `dictionary_schema` | `Schema` | `Schema.create_default()` | Schema for the main dictionary |
| `user_dictionary_schema` | `Schema` | Minimal schema | Schema for user dictionaries |

All properties support both getting and setting:

```javascript
const metadata = Metadata.createDefault();
metadata.name = "custom_dict";
metadata.encoding = "EUC-JP";
console.log(metadata.name); // "custom_dict"
```

Setting `dictionary_schema` or `user_dictionary_schema` stores a copy of the
`Schema`, which stays usable, so one schema can be set on several `Metadata`.

> [!NOTE]
> Unlike the Python, Node.js, Ruby, and PHP bindings, the WASM `Metadata` class does not expose `default_word_cost`, `default_left_context_id`, `default_right_context_id`, `default_field_value`, `flexible_csv`, or `skip_invalid_cost_or_id` as gettable/settable properties (see `lindera-wasm/src/metadata.rs`). `new Metadata()` and `Metadata.createDefault()` give them the defaults that the bindings share (word cost `-10000`, context IDs `1288`, field value `"*"`, flags `false`), and `dictionary.metadata` keeps the values of its dictionary. They cannot be changed from JavaScript. The `space_penalty` rules are not exposed either. They take effect only through the dictionary they were loaded with (see [`setSpacePenalty()`](./tokenizer_api.md#setspacepenaltyvalue)); passing `dictionary.metadata` on, for example to `loadUserDictionaryFromBytes()`, does not apply them anywhere else.

You can also access the metadata from a loaded dictionary via `dictionary.metadata`.

### Schema

The `Schema` class defines the field structure of dictionary entries.

#### Schema Constructor

```javascript
const schema = new Schema(["surface", "left_id", "right_id", "cost", "pos", "reading"]);
```

#### Schema Static Methods

- `Schema.create_default()` -- Creates a built-in 13-field schema loosely modeled on IPADIC's layout: the four system fields (`surface`, `left_context_id`, `right_context_id`, `cost`) followed by nine generic feature fields (`major_pos`, `pos_detail_1`-`pos_detail_3`, `conjugation_type`, `conjugation_form`, `base_form`, `reading`, `pronunciation`). The four part-of-speech names differ from the real `lindera-ipadic` dictionary schema, which uses `part_of_speech` and `part_of_speech_subcategory_1`-`_3`; the remaining fields match it in name and order. To match an actual IPADIC dictionary's schema, use `dictionary.metadata.dictionary_schema` from a loaded dictionary instead

#### Schema Methods

| Method | Returns | Description |
| --- | --- | --- |
| `get_field_index(name)` | `number \| undefined` | Get field index by name |
| `field_count()` | `number` | Total number of fields |
| `get_field_name(index)` | `string \| undefined` | Get field name by index (`undefined` past the end; a negative or non-integer index throws) |
| `get_custom_fields()` | `string[]` | Fields from index 4 onward (morphological features) |
| `get_all_fields()` | `string[]` | All field names |
| `get_field_by_name(name)` | `FieldDefinition \| undefined` | Get full field definition |

#### FieldDefinition

| Property | Type | Description |
| --- | --- | --- |
| `index` | `number` | Field position index |
| `name` | `string` | Field name |
| `field_type` | `FieldType` | Field type enum |
| `description` | `string \| undefined` | Optional description |

#### FieldType

| Value | Description |
| --- | --- |
| `FieldType.Surface` | Word surface text |
| `FieldType.LeftContextId` | Left context ID |
| `FieldType.RightContextId` | Right context ID |
| `FieldType.Cost` | Word cost |
| `FieldType.Custom` | Morphological feature field |

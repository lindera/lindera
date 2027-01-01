# Dictionary Management

Lindera Python provides functions for loading, building, and managing dictionaries used in morphological analysis.

## Loading Dictionaries

### System Dictionaries

Use `load_dictionary(uri)` to load a system dictionary. Download a pre-built dictionary from [GitHub Releases](https://github.com/lindera/lindera/releases) and specify the path to the extracted directory:

```python
from lindera import load_dictionary

dictionary = load_dictionary("/path/to/lindera-ipadic")
```

**Embedded dictionaries (advanced)** -- if you built with an `embed-*` feature flag, you can load an embedded dictionary:

```python
dictionary = load_dictionary("embedded://ipadic")
```

A loaded `Dictionary` also exposes its own metadata:

```python
print(dictionary.metadata_name())      # e.g. "ipadic"
print(dictionary.metadata_encoding())  # e.g. "UTF-8"
metadata = dictionary.metadata()       # the full Metadata object
```

A user dictionary must share the metadata (schema, encoding, etc.) of the
system dictionary it augments. `load_user_dictionary_for` takes the system
dictionary and uses its metadata, as in
[`lindera-python/examples/tokenize_with_userdict.py`](https://github.com/lindera/lindera/blob/main/lindera-python/examples/tokenize_with_userdict.py)
(see [User Dictionaries](#user-dictionaries)).

### User Dictionaries

User dictionaries add custom vocabulary on top of a system dictionary. Load
one for the system dictionary it is used with:

```python
from lindera import load_dictionary, load_user_dictionary_for

dictionary = load_dictionary("/path/to/lindera-ipadic")
user_dict = load_user_dictionary_for("/path/to/user_dictionary.csv", dictionary)
```

A `.csv` is built with the system dictionary's metadata and checked against
its connection matrix as it is built: a row whose context ID lies outside the
matrix raises a `ValueError` that names its CSV line and surface (see
[Context IDs](../concepts/user_dictionary.md#context-ids)). A `.bin` is loaded
as it was built.

`load_user_dictionary(uri, metadata)` loads a user dictionary with metadata
only. A `.csv` loaded this way is checked when it is combined with the system
dictionary, and the error names the entry by its word id:

```python
from lindera import load_user_dictionary, Metadata

metadata = Metadata()
user_dict = load_user_dictionary("/path/to/user_dictionary.csv", metadata)
```

Pass the user dictionary when building a tokenizer:

```python
from lindera import Mode, Tokenizer, load_dictionary, load_user_dictionary_for

dictionary = load_dictionary("/path/to/lindera-ipadic")
user_dict = load_user_dictionary_for("/path/to/user_dictionary.csv", dictionary)

tokenizer = Tokenizer(dictionary, mode=Mode.normal(), user_dictionary=user_dict)
```

Or via the builder:

```python
from lindera import TokenizerBuilder

tokenizer = (
    TokenizerBuilder()
    .set_dictionary("/path/to/lindera-ipadic")
    .set_user_dictionary("/path/to/user_dictionary.csv")
    .build()
)
```

## Building Dictionaries

### System Dictionary

Build a system dictionary from source files:

```python
from lindera import build_dictionary, Metadata

metadata = Metadata(name="custom", encoding="UTF-8")
build_dictionary("/path/to/input_dir", "/path/to/output_dir", metadata)
```

The input directory should contain the dictionary source files (CSV lexicon, matrix.def, etc.).

Metadata loaded with `Metadata.from_json_file` keeps the `space_penalty` rules of the `metadata.json`, and the built dictionary ships them. For ko-dic this means the left-space penalty stays on by default in the dictionary you build; turn it off per tokenizer with `TokenizerBuilder.set_space_penalty(False)` (see [Tokenizer API](./tokenizer_api.md#set_space_penaltyvalue)). A `Metadata` created with the constructor carries no rules.

Metadata loaded with `Metadata.from_json_file` also keeps `connection_id_mapping`, which the `metadata.json` of ko-dic, UniDic, UniDic CWJ and UniDic CSJ enables. The build then relabels the context IDs of the connection matrix by access frequency, as `lindera dictionary build` does, to improve the cache locality of connection-cost lookups; the results of tokenization do not change. Pass a context-ID frequency histogram as `context_id_freq`, such as the `context_id_freq.txt` of the dictionary crate, to rank the IDs by their frequency in a corpus, as `lindera dictionary build --context-id-freq` does. Without one, the IDs are ranked by the count of dictionary entries, a much weaker proxy. A dictionary without `connection_id_mapping` does not read the histogram.

```python
metadata = Metadata.from_json_file("/path/to/lindera-ko-dic/metadata.json")
build_dictionary(
    "/path/to/mecab-ko-dic",
    "/path/to/output_dir",
    metadata,
    context_id_freq="/path/to/lindera-ko-dic/context_id_freq.txt",
)
```

### User Dictionary

Build a user dictionary from a CSV file for the system dictionary it is used
with:

```python
from lindera import build_user_dictionary_for, load_dictionary, load_user_dictionary_for

dictionary = load_dictionary("/path/to/lindera-ipadic")
build_user_dictionary_for("user_words.csv", "/path/to/user_dictionary.bin", dictionary)
user_dict = load_user_dictionary_for("/path/to/user_dictionary.bin", dictionary)
```

The CSV is built with the system dictionary's metadata and checked against
its connection matrix: a row whose context ID lies outside the matrix raises
a `ValueError` that names its CSV line and surface, and no file is written
(see [Context IDs](../concepts/user_dictionary.md#context-ids)). The second
argument is the path of the file to write. End it with `.bin`, since the
loaders choose how to load a user dictionary by its extension.

`build_user_dictionary(kind, input_file, output_dir, metadata)` builds a user
dictionary with metadata only. Despite its name, `output_dir` is the path of
the file to write too, not a directory. The rows are checked when the user
dictionary is combined with the system dictionary, and the error names the
entry by its word id:

```python
from lindera import build_user_dictionary, Metadata

metadata = Metadata()
build_user_dictionary("ipadic", "user_words.csv", "/path/to/user_dictionary.bin", metadata)
```

The `metadata` parameter is optional. When omitted, default metadata values are used:

```python
build_user_dictionary("ipadic", "user_words.csv", "/path/to/user_dictionary.bin")
```

**Note:** the first argument (`"ipadic"` above) is currently unused and reserved
for future use -- it does not select or configure the build in any way. The
build behavior is controlled entirely by `metadata` (in particular
`metadata.user_dictionary_schema`). Any string may be passed today. To build
for a system dictionary, use `build_user_dictionary_for`.

## Dictionaries in Memory

The functions of this section need a release after 7.5.0.

| Function | What it does |
| --- | --- |
| `load_dictionary_from_bytes(files)` | Loads a dictionary from the contents of its files |
| `load_user_dictionary_from_bytes_for(csv, dictionary)` | Loads a user dictionary for a dictionary from the content of a CSV file |
| `load_user_dictionary_from_bytes(csv, metadata)` | The same, with metadata only |
| `load_user_dictionary_bin_from_bytes(bin)` | Loads a user dictionary from the content of a `.bin` file |

A program can have the files of a dictionary but no directory with them: in the data of its package, in an archive, in an object storage, or in a database. `load_dictionary_from_bytes` takes the content of each file by its name in the directory of a built dictionary: `metadata.json`, `char_def.bin`, `matrix.mtx`, `dict.trie`, `dict.valsidx`, `dict.vals`, `dict.wordsidx`, `dict.words` and `unk.bin`. Other files, such as `NOTICE.txt`, are ignored, so all the files of the directory can be given.

`files` is a `dict` or another mapping. A content is a `bytes` or another bytes-like object, such as a `bytearray` or a `memoryview`.

The program below is `lindera-python/examples/embed/__main__.py`. It reads the files from its own package, loads the dictionary, and tokenizes a text:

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

Put the package in a directory, and the directory of a dictionary in the package. Then run the package. From the root of the repository:

```bash
mkdir -p /path/to/app
cp -r lindera-python/examples/embed /path/to/app/
cp -r /path/to/lindera-ipadic /path/to/app/embed/
PYTHONPATH=/path/to/app python -m embed
```

Expected output:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

The package also runs from a zip archive, in which the files have no path. The module `zipapp` of Python makes one:

```bash
python -m zipapp /path/to/app -m embed.__main__:main -o embed.pyz
python embed.pyz
```

The archive has the dictionary, so it needs no other file for it when it runs. Lindera itself has to be installed: Python does not import an extension module from an archive.

The library copies the contents, so the program can change them, or let go of them, as soon as the function returns.

Where there is a directory, prefer `load_dictionary`. It maps the large files into memory, so that only the parts that are used are read. A dictionary loaded from bytes stays in memory as a whole: 47.5 MB for the IPADIC dictionary of v7.5.0. During the call the contents the program gives are in memory as well. Measured on Linux (x86_64) with Python 3.14 and that dictionary, the program above takes about 116 MB at its peak, and that of the [Quick Start](./quickstart.md), which loads the dictionary from its directory, about 18 MB.

A user dictionary is one file, and has a function for each form of it:

| Function | Loads | The context IDs of a row |
| --- | --- | --- |
| `load_user_dictionary_from_bytes_for` | The content of a CSV file, built with the metadata of `dictionary` | Checked against the connection matrix of the dictionary. The message of the exception names the line and the surface |
| `load_user_dictionary_from_bytes` | The content of a CSV file, built with `metadata` | Not checked here, but when a tokenizer is made with the user dictionary |
| `load_user_dictionary_bin_from_bytes` | The content of a `.bin` file that `build_user_dictionary_for` or `build_user_dictionary` wrote | Not checked here, but when a tokenizer is made with the user dictionary |

```python
from lindera import load_dictionary, load_user_dictionary_from_bytes_for

dictionary = load_dictionary("/path/to/lindera-ipadic")
csv = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n".encode()
user_dict = load_user_dictionary_from_bytes_for(csv, dictionary)
```

| Exception | When |
| --- | --- |
| `ValueError` | A file of the dictionary is missing or cut, which the message names. The [format version](../lindera-dictionary/architecture.md#dictionary-format-version) of the dictionary is not the one the library reads. A content cannot be read, such as a CSV that is not one of a user dictionary |
| `UnicodeEncodeError`, which is a `ValueError` | The name of a file has a lone surrogate, and so cannot be UTF-8 |
| `TypeError` | `files` is not a mapping, the name of a file is not a `str`, or a content is not a bytes-like object. For the content of a file, the message has the name of the file |

The messages of the library start with `Failed to load dictionary from bytes:` or `Failed to load user dictionary from bytes:`.

## Metadata

The `Metadata` class configures dictionary parameters.

### Creating Metadata

```python
from lindera import Metadata

# Default metadata
metadata = Metadata()

# Custom metadata
metadata = Metadata(
    name="my_dictionary",
    encoding="UTF-8",
    default_word_cost=-10000,
)
```

`Metadata.create_default()` is the same as `Metadata()`.

### Loading from JSON

```python
metadata = Metadata.from_json_file("metadata.json")
```

### Properties

| Property | Type | Default | Description |
| --- | --- | --- | --- |
| `name` | `str` | `"default"` | Dictionary name |
| `encoding` | `str` | `"UTF-8"` | Character encoding |
| `default_word_cost` | `int` | `-10000` | The cost of a simple entry of a user dictionary, which gives none |
| `default_left_context_id` | `int` | `1288` | Default left context ID |
| `default_right_context_id` | `int` | `1288` | Default right context ID |
| `default_field_value` | `str` | `"*"` | Default value for missing fields |
| `flexible_csv` | `bool` | `False` | Allow flexible CSV parsing |
| `skip_invalid_cost_or_id` | `bool` | `False` | Skip entries with invalid cost or ID |
| `dictionary_schema` | `Schema` | `Schema.create_default()` | Schema for the main dictionary |
| `user_dictionary_schema` | `Schema` | Minimal schema | Schema for user dictionaries |

All properties support both getting and setting:

```python
metadata = Metadata()
metadata.name = "custom_dict"
metadata.encoding = "EUC-JP"
print(metadata.name)  # "custom_dict"
```

### `to_dict()`

Returns the metadata as a `dict` of strings: the properties above, with `dictionary_schema_fields` and `user_dictionary_schema_fields` (comma-separated field names) in place of the two schemas.

```python
metadata = Metadata(name="test")
print(metadata.to_dict())
```

When the metadata carries left-space penalty rules, as ko-dic's does, the `dict` also has a `space_penalty` entry holding them as a JSON string; the key is absent otherwise:

```python
metadata = Metadata.from_json_file("/path/to/ko-dic/metadata.json")
metadata.to_dict()["space_penalty"]
# '{"rules":[{"pos":["EC","EF",...],"cost":3000},{"pos":["JC","JKB",...],"cost":6000}]}'
```

## Schema

`Schema`, `FieldDefinition`, and `FieldType` describe the field layout of a
dictionary entry. A schema is used by `Metadata.dictionary_schema` and
`Metadata.user_dictionary_schema` (see the table above).

### FieldType

`FieldType` enumerates the category of a single field:

- `FieldType.Surface` -- surface form (word text)
- `FieldType.LeftContextId` -- left context ID
- `FieldType.RightContextId` -- right context ID
- `FieldType.Cost` -- word cost
- `FieldType.Custom` -- any other, dictionary-specific field

### FieldDefinition

`FieldDefinition` describes a single field within a schema.

#### `FieldDefinition(index, name, field_type, description=None)`

```python
from lindera import FieldDefinition, FieldType

field = FieldDefinition(0, "surface", FieldType.Surface, "Surface form")
```

Leaving `description` out needs a release after 7.5.0. With 7.5.0, pass `None` for a field without one.

**Properties** (read-only):

| Property | Type | Description |
| --- | --- | --- |
| `index` | `int` | Zero-based position of the field within the schema |
| `name` | `str` | Field name |
| `field_type` | `FieldType` | Field type |
| `description` | `str` or `None` | Optional human-readable description |

### Creating a Schema

`Schema` holds an ordered list of field names and provides lookups between
field name and index.

#### `Schema(fields)`

Creates a schema from a list of field names.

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

A static method that returns the built-in default schema: 13 fields matching
the IPADIC-style layout (`surface`, `left_context_id`, `right_context_id`,
`cost`, `major_pos`, `pos_detail_1`, `pos_detail_2`, `pos_detail_3`,
`conjugation_type`, `conjugation_form`, `base_form`, `reading`,
`pronunciation`).

```python
schema = Schema.create_default()
```

### Schema Methods and Properties

| Member | Returns | Description |
| --- | --- | --- |
| `fields` (property) | `list[str]` | All field names, in order |
| `get_all_fields()` | `list[str]` | Same as `fields` |
| `field_count()` | `int` | Total number of fields |
| `get_field_index(name)` | `int` or `None` | Index of the field named `name` |
| `get_field_name(index)` | `str` or `None` | Field name at `index` |
| `get_custom_fields()` | `list[str]` | Field names after the four fixed fields (`surface`, `left_context_id`, `right_context_id`, `cost`) |
| `get_field_by_name(name)` | `FieldDefinition` or `None` | Full field definition for `name` |
| `validate_record(record)` | `None` | Raises `ValueError` if `record` does not match the schema |
| `__len__()` | `int` | Same as `field_count()` |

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

# Dictionary Management

Lindera Ruby provides functions for loading, building, and managing dictionaries used in morphological analysis.

## Loading Dictionaries

### System Dictionaries

Use `Lindera.load_dictionary(uri)` to load a system dictionary. Download a pre-built dictionary from [GitHub Releases](https://github.com/lindera/lindera/releases) and specify the path to the extracted directory:

```ruby
require 'lindera'

dictionary = Lindera.load_dictionary('/path/to/lindera-ipadic')
```

**Embedded dictionaries (advanced)** -- if you built with an `embed-*` feature flag, you can load an embedded dictionary:

```ruby
dictionary = Lindera.load_dictionary('embedded://ipadic')
```

### User Dictionaries

User dictionaries add custom vocabulary on top of a system dictionary. Load
one for the system dictionary it is used with:

```ruby
require 'lindera'

dictionary = Lindera.load_dictionary('/path/to/lindera-ipadic')
user_dict = Lindera.load_user_dictionary_for('/path/to/user_dictionary.csv', dictionary)
```

A `.csv` is built with the system dictionary's metadata and checked against
its connection matrix as it is built: a row whose context ID lies outside the
matrix raises a `RuntimeError` that names its CSV line and surface (see
[Context IDs](../concepts/user_dictionary.md#context-ids)). A `.bin` is loaded
as it was built.

`Lindera.load_user_dictionary(uri, metadata)` loads a user dictionary with
metadata only. A `.csv` loaded this way is checked when it is combined with
the system dictionary, and the error names the entry by its word id:

```ruby
require 'lindera'

dictionary = Lindera.load_dictionary('/path/to/lindera-ipadic')
metadata = dictionary.metadata
user_dict = Lindera.load_user_dictionary('/path/to/user_dictionary.csv', metadata)
```

Pass the user dictionary when building a tokenizer:

```ruby
require 'lindera'

dictionary = Lindera.load_dictionary('/path/to/lindera-ipadic')
user_dict = Lindera.load_user_dictionary_for('/path/to/user_dictionary.csv', dictionary)

tokenizer = Lindera::Tokenizer.new(dictionary, Lindera::Mode.normal, user_dict)
```

Or via the builder:

```ruby
require 'lindera'

builder = Lindera::TokenizerBuilder.new
builder.set_dictionary('/path/to/lindera-ipadic')
builder.set_user_dictionary('/path/to/user_dictionary.csv')
tokenizer = builder.build
```

## Building Dictionaries

### System Dictionary

Build a system dictionary from source files:

```ruby
require 'lindera'

metadata = Lindera::Metadata.from_json_file('metadata.json')
Lindera.build_dictionary('/path/to/input_dir', '/path/to/output_dir', metadata)
```

The input directory should contain the dictionary source files (CSV lexicon, matrix.def, etc.).

Metadata loaded with `Lindera::Metadata.from_json_file` keeps the `space_penalty` rules of the `metadata.json`, and the built dictionary ships them. For ko-dic this means the left-space penalty stays on by default in the dictionary you build; turn it off per tokenizer with `TokenizerBuilder#set_space_penalty(false)` (see [Tokenizer API](./tokenizer_api.md#set_space_penaltyvalue)).

Metadata loaded with `Lindera::Metadata.from_json_file` also keeps `connection_id_mapping`, which the `metadata.json` of ko-dic, UniDic, UniDic CWJ and UniDic CSJ enables. The build then relabels the context IDs of the connection matrix by access frequency, as `lindera dictionary build` does, to improve the cache locality of connection-cost lookups; the results of tokenization do not change. Pass a context-ID frequency histogram as the keyword argument `context_id_freq:`, such as the `context_id_freq.txt` of the dictionary crate, to rank the IDs by their frequency in a corpus, as `lindera dictionary build --context-id-freq` does. Without one, the IDs are ranked by the count of dictionary entries, a much weaker proxy. A dictionary without `connection_id_mapping` does not read the histogram.

```ruby
metadata = Lindera::Metadata.from_json_file('/path/to/lindera-ko-dic/metadata.json')
Lindera.build_dictionary('/path/to/mecab-ko-dic', '/path/to/output_dir', metadata,
                         context_id_freq: '/path/to/lindera-ko-dic/context_id_freq.txt')
```

### User Dictionary

Build a user dictionary from a CSV file for the system dictionary it is used
with:

```ruby
require 'lindera'

dictionary = Lindera.load_dictionary('/path/to/lindera-ipadic')
Lindera.build_user_dictionary_for('user_words.csv', '/path/to/user_dictionary.bin', dictionary)
user_dict = Lindera.load_user_dictionary_for('/path/to/user_dictionary.bin', dictionary)
```

The CSV is built with the system dictionary's metadata and checked against
its connection matrix: a row whose context ID lies outside the matrix raises
a `RuntimeError` that names its CSV line and surface, and no file is written
(see [Context IDs](../concepts/user_dictionary.md#context-ids)). The second
argument is the path of the file to write. End it with `.bin`, since the
loaders choose how to load a user dictionary by its extension.

`Lindera.build_user_dictionary(kind, input_file, output_dir, metadata)` builds
a user dictionary with metadata only. Despite its name, `output_dir` is the
path of the file to write too, not a directory. The rows are checked when the
user dictionary is combined with the system dictionary, and the error names
the entry by its word id:

```ruby
require 'lindera'

metadata = Lindera::Metadata.from_json_file('metadata.json')
Lindera.build_user_dictionary('ipadic', 'user_words.csv', '/path/to/user_dictionary.bin', metadata)
```

The `metadata` parameter is optional. When omitted, default metadata values are used:

```ruby
Lindera.build_user_dictionary('ipadic', 'user_words.csv', '/path/to/user_dictionary.bin', nil)
```

> [!NOTE]
> The first argument (`kind`, `'ipadic'` above) is currently unused -- it is reserved for
> future use and has no effect on the build. Any string value can be passed for it today.
> To build for a system dictionary, use `Lindera.build_user_dictionary_for`.

## Dictionaries in Memory

The functions of this section need a release after 7.5.0.

| Function | What it does |
| --- | --- |
| `Lindera.load_dictionary_from_bytes(files)` | Loads a dictionary from the contents of its files |
| `Lindera.load_user_dictionary_from_bytes_for(csv, dictionary)` | Loads a user dictionary for a dictionary from the content of a CSV file |
| `Lindera.load_user_dictionary_from_bytes(csv, metadata)` | The same, with metadata only |
| `Lindera.load_user_dictionary_bin_from_bytes(bin)` | Loads a user dictionary from the content of a `.bin` file |

A program can have the files of a dictionary but no directory with them: in an archive, in an object storage, or in a database. `Lindera.load_dictionary_from_bytes` takes the content of each file by its name in the directory of a built dictionary: `metadata.json`, `char_def.bin`, `matrix.mtx`, `dict.trie`, `dict.valsidx`, `dict.vals`, `dict.wordsidx`, `dict.words` and `unk.bin`. Other files, such as `NOTICE.txt`, are ignored, so all the files of the directory can be given.

`files` is a Hash. A name is a String and not a Symbol, so write `{ 'dict.trie' => content }` rather than `{ 'dict.trie': content }`. A content is a String too, which is read as bytes whatever its encoding says. Read a file in binary mode, as `File.binread` does.

The program below reads the files of a release archive with the gem [rubyzip](https://github.com/rubyzip/rubyzip), loads the dictionary, and tokenizes a text:

```ruby
# Tokenizes a text with the dictionary in an archive, which it does not unpack.
#
#     ruby tokenize_from_zip.rb <archive> [<text>]
require 'lindera'
require 'zip'

archive = ARGV.fetch(0)
text = ARGV.fetch(1, '関西国際空港限定トートバッグ')

files = Zip::File.open(archive) do |zip|
  # The archive has the files in a directory, which is not part of their names.
  zip.select(&:file?).to_h { |entry| [File.basename(entry.name), entry.get_input_stream.read] }
end
dictionary = Lindera.load_dictionary_from_bytes(files)

# The dictionary is one like any other.
Lindera::Tokenizer.new(dictionary).tokenize(text).each do |token|
  puts "#{token.surface}\t#{token.details.join(',')}"
end
```

Save it as `tokenize_from_zip.rb`, and run it with an archive from [GitHub Releases](https://github.com/lindera/lindera/releases):

```bash
gem install rubyzip
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
ruby tokenize_from_zip.rb lindera-ipadic-<version>.zip
```

Expected output:

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
```

The library copies the contents, so the program can change them, or let go of them, as soon as the method returns.

Where there is a directory, prefer `Lindera.load_dictionary`. It maps the large files into memory, so that only the parts that are used are read. A dictionary loaded from bytes stays in memory as a whole: 47.5 MB for the IPADIC dictionary of v7.5.0. During the call the contents the program gives are in memory as well. Measured on Linux (x86_64) with Ruby 4.0 and that dictionary, the program above takes about 139 MB at its peak, and one that loads the dictionary from its directory about 24 MB.

Load a dictionary once and use it for all the tokenizers, which share its memory. Ruby does not know how much memory a dictionary takes. A program that loads one again and again can therefore keep those it no longer uses for a long time, until Ruby collects its garbage. `GC.start` makes it do so.

A user dictionary is one file, and has a method for each form of it:

| Method | Loads | The context IDs of a row |
| --- | --- | --- |
| `Lindera.load_user_dictionary_from_bytes_for` | The content of a CSV file, built with the metadata of `dictionary` | Checked against the connection matrix of the dictionary. The message of the exception names the line and the surface |
| `Lindera.load_user_dictionary_from_bytes` | The content of a CSV file, built with `metadata` | Not checked here, but when a tokenizer is made with the user dictionary |
| `Lindera.load_user_dictionary_bin_from_bytes` | The content of a `.bin` file that `Lindera.build_user_dictionary_for` or `Lindera.build_user_dictionary` wrote | Not checked here, but when a tokenizer is made with the user dictionary |

```ruby
require 'lindera'

dictionary = Lindera.load_dictionary('/path/to/lindera-ipadic')
csv = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n"
user_dict = Lindera.load_user_dictionary_from_bytes_for(csv, dictionary)
```

The CSV is in UTF-8. Convert a String in another encoding first, with `csv.encode('UTF-8')`.

| Exception | When |
| --- | --- |
| `RuntimeError` | A file of the dictionary is missing or cut, which the message names. The [format version](../lindera-dictionary/architecture.md#dictionary-format-version) of the dictionary is not the one the library reads. A content cannot be read, such as a CSV that is not one of a user dictionary |
| `TypeError` | `files` is not a Hash, or the name of a file or a content is not a String. For the content of a file, the message has the name of the file |

The messages of the library start with `Failed to load dictionary from bytes:` or `Failed to load user dictionary from bytes:`.

## Metadata

The `Lindera::Metadata` class configures dictionary parameters.

### Creating Metadata

```ruby
require 'lindera'

# Create default metadata with standard settings
metadata = Lindera::Metadata.create_default
```

`Lindera::Metadata.new` takes all eight properties as required positional
arguments (each may be `nil` to fall back to its default) -- use it only when
you need to override specific values:

```ruby
metadata = Lindera::Metadata.new(
  'my_dict', # name
  'UTF-8',   # encoding
  -10_000,   # default_word_cost
  1288,      # default_left_context_id
  1288,      # default_right_context_id
  '*',       # default_field_value
  false,     # flexible_csv
  false      # skip_invalid_cost_or_id
)
```

### Loading from JSON

```ruby
metadata = Lindera::Metadata.from_json_file('metadata.json')
```

### Getting Metadata from a Dictionary

A loaded dictionary's metadata can be retrieved directly:

```ruby
dictionary = Lindera.load_dictionary('/path/to/lindera-ipadic')
metadata = dictionary.metadata
```

### Properties

| Property | Type | Default | Description |
| --- | --- | --- | --- |
| `name` | `String` | `"default"` | Dictionary name |
| `encoding` | `String` | `"UTF-8"` | Character encoding |
| `default_word_cost` | `Integer` | `-10000` | The cost of a simple entry of a user dictionary, which gives none |
| `default_left_context_id` | `Integer` | `1288` | Default left context ID |
| `default_right_context_id` | `Integer` | `1288` | Default right context ID |
| `default_field_value` | `String` | `"*"` | Default value for missing fields |
| `flexible_csv` | `Boolean` | `false` | Allow flexible CSV parsing |
| `skip_invalid_cost_or_id` | `Boolean` | `false` | Skip entries with invalid cost or ID |

`to_h` (and its alias `to_hash`) returns these properties as a `Hash` of strings, together with `dictionary_schema_fields` and `user_dictionary_schema_fields` (comma-separated field names). When the metadata carries left-space penalty rules, as ko-dic's does, the hash also has a `space_penalty` entry holding them as a JSON string:

```ruby
metadata = Lindera::Metadata.from_json_file('/path/to/ko-dic/metadata.json')
metadata.to_h['space_penalty']
# '{"rules":[{"pos":["EC","EF",...],"cost":3000},{"pos":["JC","JKB",...],"cost":6000}]}'
```

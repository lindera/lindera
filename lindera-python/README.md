# lindera-python

Python binding for [Lindera](https://github.com/lindera/lindera), a Japanese morphological analysis engine.

## Overview

lindera-python provides a comprehensive Python interface to the Lindera morphological analysis engine, supporting Japanese, Korean, and Chinese text analysis. This implementation includes all major features:

- **Multi-language Support**: Japanese (IPADIC, IPADIC-NEologd, UniDic, JUMAN, SudachiDict), Korean (ko-dic), Chinese (CC-CEDICT, Jieba)
- **Character Filters**: Text preprocessing with mapping, regex, Unicode normalization, and Japanese iteration mark handling
- **Token Filters**: Post-processing filters including lowercase, length filtering, stop words, and Japanese-specific filters
- **Flexible Configuration**: Configurable tokenization modes and penalty settings
- **Metadata Support**: Complete dictionary schema and metadata management

## Features

### Core Components

- **TokenizerBuilder**: Fluent API for building customized tokenizers
- **Tokenizer**: High-performance text tokenization with integrated filtering
- **CharacterFilter**: Pre-processing filters for text normalization
- **TokenFilter**: Post-processing filters for token refinement
- **Metadata & Schema**: Dictionary structure and configuration management
- **Training & Export** (optional): Train custom morphological analysis models from corpus data

### Supported Dictionaries

- **Japanese**: IPADIC, IPADIC-NEologd, UniDic, UniDic CWJ, UniDic CSJ, SudachiDict, JUMAN
- **Korean**: ko-dic
- **Chinese**: CC-CEDICT, Jieba
- **Custom**: User dictionary support

Pre-built dictionaries are available from [GitHub Releases](https://github.com/lindera/lindera/releases).
Download a dictionary archive (e.g. `lindera-ipadic-*.zip`) and specify the extracted path when loading.

### Filter Types

**Character Filters:**

- Mapping filter (character replacement)
- Regex filter (pattern-based replacement)
- Unicode normalization (NFKC, etc.)
- Japanese iteration mark normalization

**Token Filters:**

- Text case transformation (lowercase, uppercase)
- Length filtering (min/max character length)
- Stop words filtering
- Japanese-specific filters (base form, reading form, etc.)
- Korean-specific filters

## Install project dependencies

- pyenv : <https://github.com/pyenv/pyenv?tab=readme-ov-file#installation>
- Rust : <https://www.rust-lang.org/tools/install>

## Install Python

```shell
# Install Python
% pyenv install 3.13.5
```

## Setup repository and activate virtual environment

```shell
# Clone lindera project repository
% git clone git@github.com:lindera/lindera.git
% cd lindera

# Create the Python virtual environment lindera-python/.venv with maturin and pytest
% make setup-venv

# Activate Python virtual environment
% source lindera-python/.venv/bin/activate
```

## Install lindera-python in the virtual environment

This command builds the library with development settings (debug build).

```shell
(.venv) % cd lindera-python
(.venv) % maturin develop
```

## Quick Start

### Basic Tokenization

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

### Converting Tokens to Plain Data

`to_dict()` returns the token as a plain `dict`, keeping each field's natural
Python type, so it serializes without a custom encoder:

```python
import json

data = tokens[0].to_dict()
# {'surface': ..., 'byte_start': 0, 'byte_end': 9, 'position': 0,
#  'position_length': 1, 'word_id': 12345, 'is_unknown': False,
#  'details': [...], 'dependency': None}

json.dumps([token.to_dict() for token in tokens])
```

### Using Character Filters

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

### Using Token Filters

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

### Integrated Pipeline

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

### Using Filters on Their Own

A filter is also an object, which can be applied without a tokenizer and appended to a builder:

```python
from lindera import CharacterFilter, TokenFilter, Tokenizer, TokenizerBuilder, load_dictionary

dictionary = load_dictionary("/path/to/lindera-ipadic")
normalize = CharacterFilter("unicode_normalize", {"kind": "nfkc"})
stop_tags = TokenFilter("japanese_stop_tags", {"tags": ["助詞,係助詞"]})

# One by one
filtered = normalize.apply("㍿は本を読んだ。")
tokens = Tokenizer(dictionary).tokenize(filtered.text)
tokens = stop_tags.apply(tokens, dictionary)
print(filtered.correct_end_offset(tokens[0].byte_end))  # 3: the end of ㍿ in the text before the filter

# In a tokenizer
builder = TokenizerBuilder()
builder.set_dictionary(dictionary)
builder.append_character_filter(normalize)
builder.append_token_filter(stop_tags)
tokenizer = builder.build()
```

### Loading a Dictionary from Memory

A dictionary can also be loaded from the contents of its files, such as those in the data of a package (in a release after 7.5.0):

```python
from importlib.resources import files

from lindera import Tokenizer, load_dictionary_from_bytes

directory = files("my_package") / "lindera-ipadic"
dictionary = load_dictionary_from_bytes(
    {file.name: file.read_bytes() for file in directory.iterdir() if file.is_file()}
)
tokenizer = Tokenizer(dictionary)
```

`load_user_dictionary_from_bytes_for`, `load_user_dictionary_from_bytes` and `load_user_dictionary_bin_from_bytes` do the same for a user dictionary. Where there is a directory, prefer `load_dictionary`, which takes less memory. See [Dictionaries in Memory](https://lindera.github.io/lindera/lindera-python/dictionary_management.html#dictionaries-in-memory).

### Working with Metadata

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

## Advanced Usage

### Filter Configuration Examples

Character filters and token filters accept configuration as dictionary arguments:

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

See `examples/` directory for comprehensive examples including:

- `tokenize.py`: Basic tokenization
- `tokenize_with_filters.py`: Using character and token filters
- `tokenize_with_filter_objects.py`: Using filters on their own, and together in a tokenizer
- `tokenize_with_userdict.py`: Custom user dictionary
- `embed/`: A dictionary in the package of the program, loaded from the contents of its files
- `train_and_export.py`: Train and export custom dictionaries (requires `train` feature)
- `tokenize_with_decompose.py`: Decompose mode
- `build_ipadic.py`: Build a dictionary from its source

## Dictionary Support

### Japanese

- **IPADIC**: Default Japanese dictionary, good for general text
- **IPADIC-NEologd**: IPADIC with neologisms (new words)
- **UniDic**: Academic dictionary with detailed morphological information
- **UniDic CWJ**, **UniDic CSJ**: The current UniDic for written and for spoken Japanese (1.2 GB each)
- **SudachiDict**: Actively maintained vocabulary, updated several times a year upstream
- **JUMAN**: Dictionary with the parts of speech of JUMAN

### Korean  

- **ko-dic**: Standard Korean dictionary for morphological analysis

### Chinese

- **CC-CEDICT**: Community-maintained Chinese-English dictionary
- **Jieba**: Jieba-based Chinese dictionary

### Custom Dictionaries

- User dictionary support for domain-specific terms
- CSV format for easy customization

## Dictionary Training (Experimental)

lindera-python supports training custom morphological analysis models from annotated corpus data, with the `train` feature, which is on by default.

### Building with Training Support

```shell
# Install with training support
(.venv) % maturin develop --features train
```

### Training a Model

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

### Exporting Dictionary Files

```python
# Export trained model to dictionary files
lindera.trainer.export(
    model="model.dat",              # Trained model
    output="exported_dict/",        # Output directory
    metadata="metadata.json"        # Optional metadata file
)
```

This will create:

- `lex.csv`: Lexicon file
- `matrix.def`: Connection cost matrix
- `unk.def`: Unknown word definitions
- `char.def`: Character definitions
- `feature.def`: Feature templates
- `rewrite.def`: Rewrite rules
- `left-id.def`: Left context IDs
- `right-id.def`: Right context IDs
- `metadata.json`: Dictionary metadata (if provided)

See `examples/train_and_export.py` for a complete example.

## API Reference

### Core Classes

- `TokenizerBuilder`: Fluent builder for tokenizer configuration
- `Tokenizer`: Main tokenization engine
- `Mode`: Tokenization mode: normal, or decompose with a `Penalty`
- `Token`: Individual token with text, position, and linguistic features
- `CharacterFilter`: Text preprocessing filters
- `FilteredText`: Text a character filter was applied to, which corrects offsets to the text before it
- `TokenFilter`: Token post-processing filters
- `Metadata`: Dictionary metadata and configuration
- `Schema`: Dictionary schema definition

### Training Functions (requires `train` feature)

- `train()`: Train a morphological analysis model from corpus
- `export()`: Export trained model to dictionary files
- `train_chunker()`: Train the chunker of a dependency model, which segments the morphemes of a sentence into bunsetsu
- `train_parser()`: Train the parser of a dependency model, which finds the head of each bunsetsu

The files in `tests/` have more examples of the API.

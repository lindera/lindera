# Lindera Python Examples

## Prerequisites

- Python >= 3.10
- Rust toolchain
- [Maturin](https://www.maturin.rs/) (`pip install maturin`)

## Build

Run from the `lindera-python/` directory:

```bash
cd lindera-python

# Build with embedded IPADIC dictionary
maturin develop --features embed-ipadic

# Build with training feature
maturin develop --features embed-ipadic,train

# Release build
maturin develop --release --features embed-ipadic
```

## Examples

Run from the `lindera-python/` directory after building:

### Basic tokenization

```bash
python examples/tokenize.py
```

Tokenizes Japanese text using the embedded IPADIC dictionary in normal mode (`Mode.normal()`).

### Decompose mode

```bash
python examples/tokenize_with_decompose.py
```

Tokenizes text in decompose mode (`Mode.decompose()`), which decomposes compound morphemes.

### Tokenization with filters

```bash
python examples/tokenize_with_filters.py
```

Demonstrates `TokenizerBuilder` API with character filters (`unicode_normalize`, `japanese_iteration_mark`, `mapping`) and token filters (`japanese_katakana_stem`, `japanese_stop_tags`, `lowercase`, `japanese_base_form`).

### Filters as objects

```bash
python examples/tokenize_with_filter_objects.py
```

Applies a `CharacterFilter` and two `TokenFilter` objects one by one around a tokenizer without filters, then puts the same objects together in a `TokenizerBuilder`. Both ways print the same tokens.

### User dictionary

```bash
python examples/tokenize_with_userdict.py
```

Loads a custom user dictionary from `resources/ipadic_simple_userdic.csv` alongside the standard dictionary.

### Dictionary in the package of a program

```bash
mkdir -p /path/to/app
cp -r examples/embed /path/to/app/
cp -r /path/to/lindera-ipadic /path/to/app/embed/
PYTHONPATH=/path/to/app python -m embed
```

Reads the files of a dictionary from the package of the program with `importlib.resources`, and loads the dictionary from their contents with `load_dictionary_from_bytes`. The package can also be in a zip archive.

### Build dictionary from source

```bash
python examples/build_ipadic.py
```

Downloads the mecab-ipadic source tarball and builds a Lindera dictionary from it.

### Train and export (requires `train` feature)

```bash
# Build with train feature first
maturin develop --features embed-ipadic,train

python examples/train_and_export.py
```

Trains a CRF model from a sample corpus and exports dictionary files.

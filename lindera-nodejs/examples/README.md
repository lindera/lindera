# Lindera Node.js Examples

## Prerequisites

- Node.js `^22.13.0 || >= 23.5.0`
- Rust toolchain

All commands below should be run from the repository root (`lindera/`) unless otherwise noted.

## Build

Install npm dependencies and build the native module. The dependencies include the NAPI-RS CLI (`@napi-rs/cli`) that `npx napi` runs:

```bash
cd lindera-nodejs
npm install

# Build with embedded IPADIC dictionary (debug)
npx napi build --platform -p lindera-nodejs --features embed-ipadic

# Build with training feature (debug)
npx napi build --platform -p lindera-nodejs --features embed-ipadic,train

# Release build
npx napi build --platform --release -p lindera-nodejs --features embed-ipadic
```

## Examples

Run from the `lindera-nodejs/` directory after building:

```bash
cd lindera-nodejs
```

### Basic tokenization

```bash
node examples/tokenize.js
```

Tokenizes Japanese text using the embedded IPADIC dictionary in normal mode (`Mode.normal()`).

### Decompose mode

```bash
node examples/tokenize_with_decompose.js
```

Tokenizes text in decompose mode (`Mode.decompose()`), which decomposes compound morphemes.

### Tokenization with filters

```bash
node examples/tokenize_with_filters.js
```

Demonstrates `TokenizerBuilder` API with character filters (`unicode_normalize`, `japanese_iteration_mark`, `mapping`) and token filters (`japanese_katakana_stem`, `japanese_stop_tags`, `lowercase`, `japanese_base_form`).

### Filters as objects

```bash
node examples/tokenize_with_filter_objects.js
```

Applies a `CharacterFilter` and two `TokenFilter` objects one by one around a tokenizer without filters, then puts the same objects together in a `TokenizerBuilder`. Both ways print the same tokens.

### User dictionary

```bash
node examples/tokenize_with_userdict.js
```

Loads a custom user dictionary from `resources/ipadic_simple_userdic.csv` alongside the standard dictionary.

### Dictionary in an executable

```bash
mkdir -p /path/to/app
cp examples/embed/* /path/to/app/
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

Makes a single executable application of Node.js on Linux (x86_64), whose assets are the addon of Lindera and the files of a dictionary, and loads the dictionary from their contents with `loadDictionaryFromBytes`. It needs a release of Lindera after 7.5.0, and Node.js `^22.20.0 || >= 24.8.0`. See [Dictionaries in Memory](../../docs/src/lindera-nodejs/dictionary_management.md#dictionaries-in-memory) for other platforms.

### Build dictionary from source

```bash
node examples/build_ipadic.js
```

Downloads the mecab-ipadic source tarball and builds a Lindera dictionary from it. Requires `tar` command.

### Train and export (requires `train` feature)

```bash
# Build with train feature first
npx napi build --platform -p lindera-nodejs --features embed-ipadic,train

node examples/train_and_export.js
```

Trains a CRF model from a sample corpus and exports dictionary files.

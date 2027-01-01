# lindera-nodejs

Node.js binding for [Lindera](https://github.com/lindera/lindera), a Japanese morphological analysis engine.

## Overview

lindera-nodejs provides a comprehensive Node.js interface to the Lindera morphological analysis engine, supporting Japanese, Korean, and Chinese text analysis. This implementation includes all major features:

- **Multi-language Support**: Japanese (IPADIC, IPADIC-NEologd, UniDic, JUMAN, SudachiDict), Korean (ko-dic), Chinese (CC-CEDICT, Jieba)
- **Character Filters**: Text preprocessing with mapping, regex, Unicode normalization, and Japanese iteration mark handling
- **Token Filters**: Post-processing filters including lowercase, length filtering, stop words, and Japanese-specific filters
- **Flexible Configuration**: Configurable tokenization modes and penalty settings
- **Metadata Support**: Complete dictionary schema and metadata management
- **TypeScript Support**: Full type definitions included out of the box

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

- Node.js `^22.13.0 || >= 23.5.0` : <https://nodejs.org/>
- Rust : <https://www.rust-lang.org/tools/install>

## Setup repository

```shell
# Clone lindera project repository
git clone git@github.com:lindera/lindera.git
cd lindera
```

## Install lindera-nodejs

These commands install the npm dependencies and build the library in release mode. The dependencies include the NAPI-RS CLI (`@napi-rs/cli`) at the version `package.json` pins, which `npm run build` runs.

```shell
cd lindera-nodejs
npm install
npm run build
```

For a debug build, run `npm run build:debug` instead of `npm run build`.

## Quick Start

The examples below use CommonJS. The package is also importable from ESM — the
same named exports are available:

```javascript
import { loadDictionary, Mode, Tokenizer } from "lindera";
```

### Basic Tokenization

```javascript
const { loadDictionary, Mode, Tokenizer } = require("lindera");

// Load dictionary
// Load dictionary from a local path (download from GitHub Releases)
const dictionary = loadDictionary("/path/to/lindera-ipadic");

// Create a tokenizer
const tokenizer = new Tokenizer(dictionary, Mode.normal());

// Tokenize Japanese text
const text = "すもももももももものうち";
const tokens = tokenizer.tokenize(text);

for (const token of tokens) {
  console.log(`Text: ${token.surface}, Position: ${token.byteStart}-${token.byteEnd}`);
}
```

### Tokens Are Plain Objects

`tokenize` and `tokenizeNbest` return plain JavaScript objects, not class
instances. This keeps memory predictable in large synchronous batches: a napi
class instance frees its native memory through a finalizer that napi defers to
the event loop, so a loop that never yields accumulates native memory even
under forced GC, whereas plain objects are reclaimed by ordinary GC
([#930](https://github.com/lindera/lindera/issues/930)).

They also serialize without conversion:

```javascript
const tokens = tokenizer.tokenize(text);

JSON.stringify(tokens);   // works as-is
structuredClone(tokens);  // safe to send to a worker
```

Read a single detail by indexing the array — `token.details[0]` — which
replaces the `token.getDetail(0)` method that existed while tokens were class
instances (out-of-range reads now yield `undefined` rather than `null`).

### Using Character Filters

```javascript
const { Mode, TokenizerBuilder } = require("lindera");

// Create tokenizer builder
const builder = new TokenizerBuilder();
builder.setMode(Mode.normal());
builder.setDictionary("/path/to/lindera-ipadic");

// Add character filters
builder.appendCharacterFilter("mapping", { mapping: { "ー": "-" } });
builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });

// Build tokenizer with filters
const tokenizer = builder.build();
const text = "テストー１２３";
const tokens = tokenizer.tokenize(text); // Will apply filters automatically
```

### Using Token Filters

```javascript
const { Mode, TokenizerBuilder } = require("lindera");

// Create tokenizer builder
const builder = new TokenizerBuilder();
builder.setMode(Mode.normal());
builder.setDictionary("/path/to/lindera-ipadic");

// Add token filters
builder.appendTokenFilter("lowercase");
builder.appendTokenFilter("length", { min: 2, max: 10 });
builder.appendTokenFilter("japanese_stop_tags", {
  tags: ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"],
});

// Build tokenizer with filters
const tokenizer = builder.build();
const tokens = tokenizer.tokenize("テキストの解析");
```

### Integrated Pipeline

```javascript
const { Mode, TokenizerBuilder } = require("lindera");

// Build tokenizer with integrated filters
const builder = new TokenizerBuilder();
builder.setMode(Mode.normal());
builder.setDictionary("/path/to/lindera-ipadic");

// Add character filters
builder.appendCharacterFilter("mapping", { mapping: { "ー": "-" } });
builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });

// Add token filters
builder.appendTokenFilter("lowercase");
builder.appendTokenFilter("japanese_base_form");

// Build and use
const tokenizer = builder.build();
const tokens = tokenizer.tokenize("コーヒーショップ");
```

### Using Filters on Their Own

A filter is also an object, which can be applied without a tokenizer and appended to a builder:

```javascript
const {
  CharacterFilter,
  TokenFilter,
  Tokenizer,
  TokenizerBuilder,
  loadDictionary,
} = require("lindera");

const dictionary = loadDictionary("/path/to/lindera-ipadic");
const normalize = new CharacterFilter("unicode_normalize", { kind: "nfkc" });
const stopTags = new TokenFilter("japanese_stop_tags", { tags: ["助詞,係助詞"] });

// One by one
const { text, correctEndOffset } = normalize.apply("㍿は本を読んだ。");
const tokens = stopTags.apply(new Tokenizer(dictionary).tokenize(text), dictionary);
console.log(correctEndOffset(tokens[0].byteEnd)); // 3: the end of ㍿ in the text before the filter

// In a tokenizer
const tokenizer = new TokenizerBuilder()
  .setDictionary(dictionary)
  .appendCharacterFilter(normalize)
  .appendTokenFilter(stopTags)
  .build();
```

### Loading a Dictionary from Memory

A dictionary can also be loaded from the contents of its files, such as those in the assets of a single executable application or in an object storage (in a release after 7.5.0):

```javascript
const { Tokenizer, loadDictionaryFromBytes } = require("lindera");

const names = [
  "metadata.json", "char_def.bin", "matrix.mtx", "dict.trie", "dict.valsidx",
  "dict.vals", "dict.wordsidx", "dict.words", "unk.bin",
];

async function createTokenizer(url) {
  const files = {};
  for (const name of names) {
    const response = await fetch(`${url}/${name}`);
    if (!response.ok) {
      throw new Error(`${name}: ${response.status}`);
    }
    files[name] = await response.arrayBuffer();
  }
  return new Tokenizer(loadDictionaryFromBytes(files));
}
```

`loadUserDictionaryFromBytesFor`, `loadUserDictionaryFromBytes` and `loadUserDictionaryBinFromBytes` do the same for a user dictionary. Where there is a directory, prefer `loadDictionary`, which takes less memory. See [Dictionaries in Memory](https://lindera.github.io/lindera/lindera-nodejs/dictionary_management.html#dictionaries-in-memory).

### Working with Metadata

```javascript
const { Metadata } = require("lindera");

// Create metadata with default values
const metadata = new Metadata();
console.log(`Name: ${metadata.name}`);
console.log(`Encoding: ${metadata.encoding}`);

// Create metadata from a JSON file
const loaded = Metadata.fromJsonFile("metadata.json");
console.log(loaded.toObject());
```

## Advanced Usage

### Filter Configuration Examples

Character filters and token filters accept configuration as object arguments:

```javascript
const { TokenizerBuilder } = require("lindera");

const builder = new TokenizerBuilder();
builder.setDictionary("/path/to/lindera-ipadic");

// Character filters with object configuration
builder.appendCharacterFilter("unicode_normalize", { kind: "nfkc" });
builder.appendCharacterFilter("japanese_iteration_mark", {
  normalize_kanji: true,
  normalize_kana: true,
});
builder.appendCharacterFilter("mapping", {
  mapping: { "リンデラ": "lindera", "トウキョウ": "東京" },
});

// Token filters with object configuration
builder.appendTokenFilter("japanese_katakana_stem", { min: 3 });
builder.appendTokenFilter("length", { min: 2, max: 10 });
builder.appendTokenFilter("japanese_stop_tags", {
  tags: ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"],
});

// Filters without configuration can omit the object
builder.appendTokenFilter("lowercase");
builder.appendTokenFilter("japanese_base_form");

const tokenizer = builder.build();
```

See `examples/` directory for comprehensive examples including:

- `tokenize.js`: Basic tokenization
- `tokenize_with_filters.js`: Using character and token filters
- `tokenize_with_filter_objects.js`: Using filters on their own, and together in a tokenizer
- `tokenize_with_userdict.js`: Custom user dictionary
- `embed/`: A dictionary in a single executable application, loaded from the contents of its files
- `train_and_export.js`: Train and export custom dictionaries (requires `train` feature)
- `tokenize_with_decompose.js`: Decompose mode tokenization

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

lindera-nodejs supports training custom morphological analysis models from annotated corpus data, with the `train` feature, which is on by default.

### Building with Training Support

```shell
npm run build -- --features train
```

### Training a Model

```javascript
const { train } = require("lindera");

// Train a model from corpus
train({
  seed: "path/to/seed.csv",
  corpus: "path/to/corpus.txt",
  charDef: "path/to/char.def",
  unkDef: "path/to/unk.def",
  featureDef: "path/to/feature.def",
  rewriteDef: "path/to/rewrite.def",
  output: "model.dat",
  lambda: 1.0,
  maxIter: 100,
});
```

### Exporting Dictionary Files

```javascript
const { exportModel } = require("lindera");

// Export trained model to dictionary files
exportModel({
  model: "model.dat",
  output: "exported_dict/",
  metadata: "metadata.json",
});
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

See `examples/train_and_export.js` for a complete example.

## API Reference

### Core Classes

- `TokenizerBuilder`: Fluent builder for tokenizer configuration
- `Tokenizer`: Main tokenization engine
- `Mode`: Tokenization mode, normal or decompose with a `Penalty`
- `Dictionary`: A loaded system dictionary
- `UserDictionary`: A loaded user dictionary
- `CharacterFilter`: A text preprocessing filter
- `TokenFilter`: A token post-processing filter
- `Metadata`: Dictionary metadata and configuration
- `Schema`: Dictionary schema definition

### Core Types

- `Token`: A plain object with text, position, and linguistic features
- `TokenInit`: A plain object a program gives to a `TokenFilter` as a token; every `Token` is one
- `FilteredText`: A plain object with the text a character filter made, and two functions that correct offsets to the text before it
- `NbestResult`: A plain object holding one N-best candidate (`tokens` and `cost`)

### Training Functions (requires `train` feature)

- `train()`: Train a morphological analysis model from corpus
- `exportModel()`: Export trained model to dictionary files
- `trainChunker()`: Train the chunker of a dependency model, which segments the morphemes of a sentence into bunsetsu
- `trainParser()`: Train the parser of a dependency model, which finds the head of each bunsetsu

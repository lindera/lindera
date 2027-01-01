# Feature Flags

Lindera uses Cargo feature flags to control optional functionality and dictionary embedding.

## Core Features

| Feature | Description | Default |
| --- | --- | --- |
| `analysis` | The analysis chain (`lindera::analysis`: character filters, token filters, and the `Tokenizer`), re-exported from `lindera-analysis` | Yes |
| `mmap` | Memory-mapped loading of filesystem dictionaries, the default of `use_mmap`; without it, `memmap2` is not linked and `use_mmap = true` reads the files | Yes |
| `train` | CRF-based dictionary training (depends on `lindera-trainer`; `lindera::dictionary::trainer`) | See below |
| `dependency` | The token filter `japanese_dependency`: bunsetsu dependency analysis, with `lindera-dependency` (implies `analysis`) | See below |
| `embed-dependency-ipadic` | Embeds the model of that filter for IPADIC in the build, for `model: "embedded://ipadic"` (implies `dependency`); see [The model for IPADIC](../lindera-dependency/model_file.md#embedding-it) for where a build takes it from | No |
| `embed-dependency-unidic`, `embed-dependency-unidic-cwj`, `embed-dependency-unidic-csj` | Embed the model of that filter for a UniDic dictionary, for `model: "embedded://unidic"` and the like (each implies `dependency`); see [The models for UniDic](../lindera-dependency/model_file.md#the-models-for-unidic) | No |

- `analysis` and `mmap` are both enabled by default in the `lindera` facade.
  `default-features = false` turns both off and leaves the pure segmenter (the
  `lindera-segmenter` crate); re-enable them selectively with
  `features = ["mmap"]` or `features = ["analysis"]`.
- Since v7.0 the analysis chain is part of `lindera` again: `lindera::analysis`
  re-exports the `lindera-analysis` crate. In v5.x and v6.x it had to be added
  as a separate dependency.
- `train` is enabled by default in `lindera-cli`, `lindera-c`, `lindera-java`, `lindera-python`, `lindera-nodejs`, `lindera-ruby`, and `lindera-php`. It is disabled by default in the `lindera` library crate -- enable it explicitly with `features = ["train"]` for library usage. It is not available in `lindera-wasm`.
- `dependency` is enabled by default in `lindera-c` and `lindera-java`, and in `lindera-cli`, `lindera-python`, `lindera-nodejs`, `lindera-ruby`, `lindera-php` and `lindera-wasm`, from 7.1.0 on: the packages have the filter, and no model, which a user downloads (`lindera dependency download ipadic`). It is disabled by default in the `lindera` and `lindera-analysis` library crates.

## Using External Dictionaries (Recommended)

The recommended approach is to use pre-built dictionaries as external files. Download a dictionary from [GitHub Releases](https://github.com/lindera/lindera/releases) and specify its path at runtime:

```rust
let dictionary = load_dictionary("/path/to/lindera-ipadic")?;
```

No additional feature flags are required for this usage.

## Dictionary Embedding Features (Advanced)

These features embed pre-built dictionaries directly into the binary, eliminating the need for external dictionary files at runtime. This is intended for advanced users who need self-contained binaries.

| Feature | Dictionary | Language |
| --- | --- | --- |
| `embed-ipadic` | IPADIC | Japanese |
| `embed-ipadic-neologd` | IPADIC NEologd | Japanese |
| `embed-unidic` | UniDic | Japanese |
| `embed-unidic-cwj` | UniDic CWJ | Japanese |
| `embed-unidic-csj` | UniDic CSJ | Japanese |
| `embed-sudachidict` | SudachiDict | Japanese |
| `embed-jumandic` | JUMAN dictionary | Japanese |
| `embed-ko-dic` | ko-dic | Korean |
| `embed-cc-cedict` | CC-CEDICT | Chinese |
| `embed-jieba` | Jieba | Chinese |

None of these are enabled by default. Enable them as needed:

```toml
[dependencies]
lindera = { version = "7", features = ["embed-ipadic"] }
```

When embedding is enabled, you can load the dictionary with:

```rust
let dictionary = load_dictionary("embedded://ipadic")?;
```

> [!NOTE]
> Dictionary data carries its own license, separate from Lindera's. When you
> distribute a binary with an embedded dictionary (or redistribute a built
> dictionary), reproduce the attribution from the corresponding dictionary
> crate's `NOTICE.txt` (e.g. `lindera-unidic/NOTICE.txt`) in the
> documentation or other materials provided with your distribution.

### Combination Features

These meta-features enable multiple dictionaries at once for multilingual applications.

| Feature | Included Dictionaries |
| --- | --- |
| `embed-cjk` | IPADIC + ko-dic + Jieba |
| `embed-cjk2` | UniDic + ko-dic + Jieba |
| `embed-cjk3` | IPADIC NEologd + ko-dic + Jieba |
| `embed-cjk4` | SudachiDict + ko-dic + Jieba |

### Combining Feature Flags

Multiple feature flags can be combined. For example, to embed both Japanese and Korean dictionaries:

```toml
[dependencies]
lindera = { version = "7", features = ["embed-ipadic", "embed-ko-dic"] }
```

Or from the command line:

```bash
cargo build --features embed-ipadic,embed-ko-dic
```

### Notes

- Embedding dictionaries increases binary size significantly. Only embed dictionaries you actually need.
- The `train` feature adds a dependency on `lindera-trainer` and on the training part of `lindera-crf` (L-BFGS through `argmin`), and increases compile time. It is not needed for tokenization-only use cases. Without it, `lindera-segmenter` still depends on `lindera-crf`, with only its `console` feature, to write warnings without panicking on a full or closed standard error.
- The `mmap` feature enables memory-mapped loading of dictionaries on the filesystem, and a build with it maps every such dictionary by default. `"use_mmap": false` in the `segmenter` config reads the files into memory instead; the `--mmap` option of the CLI asks for what is already the default. Every large component stays lazily paged and costs no anonymous memory: the word-list files (`dict.vals`/`dict.wordsidx`/`dict.words`), the connection-cost matrix (`matrix.mtx`), and the prefix-dictionary trie (`dict.trie`), which is walked in place over its serialized bytes. Nothing is fully materialized at load. It has no effect on embedded dictionaries, whose data is read in place from the binary regardless.

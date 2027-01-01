# Architecture

## Module Structure

```text
lindera-dictionary/src/
├── lib.rs               # Public API
├── dictionary.rs        # Dictionary, UserDictionary
├── builder.rs           # DictionaryBuilder
├── loader.rs            # DictionaryLoader trait, FSDictionaryLoader
├── viterbi.rs           # Lattice, Edge, Viterbi segmentation
├── nbest.rs             # NBestGenerator, UniqueNBestGenerator (Forward-DP Backward-A*)
├── mode.rs              # Mode (Normal/Decompose), Penalty
├── error.rs             # LinderaError, LinderaErrorKind
├── assets.rs            # Download and file management
├── macros.rs            # embedded_dictionary! macro shared by dictionary crates
├── break_characters.rs  # BreakCharacters: characters that an unknown word does not cross
├── space_penalty.rs     # SpacePenaltyConfig: cost of a word right after whitespace
├── whitespace.rs        # WhitespaceClassifier: whitespace by the SPACE category
├── source_digest.rs     # Digest of the source, for the cache of built dictionaries
├── util.rs              # Reading, mapping and writing files
├── assets/              # A file that a release publishes, for a build script
├── builder/             # The builder of each file of a dictionary
├── loader/              # The loader of each file of a dictionary
├── dictionary/
│   ├── character_definition.rs    # Character type definitions
│   ├── connection_cost_matrix.rs  # Connection cost matrix
│   ├── context_id_map.rs          # ContextIdMap: connection-cost context-ID remap
│   ├── lexicon_format.rs          # LexiconFormat: format of the source rows (MeCab, Sudachi)
│   ├── prefix_dictionary.rs       # Prefix dictionary (char-wise double-array trie)
│   ├── unknown_dictionary.rs      # Unknown word handling
│   ├── metadata.rs                # Dictionary metadata
│   └── schema.rs                  # Schema definitions
```

## Key Components

### Dictionary / UserDictionary

Main data structures holding the compiled dictionary data. A `Dictionary` contains the character definitions, connection cost matrix, prefix dictionary, and unknown word dictionary. The prefix dictionary is a char-wise double-array trie, built with `crawdad` at build time and walked in place over its serialized bytes at runtime — loading it is an O(1) header check, not a deserialization pass. `UserDictionary` allows users to add custom vocabulary on top of the system dictionary; unlike the system dictionary, it still uses a `daachorse` automaton inside its rkyv-archived `.bin` files.

### DictionaryBuilder

Fluent API for building dictionaries from source CSV files. It compiles MeCab-format dictionary sources into the binary format used at runtime. Its four build stages (metadata, unknown dictionary, prefix dictionary, connection cost matrix) run concurrently on scoped threads on non-wasm targets, falling back to a sequential build on wasm (which has no OS threads); the concurrent path has higher peak memory, since all four stages' working sets are held at once.

### DictionaryLoader / FSDictionaryLoader

`DictionaryLoader` is a trait for loading compiled dictionaries. `FSDictionaryLoader` is the filesystem-based implementation that reads dictionary files from a directory, with optional memory-mapped file support.

Every way to load a compiled dictionary ends in one private function of `Dictionary`, which knows the names of the files and checks the [format version](#dictionary-format-version) before it reads the other files. `Dictionary::load_from_path` gives it the files of a directory, and `Dictionary::load_from_bytes` the contents that a caller has in memory.

A file that is cut, as by a download or a copy that stopped, is an error that names the file, such as `dict.vals is cut or damaged: it has 196063 entries, but dict.valsidx counts 392126` ([#1768](https://github.com/lindera/lindera/issues/1768)). `metadata.json`, `char_def.bin` and `unk.bin` are decoded as a whole, and `dict.trie` and `matrix.mtx` start with their sizes. The other four files do not, so `PrefixDictionary::load` checks them against each other: the last entry of `dict.valsidx` is the number of entries in `dict.vals`, and the last entry of `dict.wordsidx` points to a record that ends exactly where `dict.words` ends. These checks read a few bytes at the ends of the files, however large the dictionary is, so a memory-mapped dictionary loads as fast as without them. They do not find damage that leaves the size of a file as it was, such as a changed byte.

### Embedded Dictionary Macro

The `embedded_dictionary!` macro (`lindera-dictionary/src/macros.rs`, `#[macro_export]`) generates the boilerplate each dictionary crate needs to bake its compiled dictionary into the binary: a `load()` function that gives the files, embedded via `include_bytes!`, to `Dictionary::load_from_bytes`, and a loader struct implementing `DictionaryLoader`. The `embedded.rs` of every dictionary crate, such as `lindera-ipadic`, invokes this macro instead of duplicating the loading logic.

### Viterbi (Lattice, Edge)

Builds a lattice of candidate tokens from the input text and finds the optimal segmentation path using the Viterbi algorithm. Each `Edge` in the lattice represents a candidate token with associated costs (word cost + connection cost).

### NBestGenerator

Generates N-best segmentation paths using the Forward-DP Backward-A* algorithm. This enables applications to consider alternative segmentations beyond the single best path.

### UniqueNBestGenerator

Generates the N-best distinct segmentations: for each sequence of word boundaries, its cheapest path, in ascending order of cost. Unique N-best (`unique`, `--nbest-unique`) uses it. A segmentation has one path per choice of dictionary entry for each of its words, which can be millions of paths for a short line, so the search runs backward over suffixes of word boundaries instead of paths: one search node holds every candidate of a span, and its cost is exact, so each segmentation comes out once and the work grows with the number of results and the length of the line, not with the number of paths. The first result is the 1-best path, and of identical entries (same surface, context ids and cost) every result holds the first CSV row, as the 1-best path does.

### Mode

Controls tokenization behavior:

- **Normal**: Standard tokenization using the optimal Viterbi path
- **Decompose**: Further splits compound nouns based on configurable `Penalty` thresholds

### Dictionary Format Version

A built dictionary directory records the on-disk layout it was written in, as `format_version` in `metadata.json`. `DictionaryBuilder::build_metadata` stamps the value from `DICTIONARY_FORMAT_VERSION` (`lindera-dictionary/src/dictionary/metadata.rs`) — the builder is the only thing that can state truthfully what it just wrote, so a value in the *source* `metadata.json` is ignored. Loading a dictionary directory checks the recorded version and fails with an actionable message if it does not match.

The check matters because some artifacts have no header of their own: `dict.vals` and `dict.words` are raw arrays, so a dictionary from an older layout that happens to be a plausible length decodes into garbage rather than failing. A source `metadata.json` — the hand-written kind checked into each dictionary crate — describes build *inputs*, carries no `format_version`, and is never format-checked.

`build_metadata` stamps `lindera_version`, the version of Lindera that built the dictionary, in the same way. Loading does not check it: `lindera dictionary list` shows it, and `lindera dictionary download` downloads a dictionary again when it differs from the CLI's version. Dictionaries built before v7.0.0 do not have it.

Bump `DICTIONARY_FORMAT_VERSION` on any change to the bytes of a built artifact. That includes upgrading a dependency whose serialized form is written verbatim (`crawdad` for `dict.trie`, `rkyv` for `char_def.bin` and `unk.bin`, `daachorse` inside user dictionary `.bin` files), which is easy to overlook because no line of this crate changes. The build cache is keyed on the format version for exactly that reason.

The current format version is 3. Version 2 (v6.0.0) replaced the system prefix dictionary's byte-wise daachorse Aho-Corasick automaton (`dict.da`) with a char-wise double-array trie (`dict.trie`) plus a `u32` prefix-sum index (`dict.valsidx`). Version 3 (v7.0.0) lists each code point's default category first in its `char_def.bin` row, followed by its other categories in category id order, because unknown words come from the default category only, as in MeCab; a version 2 row would silently give the wrong default category. Version 3 also covers the earlier 7.0.0 changes to what the builder writes (see [Migrating from v6 to v7](../migration_v6_to_v7.md)), and a later one, made before any release read version 3: `char_def.bin` records the format of `char.def` and, in Sudachi's format, the flags of each row ([#1388](https://github.com/lindera/lindera/issues/1388)). Dictionaries at version 2 or earlier are rejected at load time with an actionable error. User dictionary `.bin` files were not affected by *that* change — but they are written by `daachorse`, so a `daachorse` upgrade does invalidate them, which is exactly why it belongs in the list above.

### Context ID Remapping

Dictionary metadata (`lindera-dictionary/src/dictionary/metadata.rs`) carries a `connection_id_mapping: bool` flag and an optional `context_id_map: Option<ContextIdMap>`. When a dictionary crate (e.g. `lindera-unidic`) enables `connection_id_mapping`, `DictionaryBuilder` relabels the connection matrix's left/right context IDs by access frequency at build time, so that frequently-used connection-cost cells cluster together for better cache locality; `DictionaryBuilder::with_context_id_freq` attaches an optional bundled frequency histogram used to rank the IDs, and the remap itself is computed in `lindera-dictionary/src/builder/context_id_remap.rs`. `ContextIdMap` (`lindera-dictionary/src/dictionary/context_id_map.rs`) holds the resulting `left`/`right` permutation and is persisted into the built `metadata.json` so the same mapping can be reapplied later. Because user dictionaries are always compiled in the original, un-remapped ID space, `UserDictionary::remap_context_ids` (`lindera-dictionary/src/dictionary.rs`) uses the persisted `ContextIdMap` to relabel a user dictionary's context IDs into the same space as the system dictionary it is attached to. The remap is a bijective relabeling, so it does not change tokenization output, only lookup locality.

### Training

The CRF-based dictionary training pipeline lives in the separate `lindera-trainer` crate, which builds on this crate's runtime types. See the training pipeline documentation for details.

## Feature Flags

| Feature | Description | Default |
| --------- | ------------- | --------- |
| `mmap` | Memory-mapped file support for filesystem-based dictionary loading (the word-list files, the connection-cost matrix, and the trie all stay lazily paged; nothing is fully materialized at load) | Yes |
| `build_rs` | HTTP download for dictionary sources | No |
| `ctxfreq` | Experimental: instruments connection-matrix access-frequency profiling, used to build the context-ID frequency remap | No |

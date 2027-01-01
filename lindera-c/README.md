# lindera-c

A C API for [Lindera](https://github.com/lindera/lindera), a morphological analysis engine for CJK text.

## Overview

lindera-c is a header (`lindera.h`) and a library over the Lindera morphological analysis engine, for C and C++ and for the languages that call C, such as Go (cgo) and C# (P/Invoke).

- **Multi-language Support**: Japanese (IPADIC, IPADIC-NEologd, UniDic, JUMAN, SudachiDict), Korean (ko-dic), Chinese (CC-CEDICT, Jieba)
- **Character Filters and Token Filters**: appended to a builder by name, with their arguments as JSON, or made as objects, which can also be applied without a tokenizer
- **Modes, N-best and User Dictionaries**: normal and decompose modes with their penalty, the N best tokenizations with their costs, and the words of a CSV file
- **Batches**: several texts in one call, on several threads
- **Dependency Analysis**: the token filter `japanese_dependency` writes the bunsetsu of each token and what it depends on
- **One call per text**: a tokenization returns arrays of structs, which a program reads without calling the library again
- **Shared and static libraries**, with a pkg-config file

| File | What it is |
| --- | --- |
| `lindera.h` | The header: every type, constant and function, with the rules of the API at its top |
| `liblindera.so`, `liblindera.dylib`, `lindera.dll` (with `lindera.dll.lib`) | The shared library on Linux, macOS and Windows |
| `liblindera.a`, `lindera.lib` | The static library |
| `lindera.pc` | The pkg-config file, which also names what a program that links the static library needs |
| `lindera-static.pc` | The pkg-config file of the static library, in the archives for Linux and macOS: it names `liblindera.a` by its path |

The API is experimental: it can change in a minor version of Lindera. `LINDERA_ABI_VERSION` of the header changes when it does, and a program compares it with what `lindera_abi_version()` returns when it starts. It tokenizes (one text or several in one call, the best tokenization or the N best, with a mode, a user dictionary and filters), reads the metadata and the schema of a dictionary, builds dictionaries, and trains them from a corpus.

## Pre-built archives

From 7.4.0, each [release](https://github.com/lindera/lindera/releases) has the header, the libraries and the pkg-config file for each system in an archive, `lindera-c-<target>-<version>.zip`. [Installation](https://lindera.github.io/lindera/lindera-c/installation.html) lists the targets and says how to use an archive.

## Requirements

To build the library from the sources:

- Rust >= 1.89
- [cargo-c](https://github.com/lu-zero/cargo-c) >= 0.10.28, which builds the library and installs it under the names above
- A C compiler, to use the library

## Build from Source

From the root of the repository:

```bash
cargo install --locked cargo-c
cargo cinstall --release -p lindera-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
```

`dist/` then has `include/lindera.h`, `lib/` with the libraries and `lib/pkgconfig/lindera.pc` (on Windows, `lindera.dll` is in `bin/`).

## Dictionary

Pre-built dictionaries are available from [GitHub Releases](https://github.com/lindera/lindera/releases).
Download a dictionary archive (e.g. `lindera-ipadic-*.zip`) and extract it: the archive holds one directory (`lindera-ipadic`), which is the path a program passes.

A library built with a Cargo feature such as `--features embed-ipadic` holds the dictionary, which a program names as `embedded://ipadic`.

A program that has the files of a dictionary in memory, and no directory with them, loads the dictionary with `lindera_dictionary_load_from_bytes`, in a release after 7.5.0 ([Dictionaries in memory](https://lindera.github.io/lindera/lindera-c/dictionary_management.html#dictionaries-in-memory)).

## Usage

[`lindera-c/examples/tokenize.c`](https://github.com/lindera/lindera/blob/main/lindera-c/examples/tokenize.c), the program of the [Quick Start](https://lindera.github.io/lindera/lindera-c/quickstart.html), builds a tokenizer, tokenizes a text and prints the tokens. With the program saved as `tokenize.c`:

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o tokenize tokenize.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./tokenize /path/to/lindera-ipadic
```

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

The calls of the program, without their error handling:

```c
LinderaTokenizerBuilder *builder = NULL;
LinderaTokenizer *tokenizer = NULL;
LinderaResult *result = NULL;
LinderaTokens tokens;

lindera_tokenizer_builder_new(&builder, NULL);
lindera_tokenizer_builder_set_dictionary(builder, (const uint8_t *)dictionary, strlen(dictionary), NULL);
lindera_tokenizer_builder_build(builder, &tokenizer, NULL);
lindera_tokenizer_builder_free(builder);

lindera_tokenizer_tokenize(tokenizer, (const uint8_t *)text, strlen(text), &result, &tokens, NULL);
for (size_t i = 0; i < tokens.len; i++) {
    const LinderaToken *token = &tokens.tokens[i];
    printf("%.*s\n", (int)token->surface.len, (const char *)token->surface.ptr);
}

lindera_result_free(result);
lindera_tokenizer_free(tokenizer);
```

## The rules of the API

- An object is an opaque struct behind a pointer. A function that returns such a pointer, or stores one through its `out` argument, makes an object, which the caller frees with `lindera_<type>_free`. Freeing `NULL` does nothing.
- A function that can fail returns a `LinderaStatus` (`LINDERA_STATUS_OK` is 0) and takes `LinderaError **error` as its last argument. When it fails and `error` is not `NULL`, it stores an error object there, which the caller frees with `lindera_error_free`.
- Text goes in as a pointer and a length, in UTF-8, and comes out as a `LinderaStr`, which is valid until the object it was read from is freed or the value is set again.
- Any thread may use or free any object.
- A panic inside the library does not leave it: the function returns `LINDERA_STATUS_PANIC`.

The documentation has the functions and the types: <https://lindera.github.io/lindera/lindera-c.html>.

## Development

```bash
make setup-lindera-c-tools   # cbindgen and cargo-c, at the versions the Makefile pins
make header-lindera-c        # make include/lindera.h again after a change of the functions
make test-lindera-c          # the Rust unit tests, then the C tests (needs CMake)
```

The header is made by cbindgen from the sources and kept in the repository; the CI fails when it is stale. A function that is added goes into `abi/symbols.txt` too.

## License

MIT

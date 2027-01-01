# lindera-go

Go bindings for [Lindera](https://github.com/lindera/lindera), a morphological analysis engine for CJK text.

## Overview

lindera-go is a Go module over the C API of Lindera ([lindera-c](../lindera-c/)), which it calls through cgo.

- **Multi-language Support**: Japanese (IPADIC, IPADIC-NEologd, UniDic, JUMAN, SudachiDict), Korean (ko-dic), Chinese (CC-CEDICT, Jieba)
- **Modes and User Dictionaries**: the normal mode and the decompose mode with its penalty, and words a program adds to a dictionary
- **N-best Results and Batches**: the N best tokenizations of a text, and several texts in one call
- **Character Filters and Token Filters**: appended to a builder by name, with their arguments as Go values, or made as objects and applied on their own
- **Dictionary Management**: build a dictionary and a user dictionary from their source files, load them from memory, and read the metadata and the schema of a dictionary
- **Training**: train a dictionary from an annotated corpus, and the chunker and the parser of a dependency model
- **Tokens as Go Values**: a tokenization returns a slice of structs, with nothing to free
- **Goroutines in Parallel**: goroutines tokenize with one tokenizer at the same time

The binding is experimental, as the C API it calls is. It has the whole of that API: it tokenizes, reads and writes the metadata and the schema of a dictionary, builds dictionaries, trains a dictionary from a corpus, and trains dependency models.

## Requirements

- Go >= 1.26
- A C compiler, which cgo runs (on Windows, a MinGW-w64 gcc)
- pkg-config, on Linux and macOS
- The library of lindera-c, of the version of the module

## Install

From 7.4.0, each [release](https://github.com/lindera/lindera/releases) has the library for each system in an archive, `lindera-c-<target>-<version>.zip`, and the module has a version for each release:

```bash
go get github.com/lindera/lindera/lindera-go/v7
```

On Linux and macOS, pkg-config finds the library through the directory the archive was extracted to. The program links the static library, and runs by itself:

```bash
export PKG_CONFIG_PATH="$PWD/lindera-c-x86_64-unknown-linux-gnu-<version>/lib/pkgconfig"
go build
```

[Installation](https://lindera.github.io/lindera/lindera-go/installation.html) has the settings for Windows, for the shared library, and for a library built from the sources.

## Dictionary

Pre-built dictionaries are available from [GitHub Releases](https://github.com/lindera/lindera/releases).
Download a dictionary archive (e.g. `lindera-ipadic-*.zip`) and extract it: the archive holds one directory (`lindera-ipadic`), which is the path a program passes.

A program can also embed the files of the directory with `go:embed`, and load the dictionary from them with `LoadDictionaryFromBytes` (in a release after 7.5.0), as [`examples/embed/main.go`](examples/embed/main.go) does. See [Dictionaries in memory](https://lindera.github.io/lindera/lindera-go/dictionary_management.html#dictionaries-in-memory).

## Usage

[`examples/tokenize/main.go`](examples/tokenize/main.go) builds a tokenizer, tokenizes a text and prints the tokens:

```bash
./tokenize /path/to/lindera-ipadic
```

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

The calls of the program:

```go
// A builder collects the settings; the tokenizer is built from them.
tokenizer, err := lindera.NewTokenizerBuilder().
	SetDictionary(dictionary).
	Build()
if err != nil {
	return err
}
defer tokenizer.Close()

// The tokens are Go values: there is nothing to free after them.
tokens, err := tokenizer.Tokenize(text)
if err != nil {
	return err
}
for _, token := range tokens {
	fmt.Printf("%s\t%s\n", token.Surface, strings.Join(token.Details, ","))
}
fmt.Println("EOS")
```

An error of the library has its kind, which `errors.Is` tells:

```go
_, err := lindera.LoadDictionary("/no/such/dictionary")
fmt.Println(errors.Is(err, lindera.ErrIO))
```

## Development

From the root of the repository:

```bash
make format-lindera-go   # gofmt
make lint-lindera-go     # fail when gofmt would change a file
make test-lindera-go     # go vet and the tests, against the library cargo-c installs
```

## Documentation

- [Lindera Go](https://lindera.github.io/lindera/lindera-go.html)
- [Quick Start](https://lindera.github.io/lindera/lindera-go/quickstart.html)
- [Tokenizer API](https://lindera.github.io/lindera/lindera-go/tokenizer_api.html)
- [Dictionary Management](https://lindera.github.io/lindera/lindera-go/dictionary_management.html)
- [Text Processing Pipeline](https://lindera.github.io/lindera/lindera-go/text_processing_pipeline.html)
- [Training](https://lindera.github.io/lindera/lindera-go/training.html)

## License

MIT

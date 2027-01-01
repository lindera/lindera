# Installation

Lindera C is a header, a library and a pkg-config file. A release has them in an archive for each system ([Pre-built archives](#pre-built-archives)). From the sources, [cargo-c](https://github.com/lu-zero/cargo-c) builds the crate `lindera-c` and installs them under the names a C program expects ([Build and install](#build-and-install)).

## Pre-built archives

From 7.4.0, each [release](https://github.com/lindera/lindera/releases) has an archive of the library for each of these targets, `lindera-c-<target>-<version>.zip`:

| Target | System |
| --- | --- |
| `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | Linux (glibc) |
| `aarch64-apple-darwin`, `x86_64-apple-darwin` | macOS |
| `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc` | Windows (MSVC) |

There is no archive for Linux with musl. From the sources, `cargo cinstall` with `--target <target> --library-type staticlib` builds the static library (a shared library is not built for musl). A program that links it also needs an unwinder (`lindera.pc` asks for `-lunwind`), which the musl C toolchain has to provide.

An archive holds one directory, `lindera-c-<target>-<version>`, with the files `cargo cinstall` installs (see [Build and install](#build-and-install)), `LICENSE` and `README.md`. The archives for Linux and macOS also have `lib/pkgconfig/lindera-static.pc`, the pkg-config file of the static library (see [Linking the static library](#linking-the-static-library)). The library is built with the default features (`train` and `dependency`) and no embedded dictionary.

```bash
# Example: the library for Linux on x86_64
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-c-x86_64-unknown-linux-gnu-<version>.zip
unzip lindera-c-x86_64-unknown-linux-gnu-<version>.zip
export PKG_CONFIG_PATH="$PWD/lindera-c-x86_64-unknown-linux-gnu-<version>/lib/pkgconfig"
```

The directory can be anywhere: `lindera.pc` gives the paths of the directory it is in. The rest of this page applies with that directory in place of `dist` (see [Compiling a program](#compiling-a-program)).

- **macOS.** The install name of `liblindera.dylib` is `@rpath/liblindera.dylib`: a program that links it needs a run path to the directory of the library (`-Wl,-rpath,<directory>/lib`).
- **Windows.** A program links the import library `lib/lindera.dll.lib`, and finds `bin/lindera.dll` through `PATH`.

## Prerequisites

To build the library from the sources:

- **Rust toolchain 1.89 or later** -- Install via [rustup](https://rustup.rs/)
- **cargo-c 0.10.28 or later** -- `cargo install --locked cargo-c`
- **A C compiler**, to compile a program with the library

## Build and install

From the root of the Lindera repository:

```bash
cargo cinstall --release -p lindera-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
```

`--prefix` is where the files go. `--libdir lib` keeps the libraries in `lib/`: without it, cargo-c follows the system, and on Debian and Ubuntu puts them in `lib/x86_64-linux-gnu/`. `--target-dir target/capi` gives the build a directory of its own, apart from the other builds of the workspace.

On Linux, the command installs these files:

```text
dist/include/lindera.h
dist/lib/liblindera.a
dist/lib/liblindera.so
dist/lib/pkgconfig/lindera.pc
```

On macOS the shared library is `lib/liblindera.dylib`. On Windows (MSVC) it is `bin/lindera.dll`, with its import library `lib/lindera.dll.lib`, and the static library is `lib/lindera.lib`.

The library is built with the default features (`train` and `dependency`) and no embedded dictionary; see [Obtaining Dictionaries](#obtaining-dictionaries). To enable other [feature flags](#feature-flags), pass `--features`:

```bash
cargo cinstall --release -p lindera-c --features embed-ipadic --target-dir target/capi --prefix "$PWD/dist" --libdir lib
```

## Compiling a program

With pkg-config, which reads `lindera.pc`:

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o tokenize tokenize.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./tokenize /path/to/lindera-ipadic
```

`tokenize.c` is the program of the [Quick Start](./quickstart.md), saved in a file of that name; in the repository, it is `lindera-c/examples/tokenize.c`. The last line tells the loader where the shared library is, as `dist/` is not a directory it searches.

### Linking the static library

A program that links `liblindera.a` also links what the Rust standard library needs. `pkg-config --libs --static lindera` prints the list, from the `Libs.private` of `lindera.pc`; on Linux:

```text
-L<prefix>/lib -llindera -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc
```

With `lindera.pc`, a linker takes the shared library when the two are in the same directory, as they are after `cargo cinstall`. `lindera-static.pc` names the static library by its path, with that list. The archives of a release for Linux and macOS have it; from the sources, a script writes it beside `lindera.pc`:

```bash
scripts/write_lindera_static_pc.sh "$PWD/dist"
cc -o tokenize tokenize.c $(pkg-config --cflags --libs lindera-static)
./tokenize /path/to/lindera-ipadic
```

Without the file, name the library:

```bash
cc -o tokenize tokenize.c $(pkg-config --cflags lindera) \
    "$PWD/dist/lib/liblindera.a" -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc
```

Either way, the program runs without `liblindera.so`.

## Obtaining Dictionaries

The default build embeds no dictionary. A program loads one from a directory, or the library is built with one.

### Download from GitHub Releases

Pre-built dictionaries are available on the [GitHub Releases](https://github.com/lindera/lindera/releases) page. Download and extract the dictionary archive; the archive holds one directory, `lindera-ipadic` for IPADIC:

```bash
# Example: download and extract the IPADIC dictionary
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d /path/to
```

The dictionary is then `/path/to/lindera-ipadic`, which is what a program passes to `lindera_tokenizer_builder_set_dictionary` or to `lindera_dictionary_load`.

### Embed a dictionary

A library built with an `embed-*` feature holds the dictionary, and a program names it as `embedded://<name>`, for example `embedded://ipadic`. The library grows by the size of the dictionary.

## Feature Flags

| Feature | Description | Default |
| --- | --- | --- |
| `train` | The [training](./training.md) of a dictionary and of a dependency model. Without it the functions are there and fail with `LINDERA_STATUS_RUNTIME` | Enabled |
| `dependency` | The token filter `japanese_dependency` (bunsetsu dependency analysis) | Enabled |
| `embed-ipadic` | Embed the Japanese dictionary (IPADIC) | Disabled |
| `embed-ipadic-neologd` | Embed the Japanese dictionary (IPADIC NEologd) | Disabled |
| `embed-unidic` | Embed the Japanese dictionary (UniDic) | Disabled |
| `embed-unidic-cwj` | Embed the Japanese dictionary (UniDic CWJ) | Disabled |
| `embed-unidic-csj` | Embed the Japanese dictionary (UniDic CSJ) | Disabled |
| `embed-sudachidict` | Embed the Japanese dictionary (SudachiDict) | Disabled |
| `embed-jumandic` | Embed the Japanese dictionary (JUMAN) | Disabled |
| `embed-ko-dic` | Embed the Korean dictionary (ko-dic) | Disabled |
| `embed-cc-cedict` | Embed the Chinese dictionary (CC-CEDICT) | Disabled |
| `embed-jieba` | Embed the Chinese dictionary (Jieba) | Disabled |
| `embed-cjk` | Embed IPADIC, ko-dic and Jieba | Disabled |
| `embed-dependency-ipadic`, `embed-dependency-unidic`, `embed-dependency-unidic-cwj`, `embed-dependency-unidic-csj` | Embed the model of the token filter `japanese_dependency` for that dictionary | Disabled |

`lindera_has_feature` tells a program which of them the library has. `embed-cjk` is a group, and not a name to ask for: ask for `embed-ipadic`, `embed-ko-dic` and `embed-jieba`, which it turns on. In a library of 7.5.0 or before that was built with `embed-cjk`, the function answers `false` for these three, too:

```c
if (lindera_has_feature((const uint8_t *)"embed-ipadic", 12)) {
    /* embedded://ipadic can be loaded */
}
```

## Development

The Makefile has the targets of the crate:

```bash
make setup-lindera-c-tools   # cbindgen and cargo-c, at the versions the Makefile pins
make header-lindera-c        # make lindera-c/include/lindera.h again from the sources
make check-header-lindera-c  # fail when the header is stale, as CI does
make test-lindera-c          # the Rust unit tests, then the C tests (needs CMake 3.22 or later)
make lint-lindera-c          # clippy
```

The header is made by [cbindgen](https://github.com/mozilla/cbindgen) from the sources and kept in the repository. After a function is added or changed, run `make header-lindera-c` and add the function to `lindera-c/abi/symbols.txt`; a unit test compares both with the sources.

The C tests (`lindera-c/tests/c`) are compiled against the library as `cargo cinstall` installs it, and run with the shared and with the static library. On Linux they run a second time with AddressSanitizer and UndefinedBehaviorSanitizer.

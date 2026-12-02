# lindera-c

A C API for [Lindera](https://github.com/lindera/lindera), a morphological analysis engine for CJK text.

## Overview

lindera-c is a header (`lindera.h`) and a library over the Lindera morphological analysis engine, for C and C++ and for the languages that call C, such as Go (cgo) and C# (P/Invoke).

| File | What it is |
| --- | --- |
| `lindera.h` | The header: every type, constant and function, with the rules of the API at its top |
| `liblindera.so`, `liblindera.dylib`, `lindera.dll` (with `lindera.dll.lib`) | The shared library on Linux, macOS and Windows |
| `liblindera.a`, `lindera.lib` | The static library |
| `lindera.pc` | The pkg-config file, which also names what a program that links the static library needs |

The API is experimental: it can change in a minor version of Lindera. `LINDERA_ABI_VERSION` of the header changes when it does, and a program compares it with what `lindera_abi_version()` returns when it starts.

## Requirements

- Rust >= 1.89
- [cargo-c](https://github.com/lu-zero/cargo-c), which builds the library and installs it under the names above
- A C compiler, to use the library

## Build from Source

```bash
cargo install --locked cargo-c --version 0.10.28
cargo cinstall --release -p lindera-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
```

`dist/` then has `include/lindera.h`, `lib/` with the libraries and `lib/pkgconfig/lindera.pc` (on Windows, `lindera.dll` is in `bin/`). A dictionary is embedded with a Cargo feature, for example `--features embed-ipadic`; without one, the library loads a dictionary from a path.

## The rules of the API

- An object is an opaque struct behind a pointer. The functions that end in `_new`, `_load`, `_from_*` or `_build` make one, and `lindera_<type>_free` frees it. Freeing `NULL` does nothing.
- A function that can fail returns a `LinderaStatus` (`LINDERA_STATUS_OK` is 0) and takes `LinderaError **error` as its last argument. When it fails and `error` is not `NULL`, it stores an error object there, which the caller frees with `lindera_error_free`.
- Text goes in as a pointer and a length, in UTF-8, and comes out as a `LinderaStr`, which is valid until the object it was read from is freed.
- Any thread may use or free any object.
- A panic inside the library does not leave it: the function returns `LINDERA_STATUS_PANIC`.

```c
#include <stdio.h>

#include "lindera.h"

int main(void) {
    LinderaTokenizerBuilder *builder = NULL;
    LinderaError *error = NULL;

    if (lindera_abi_version() != LINDERA_ABI_VERSION) {
        fprintf(stderr, "lindera.h and the library do not agree\n");
        return 1;
    }
    if (lindera_tokenizer_builder_new(&builder, &error) != LINDERA_STATUS_OK) {
        LinderaStr message = lindera_error_message(error);
        fprintf(stderr, "%.*s\n", (int)message.len, (const char *)message.ptr);
        lindera_error_free(error);
        return 1;
    }
    printf("Lindera %s\n", lindera_version());
    lindera_tokenizer_builder_free(builder);
    return 0;
}
```

## Development

```bash
make setup-lindera-c-tools   # cbindgen and cargo-c, at the versions the Makefile pins
make header-lindera-c        # make include/lindera.h again after a change of the functions
make test-lindera-c          # the Rust unit tests, then the C tests (needs CMake)
```

The header is made by cbindgen from the sources and kept in the repository; the CI fails when it is stale. A function that is added goes into `abi/symbols.txt` too.

## License

MIT

# Installation

## Install via Cargo

You can install the binary via cargo:

```shell
% cargo install lindera-cli
```

## Download from GitHub Releases

Alternatively, you can download a pre-built binary from the [GitHub Releases](https://github.com/lindera/lindera/releases) page. Next to the archives of the dictionaries, the dependency models and the bindings, each release has one zip archive of the command for each platform, named `lindera-<target>-<version>.zip`:

| Platform | Archive |
| --- | --- |
| macOS on Apple silicon | `lindera-aarch64-apple-darwin-<version>.zip` |
| macOS on Intel | `lindera-x86_64-apple-darwin-<version>.zip` |
| Linux x86_64 (glibc) | `lindera-x86_64-unknown-linux-gnu-<version>.zip` |
| Linux arm64 (glibc) | `lindera-aarch64-unknown-linux-gnu-<version>.zip` |
| Linux x86_64 (musl) | `lindera-x86_64-unknown-linux-musl-<version>.zip` |
| Linux arm64 (musl) | `lindera-aarch64-unknown-linux-musl-<version>.zip` |
| Windows x86_64 | `lindera-x86_64-pc-windows-msvc-<version>.zip` |
| Windows arm64 | `lindera-aarch64-pc-windows-msvc-<version>.zip` |

The glibc builds need glibc 2.34 or newer (e.g. Ubuntu 22.04, Debian 12, RHEL 9). The musl builds are statically linked, so they also run on Alpine and on older distributions.

The archive holds the one file `lindera` (`lindera.exe` on Windows); put it in a directory on your `PATH`. For example, on Linux x86_64:

```shell
% curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-x86_64-unknown-linux-gnu-<version>.zip
% unzip lindera-x86_64-unknown-linux-gnu-<version>.zip
% ./lindera --version
lindera <version>
```

## Obtaining Dictionaries

Lindera does not bundle dictionaries with the binary. The easiest way to obtain one is the `dictionary download` command, which fetches the pre-built dictionary matching the CLI version, installs it in the dictionaries directory (`~/.local/share/lindera/dictionaries/ipadic` on Linux) and prints its path, which `--dict` takes:

```shell
% DICT_DIR=$(lindera dictionary download ipadic)
% echo "関西国際空港限定トートバッグ" | lindera tokenize --dict "$DICT_DIR"
```

See [Commands](commands.md#download) for the available dictionary names and storage locations, and [`lindera dictionary list`](commands.md#list) for the dictionaries in place.

Alternatively, you can download a pre-built dictionary manually from the [GitHub Releases](https://github.com/lindera/lindera/releases) page:

```shell
# Example: download and extract the IPADIC dictionary
% curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
% unzip lindera-ipadic-<version>.zip -d /path/to
```

The archive holds one directory, `lindera-ipadic` for IPADIC, so the dictionary is then `/path/to/lindera-ipadic`, which the CLI takes with `--dict`:

```shell
% echo "関西国際空港限定トートバッグ" | lindera tokenize --dict /path/to/lindera-ipadic
```

## Build from Source

### Build without dictionaries (default)

Build a binary with the tokenizer, the trainer and the dependency analysis, without embedded dictionaries:

```shell
% cargo build --release
```

### Build with all features

```shell
% cargo build --release --all-features
```

### Build with Embedded Dictionaries (Advanced)

For advanced users who want to embed dictionaries directly into the binary, use the `embed-*` feature flags. This eliminates the need for external dictionary files at runtime but increases the binary size.

#### IPADIC (Japanese dictionary)

```shell
% cargo build --release --features=embed-ipadic
```

#### IPADIC NEologd (Japanese dictionary)

```shell
% cargo build --release --features=embed-ipadic-neologd
```

#### UniDic (Japanese dictionary)

```shell
% cargo build --release --features=embed-unidic
```

#### UniDic CWJ (Japanese dictionary)

```shell
% cargo build --release --features=embed-unidic-cwj
```

The binary carries the 1.2 GB dictionary, and the build takes about 11 GiB of memory. `lindera dictionary download unidic-cwj` gets the dictionary without embedding it.

#### UniDic CSJ (Japanese dictionary)

```shell
% cargo build --release --features=embed-unidic-csj
```

The binary carries the 1.2 GB dictionary, and the build takes 8 to 11 GiB of memory, as for UniDic CWJ. `lindera dictionary download unidic-csj` gets the dictionary without embedding it.

#### SudachiDict (Japanese dictionary)

```shell
% cargo build --release --features=embed-sudachidict
```

#### JUMAN dictionary (Japanese dictionary)

```shell
% cargo build --release --features=embed-jumandic
```

#### ko-dic (Korean dictionary)

```shell
% cargo build --release --features=embed-ko-dic
```

#### CC-CEDICT (Chinese dictionary)

```shell
% cargo build --release --features=embed-cc-cedict
```

#### Jieba (Chinese dictionary)

```shell
% cargo build --release --features=embed-jieba
```

> [!TIP]
> After building with an `embed-*` feature flag, use the `embedded://` scheme to load the embedded dictionary:
>
> ```shell
> % echo "関西国際空港限定トートバッグ" | lindera tokenize --dict embedded://ipadic
> ```
>
> See [Feature Flags](../development/feature_flags.md) for details.

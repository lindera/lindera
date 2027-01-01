# Installation

## Installing from PyPI

Pre-built wheels are available on [PyPI](https://pypi.org/project/lindera/):

```bash
pip install lindera
```

The wheels cover CPython 3.10 to 3.15 on Linux (x86_64 and aarch64, glibc), macOS (x86_64 and arm64), and Windows (x64 and arm64). On any other platform, such as musl-based Linux (Alpine), other CPU architectures, or free-threaded CPython, `pip install lindera` builds the package from the source distribution instead. That build needs the Rust toolchain 1.89 or later (install it via [rustup](https://rustup.rs/)) and a C linker such as `cc`, and takes several minutes.

> [!NOTE]
> The PyPI package does not include dictionaries. See [Obtaining Dictionaries](#obtaining-dictionaries) below.

## Obtaining Dictionaries

Lindera does not bundle dictionaries with the package. You need to obtain a pre-built dictionary separately.

### Download from GitHub Releases

Pre-built dictionaries are available on the [GitHub Releases](https://github.com/lindera/lindera/releases) page. Download and extract the dictionary archive; the archive holds one directory, `lindera-ipadic` for IPADIC:

```bash
# Example: download and extract the IPADIC dictionary
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d /path/to
```

The dictionary is then `/path/to/lindera-ipadic`, which is what a program passes to `set_dictionary` or to `load_dictionary`.

A program can also have the files of the directory in its own package, and load the dictionary from their contents. See [Dictionaries in Memory](./dictionary_management.md#dictionaries-in-memory).

## Building from Source

If you need to build from source (e.g., to enable specific feature flags), the following prerequisites are required:

- **Python 3.10 or later** (up to 3.15)
- **Rust toolchain** -- Install via [rustup](https://rustup.rs/)
- **maturin** -- Python package for building Rust-based Python extensions

Install maturin with pip:

```bash
pip install maturin
```

### Development Build

Build and install lindera-python in development mode:

```bash
cd lindera-python
maturin develop
```

Or let the project Makefile create the virtual environment that `maturin develop` installs into: `make setup-venv` creates `lindera-python/.venv` with maturin and pytest installed:

```bash
make setup-venv
source lindera-python/.venv/bin/activate
cd lindera-python
maturin develop
```

#### Build with Training Support

The `train` feature enables CRF-based dictionary training functionality. It is enabled by default:

```bash
maturin develop --features train
```

## Feature Flags

| Feature | Description | Default |
| --- | --- | --- |
| `train` | CRF training functionality | Enabled |
| `dependency` | The token filter `japanese_dependency` (bunsetsu dependency analysis), without a model | Enabled |
| `embed-ipadic` | Embed Japanese dictionary (IPADIC) into the binary | Disabled |
| `embed-unidic` | Embed Japanese dictionary (UniDic) into the binary | Disabled |
| `embed-unidic-cwj` | Embed Japanese dictionary (UniDic CWJ, 1.2 GB) into the binary | Disabled |
| `embed-unidic-csj` | Embed Japanese dictionary (UniDic CSJ, 1.2 GB) into the binary | Disabled |
| `embed-sudachidict` | Embed Japanese dictionary (SudachiDict) into the binary | Disabled |
| `embed-jumandic` | Embed Japanese dictionary (JUMAN) into the binary | Disabled |
| `embed-ipadic-neologd` | Embed Japanese dictionary (IPADIC NEologd) into the binary | Disabled |
| `embed-ko-dic` | Embed Korean dictionary (ko-dic) into the binary | Disabled |
| `embed-cc-cedict` | Embed Chinese dictionary (CC-CEDICT) into the binary | Disabled |
| `embed-jieba` | Embed Chinese dictionary (Jieba) into the binary | Disabled |
| `embed-cjk` | Embed all CJK dictionaries (IPADIC, ko-dic, Jieba) into the binary | Disabled |
| `embed-dependency-ipadic` | Embed the model of `japanese_dependency` for IPADIC into the binary | Disabled |
| `embed-dependency-unidic`, `embed-dependency-unidic-cwj`, `embed-dependency-unidic-csj` | Embed the model of `japanese_dependency` for that UniDic dictionary into the binary | Disabled |

Multiple features can be combined:

```bash
maturin develop --features "train,embed-ipadic,embed-ko-dic"
```

> [!TIP]
> If you want to embed a dictionary directly into the binary (advanced usage), enable the corresponding `embed-*` feature flag and load it using the `embedded://` scheme:
>
> ```python
> dictionary = load_dictionary("embedded://ipadic")
> ```
>
> See [Feature Flags](../development/feature_flags.md) for details.

## Verifying the Installation

After installation, verify that lindera is available in Python:

```python
import lindera

print(lindera.version())
```

# Lindera CLI

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT) [![Crates.io](https://img.shields.io/crates/v/lindera-cli.svg)](https://crates.io/crates/lindera-cli)

A morphological analysis command-line interface for [Lindera](https://github.com/lindera-morphology/lindera).

## Documentation

- [English Documentation](https://lindera.github.io/lindera/lindera-cli.html)
- [Japanese Documentation (日本語ドキュメント)](https://lindera.github.io/lindera/ja/lindera-cli.html)

## Install

You can install binary via cargo as follows:

```shell script
% cargo install lindera-cli
```

Alternatively, you can download a binary from the following release page:

- [https://github.com/lindera/lindera/releases](https://github.com/lindera/lindera/releases)

The archive of the command is `lindera-<target>-<version>.zip`, e.g. `lindera-x86_64-unknown-linux-gnu-<version>.zip` for Linux x86_64 and `lindera-aarch64-apple-darwin-<version>.zip` for macOS on Apple silicon. See [Installation](https://lindera.github.io/lindera/lindera-cli/installation.html) for every platform.

## Dictionary

The easiest way to obtain a dictionary is the `dictionary download` command, which installs the pre-built dictionary matching the CLI version in the dictionaries directory (`LINDERA_DICTIONARIES_DIR`, by default `~/.local/share/lindera/dictionaries` on Linux) and prints its path, which `--dict` takes:

```shell script
% DICT_DIR=$(lindera dictionary download ipadic)
% echo "日本語の形態素解析を行うことができます。" | lindera tokenize --dict "$DICT_DIR"
```

`lindera dictionary list` shows the dictionaries in place and those embedded in the binary.

`lindera dependency parse` cuts each line of its text into sentences and writes the bunsetsu of each sentence and their dependencies, from 7.1.0 on: see the chapter of [`lindera-dependency`](https://lindera.github.io/lindera/lindera-dependency/command_line.html).

Available dictionary names: `ipadic`, `ipadic-neologd`, `unidic`, `unidic-cwj`, `unidic-csj`, `sudachidict`, `jumandic`, `ko-dic`, `cc-cedict`, `jieba`.

`lindera dependency download ipadic` gets the model of the dependency parser for IPADIC the same way, from 7.1.0 on (`unidic`, `unidic-cwj` and `unidic-csj` the ones for UniDic), and prints the path of the model file, which the token filter `japanese_dependency` takes as `model`.

Alternatively, pre-built dictionaries are available from [GitHub Releases](https://github.com/lindera/lindera/releases).
Download a dictionary archive (e.g. `lindera-ipadic-*.zip`), extract it, and specify the path with the `--dict` option.

## License

MIT

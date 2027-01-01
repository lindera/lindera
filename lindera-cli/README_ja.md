# Lindera CLI

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT) [![Crates.io](https://img.shields.io/crates/v/lindera-cli.svg)](https://crates.io/crates/lindera-cli)

[Lindera](https://github.com/lindera-morphology/lindera) の形態素解析コマンドラインインターフェース。

## ドキュメント

- [英語ドキュメント](https://lindera.github.io/lindera/lindera-cli.html)
- [日本語ドキュメント](https://lindera.github.io/lindera/ja/lindera-cli.html)

## インストール

cargo を使用してバイナリをインストールできます:

```shell script
% cargo install lindera-cli
```

または、以下のリリースページからバイナリをダウンロードできます:

- [https://github.com/lindera/lindera/releases](https://github.com/lindera/lindera/releases)

コマンドのアーカイブは `lindera-<target>-<version>.zip` です（例: Linux x86_64 なら `lindera-x86_64-unknown-linux-gnu-<version>.zip`、Apple silicon の macOS なら `lindera-aarch64-apple-darwin-<version>.zip`）。すべてのプラットフォームは[インストール](https://lindera.github.io/lindera/ja/lindera-cli/installation.html)を参照してください。

## 辞書

辞書を入手する最も簡単な方法は `dictionary download` コマンドです。CLI のバージョンに合ったビルド済み辞書を辞書ディレクトリ（`LINDERA_DICTIONARIES_DIR`。Linux でのデフォルトは `~/.local/share/lindera/dictionaries`）にインストールし、`--dict` に渡すパスを表示します:

```shell script
% DICT_DIR=$(lindera dictionary download ipadic)
% echo "日本語の形態素解析を行うことができます。" | lindera tokenize --dict "$DICT_DIR"
```

`lindera dictionary list` は、インストール済みの辞書と、バイナリに埋め込まれた辞書を表示します。

`lindera dependency parse` は、テキストの各行を文に分け、各文の文節とその係り受けを書き出します（7.1.0 以降）。[`lindera-dependency` の章](https://lindera.github.io/lindera/ja/lindera-dependency/command_line.html)を参照してください。

使える辞書の名前は `ipadic`、`ipadic-neologd`、`unidic`、`unidic-cwj`、`unidic-csj`、`sudachidict`、`jumandic`、`ko-dic`、`cc-cedict`、`jieba` です。

`lindera dependency download ipadic` は、IPADIC 用の係り受け解析器のモデルを同じように入手し（7.1.0 以降。UniDic 用は `unidic`、`unidic-cwj`、`unidic-csj`）、モデルファイルのパスを表示します。トークンフィルター `japanese_dependency` は、このパスを `model` で受け取ります。

ビルド済み辞書は、[GitHub Releases](https://github.com/lindera/lindera/releases) からも入手できます。
辞書アーカイブ（例: `lindera-ipadic-*.zip`）をダウンロードして展開し、`--dict` オプションでパスを指定します。

## ライセンス

MIT

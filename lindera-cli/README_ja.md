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

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) から入手できます。
辞書アーカイブ（例: `lindera-ipadic-*.zip`）をダウンロードして展開し、`--dict` オプションでパスを指定します。

## ライセンス

MIT

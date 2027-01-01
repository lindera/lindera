# インストール

## cargo経由でインストール

cargo経由でバイナリをインストールできます：

```shell
% cargo install lindera-cli
```

## GitHub Releasesからダウンロード

または、[GitHub Releases](https://github.com/lindera/lindera/releases) ページからビルド済みバイナリをダウンロードすることもできます。各リリースには、辞書、係り受けのモデル、バインディングのアーカイブと並んで、プラットフォームごとにコマンドの zip アーカイブが 1 つずつあり、名前は `lindera-<target>-<version>.zip` です：

| プラットフォーム | アーカイブ |
| --- | --- |
| macOS（Apple silicon） | `lindera-aarch64-apple-darwin-<version>.zip` |
| macOS（Intel） | `lindera-x86_64-apple-darwin-<version>.zip` |
| Linux x86_64（glibc） | `lindera-x86_64-unknown-linux-gnu-<version>.zip` |
| Linux arm64（glibc） | `lindera-aarch64-unknown-linux-gnu-<version>.zip` |
| Linux x86_64（musl） | `lindera-x86_64-unknown-linux-musl-<version>.zip` |
| Linux arm64（musl） | `lindera-aarch64-unknown-linux-musl-<version>.zip` |
| Windows x86_64 | `lindera-x86_64-pc-windows-msvc-<version>.zip` |
| Windows arm64 | `lindera-aarch64-pc-windows-msvc-<version>.zip` |

glibc 版には glibc 2.34 以降が必要です（例: Ubuntu 22.04、Debian 12、RHEL 9）。musl 版は静的リンクなので、Alpine や古いディストリビューションでも動きます。

アーカイブには `lindera`（Windows では `lindera.exe`）の 1 ファイルだけが入っています。`PATH` の通ったディレクトリに置いてください。例えば Linux x86_64 では：

```shell
% curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-x86_64-unknown-linux-gnu-<version>.zip
% unzip lindera-x86_64-unknown-linux-gnu-<version>.zip
% ./lindera --version
lindera <version>
```

## 辞書の入手

Lindera はバイナリに辞書を同梱していません。最も簡単な入手方法は `dictionary download` コマンドで、CLI と同じバージョンのビルド済み辞書を取得して辞書ディレクトリ（Linux では `~/.local/share/lindera/dictionaries/ipadic`）にインストールし、`--dict` に渡すパスを表示します：

```shell
% DICT_DIR=$(lindera dictionary download ipadic)
% echo "関西国際空港限定トートバッグ" | lindera tokenize --dict "$DICT_DIR"
```

利用可能な辞書名と保存場所については[コマンド](commands.md#download)を、置いてある辞書の一覧については [`lindera dictionary list`](commands.md#list) を参照してください。

または、[GitHub Releases](https://github.com/lindera/lindera/releases) ページからビルド済み辞書を手動でダウンロードすることもできます：

```shell
# 例: IPADIC 辞書のダウンロードと展開
% curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
% unzip lindera-ipadic-<version>.zip -d /path/to
```

アーカイブにはディレクトリが 1 つ入っている（IPADIC なら `lindera-ipadic`）ので、辞書は `/path/to/lindera-ipadic` になります。CLI には、このパスを `--dict` で渡します：

```shell
% echo "関西国際空港限定トートバッグ" | lindera tokenize --dict /path/to/lindera-ipadic
```

## ソースからビルド

### 辞書なしでビルド（デフォルト）

辞書を埋め込まず、トークナイザー、トレーナー、係り受け解析を含むバイナリをビルドします：

```shell
% cargo build --release
```

### 全機能を含めてビルド

```shell
% cargo build --release --all-features
```

### 辞書埋め込みビルド（上級者向け）

辞書をバイナリに直接埋め込みたい上級者向けに、`embed-*` feature フラグを使用できます。実行時の外部辞書ファイルが不要になりますが、バイナリサイズが増加します。

#### IPADIC（日本語辞書）

```shell
% cargo build --release --features=embed-ipadic
```

#### IPADIC NEologd（日本語辞書）

```shell
% cargo build --release --features=embed-ipadic-neologd
```

#### UniDic（日本語辞書）

```shell
% cargo build --release --features=embed-unidic
```

#### UniDic CWJ（日本語辞書）

```shell
% cargo build --release --features=embed-unidic-cwj
```

実行ファイルは 1.2 GB の辞書を含み、ビルドには 11 GiB ほどのメモリを使います。`lindera dictionary download unidic-cwj` なら、埋め込まずに辞書を取得できます。

#### UniDic CSJ（日本語辞書）

```shell
% cargo build --release --features=embed-unidic-csj
```

実行ファイルは 1.2 GB の辞書を含み、ビルドには、UniDic CWJ と同じく 8〜11 GiB のメモリを使います。`lindera dictionary download unidic-csj` なら、埋め込まずに辞書を取得できます。

#### SudachiDict（日本語辞書）

```shell
% cargo build --release --features=embed-sudachidict
```

#### JUMAN 辞書（日本語辞書）

```shell
% cargo build --release --features=embed-jumandic
```

#### ko-dic（韓国語辞書）

```shell
% cargo build --release --features=embed-ko-dic
```

#### CC-CEDICT（中国語辞書）

```shell
% cargo build --release --features=embed-cc-cedict
```

#### Jieba（中国語辞書）

```shell
% cargo build --release --features=embed-jieba
```

> [!TIP]
> `embed-*` feature フラグ付きでビルドした後、`embedded://` スキームで埋め込み辞書をロードできます：
>
> ```shell
> % echo "関西国際空港限定トートバッグ" | lindera tokenize --dict embedded://ipadic
> ```
>
> 詳細は [Feature フラグ](../development/feature_flags.md) を参照してください。

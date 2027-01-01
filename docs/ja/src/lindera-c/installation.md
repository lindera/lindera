# インストール

Lindera C は、ヘッダー、ライブラリ、pkg-config のファイルからなります。リリースには、これらをシステムごとにまとめたアーカイブがあります（[ビルド済みのアーカイブ](#ビルド済みのアーカイブ)）。ソースからは、[cargo-c](https://github.com/lu-zero/cargo-c) がクレート `lindera-c` をビルドし、C のプログラムが期待する名前でインストールします（[ビルドとインストール](#ビルドとインストール)）。

## ビルド済みのアーカイブ

7.4.0 から、各[リリース](https://github.com/lindera/lindera/releases)に、次のターゲットごとのライブラリのアーカイブ `lindera-c-<target>-<version>.zip` があります。

| ターゲット | システム |
| --- | --- |
| `x86_64-unknown-linux-gnu`、`aarch64-unknown-linux-gnu` | Linux（glibc） |
| `aarch64-apple-darwin`、`x86_64-apple-darwin` | macOS |
| `x86_64-pc-windows-msvc`、`aarch64-pc-windows-msvc` | Windows（MSVC） |

musl の Linux 向けのアーカイブはありません。ソースからは、`cargo cinstall` に `--target <target> --library-type staticlib` を付けると、静的ライブラリをビルドできます（musl では共有ライブラリはビルドされません）。これをリンクするプログラムには unwinder も要ります（`lindera.pc` が `-lunwind` を指定します）。unwinder は、musl の C のツールチェーンの側で用意します。

アーカイブには、ディレクトリ `lindera-c-<target>-<version>` が 1 つ入っています。中身は、`cargo cinstall` がインストールするファイル（[ビルドとインストール](#ビルドとインストール)を参照）と、`LICENSE`、`README.md` です。Linux と macOS 向けのアーカイブには、静的ライブラリ用の pkg-config のファイル `lib/pkgconfig/lindera-static.pc` も入っています（[静的ライブラリのリンク](#静的ライブラリのリンク)を参照）。ライブラリは、デフォルトの feature（`train` と `dependency`）で、辞書を埋め込まずにビルドされています。

```bash
# 例: x86_64 の Linux 向けのライブラリ
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-c-x86_64-unknown-linux-gnu-<version>.zip
unzip lindera-c-x86_64-unknown-linux-gnu-<version>.zip
export PKG_CONFIG_PATH="$PWD/lindera-c-x86_64-unknown-linux-gnu-<version>/lib/pkgconfig"
```

ディレクトリは、どこに置いてもかまいません。`lindera.pc` は、自分が置かれたディレクトリのパスを返します。このページの残りは、`dist` をそのディレクトリに読み替えれば当てはまります（[プログラムのコンパイル](#プログラムのコンパイル)を参照）。

- **macOS。** `liblindera.dylib` の install name は `@rpath/liblindera.dylib` です。このライブラリをリンクするプログラムには、ライブラリのディレクトリへの run path（`-Wl,-rpath,<directory>/lib`）が要ります。
- **Windows。** プログラムはインポートライブラリ `lib/lindera.dll.lib` をリンクし、`bin/lindera.dll` を `PATH` から見つけます。

## 前提条件

ソースからライブラリをビルドするには、次のものが要ります。

- **Rust ツールチェーン 1.89 以降** -- [rustup](https://rustup.rs/) 経由でインストール
- **cargo-c 0.10.28 以降** -- `cargo install --locked cargo-c`
- **C コンパイラ** -- ライブラリを使うプログラムのコンパイルに必要

## ビルドとインストール

Lindera のリポジトリのルートで実行します：

```bash
cargo cinstall --release -p lindera-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
```

`--prefix` はファイルの置き場所です。`--libdir lib` は、ライブラリを `lib/` に置く指定です。付けないと cargo-c はシステムの流儀に従い、Debian と Ubuntu では `lib/x86_64-linux-gnu/` に置きます。`--target-dir target/capi` は、このビルドに専用のディレクトリを与え、workspace のほかのビルドと分けます。

Linux では、次のファイルがインストールされます：

```text
dist/include/lindera.h
dist/lib/liblindera.a
dist/lib/liblindera.so
dist/lib/pkgconfig/lindera.pc
```

macOS では、共有ライブラリは `lib/liblindera.dylib` です。Windows（MSVC）では `bin/lindera.dll` で、インポートライブラリが `lib/lindera.dll.lib`、静的ライブラリが `lib/lindera.lib` です。

ライブラリは、デフォルトの feature（`train` と `dependency`）でビルドされ、辞書は埋め込まれません。辞書は[辞書の入手](#辞書の入手)を参照してください。その他の [Feature フラグ](#feature-フラグ)を有効にするには、`--features` を渡します：

```bash
cargo cinstall --release -p lindera-c --features embed-ipadic --target-dir target/capi --prefix "$PWD/dist" --libdir lib
```

## プログラムのコンパイル

`lindera.pc` を読む pkg-config を使います：

```bash
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o tokenize tokenize.c $(pkg-config --cflags --libs lindera)
LD_LIBRARY_PATH="$PWD/dist/lib" ./tokenize /path/to/lindera-ipadic
```

`tokenize.c` は、[クイックスタート](./quickstart.md)のプログラムを、その名前で保存したファイルです。リポジトリでは `lindera-c/examples/tokenize.c` です。最後の行は、共有ライブラリの場所をローダーに伝えます。`dist/` は、ローダーが探すディレクトリではないためです。

### 静的ライブラリのリンク

`liblindera.a` をリンクするプログラムは、Rust の標準ライブラリが必要とするライブラリもリンクします。`pkg-config --libs --static lindera` が、`lindera.pc` の `Libs.private` からその一覧を出力します。Linux では次のとおりです：

```text
-L<prefix>/lib -llindera -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc
```

`lindera.pc` では、2 つのライブラリが同じディレクトリにあると（`cargo cinstall` の後はそうなります）、リンカーは共有ライブラリを選びます。`lindera-static.pc` は、静的ライブラリをパスで指定し、上の一覧を添えます。リリースの Linux と macOS 向けのアーカイブには、このファイルが入っています。ソースからは、スクリプトが `lindera.pc` の隣に書き出します：

```bash
scripts/write_lindera_static_pc.sh "$PWD/dist"
cc -o tokenize tokenize.c $(pkg-config --cflags --libs lindera-static)
./tokenize /path/to/lindera-ipadic
```

このファイルを使わないときは、ライブラリのファイルを直接指定します：

```bash
cc -o tokenize tokenize.c $(pkg-config --cflags lindera) \
    "$PWD/dist/lib/liblindera.a" -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc
```

どちらの方法で作ったプログラムも、`liblindera.so` なしで動きます。

## 辞書の入手

デフォルトのビルドは辞書を埋め込みません。プログラムがディレクトリから辞書を読み込むか、辞書付きでライブラリをビルドします。

### GitHub Releases からのダウンロード

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) ページから入手できます。辞書アーカイブをダウンロードして展開してください。アーカイブにはディレクトリが 1 つ入っています（IPADIC なら `lindera-ipadic`）：

```bash
# 例: IPADIC 辞書のダウンロードと展開
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d /path/to
```

辞書は `/path/to/lindera-ipadic` になります。プログラムは、このパスを `lindera_tokenizer_builder_set_dictionary` か `lindera_dictionary_load` に渡します。

### 辞書の埋め込み

`embed-*` の feature 付きでビルドしたライブラリは辞書を内蔵し、プログラムは `embedded://<name>`（たとえば `embedded://ipadic`）で指定します。ライブラリは辞書の分だけ大きくなります。

## Feature フラグ

| Feature | 説明 | デフォルト |
| --- | --- | --- |
| `train` | 辞書と係り受けのモデルの[学習](./training.md)。無効のときも関数はあり、`LINDERA_STATUS_RUNTIME` で失敗する | 有効 |
| `dependency` | トークンフィルタ `japanese_dependency`（文節の係り受け解析） | 有効 |
| `embed-ipadic` | 日本語辞書（IPADIC）を埋め込む | 無効 |
| `embed-ipadic-neologd` | 日本語辞書（IPADIC NEologd）を埋め込む | 無効 |
| `embed-unidic` | 日本語辞書（UniDic）を埋め込む | 無効 |
| `embed-unidic-cwj` | 日本語辞書（UniDic CWJ）を埋め込む | 無効 |
| `embed-unidic-csj` | 日本語辞書（UniDic CSJ）を埋め込む | 無効 |
| `embed-sudachidict` | 日本語辞書（SudachiDict）を埋め込む | 無効 |
| `embed-jumandic` | 日本語辞書（JUMAN）を埋め込む | 無効 |
| `embed-ko-dic` | 韓国語辞書（ko-dic）を埋め込む | 無効 |
| `embed-cc-cedict` | 中国語辞書（CC-CEDICT）を埋め込む | 無効 |
| `embed-jieba` | 中国語辞書（Jieba）を埋め込む | 無効 |
| `embed-cjk` | IPADIC、ko-dic、Jieba を埋め込む | 無効 |
| `embed-dependency-ipadic`、`embed-dependency-unidic`、`embed-dependency-unidic-cwj`、`embed-dependency-unidic-csj` | その辞書用の、トークンフィルタ `japanese_dependency` のモデルを埋め込む | 無効 |

プログラムは、ライブラリがどの feature を持つかを `lindera_has_feature` で調べられます。`embed-cjk` はまとめて有効にするための名前なので、この関数には渡せません。`embed-cjk` が有効にする `embed-ipadic`、`embed-ko-dic`、`embed-jieba` を調べてください。`embed-cjk` でビルドした 7.5.0 以前のライブラリでは、この 3 つにも `false` を返します：

```c
if (lindera_has_feature((const uint8_t *)"embed-ipadic", 12)) {
    /* embedded://ipadic を読み込める */
}
```

## 開発

Makefile に、このクレートのターゲットがあります：

```bash
make setup-lindera-c-tools   # cbindgen と cargo-c を、Makefile が固定するバージョンで入れる
make header-lindera-c        # lindera-c/include/lindera.h をソースから作り直す
make check-header-lindera-c  # ヘッダーが古ければ失敗する（CI と同じ）
make test-lindera-c          # Rust の単体テストと C のテスト（CMake 3.22 以降が必要）
make lint-lindera-c          # clippy
```

ヘッダーは、[cbindgen](https://github.com/mozilla/cbindgen) がソースから生成し、リポジトリに置いています。関数を追加または変更したら、`make header-lindera-c` を実行し、その関数を `lindera-c/abi/symbols.txt` に加えます。単体テストが、この 2 つをソースと照合します。

C のテスト（`lindera-c/tests/c`）は、`cargo cinstall` がインストールしたままのライブラリに対してコンパイルし、共有ライブラリと静的ライブラリの両方で実行します。Linux では、AddressSanitizer と UndefinedBehaviorSanitizer を付けてもう一度実行します。

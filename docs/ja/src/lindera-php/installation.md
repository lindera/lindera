# インストール

lindera-php は PHP 拡張です。[Packagist](https://packagist.org/packages/lindera/lindera) に `lindera/lindera` として公開されており、PHP 拡張インストーラーの [PIE](https://github.com/php/pie) でインストールします。拡張名は `lindera` です。

## 前提条件

- **PHP 8.3 以降**（Linux または macOS）。Windows は非対応です
- **PIE 1.4 以降**と `unzip` -- [PIE のインストール方法](https://github.com/php/pie/blob/HEAD/docs/usage.md)を参照。それより古い PIE はこのパッケージのメタデータを読めないため、`pie self-update` で更新してください
- PIE がソースからのビルドにフォールバックする場合のみ、**Rust ツールチェーン**（[rustup](https://rustup.rs/)）、**libclang**（Debian/Ubuntu は `libclang-dev`、macOS は Xcode コマンドラインツールまたは `brew install llvm`。複数の LLVM が入っている場合は[複数の LLVM が入っている環境](#複数の-llvm-が入っている環境)を参照）、および PHP 拡張の標準的なビルドツール（`autoconf`、`libtool`、`make`）が必要です

## PIE でのインストール

```bash
pie install lindera/lindera
```

> [!NOTE]
> `lindera/lindera` は lindera v6.1.0 以降で Packagist から利用できます。それ以前のバージョンは、以下の手順でソースからビルドしてください。

使用中の PHP とプラットフォームに対応するビルド済み `lindera.so` が GitHub Release にあれば、PIE はそれをダウンロードして拡張ディレクトリにインストールし、有効化します。コンパイルは行わず、Rust ツールチェーンも不要です。ビルド済みバイナリの対象は次のとおりです：

- PHP 8.3〜8.6、NTS と ZTS
- glibc 2.35 以降の Linux x86_64 / arm64（例: Ubuntu 22.04、Debian 12）
- macOS（Apple silicon）

それ以外のプラットフォーム（Alpine などの musl 環境、Intel Mac）では、同じコマンドが検出した PHP 向けのソースビルドにフォールバックします。別の PHP を対象にする場合は `--with-php-config=/path/to/php-config` を指定してください。Composer 自体は `php-ext` パッケージをインストールしないため、`composer require lindera/lindera` ではインストールできません。

> [!WARNING]
> PIE は glibc のバージョンを確認しません。glibc 2.35 未満の環境（例: Ubuntu 20.04、Debian 11、RHEL 8）でもビルド済みバイナリをインストールし、その拡張は読み込みに失敗します。その場合はソースからビルドしてください。PIE 1.5 以降なら `pie install --suppress-download-url-method=pre-packaged-binary lindera/lindera` を実行するか、後述の手順で手動ビルドします。

パッケージには辞書は埋め込まれていません。[辞書の入手](#辞書の入手)を参照してください。

## 辞書の入手

Lindera はパッケージに辞書を同梱していません。ビルド済み辞書を別途入手する必要があります。

### GitHub Releases からのダウンロード

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) ページから入手できます。辞書アーカイブをダウンロードして展開してください。アーカイブにはディレクトリが 1 つ入っています（IPADIC なら `lindera-ipadic`）：

```bash
# 例: IPADIC 辞書のダウンロードと展開
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d /path/to
```

辞書は `/path/to/lindera-ipadic` になります。プログラムは、このパスを `setDictionary` か `Lindera\Dictionary::load` に渡します。

アーカイブを展開せずに、その中のファイルの中身から辞書を読み込むこともできます。[メモリ上の辞書](./dictionary_management.md#メモリ上の辞書)を参照してください。

## ソースからのビルド

lindera-php をビルドします：

```bash
cargo build -p lindera-php
```

または、プロジェクトの Makefile を使用します：

```bash
make build-lindera-php
```

### 学習機能付きビルド

`train` feature を有効にすると、CRF ベースの辞書学習機能が利用可能になります。デフォルトで有効になっています：

```bash
cargo build -p lindera-php --features train
```

### 複数の LLVM が入っている環境

ビルドでは、bindgen が PHP のバインディングを生成します。bindgen は PHP のヘッダを libclang で解析し、その libclang には、`LIBCLANG_PATH` で指定しない限り、見つかったうちで一番新しいものを使います。一方、clang 自身のヘッダを含むシステムのインクルードパスは、`clang` の実行ファイル（`CLANG_PATH`、なければ `llvm-config --bindir` にあるもの、それもなければ `PATH` にあるもの）から取得します。複数の LLVM が入っていると、この 2 つが別のバージョンになることがあり、その場合は clang のヘッダでエラーが出たあと、`Unable to generate bindings for PHP` でビルドが止まります：

```text
/usr/lib/llvm-21/lib/clang/21/include/xmmintrin.h:245:10: error: invalid conversion between vector type '__m128' (vector of 4 'float' values) and integer type 'int' of different size
/usr/lib/llvm-21/lib/clang/21/include/emmintrin.h:253:11: error: initializing '__m128d' (vector of 2 'double' values) with an expression of incompatible type 'int'
Error: Unable to generate bindings for PHP
```

両方を同じバージョンの LLVM に合わせてから、同じシェルで `pie install lindera/lindera` または `cargo build -p lindera-php` をもう一度実行してください。Debian や Ubuntu で LLVM 21 に合わせる例：

```bash
export LIBCLANG_PATH=/usr/lib/llvm-21/lib
export CLANG_PATH=/usr/lib/llvm-21/bin/clang
```

### PHP 拡張の読み込み

ビルド後、`-d extension=` オプションでビルドされた共有ライブラリを指定して PHP を実行します：

```bash
php -d extension=target/debug/liblindera_php.so script.php
```

リリースビルドの場合：

```bash
cargo build -p lindera-php --release
php -d extension=target/release/liblindera_php.so script.php
```

`php.ini` に追加して常に読み込むこともできます：

```ini
extension=/absolute/path/to/liblindera_php.so
```

macOS では cargo は `liblindera_php.dylib` を生成します。どの方法で読み込んでも拡張名は `lindera` です。`php -m` には `lindera` と表示され、`extension_loaded('lindera')` で確認できます。

## Feature フラグ

| Feature | 説明 | デフォルト |
| --- | --- | --- |
| `train` | 辞書（CRF）と係り受けのモデルの学習機能 | 有効 |
| `dependency` | トークンフィルター `japanese_dependency`（文節の係り受け解析） | 有効 |
| `embed-ipadic` | 日本語辞書（IPADIC）をバイナリに埋め込み | 無効 |
| `embed-unidic` | 日本語辞書（UniDic）をバイナリに埋め込み | 無効 |
| `embed-unidic-cwj` | 日本語辞書（UniDic CWJ、1.2 GB）をバイナリに埋め込み | 無効 |
| `embed-unidic-csj` | 日本語辞書（UniDic CSJ、1.2 GB）をバイナリに埋め込み | 無効 |
| `embed-sudachidict` | 日本語辞書（SudachiDict）をバイナリに埋め込み | 無効 |
| `embed-jumandic` | 日本語辞書（JUMAN）をバイナリに埋め込み | 無効 |
| `embed-ipadic-neologd` | 日本語辞書（IPADIC NEologd）をバイナリに埋め込み | 無効 |
| `embed-ko-dic` | 韓国語辞書（ko-dic）をバイナリに埋め込み | 無効 |
| `embed-cc-cedict` | 中国語辞書（CC-CEDICT）をバイナリに埋め込み | 無効 |
| `embed-jieba` | 中国語辞書（Jieba）をバイナリに埋め込み | 無効 |
| `embed-cjk` | IPADIC、ko-dic、Jieba をバイナリに埋め込み | 無効 |
| `embed-dependency-ipadic`、`embed-dependency-unidic`、`embed-dependency-unidic-cwj`、`embed-dependency-unidic-csj` | その辞書用の `japanese_dependency` のモデルをバイナリに埋め込み | 無効 |

複数の feature を組み合わせることができます：

```bash
cargo build -p lindera-php --features "train,embed-ipadic,embed-ko-dic"
```

ビルド済みバイナリと PIE のソースビルドは、デフォルトの feature（`train` と `dependency`、辞書の埋め込みなし）を使います。

> [!TIP]
> 辞書をバイナリに直接埋め込みたい場合（上級者向け）は、対応する `embed-*` feature フラグを有効にしてビルドし、`embedded://` スキームでロードしてください：
>
> ```php
> $dictionary = Lindera\Dictionary::load('embedded://ipadic');
> ```
>
> 詳細は [Feature フラグ](../development/feature_flags.md) を参照してください。

## インストールの確認

インストール後、PHP で lindera が利用可能であることを確認します：

```php
<?php

$version = Lindera\Dictionary::version();
echo "Lindera version: {$version}\n";
```

実行方法：

```bash
# PIE でインストールした場合
php script.php

# 自分でビルドした場合
php -d extension=target/debug/liblindera_php.so script.php
```

## 静的解析用スタブ

[`lindera-php/stubs/lindera.stubs.php`](https://github.com/lindera/lindera/blob/main/lindera-php/stubs/lindera.stubs.php) は、拡張の全クラスを IDE・PHPStan・Psalm 向けに宣言したスタブです。ビルドした拡張から生成され、内容が古くなるとテストが失敗します。ファイルのコピーを解析ツールに指定してください。拡張がクラスを宣言済みのため、実行時に include してはいけません。

```neon
# phpstan.neon
parameters:
    stubFiles:
        - path/to/lindera.stubs.php
```

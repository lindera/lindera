# インストール

Lindera .NET はパッケージ `Lindera` で、[Lindera C](../lindera-c.md) のライブラリをプラットフォームごとに持ちます。プログラムはパッケージを足すだけで使えます。

## 前提条件

- **.NET 10 以降**: パッケージは `net10.0` を対象にしています
- **対応するプラットフォーム**（下の表）

## パッケージの追加

7.4.0 から、Lindera のリリースごとにパッケージの版があります：

```bash
dotnet add package Lindera
```

パッケージの版は Lindera の版で、パッケージはその版のライブラリを持ちます。

## プラットフォーム

パッケージは、次の各プラットフォームについて、リリースの C のアーカイブのライブラリを `runtimes/<rid>/native/` に持ちます。.NET は、マシンのライブラリを設定なしに見つけます。`dotnet run` で動かすとき、ランタイム識別子を指定して publish したとき（`-r linux-x64`）、self-contained、単一ファイル、Native AOT のどれでも同じです。

| プラットフォーム | ランタイム識別子 | ライブラリ |
| --- | --- | --- |
| x86_64 の Linux（glibc 2.34 以降） | `linux-x64` | `liblindera.so` |
| arm64 の Linux（glibc 2.34 以降） | `linux-arm64` | `liblindera.so` |
| x86_64 の macOS | `osx-x64` | `liblindera.dylib` |
| arm64 の macOS | `osx-arm64` | `liblindera.dylib` |
| x86_64 の Windows | `win-x64` | `lindera.dll` |
| arm64 の Windows | `win-arm64` | `lindera.dll` |

arm64 の Windows のライブラリはパッケージに入っていますが、Lindera のテストでは動かしていません。

Linux のライブラリは glibc 2.34 以降が必要です（Ubuntu 22.04、Debian 12、RHEL 9 以降）。パッケージに musl（Alpine Linux）のライブラリはありません。Alpine では .NET が glibc 用のライブラリを選び、その読み込みに失敗します。Alpine のプログラムは、musl 向けにビルドしたライブラリを `LINDERA_LIBRARY_FILE`（下記）で使います。

## 自前のライブラリ

環境変数 `LINDERA_LIBRARY_FILE` がファイルを指していると、パッケージは自分のライブラリの代わりに、そのファイルからライブラリを読み込みます：

```bash
export LINDERA_LIBRARY_FILE=/path/to/liblindera.so
```

パッケージにライブラリの無いプラットフォームや、ソースからビルドしたライブラリ（辞書を埋め込んだものなど。[Lindera C](../lindera-c/installation.md)）に使います。読み込めないファイルは、そのファイル名を含むエラーになり、パッケージのライブラリには戻りません。ライブラリは、パッケージと同じインターフェースを持ち、パッケージの版以降である必要があります（[版](../lindera-dotnet.md#版)を参照）。

ライブラリを静的にリンクする Native AOT のプログラムは、この変数を読みません。

## 辞書の入手

パッケージのライブラリは辞書を埋め込んでいません。プログラムは、ディレクトリから辞書を読み込むか、辞書のファイルをリソースとして埋め込んで[メモリから](./dictionary_management.md#メモリ上の辞書)読み込みます。

ビルド済みの辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) のページにあります。辞書のアーカイブをダウンロードして展開します。アーカイブはディレクトリを 1 つ持ち、IPADIC なら `lindera-ipadic` です：

```bash
# 例: IPADIC 辞書をダウンロードして展開する
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d /path/to
```

辞書は `/path/to/lindera-ipadic` になり、プログラムはこれを `SetDictionary` や `Dictionary.Load` に渡します。

`embed-*` の feature 付きでソースからビルドしたライブラリは辞書を持ち、プログラムは `embedded://<name>`（例えば `embedded://ipadic`）で指します（[Feature フラグ](../lindera-c/installation.md#feature-フラグ)を参照）。

## 開発

Makefile に、このバインディングのターゲットがあります：

```bash
make format-lindera-dotnet   # dotnet format
make lint-lindera-dotnet     # dotnet format がファイルを変えるなら失敗
make test-lindera-dotnet     # cargo-c が入れたライブラリで、ビルド、テスト、パッケージ
```

`make test-lindera-dotnet` は、Lindera C のライブラリをテスト用の feature でビルドして `target/capi/stage-dotnet` に入れます。続けて、ソリューション `lindera-dotnet/Lindera.slnx` を警告をエラーにしてビルドし、そのライブラリを隣に置いてテストを流し、そのライブラリでパッケージを作って、別のプロジェクトからクイックスタートの例を動かします（`scripts/test_lindera_dotnet.sh`）。.NET SDK 10 と cargo-c（`make setup-lindera-c-tools`）が必要です。ビルドの出力は `target/dotnet` に書かれます。

テストの 1 つが、C の API の関数と定数（`lindera-c/abi/symbols.txt`、`lindera.h`）を、パッケージの宣言と照合します。C の API に増えたものは、パッケージが宣言するか、使わない理由とともに `lindera-dotnet/tests/Lindera.Tests/CApiTests.cs` に書く必要があります。

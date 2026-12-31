# インストール

Lindera Go は、Go のモジュールと、モジュールが cgo で呼び出す [Lindera C](../lindera-c.md) のライブラリからなります。モジュールは `go get` で取得します。ライブラリは、リリースのアーカイブから別にインストールし（[ライブラリ](#ライブラリ)）、その場所を go コマンドに伝えます（[プログラムのビルド](#プログラムのビルド)）。

## 前提条件

- **Go 1.26 以降**
- **C コンパイラー**（cgo が実行します）: Linux と macOS では gcc か clang、Windows では MinGW-w64 の gcc
- **pkg-config**（Linux と macOS）
- **Lindera C のライブラリ**（モジュールと同じバージョン）

## ライブラリ

7.4.0 から、各[リリース](https://github.com/lindera/lindera/releases)に、システムごとのライブラリのアーカイブ `lindera-c-<target>-<version>.zip` があります（ターゲットは[ビルド済みのアーカイブ](../lindera-c/installation.md#ビルド済みのアーカイブ)を参照）。あるバージョンのモジュールは、同じバージョンのアーカイブと組み合わせて使います。

```bash
# 例: x86_64 の Linux 向けのライブラリ
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-c-x86_64-unknown-linux-gnu-<version>.zip
unzip lindera-c-x86_64-unknown-linux-gnu-<version>.zip
```

ディレクトリは、どこに置いてもかまいません。musl の Linux 向けのアーカイブはありません。

Lindera のソースからは、[cargo-c](https://github.com/lu-zero/cargo-c) が同じファイルをインストールします。アーカイブに入っている静的ライブラリ用の pkg-config のファイルは、スクリプトが書き出します：

```bash
cargo cinstall --release -p lindera-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
scripts/write_lindera_static_pc.sh "$PWD/dist"
```

## モジュール

7.4.0 から、モジュールには Lindera のリリースごとのバージョンがあります：

```bash
go get github.com/lindera/lindera/lindera-go/v7@v<version>
```

プログラムは、モジュールをそのパスで import し、パッケージ `lindera` を使います：

```go
import (
	"fmt"
	"os"
	"strings"

	"github.com/lindera/lindera/lindera-go/v7"
)
```

パスの末尾は、Lindera のメジャーバージョンです。次のメジャーバージョンに移るプログラムは、import のパスを書き換えます。

## プログラムのビルド

### Linux と macOS

pkg-config が、アーカイブのディレクトリを通してライブラリを見つけます：

```bash
export PKG_CONFIG_PATH="$PWD/lindera-c-x86_64-unknown-linux-gnu-<version>/lib/pkgconfig"
go build
```

プログラムは静的ライブラリをリンクするので（アーカイブの `lindera-static.pc`）、単体で動きます。プログラムを動かす場所にライブラリを置く必要はありません。

ビルドタグ `lindera_dynamic` を付けると、プログラムは共有ライブラリをリンクします。このときは、起動時にローダーが探す場所に共有ライブラリが要ります。Linux では次のとおりです：

```bash
go build -tags lindera_dynamic
LD_LIBRARY_PATH="$PWD/lindera-c-x86_64-unknown-linux-gnu-<version>/lib" ./tokenize /path/to/lindera-ipadic
```

macOS では、アーカイブのライブラリの install name が `@rpath/liblindera.dylib` なので、プログラムにライブラリのディレクトリへの run path を持たせます：

```bash
CGO_LDFLAGS="-Wl,-rpath,$PWD/lindera-c-aarch64-apple-darwin-<version>/lib" go build -tags lindera_dynamic
```

### Windows

cgo は MinGW-w64 の gcc を使い、アーカイブの DLL をリンクします（アーカイブの静的ライブラリは MSVC のツールチェーン用です）。`CGO_CFLAGS` と `CGO_LDFLAGS` で、ヘッダーと DLL のディレクトリを指定します。プログラムの実行時には、DLL を `PATH` から見つけます。Git Bash では次のとおりです：

```bash
export CGO_CFLAGS="-I$PWD/lindera-c-x86_64-pc-windows-msvc-<version>/include"
export CGO_LDFLAGS="-L$PWD/lindera-c-x86_64-pc-windows-msvc-<version>/bin"
go build
PATH="$PWD/lindera-c-x86_64-pc-windows-msvc-<version>/bin:$PATH" ./tokenize.exe /path/to/lindera-ipadic
```

### そのほかの設定

ビルドタグ `lindera_flags` を付けると、パッケージはライブラリを指定せず、`CGO_CFLAGS` と `CGO_LDFLAGS` がすべてを決めます。pkg-config の無いシステムや、ライブラリが別の場所にあるときに使います。Linux で静的ライブラリをリンクする例です：

```bash
export CGO_CFLAGS="-I$PWD/dist/include"
export CGO_LDFLAGS="$PWD/dist/lib/liblindera.a -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc"
go build -tags lindera_flags
```

`liblindera.a` の後ろのライブラリは、`lindera.pc` の `Libs.private` に書かれているものです。

### ライブラリを変えた後

go コマンドは、リンクするライブラリが変わってもパッケージをビルドし直しません。別のバージョンのライブラリをインストールした後や、上の設定を変えた後は、ビルドキャッシュを消します。

```bash
go clean -cache
```

## 辞書の入手

アーカイブのライブラリは辞書を埋め込んでいません。プログラムは、ディレクトリから辞書を読み込むか、辞書のファイルを `go:embed` で埋め込んで[メモリから](./dictionary_management.md#メモリ上の辞書)読み込みます。

ビルド済み辞書は [GitHub Releases](https://github.com/lindera/lindera/releases) ページから入手できます。辞書アーカイブをダウンロードして展開してください。アーカイブにはディレクトリが 1 つ入っています（IPADIC なら `lindera-ipadic`）：

```bash
# 例: IPADIC 辞書のダウンロードと展開
curl -LO https://github.com/lindera/lindera/releases/download/v<version>/lindera-ipadic-<version>.zip
unzip lindera-ipadic-<version>.zip -d /path/to
```

辞書は `/path/to/lindera-ipadic` になります。プログラムは、このパスを `SetDictionary` か `LoadDictionary` に渡します。

ソースから `embed-*` の feature 付きでビルドしたライブラリは辞書を持ち、プログラムは `embedded://<name>`（たとえば `embedded://ipadic`）で辞書を指定します（[Feature フラグ](../lindera-c/installation.md#feature-フラグ)を参照）。

## 開発

Makefile に、このバインディングのターゲットがあります：

```bash
make format-lindera-go   # gofmt
make lint-lindera-go     # gofmt がファイルを書き換えるなら失敗する
make test-lindera-go     # cargo-c がインストールしたライブラリに対して、go vet とテストを実行する
```

`make test-lindera-go` は、Lindera C のライブラリをそのテストと同じ feature でビルドして `target/capi` の下にインストールし、`go vet`、race detector 付きのテスト、cgo の検査付きのテスト、共有ライブラリでのテスト、独立したモジュールからのクイックスタートの例のビルドと実行を行います（`scripts/test_lindera_go.sh`）。cargo-c が必要です（`make setup-lindera-c-tools`）。

テストの 1 つが、C の API の関数と定数（`lindera-c/abi/symbols.txt`、`lindera.h`）を、パッケージが使っているものと照合します。C の API に関数や定数が増えたら、パッケージで使うか、使わない理由を添えて `lindera-go/capi_test.go` に書きます。

# Lindera C

Lindera C は、Lindera 形態素解析エンジンの C の API です。クレート `lindera-c` からビルドするヘッダー（`lindera.h`）とライブラリからなります。C と C++ のプログラムから直接使えるほか、Go（cgo）や C#（P/Invoke）のように C を呼び出せる言語からも使えます。

> [!NOTE]
> この API は実験的です。Lindera のマイナーバージョンで変わることがあり、変わるときは `LINDERA_ABI_VERSION` も変わります（[バージョン](#バージョン)を参照）。できるのは、トークナイズ、辞書のメタデータとスキーマの読み書き、辞書のビルド、コーパスからの辞書の学習、係り受けのモデルの学習です。トークナイズは、1 つのテキストでも、1 回の呼び出しで複数のテキストでも、最良の結果だけでも N-best でも行え、モード、ユーザー辞書、文字フィルタとトークンフィルタを使えます。

## 特徴

- **多言語対応**: 日本語（IPADIC、IPADIC NEologd、UniDic、JUMAN、SudachiDict）、韓国語（ko-dic）、中国語（CC-CEDICT、Jieba）のテキストをトークナイズ
- **テキスト処理パイプライン**: 文字フィルタとトークンフィルタを組み合わせる。引数は JSON で渡す。単独でも適用できる
- **複数のトークナイズモード**: Normal モードと Decompose モード。Decompose モードのペナルティも設定できる
- **N-best トークナイズ**: コスト順に並んだ複数のトークナイズ候補を取得
- **ユーザー辞書**: CSV ファイルの語で辞書を拡張
- **一括のトークナイズ**: 複数のテキストを 1 回の呼び出しで、複数のスレッドでトークナイズ
- **辞書のビルド**: 辞書とユーザー辞書をソースファイルからビルド。辞書のメタデータとスキーマも扱える
- **学習**: アノテーション付きコーパスからモデルを学習し、モデルから辞書のソースファイルを書き出す。係り受けのモデルの区切りと解析器を学習する
- **係り受け解析**: トークンフィルタ `japanese_dependency` が、各トークンの文節と係り先を書き込む
- **1 つのテキストに 1 回の呼び出し**: トークナイズの結果は構造体の配列で返り、プログラムはライブラリを呼び直さずに読める
- **共有ライブラリと静的ライブラリ**、および pkg-config のファイル

## ファイル

| ファイル | 内容 |
| --- | --- |
| `lindera.h` | ヘッダー。すべての型、定数、関数 |
| `liblindera.so`（Linux）、`liblindera.dylib`（macOS）、`lindera.dll` とそのインポートライブラリ `lindera.dll.lib`（Windows） | 共有ライブラリ |
| `liblindera.a`（Linux、macOS）、`lindera.lib`（Windows） | 静的ライブラリ |
| `lindera.pc` | pkg-config のファイル。`Libs.private` に、静的ライブラリをリンクするプログラムに必要なライブラリが書かれている |

## API の規則

すべての関数が同じ規則に従います。同じ規則が `lindera.h` の冒頭にも書かれています。

### オブジェクト

オブジェクト（辞書、ユーザー辞書、メタデータ、スキーマ、フィールドの定義、モード、ペナルティ、ビルダー、トークナイザー、文字フィルタ、その結果のテキスト、トークンフィルタ、結果、学習の設定、区切りと解析器の学習の設定、エラー）は、中身を公開しない構造体で、ポインターを通して扱います。オブジェクトへのポインターを返す関数と、`out` の引数を通してポインターを書き込む関数は、オブジェクトを作ります。作られたオブジェクトは、呼び出し側が `lindera_<type>_free` で解放します。`lindera_dictionary_load` や `lindera_tokenizer_builder_build` のほか、`lindera_mode_penalty` や `lindera_dictionary_metadata` のようにコピーを返す関数も、オブジェクトを作ります。`NULL` の解放は何もしません。それ以外の関数が引数の所有権を取ることはありません。プログラムが作ったオブジェクトは、プログラムが 1 回だけ解放します。

### エラー

失敗しうる関数は `LinderaStatus` を返し、最後の引数に `LinderaError **error` を取ります。

| 状態 | 値 | 意味 |
| --- | --- | --- |
| `LINDERA_STATUS_OK` | 0 | 呼び出しが成功した |
| `LINDERA_STATUS_INVALID_ARGUMENT` | 1 | 引数が正しくない |
| `LINDERA_STATUS_DICTIONARY` | 2 | 辞書が見つからない、読み込めない、または解決できない |
| `LINDERA_STATUS_BUILD` | 3 | トークナイザーなどの部品を組み立てられない |
| `LINDERA_STATUS_IO` | 4 | 入出力の操作が失敗した |
| `LINDERA_STATUS_PARSE` | 5 | データを解析またはデコードできない |
| `LINDERA_STATUS_VALIDATION` | 6 | スキーマまたはレコードが正しくない |
| `LINDERA_STATUS_RUNTIME` | 7 | ほかのどれにも当たらない失敗 |
| `LINDERA_STATUS_PANIC` | 8 | ライブラリが panic した。ライブラリのバグである |

失敗がどの状態になるかは、Lindera が自分のエラーをどう分類するかに従います。たとえば、存在しない辞書のパスは `LINDERA_STATUS_IO` に、設定からトークナイザーを組み立てられない場合は `LINDERA_STATUS_PARSE` になります。プログラムは、`LINDERA_STATUS_OK` 以外の値をすべて失敗として扱い、メッセージを読みます。

呼び出しが失敗し、`error` が `NULL` でなければ、関数はそこにエラーのオブジェクトを格納します。`lindera_error_message` でメッセージを読み、`lindera_error_free` で解放します。状態だけが必要なプログラムは `NULL` を渡します。ライブラリはスレッドごとのエラーを保持しません。そのため、処理がスレッドの間を移るプログラム（goroutine や、スレッドプールのタスク）でも、渡されたエラーをそのまま読めます。

```c
LinderaError *error = NULL;
LinderaStatus status = lindera_tokenizer_builder_build(builder, &tokenizer, &error);
if (status != LINDERA_STATUS_OK) {
    LinderaStr message = lindera_error_message(error);
    fprintf(stderr, "%s: %.*s\n", lindera_status_name(status), (int)message.len,
            (const char *)message.ptr);
    lindera_error_free(error);
}
```

### テキスト

テキストは、ポインターと長さ（`const uint8_t *ptr, size_t len`）の組で、UTF-8 でライブラリに渡します。末尾に NUL は要らず、途中に NUL があってもかまいません。UTF-8 でないバイト列は `LINDERA_STATUS_INVALID_ARGUMENT` になります。パスもテキストとして渡します。パスの代わりにファイルの中身を受け取る関数（`*_from_bytes`）では、中身もポインターと長さの組で渡しますが、どんなバイト列でもかまいません。ライブラリは、必要な分をコピーします。

ライブラリが返すテキストは `LinderaStr`（ポインターと長さ）です。読み出した元のオブジェクトから借りているもので、そのオブジェクトを解放するまで有効です。末尾に NUL はありません。`%.*s` で表示するか、コピーして使います。NUL で終わる `const char *` になるのは、静的なテキスト（バージョンや状態の名前）だけです。

### スレッド

どのスレッドも、どのオブジェクトを使っても解放してもかまいません。`const` のポインターを取る関数は、同じオブジェクトに対して同時に呼べます。それ以外の関数（ビルダーを変更する関数と `_free` の関数）は、同時に走らないようにプログラムが排他します。

1 つのトークナイザーを複数のスレッドから同時にトークナイズに使えます。呼び出しは順番に処理されます。並列にトークナイズするには、スレッドごとにトークナイザーを作ります。[`lindera_tokenizer_clone`](./lindera-c/tokenizer_api.md#トークナイザーのコピー) が、トークナイザーのコピーを作ります。

### panic

ライブラリの中の panic が外に出ることはありません。関数は `LINDERA_STATUS_PANIC` を返し、エラーのオブジェクトに panic のメッセージが入り、プロセスは動き続けます。Rust の panic フックは、このときも標準エラー出力に 1 行を書きます。値を返す関数は、ヘッダーのコメントに書かれた値を返します。

## バージョン

| 名前 | 内容 |
| --- | --- |
| `LINDERA_VERSION_MAJOR`、`_MINOR`、`_PATCH` | ヘッダーが属する Lindera のバージョン |
| `lindera_version()` | ライブラリのバージョンのテキスト（たとえば `"1.2.3"`） |
| `lindera_version_number()` | 同じバージョンの数値。`major * 10000 + minor * 100 + patch` |
| `LINDERA_ABI_VERSION` | ヘッダーが記述するバイナリインターフェースのバージョン |
| `lindera_abi_version()` | ライブラリのバイナリインターフェースのバージョン |

`lindera_abi_version()` が `LINDERA_ABI_VERSION` を返すとき、ヘッダーとライブラリは一致しています。プログラムは起動時にこの 2 つを比べ、違う値を返すライブラリを使いません。この番号は、関数が削除されたとき、関数の引数が変わったとき、ヘッダーの構造体や定数が変わったときに変わります。関数の追加では変わりません。

ライブラリは、どのビルドでも同じ関数を持ちます。`lindera_has_feature` で、ライブラリがある feature（`"train"`、`"dependency"`、`"embed-ipadic"` など）付きでビルドされたかを調べられます。

## ドキュメント

- [インストール](./lindera-c/installation.md) -- ライブラリのビルドと、ライブラリを使うプログラムのコンパイル
- [クイックスタート](./lindera-c/quickstart.md) -- トークナイズするプログラム
- [トークナイザー API](./lindera-c/tokenizer_api.md) -- 辞書、ビルダー、トークナイザー、トークン、フィルタ
- [辞書管理](./lindera-c/dictionary_management.md) -- 辞書のビルド、メタデータ、スキーマ
- [テキスト処理パイプライン](./lindera-c/text_processing_pipeline.md) -- 文字フィルタとトークンフィルタ
- [学習](./lindera-c/training.md) -- モデルの学習と、モデルからの辞書の書き出し、係り受けのモデルの学習

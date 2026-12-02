# トークナイザー API

`lindera.h` の、トークナイズのための関数と型です。辞書、ビルダー、トークナイザー、トークンを扱います。これらに共通する規則（オブジェクトを誰が解放するか、エラーをどう返すか、テキストをどう渡すか、どのスレッドから何を呼べるか）は、[Lindera C](../lindera-c.md#api-の規則) にあります。

以下のプロトタイプでは、テキストは 2 つの引数 `const uint8_t *ptr, size_t len` の組です。`len` バイトの UTF-8 で、末尾に NUL は要りません。

## バージョンと feature

```c
const char *lindera_version(void);
uint32_t lindera_version_number(void);
uint32_t lindera_abi_version(void);
bool lindera_has_feature(const uint8_t *name, size_t name_len);
```

| 関数 | 戻り値 |
| --- | --- |
| `lindera_version` | Lindera のバージョン。NUL で終わる静的なテキスト（`"7.3.0"`） |
| `lindera_version_number` | `major * 10000 + minor * 100 + patch`（7.3.0 なら 70300） |
| `lindera_abi_version` | ライブラリのバイナリインターフェースのバージョン。`LINDERA_ABI_VERSION` と比べる |
| `lindera_has_feature` | ライブラリがその feature 付きでビルドされたか。`"train"`、`"dependency"`、`"embed-<dictionary>"`、`"embed-dependency-<dictionary>"`。feature でない名前には `false` |

## エラー

```c
void lindera_error_free(LinderaError *error);
LinderaStatus lindera_error_status(const LinderaError *error);
LinderaStr lindera_error_message(const LinderaError *error);
const char *lindera_status_name(LinderaStatus status);
```

| 関数 | 戻り値 |
| --- | --- |
| `lindera_error_status` | 失敗した呼び出しが返した状態。`NULL` には `LINDERA_STATUS_OK` |
| `lindera_error_message` | メッセージ。エラーを解放するまで有効。`NULL` には文字列なし（`ptr` が `NULL`） |
| `lindera_status_name` | 状態の名前。小文字の静的なテキストで、`"ok"`、`"invalid_argument"`、`"dictionary"`、`"build"`、`"io"`、`"parse"`、`"validation"`、`"runtime"`、`"panic"` のどれか。それ以外の値には `"unknown"` |

`lindera_error_free` はエラーを解放します。`NULL` には何もしません。

## LinderaDictionary

読み込んだ辞書です。

```c
LinderaStatus lindera_dictionary_load(const uint8_t *uri, size_t uri_len,
                                      LinderaDictionary **out, LinderaError **error);
void lindera_dictionary_free(LinderaDictionary *dictionary);
LinderaStr lindera_dictionary_metadata_name(const LinderaDictionary *dictionary);
LinderaStr lindera_dictionary_metadata_encoding(const LinderaDictionary *dictionary);
```

`lindera_dictionary_load` は、`uri` の辞書を読み込みます。指定できるのは、ビルド済み辞書のディレクトリのパスか、ライブラリに埋め込まれた辞書を指す `embedded://<name>`（たとえば `embedded://ipadic`）です。パスが存在しないときは `LINDERA_STATUS_IO` で、ライブラリがその埋め込みの辞書付きでビルドされていないときは `LINDERA_STATUS_DICTIONARY` で失敗します。

`lindera_dictionary_metadata_name` と `lindera_dictionary_metadata_encoding` は、辞書のメタデータに記録された名前（`"ipadic"`）と文字エンコーディング（`"UTF-8"`）を返します。文字列は、辞書を解放するまで有効です。

このバージョンでは、トークナイザーは辞書の URI から作り、辞書はビルダーが読み込みます。`LinderaDictionary` からトークナイザーを作る関数は、この後のバージョンで加わります。

## LinderaTokenizerBuilder

ビルダーは、トークナイザーの設定を集めます。ビルダーを変更する関数を、同じビルダーに対して同時に呼んではいけません。

### 作成と解放

```c
LinderaStatus lindera_tokenizer_builder_new(LinderaTokenizerBuilder **out, LinderaError **error);
LinderaStatus lindera_tokenizer_builder_from_file(const uint8_t *path, size_t path_len,
                                                  LinderaTokenizerBuilder **out,
                                                  LinderaError **error);
void lindera_tokenizer_builder_free(LinderaTokenizerBuilder *builder);
```

`lindera_tokenizer_builder_new` はデフォルトの設定のビルダーを作り、`lindera_tokenizer_builder_from_file` は YAML の設定ファイルからビルダーを作ります。

### 設定

次の関数はどれも `LinderaStatus` を返し、最後の引数に `LinderaError **error` を取ります。

| 関数 | 引数 | 設定する内容 |
| --- | --- | --- |
| `lindera_tokenizer_builder_set_dictionary` | `uri` | 辞書。パスか `embedded://<name>`。トークナイザーを作るときに読み込まれる |
| `lindera_tokenizer_builder_set_keep_whitespace` | `bool keep_whitespace` | 出力に空白トークンを含めるか。残した空白はラティスにも残るため、ほかのトークンがデフォルトの出力と変わることがある |
| `lindera_tokenizer_builder_set_skip_whitespace` | `bool skip_whitespace` | 空白をラティス上で読み飛ばすか。`true` は、MeCab と同様に空白の前後の語を直接接続する。`false` は、空白を独立したノードとしてラティスに残す（出力からは引き続き除外される）。空白トークンを残すときは効果がない |
| `lindera_tokenizer_builder_reset_skip_whitespace` | | その設定を取り消し、辞書のデフォルト（SudachiDict 以外は読み飛ばす）に戻す |
| `lindera_tokenizer_builder_set_break_characters` | `break_characters` | 区切り文字。未知語は区切り文字とほかの文字の境目をまたがず、decompose モードでは辞書の語もまたがない。空のテキストはこの規則を無効にし、MeCab と同じ分割になる |
| `lindera_tokenizer_builder_reset_break_characters` | | その設定を取り消し、デフォルト（`・`）に戻す |
| `lindera_tokenizer_builder_append_character_filter` | `kind`、`args_json` | 文字フィルタを追加する |
| `lindera_tokenizer_builder_append_token_filter` | `kind`、`args_json` | トークンフィルタを追加する |

`kind` はフィルタの名前で、`args_json` はその引数を表す JSON のオブジェクトです。空のテキスト（`NULL, 0`）は、引数なしを表します。JSON のオブジェクトでないテキストは `LINDERA_STATUS_INVALID_ARGUMENT` になります。フィルタは、追加した順に実行されます。フィルタが受け付けない名前や引数は、トークナイザーを作るときに報告されます。フィルタとその引数の一覧は、[フィルタ](../lindera-analysis/filters.md)にあります。

IPADIC では、区切り文字と空白の読み飛ばしは次のように働きます。

| テキスト | 設定 | トークン |
| --- | --- | --- |
| `レノン・ジョン` | デフォルト（`・` が区切り文字） | `レノン` / `・` / `ジョン` |
| `レノン・ジョン` | 空のテキストで `set_break_characters` | `レノン・ジョン` |
| `Google が 新しい` | デフォルト（空白を読み飛ばす） | `が` は助詞（`助詞`） |
| `Google が 新しい` | `set_skip_whitespace(false)` | `が` は接続詞（`接続詞`） |

### ビルド

```c
LinderaStatus lindera_tokenizer_builder_build(const LinderaTokenizerBuilder *builder,
                                              LinderaTokenizer **out, LinderaError **error);
```

設定からトークナイザーを作ります。ビルダーは変更されず、もう一度トークナイザーを作れます。作ったトークナイザーは、その後ビルダーを必要としません。辞書が設定されていないとき、辞書を読み込めないとき、設定やフィルタが正しくないときに失敗します。

## LinderaTokenizer

```c
LinderaStatus lindera_tokenizer_tokenize(const LinderaTokenizer *tokenizer,
                                         const uint8_t *text, size_t text_len,
                                         LinderaResult **out_result, LinderaTokens *out_tokens,
                                         LinderaError **error);
void lindera_tokenizer_free(LinderaTokenizer *tokenizer);
void lindera_result_free(LinderaResult *result);
```

`lindera_tokenizer_tokenize` は `text` をトークナイズします。成功すると、`out_result` に結果を格納し、`out_tokens` に書き込みます：

```c
LinderaResult *result = NULL;
LinderaTokens tokens;

if (lindera_tokenizer_tokenize(tokenizer, text, text_len, &result, &tokens, &error) ==
    LINDERA_STATUS_OK) {
    for (size_t i = 0; i < tokens.len; i++) {
        const LinderaToken *token = &tokens.tokens[i];
        /* ... */
    }
    lindera_result_free(result);
}
```

`tokens` が指すもの（トークン、その詳細情報、その文字列）はすべて結果に属し、`lindera_result_free` まで有効です。プログラムは結果を 1 回だけ解放します。結果は、トークナイザーを解放した後も有効です。トークンの無いテキストは、`len` が 0 の結果になります。失敗したときは、`*out_result` が `NULL`、`out_tokens->len` が 0 になります。

同じトークナイザーに対して、複数のスレッドから同時に `lindera_tokenizer_tokenize` を呼べます。呼び出しは順番に処理されます。

### LinderaTokens

| フィールド | 型 | 内容 |
| --- | --- | --- |
| `tokens` | `const LinderaToken *` | トークン。テキストの順に並ぶ。`len` が 0 のときは `NULL` |
| `len` | `size_t` | トークンの数 |
| `arena` | `LinderaStr` | これらのトークンのすべての文字列が指している、1 つのバイト列。文字列をコピーするプログラムは、このバイト列を 1 回コピーし、各文字列を `arena.ptr` からの距離で見つけられる |

### LinderaToken

| フィールド | 型 | 内容 |
| --- | --- | --- |
| `surface` | `LinderaStr` | 表層形 |
| `byte_start` | `size_t` | テキストでの開始バイト位置 |
| `byte_end` | `size_t` | テキストでの終了バイト位置（この位置を含まない） |
| `position` | `size_t` | トークンの並びの中での位置。0 から |
| `details` | `const LinderaStr *` | 詳細情報。辞書でのその語のフィールド（品詞、読みなど） |
| `details_len` | `size_t` | 詳細情報の数 |
| `dependency` | `const LinderaTokenDependency *` | トークンの係り受け。トークンフィルタ `japanese_dependency` が書き込んでいなければ `NULL` |
| `word_id` | `uint32_t` | 辞書での語の ID |
| `flags` | `uint32_t` | ビットの集まり。語が辞書に無いとき、`LINDERA_TOKEN_FLAG_UNKNOWN` が立つ |

辞書に無い語の詳細情報は、未知語の定義の中の、その語に当たる行です（IPADIC でのカタカナの語なら `名詞,一般,*,*,*,*,*,*,*`）。

### LinderaTokenDependency

トークンフィルタ `japanese_dependency` が書き込む内容です。トークンの文節と、その文節の係り先の文節を表します。フィルタとモデルについては、[トークンフィルター](../lindera-dependency/token_filter.md)を参照してください。

| フィールド | 型 | 内容 |
| --- | --- | --- |
| `score` | `double` | 文節を係り先に付けた判断のスコア |
| `sentence` | `uint32_t` | テキストの中での文の番号。0 から |
| `bunsetsu` | `uint32_t` | 文の中での、そのトークンの文節の番号。0 から |
| `head` | `uint32_t` | その文節の係り先の文節の番号。文の最後の文節では `LINDERA_NO_HEAD` |
| `role` | `LinderaBunsetsuRole` | 文節の中でのトークンの役割。`LINDERA_BUNSETSU_ROLE_HEAD`、`_FUNCTION`、`_HEAD_FUNCTION`、`_OTHER` のどれか |

`lindera_bunsetsu_role_name` は、役割の名前を静的なテキストで返します。`"head"`、`"function"`、`"head_function"`、`"other"` のどれかです。

フィルタは、モデルファイルのパスを引数に取ります：

```c
static const char kind[] = "japanese_dependency";
static const char args[] = "{\"model\":\"/path/to/ipadic.model\"}";

lindera_tokenizer_builder_append_token_filter(builder, (const uint8_t *)kind, strlen(kind),
                                              (const uint8_t *)args, strlen(args), &error);
```

## 構造体の配置

`LinderaStr`、`LinderaToken`、`LinderaTokenDependency`、`LinderaTokens` の配置は固定で、バイナリインターフェースの一部です。ほかの言語のプログラムは、これらをオフセットで読みます。64 ビットのシステムでは、大きさは順に 16、72、24、32 バイトです。配置が変わると、`LINDERA_ABI_VERSION` が変わります。

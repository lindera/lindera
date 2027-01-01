# トークナイザー API

`lindera.h` の、トークナイズのための関数と型です。辞書とユーザー辞書、モード、ビルダー、トークナイザー、トークン、単独で使うフィルタを扱います。これらに共通する規則（オブジェクトを誰が解放するか、エラーをどう返すか、テキストをどう渡すか、どのスレッドから何を呼べるか）は、[Lindera C](../lindera-c.md#api-の規則) にあります。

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
| `lindera_version` | Lindera のバージョン。NUL で終わる静的なテキスト（たとえば `"1.2.3"`） |
| `lindera_version_number` | `major * 10000 + minor * 100 + patch`（1.2.3 なら 10203） |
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

`lindera_dictionary_load` は、`uri` の辞書を読み込みます。指定できるのは、ビルド済み辞書のディレクトリのパスか、ライブラリに埋め込まれた辞書を指す `embedded://<name>`（たとえば `embedded://ipadic`）です。パスが存在しないときは `LINDERA_STATUS_IO` で、ライブラリがその埋め込みの辞書付きでビルドされていないときは `LINDERA_STATUS_DICTIONARY` で失敗します。辞書のファイルをメモリに持つプログラムは、`lindera_dictionary_load_from_bytes` で読み込みます（[メモリ上の辞書](./dictionary_management.md#メモリ上の辞書) を参照）。

`lindera_dictionary_metadata_name` と `lindera_dictionary_metadata_encoding` は、辞書のメタデータに記録された名前（`"ipadic"`）と文字エンコーディング（`"UTF-8"`）を返します。文字列は、辞書を解放するまで有効です。

読み込んだ辞書からは、[`lindera_tokenizer_new`](#辞書からのトークナイザー) でトークナイザーを作れます。[ビルダー](#設定)に渡せば、フィルタ付きのトークナイザーも作れます。ユーザー辞書も、読み込んだ辞書に対して読み込みます。辞書のメタデータの全体（`lindera_dictionary_metadata`）とスキーマ、辞書のビルドは、[辞書管理](./dictionary_management.md) にあります。

## LinderaUserDictionary

ユーザー辞書です。辞書の語に、プログラムが語を足します。

```c
LinderaStatus lindera_user_dictionary_load_for(const uint8_t *uri, size_t uri_len,
                                               const LinderaDictionary *dictionary,
                                               LinderaUserDictionary **out,
                                               LinderaError **error);
void lindera_user_dictionary_free(LinderaUserDictionary *user_dictionary);
```

`lindera_user_dictionary_load_for` は、`uri` のファイルを `dictionary` 用に読み込みます。`.csv` のファイルは、辞書のメタデータでビルドされ、辞書の連接コスト行列と照合されます。`.bin` のファイルは、前にビルドしたユーザー辞書です。CSV の中に辞書が持てない行があると呼び出しは失敗し、メッセージに行と表層形が入ります（`line 2 (surface: '東京スカイツリー')`）。

いちばん簡単な CSV の 1 行は、表層形、品詞、読みです：

```csv
東京スカイツリー,カスタム名詞,トウキョウスカイツリー
```

これを読み込むと、`東京スカイツリー` は 1 つのトークンになり、その最初の詳細情報は `カスタム名詞` です。

ユーザー辞書を `.bin` のファイルにビルドする方法と、辞書の代わりにメタデータで読み込む方法（`lindera_user_dictionary_load`）は、[辞書管理](./dictionary_management.md#ユーザー辞書のビルド) にあります。[メモリから](./dictionary_management.md#メモリ上の辞書)読み込む関数も、同じページにあります。

## LinderaPenalty と LinderaMode

トークナイザーは、normal モードか decompose モードで動きます。decompose モードは、長い語よりも、その語を構成する短い語を優先します。decompose モードにはペナルティがあります。しきい値より文字数の多い語には、超えた 1 文字ごとにペナルティのコストが加わり、漢字だけの語には専用のしきい値とペナルティがあります。

```c
LinderaPenalty *lindera_penalty_new(void);
void lindera_penalty_free(LinderaPenalty *penalty);

LinderaMode *lindera_mode_normal(void);
LinderaMode *lindera_mode_decompose(const LinderaPenalty *penalty);
LinderaStatus lindera_mode_from_str(const uint8_t *name, size_t name_len, LinderaMode **out,
                                    LinderaError **error);
void lindera_mode_free(LinderaMode *mode);
```

`lindera_penalty_new` は、デフォルトの値のペナルティを作ります。それぞれの値に、読み出す関数 `lindera_penalty_<value>` と、設定する関数 `lindera_penalty_set_<value>` があります。設定する関数は `LinderaStatus` を返します。

| 値 | 型 | デフォルト | 内容 |
| --- | --- | --- | --- |
| `kanji_penalty_length_threshold` | `size_t` | 2 | 漢字だけの語にペナルティがかかり始める文字数 |
| `kanji_penalty_length_penalty` | `int32_t` | 3000 | その語の、しきい値を超えた 1 文字ごとのコスト |
| `other_penalty_length_threshold` | `size_t` | 7 | それ以外の語にペナルティがかかり始める文字数 |
| `other_penalty_length_penalty` | `int32_t` | 1700 | その語の、しきい値を超えた 1 文字ごとのコスト |

`lindera_mode_normal` は normal モードを、`lindera_mode_decompose` は `penalty` のコピーを持つ decompose モードを作ります。`NULL` はデフォルトのペナルティです。`lindera_mode_from_str` は、名前（`"normal"` か `"decompose"`。後者はデフォルトのペナルティ）に当たるモードを作ります。それ以外の名前は `LINDERA_STATUS_INVALID_ARGUMENT` になります。

| 関数 | 戻り値 |
| --- | --- |
| `lindera_mode_name` | `"normal"` か `"decompose"`。静的なテキスト。`NULL` には `NULL` |
| `lindera_mode_penalty` | decompose モードのペナルティのコピー。呼び出し側が `lindera_penalty_free` で解放する。normal モードには `NULL` |
| `lindera_mode_is_normal`、`lindera_mode_is_decompose` | そのモードかどうか |
| `lindera_mode_equals` | 2 つのモードが、どちらも normal か、同じペナルティの decompose か |

IPADIC では、`関西国際空港限定トートバッグ` は次のようになります。

| モード | トークン |
| --- | --- |
| Normal | `関西国際空港` / `限定` / `トートバッグ` |
| Decompose（デフォルトのペナルティ） | `関西` / `国際` / `空港` / `限定` / `トートバッグ` |
| Decompose（`other_penalty_length_threshold` が 4、`other_penalty_length_penalty` が 3000） | `関西` / `国際` / `空港` / `限定` / `トー` / `トバッグ` |
| Decompose（2 つのペナルティが 0） | `関西国際空港` / `限定` / `トートバッグ` |

## LinderaTokenizerBuilder

ビルダーは、トークナイザーの設定を集めます。ビルダーを変更する関数を、同じビルダーに対して同時に呼んではいけません。

### 作成と解放

```c
LinderaStatus lindera_tokenizer_builder_new(LinderaTokenizerBuilder **out, LinderaError **error);
LinderaStatus lindera_tokenizer_builder_from_file(const uint8_t *path, size_t path_len,
                                                  LinderaTokenizerBuilder **out,
                                                  LinderaError **error);
LinderaStatus lindera_tokenizer_builder_from_config(const uint8_t *config_json,
                                                    size_t config_json_len,
                                                    LinderaTokenizerBuilder **out,
                                                    LinderaError **error);
void lindera_tokenizer_builder_free(LinderaTokenizerBuilder *builder);
```

`lindera_tokenizer_builder_new` は、デフォルトの設定か、環境変数 [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) が指すファイルの設定のビルダーを作ります。`lindera_tokenizer_builder_from_file` は YAML の設定ファイルからビルダーを作ります。

`lindera_tokenizer_builder_from_config` は、環境変数を読まずに、渡した設定からビルダーを作ります。`config_json` は、[設定ファイル](../lindera-analysis/configuration.md)と同じ内容の JSON のオブジェクトで、たとえば `{"segmenter":{"dictionary":"embedded://ipadic"},"token_filters":[{"kind":"lowercase"}]}` です。空のテキストか `{}` を渡すと、何も設定していないビルダーになります。ライブラリの中では、環境によってトークンが変わらないように、`lindera_tokenizer_builder_new` ではなくこれを使ってください。テキストか、その中の `segmenter` が JSON のオブジェクトでないときは `LINDERA_STATUS_INVALID_ARGUMENT` を返します。辞書・モード・フィルタの間違いは、トークナイザーを作るときに報告されます。綴りの違うキーなど、そのほかの間違いは、標準エラー出力に警告が出ます。詳しくは[コードで渡す設定](../lindera-analysis/configuration.md#コードで渡す設定)と[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

### 設定

次の関数はどれも `LinderaStatus` を返し、最後の引数に `LinderaError **error` を取ります。

| 関数 | 引数 | 設定する内容 |
| --- | --- | --- |
| `lindera_tokenizer_builder_set_dictionary` | `uri` | 辞書。パスか `embedded://<name>`。トークナイザーを作るときに読み込まれる |
| `lindera_tokenizer_builder_set_dictionary_instance` | `const LinderaDictionary *dictionary` | 読み込んだ辞書。先に設定した辞書と入れ替わる |
| `lindera_tokenizer_builder_set_mode` | `const LinderaMode *mode` | モード。ビルダーがコピーを持つ。デフォルトは normal モード |
| `lindera_tokenizer_builder_set_user_dictionary` | `uri` | ユーザー辞書。`.csv` か `.bin` のファイルのパス。トークナイザーを作るときに読み込まれる |
| `lindera_tokenizer_builder_set_user_dictionary_instance` | `const LinderaUserDictionary *user_dictionary` | 読み込んだユーザー辞書。先に設定したユーザー辞書と入れ替わる |
| `lindera_tokenizer_builder_set_space_penalty` | `json` | 左側空白ペナルティ（韓国語）を表す JSON のテキスト。`null` か空のテキストはデフォルト（辞書が同梱するルールがあれば、それ）、`false` はペナルティなし、`true` は辞書のルール（辞書が同梱している必要がある）、`{"rules":[{"pos":["JKS"],"cost":6000}]}` のようなオブジェクトは、そのルール |
| `lindera_tokenizer_builder_set_keep_whitespace` | `bool keep_whitespace` | 出力に空白トークンを含めるか。残した空白はラティスにも残るため、ほかのトークンがデフォルトの出力と変わることがある |
| `lindera_tokenizer_builder_set_skip_whitespace` | `bool skip_whitespace` | 空白をラティス上で読み飛ばすか。`true` は、MeCab と同様に空白の前後の語を直接接続する。`false` は、空白を独立したノードとしてラティスに残す（出力からは引き続き除外される）。空白トークンを残すときは効果がない |
| `lindera_tokenizer_builder_reset_skip_whitespace` | | その設定を取り消し、辞書のデフォルト（SudachiDict 以外は読み飛ばす）に戻す |
| `lindera_tokenizer_builder_set_break_characters` | `break_characters` | 区切り文字。未知語は区切り文字とほかの文字の境目をまたがず、decompose モードでは辞書の語もまたがない。空のテキストはこの規則を無効にし、MeCab と同じ分割になる |
| `lindera_tokenizer_builder_reset_break_characters` | | その設定を取り消し、デフォルト（`・`）に戻す |
| `lindera_tokenizer_builder_append_character_filter` | `kind`、`args_json` | 文字フィルタを追加する |
| `lindera_tokenizer_builder_append_character_filter_instance` | `const LinderaCharacterFilter *filter` | 作成済みの文字フィルタを追加する |
| `lindera_tokenizer_builder_append_token_filter` | `kind`、`args_json` | トークンフィルタを追加する |
| `lindera_tokenizer_builder_append_token_filter_instance` | `const LinderaTokenFilter *filter` | 作成済みのトークンフィルタを追加する |

`kind` はフィルタの名前で、`args_json` はその引数を表す JSON のオブジェクトです。空のテキスト（`NULL, 0`）は、引数なしを表します。JSON のオブジェクトでないテキストは `LINDERA_STATUS_INVALID_ARGUMENT` になります。フィルタは、追加した順に実行されます。フィルタでない名前と、フィルタが処理できない引数は、トークナイザーを作るときに報告されます。フィルタが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。フィルタの使い方の例は[テキスト処理パイプライン](./text_processing_pipeline.md)に、すべてのフィルタとその引数の一覧は[フィルタ](../lindera-analysis/filters.md)にあります。

`_instance` で終わる関数は、プログラムが作ったオブジェクト（[`LinderaDictionary`](#linderadictionary)、[`LinderaUserDictionary`](#linderauserdictionary)、[`LinderaCharacterFilter`](#linderacharacterfilter)、[`LinderaTokenFilter`](#linderatokenfilter)）を受け取ります。ビルダーは、オブジェクトから必要なものを受け取ります。オブジェクトは、ビルダーとトークナイザーの解放の前でも後でも、プログラムが解放します。辞書がもう一度読み込まれることはありません。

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

### 辞書からのトークナイザー

```c
LinderaStatus lindera_tokenizer_new(const LinderaDictionary *dictionary, const LinderaMode *mode,
                                    const LinderaUserDictionary *user_dictionary,
                                    const uint8_t *space_penalty_json,
                                    size_t space_penalty_json_len, LinderaTokenizer **out,
                                    LinderaError **error);
```

読み込んだ辞書から、ビルダーを使わずにトークナイザーを作ります。`mode` はモードで、`NULL` は normal モードです。`user_dictionary` はユーザー辞書で、`NULL` はユーザー辞書なしです。`space_penalty_json` は左側空白ペナルティで、`lindera_tokenizer_builder_set_space_penalty` と同じ形式で渡します。空のテキスト（`NULL, 0`）は辞書のデフォルトです。トークナイザーは 3 つのオブジェクトから必要なものを受け取るので、プログラムは、トークナイザーの解放の前でも後でも、これらを解放できます。

この方法で作ったトークナイザーにはフィルタがありません。フィルタ付きのトークナイザーは、ビルダーで作ります。

```c
LinderaDictionary *dictionary = NULL;
LinderaMode *mode = lindera_mode_decompose(NULL);
LinderaTokenizer *tokenizer = NULL;

lindera_dictionary_load(uri, uri_len, &dictionary, &error);
lindera_tokenizer_new(dictionary, mode, NULL, NULL, 0, &tokenizer, &error);
lindera_mode_free(mode);
lindera_dictionary_free(dictionary);
```

### トークナイザーのコピー

```c
LinderaStatus lindera_tokenizer_clone(const LinderaTokenizer *tokenizer, LinderaTokenizer **out,
                                      LinderaError **error);
```

同じ辞書、モード、フィルタ、設定を持ち、同じトークンを返すトークナイザーを作ります。1 つのトークナイザーへの呼び出しは順番に処理されるので、並列にトークナイズするスレッドには、それぞれのトークナイザーが要ります。コピーは、辞書を読み込み直さずに作れるトークナイザーです。コピーは、元のトークナイザーの辞書を共有し、ユーザー辞書の写しを持ちます。プログラムは、2 つのそれぞれを `lindera_tokenizer_free` で解放します。順序は問いません。

```c
LinderaTokenizer *copy = NULL;

/* One for each thread. */
lindera_tokenizer_clone(tokenizer, &copy, &error);
/* ... */
lindera_tokenizer_free(copy);
```

### トークナイズ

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

同じトークナイザーに対して、複数のスレッドから同時に `lindera_tokenizer_tokenize` を呼べます。呼び出しは順番に処理されます。並列にトークナイズするには、スレッドごとに[コピー](#トークナイザーのコピー)を持たせます。

### そのほかの形

どの形も、結果を 1 つ返し、構造体を 1 つ書き込みます。結果はすべての配列を所有し、`lindera_result_free` で 1 回だけ解放します。失敗したときは、結果が `NULL`、構造体の `len` が 0 になります。

| 関数 | トークナイザーの後の引数 | 書き込む構造体 |
| --- | --- | --- |
| `lindera_tokenizer_tokenize` | `text` | `LinderaTokens` |
| `lindera_tokenizer_tokenize_surfaces` | `text` | `LinderaSurfaces` |
| `lindera_tokenizer_tokenize_nbest` | `text`、`size_t n`、`bool unique`、`const int64_t *cost_threshold` | `LinderaNbest` |
| `lindera_tokenizer_tokenize_batch` | `const LinderaStr *texts`、`size_t texts_len`、`size_t max_threads` | `LinderaTokensBatch` |
| `lindera_tokenizer_tokenize_surfaces_batch` | `texts`、`texts_len`、`max_threads` | `LinderaSurfacesBatch` |
| `lindera_tokenizer_tokenize_nbest_batch` | `texts`、`texts_len`、`n`、`unique`、`cost_threshold`、`max_threads` | `LinderaNbestBatch` |

どの関数も、最後の 3 つの引数に、`LinderaResult **out_result`、書き込む構造体へのポインター、`LinderaError **error` を取ります。

**表層形だけ。** `lindera_tokenizer_tokenize_surfaces` は、各トークンの表層形と位置を、詳細情報なしで返します。語だけが必要で品詞は要らないプログラム向けの、速い方法です。表層形は、`lindera_tokenizer_tokenize` が返すものと同じです。

**N-best。** `lindera_tokenizer_tokenize_nbest` は、最大 `n` 個のトークナイズを、最良のものから順に、それぞれのコストと一緒に返します。`unique` は、前に出たものと語の境界が同じトークナイズを除きます。`cost_threshold` は `NULL` か、数値へのポインターです。最良のものより、その数値を超えて高いコストのトークナイズは除かれます。

```c
LinderaResult *result = NULL;
LinderaNbest nbest;

if (lindera_tokenizer_tokenize_nbest(tokenizer, text, text_len, 3, false, NULL, &result, &nbest,
                                     &error) == LINDERA_STATUS_OK) {
    for (size_t i = 0; i < nbest.len; i++) {
        const LinderaNbestResult *candidate = &nbest.results[i];
        /* candidate->cost, and candidate->tokens.tokens[j] for j < candidate->tokens.len */
    }
    lindera_result_free(result);
}
```

**複数のテキスト。** 一括の形は、`texts_len` 個のテキストのそれぞれを、1 つのテキスト用の形と同じようにトークナイズします。使うスレッドは最大 `max_threads` 個で、0 はシステムが報告するスレッド数です。`texts[i]` は `LinderaStr`（ポインターと長さ）です。スレッドは、テキストのトークンを結果の形に詰めるところまで行い、呼び出したスレッドが、それらを結果の 1 つのブロックにつなぎます。書き込まれる構造体は、`texts` の順に、テキストごとの要素を 1 つずつ持ちます。その順で最初に失敗したテキストが、呼び出しを失敗させます。

```c
LinderaStr texts[2] = {{first, first_len}, {second, second_len}};
LinderaResult *result = NULL;
LinderaTokensBatch batch;

if (lindera_tokenizer_tokenize_batch(tokenizer, texts, 2, 0, &result, &batch, &error) ==
    LINDERA_STATUS_OK) {
    for (size_t i = 0; i < batch.len; i++) {
        const LinderaTokens *tokens = &batch.texts[i];
        /* tokens->tokens[j] for j < tokens->len */
    }
    lindera_result_free(result);
}
```

### LinderaTokens

| フィールド | 型 | 内容 |
| --- | --- | --- |
| `tokens` | `const LinderaToken *` | トークン。テキストの順に並ぶ。`len` が 0 のときは `NULL` |
| `len` | `size_t` | トークンの数 |
| `arena` | `LinderaStr` | 結果のすべての文字列が指している、1 つのバイト列。文字列をコピーするプログラムは、このバイト列を 1 回コピーし、各文字列を `arena.ptr` からの距離で見つけられる。1 つの結果のリスト（一括のテキスト、N-best のトークナイズ）は同じバイト列を返し、1 つのリストのバイトはその中でひと続きに並ぶ |

### LinderaToken

| フィールド | 型 | 内容 |
| --- | --- | --- |
| `surface` | `LinderaStr` | 表層形 |
| `byte_start` | `size_t` | テキストでの開始バイト位置 |
| `byte_end` | `size_t` | テキストでの終了バイト位置（この位置を含まない） |
| `position` | `size_t` | トークンの並びの中での位置。0 から |
| `position_length` | `size_t` | トークンが占める位置の数。ふつうは 1 で、トークンフィルタが複数のトークンから作ったトークンと、部分と一緒に残したトークンでは 2 以上になる |
| `details` | `const LinderaStr *` | 詳細情報。辞書でのその語のフィールド（品詞、読みなど） |
| `details_len` | `size_t` | 詳細情報の数 |
| `dependency` | `const LinderaTokenDependency *` | トークンの係り受け。トークンフィルタ `japanese_dependency` が書き込んでいなければ `NULL` |
| `word_id` | `uint32_t` | 辞書での語の ID |
| `flags` | `uint32_t` | ビットの集まり。語が辞書に無いとき、`LINDERA_TOKEN_FLAG_UNKNOWN` が立つ |

辞書に無い語の詳細情報は、未知語の定義の中の、その語に当たる行です（IPADIC でのカタカナの語なら `名詞,一般,*,*,*,*,*,*,*`）。

### LinderaSurfaces と LinderaSurface

`LinderaSurfaces` は、`LinderaTokens` と同じく、`surfaces`（`const LinderaSurface *`。`len` が 0 のときは `NULL`）、`len`、`arena` を持ちます。

| `LinderaSurface` のフィールド | 型 | 内容 |
| --- | --- | --- |
| `surface` | `LinderaStr` | 表層形 |
| `byte_start` | `size_t` | テキストでの開始バイト位置 |
| `byte_end` | `size_t` | テキストでの終了バイト位置（この位置を含まない） |

### LinderaNbest と LinderaNbestResult

`LinderaNbest` は、`results`（`const LinderaNbestResult *`。`len` が 0 のときは `NULL`）と `len` を持ちます。

| `LinderaNbestResult` のフィールド | 型 | 内容 |
| --- | --- | --- |
| `tokens` | `LinderaTokens` | このトークナイズのトークン |
| `cost` | `int64_t` | そのコスト。低いほど良い |

### 一括の結果

`LinderaTokensBatch`、`LinderaSurfacesBatch`、`LinderaNbestBatch` は、`texts` と `len` を持ちます。`texts[i]` は、テキスト `i` の `LinderaTokens`、`LinderaSurfaces`、`LinderaNbest` です。`len` が 0 のとき、`texts` は `NULL` です。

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

## LinderaCharacterFilter

単独で使える文字フィルタです。部品を組み合わせたプログラムは、[フィルタを単独で使う](./text_processing_pipeline.md#フィルタを単独で使う)にあります。

```c
LinderaStatus lindera_character_filter_new(const uint8_t *kind, size_t kind_len,
                                           const uint8_t *args_json, size_t args_json_len,
                                           LinderaCharacterFilter **out, LinderaError **error);
LinderaStatus lindera_character_filter_apply(const LinderaCharacterFilter *filter,
                                             const uint8_t *text, size_t text_len,
                                             LinderaFilteredText **out, LinderaError **error);
void lindera_character_filter_free(LinderaCharacterFilter *filter);
```

`lindera_character_filter_new` は、名前と引数からフィルタを作ります。どちらも `lindera_tokenizer_builder_append_character_filter` に渡すものと同じです。文字フィルタに無い名前と、フィルタが処理できない引数は、ここで失敗します。`lindera_character_filter_apply` は、フィルタをテキストに適用し、結果のテキストのオブジェクトを `out` に書き込みます。

フィルタは、作った後に変わりません。1 つのフィルタを、いくつのテキストにも、同時に複数のスレッドからも、複数のビルダーでも使えます。

## LinderaFilteredText

文字フィルタをテキストに適用した結果です。元のフィルタもテキストも、その後は必要としません。

```c
LinderaStr lindera_filtered_text_text(const LinderaFilteredText *filtered_text);
size_t lindera_filtered_text_correct_start_offset(const LinderaFilteredText *filtered_text,
                                                  size_t offset);
size_t lindera_filtered_text_correct_end_offset(const LinderaFilteredText *filtered_text,
                                                size_t offset);
LinderaOffsetCorrections
lindera_filtered_text_corrections(const LinderaFilteredText *filtered_text);
LinderaStatus
lindera_filtered_text_corrections_utf16(const LinderaFilteredText *filtered_text,
                                        const uint8_t *original, size_t original_len,
                                        LinderaOffsetCorrections *out, LinderaError **error);
void lindera_filtered_text_free(LinderaFilteredText *filtered_text);
```

| 関数 | 戻り値 |
| --- | --- |
| `lindera_filtered_text_text` | フィルタを適用したテキスト。オブジェクトを解放するまで有効。`NULL` には文字列なし（`ptr` が `NULL`） |
| `lindera_filtered_text_correct_start_offset` | フィルタを適用した後のテキストでのトークンの始まりが、適用する前のテキストのどこに当たるか。どちらも、トークンの `byte_start` と同じくバイト単位。末尾より後ろの位置は、末尾として扱う。`NULL` には 0 |
| `lindera_filtered_text_correct_end_offset` | 同じことを、トークンの終わりを直すときに使う。2 つの結果が違うのは、フィルタが文字を消したところ（[トークンの始まりと終わり](../concepts/filters_in_each_language.md#トークンの始まりと終わり)を参照） |
| `lindera_filtered_text_corrections` | 同じ対応を表にしたもの（下で説明）。オブジェクトを解放するまで有効。`NULL` には要素なし |
| `lindera_filtered_text_corrections_utf16` | 状態。`out` に、UTF-16 のコード単位の表（下で説明）を書き込む。オブジェクトを解放するまで有効 |

```c
static const char kind[] = "unicode_normalize";
static const char args[] = "{\"kind\":\"nfkc\"}";
static const char text[] = "㍿の本";
LinderaCharacterFilter *normalize = NULL;
LinderaFilteredText *filtered = NULL;

lindera_character_filter_new((const uint8_t *)kind, strlen(kind), (const uint8_t *)args, strlen(args),
                             &normalize, &error);
lindera_character_filter_apply(normalize, (const uint8_t *)text, strlen(text), &filtered, &error);
/* lindera_filtered_text_text(filtered) は 株式会社の本、
 * lindera_filtered_text_correct_end_offset(filtered, 12) は 3 */
```

`株式会社` は適用した後のテキストの 0〜12 バイト、`㍿` は適用する前のテキストの 0〜3 バイトなので、終わりの位置 12 は 3 に直ります。

表は、ほかの言語のバインディングのように、結果のテキストをライブラリの外にコピーし、位置をライブラリなしで直すプログラムのためのものです。`LinderaOffsetCorrections` は、要素の配列（`corrections`）と要素の数（`len`）を持ちます。

| `LinderaOffsetCorrection` のフィールド | 型 | 内容 |
| --- | --- | --- |
| `offset` | `size_t` | フィルタを適用した後のテキストの、どの位置からこの要素を使うか |
| `start` | `size_t` | そこからトークンが始まるときに、適用する前のテキストで当たる位置 |
| `end` | `size_t` | そこでトークンが終わるときに、適用する前のテキストで当たる位置。フィルタが文字を消したところでは、`start` より小さい。UTF-16 では、`start` より大きいこともある |

ある位置には、`offset` がその位置以下の要素のうち、最後のものを使います。直した位置は、トークンの始まりなら `start` に、終わりなら `end` に、位置と `offset` の差を足したものです。末尾より後ろの位置は、先に末尾に置き換えてください。

`lindera_filtered_text_corrections_utf16` は、文字列を UTF-16 で数えるプログラムのための表を渡します。`original` は、フィルタを適用する前のテキストです。オブジェクトはこのテキストを持っていないので、渡す必要があります。UTF-16 では文字の途中を指せません。そのため、フィルタが 1 文字を複数の文字に置き換えたところでは、その文字の間から始まるトークンの始まりを元の文字の始まりに、終わりを元の文字の終わりに動かします。

## LinderaTokenFilter

単独で使えるトークンフィルタです。`LinderaCharacterFilter` と同じく、作った後に変わりません。

```c
LinderaStatus lindera_token_filter_new(const uint8_t *kind, size_t kind_len,
                                       const uint8_t *args_json, size_t args_json_len,
                                       LinderaTokenFilter **out, LinderaError **error);
LinderaStatus lindera_token_filter_apply(const LinderaTokenFilter *filter,
                                         const LinderaToken *tokens, size_t tokens_len,
                                         const LinderaDictionary *dictionary,
                                         LinderaResult **out_result, LinderaTokens *out_tokens,
                                         LinderaError **error);
void lindera_token_filter_free(LinderaTokenFilter *filter);
```

`lindera_token_filter_new` は、名前と引数からフィルタを作ります。どちらも `lindera_tokenizer_builder_append_token_filter` に渡すものと同じです。トークンフィルタに無い名前と、フィルタが処理できない引数は、ここで失敗します。`japanese_dependency` の `model` のようなファイルを読み込めないときも、ここで失敗します。

`lindera_token_filter_apply` は、テキストの順に並んだ `tokens_len` 個のトークンにフィルタを適用し、`lindera_tokenizer_tokenize` と同じように、結果とそのトークンを書き込みます。`dictionary` は、トークンの辞書です。フィルタは、詳細情報のフィールドの名前を決めるスキーマと、辞書の名前を読みます。語は引きません。渡したトークンと、それが指すものは、呼び出しの間だけ読まれ、変わりません。新しい結果は、持っているものをすべてコピーとして持つので、呼び出しの後は、渡したトークンを必要としません。

渡すトークンは、結果のトークン（`tokens.tokens` と `tokens.len`）でも、プログラムが値を入れたトークンでもかまいません。プログラムが値を入れるときの規則は、次のとおりです。

- `position_length` は 1 以上にする。ほかのフィールドは、0 か `NULL` のままでもよい
- 文字列は UTF-8 で、末尾の NUL は要らない。`flags` は 0 か `LINDERA_TOKEN_FLAG_UNKNOWN` にする
- `byte_end` は `byte_start` より小さくしない。フィルタは、位置が表層形の長さと合わなくても、そのまま引き継ぐ

この規則に反するトークンや、`role` が定数のどれでもないトークンがあると、`LINDERA_STATUS_INVALID_ARGUMENT` で失敗します。メッセージには、そのトークンの番号が入ります。

```c
LinderaStr details[4] = {
    {(const uint8_t *)"名詞", 6}, {(const uint8_t *)"数", 3},
    {(const uint8_t *)"*", 1},    {(const uint8_t *)"*", 1},
};
LinderaToken token;

/* 値を入れないフィールドは、0 か NULL になる */
memset(&token, 0, sizeof(token));
token.surface.ptr = (const uint8_t *)"一〇";
token.surface.len = 6;
token.byte_end = 6;
token.position_length = 1;
token.details = details;
token.details_len = 4;

/* トークンと文字列は、呼び出しから戻るまで残しておく */
lindera_token_filter_apply(filter, &token, 1, dictionary, &result, &tokens, &error);
```

### UTF-16 での位置

ほかの言語のバインディングのように、文字列を UTF-16 で数えるプログラムは、トークンの UTF-16 での位置を、バイト単位の位置と並べて渡します。

```c
#define LINDERA_NO_OFFSET ~(size_t)0

typedef struct LinderaUtf16Range { size_t start; size_t end; } LinderaUtf16Range;
typedef struct LinderaUtf16Tokens {
    LinderaTokens tokens;
    const LinderaUtf16Range *ranges;
} LinderaUtf16Tokens;

LinderaStatus lindera_token_filter_apply_utf16(const LinderaTokenFilter *filter,
                                               const LinderaToken *tokens,
                                               const LinderaUtf16Range *ranges, size_t tokens_len,
                                               const LinderaDictionary *dictionary,
                                               LinderaResult **out_result,
                                               LinderaUtf16Tokens *out_tokens,
                                               LinderaError **error);
```

`ranges` は、各トークンの位置の配列（`tokens_len` 個）です。`out_tokens->ranges` には、結果の各トークンの位置が入ります。フィルタの結果は `lindera_token_filter_apply` と同じで、トークンはどちらの位置も持ち続けます。

プログラムが作ったトークンには、バイト単位の位置がなくてもかまいません。`byte_start` と `byte_end` を `LINDERA_NO_OFFSET` にすると、フィルタは UTF-16 での位置を比べます。そのトークンからフィルタが作ったトークンも、バイト単位の位置を持ちません。上の `byte_end` の規則は、`LinderaUtf16Range` の `end` にも当てはまります。

## 構造体の配置

ヘッダーの構造体の配置は固定で、バイナリインターフェースの一部です。ほかの言語のプログラムは、これらをオフセットで読みます。配置が変わると、`LINDERA_ABI_VERSION` が変わります。64 ビットのシステムでの大きさは、次のとおりです。

| 構造体 | バイト |
| --- | --- |
| `LinderaStr`、`LinderaStrs` | 16 |
| `LinderaFile` | 32 |
| `LinderaToken` | 80 |
| `LinderaTokenDependency` | 24 |
| `LinderaOffsetCorrection` | 24 |
| `LinderaOffsetCorrections` | 16 |
| `LinderaUtf16Range` | 16 |
| `LinderaUtf16Tokens` | 40 |
| `LinderaTokens`、`LinderaSurface`、`LinderaSurfaces` | 32 |
| `LinderaNbestResult` | 40 |
| `LinderaNbest`、`LinderaTokensBatch`、`LinderaSurfacesBatch`、`LinderaNbestBatch` | 16 |

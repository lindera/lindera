# v7.5 から v7.6 への移行

このガイドは、v7.6.0 で、既存のコードと設定に影響する変更をまとめたものです。v7.6 では、Rust とすべてのバインディングで、辞書をファイルの中身から読み込めるようになりました（[#1741](https://github.com/lindera/lindera/issues/1741)）。アプリの assets、jar のリソース、展開していないアーカイブなど、ファイルをメモリに持っているプログラムは、ディレクトリに書き出す必要がなくなりました。Rust は[メモリ上の辞書](./lindera/segmenter.md#メモリ上の辞書)を、バインディングはそれぞれの辞書のページを見てください。削除したものはなく、v7.5 の呼び出しは、次に挙げるものを除いてこれまでどおり動きます。最初に確かめるのは、[途中で切れた辞書](#途中で切れた辞書)です。v7.5 では誤ったトークンを黙って返していましたが、エラーになりました。

## 概要

| 変更 | 影響を受けるもの | すること |
| --- | --- | --- |
| **途中で切れたファイルを含む辞書が、エラーになった**（[#1768](https://github.com/lindera/lindera/issues/1768)） | ダウンロードやコピーが途中で止まった辞書を読み込むプログラム。組にならないファイルを渡して `PrefixDictionary::load` を呼ぶ Rust のコード | 辞書をダウンロードし直すか、コピーし直す。[途中で切れた辞書](#途中で切れた辞書)を参照 |
| **壊れた辞書のエラーが、ファイル名を含むようになった** | そうしたエラーの文面を比べるプログラム | 新しい文面と比べるか、先頭のファイル名だけを比べる |
| **Python が `LinderaValueError` と `LinderaIOError` を送出する**（[#1775](https://github.com/lindera/lindera/issues/1775)） | `type(e) is ValueError` のようにエラーのクラスそのものを調べる Python のコードや、トレースバックのようにクラスの名前を読むコード | `isinstance` を使うか、`ValueError`・`OSError`・`lindera.LinderaError` を `except` で捕まえる。[Python](#python) を参照 |
| **Node.js の `JsFieldType` と `JsFieldDefinition` が非推奨になった** | この名前を使う Node.js と TypeScript のコード | v8.0.0 で古い名前が削除される前に、`FieldType` と `FieldDefinition` に変える |
| **WebAssembly の `loadDictionaryFromBytes` に、ファイルを 1 つずつ引数で渡す形が非推奨になった**（[#1751](https://github.com/lindera/lindera/issues/1751)） | 9 個のファイルを 9 個の引数で渡す JavaScript のコード | ファイル名ごとに中身を持つオブジェクトを 1 つ渡す。`loadDictionaryFiles` の結果をそのまま渡せる。[WebAssembly](#webassembly) を参照 |
| **ユーザー辞書を読み込む WebAssembly の関数が、`ArrayBuffer` を読むようになった** | これらの関数に `ArrayBuffer` を渡している JavaScript のコード。v7.5 は空のファイルとして読んだので、ユーザー辞書が効いていなかった | トークンを確かめる。ユーザー辞書が効くようになる |
| **`lindera-wasm/opfs` の `downloadDictionary()` が、新しい辞書を保存する前に古い辞書を消すようになった**（[#1777](https://github.com/lindera/lindera/issues/1777)） | 使っている名前で辞書をダウンロードし、新しい辞書の保存に失敗したら古い辞書を使い続けるページ | 新しい辞書を別の名前でダウンロードし、その後で古い辞書を消す。[WebAssembly](#webassembly) を参照 |
| **`embed-cjk` でビルドした C と Java のライブラリが、`embed-ipadic`、`embed-ko-dic`、`embed-jieba` を持つと答えるようになった** | `lindera_has_feature` や `Lindera.hasFeature` にこの 3 つを尋ね、`false` なら辞書をほかから取る C と Java のプログラム | 何もしなくてよい。埋め込みの辞書を使うようになる。回避策を入れていれば外す |
| **コンストラクタの無い Ruby のクラスの `new` が、`TypeError` を送出するようになった** | `Lindera::Dictionary`、`UserDictionary`、`FieldType`、`FieldDefinition`、`FilteredText` の `new` を呼ぶ Ruby のコード | これらのオブジェクトは、それを返す関数やメソッドから得る。[Ruby](#ruby) を参照 |
| **`rewrite.def` のルールを、ファイルの順に試すようになった**（[#1775](https://github.com/lindera/lindera/issues/1775)） | 自作の `rewrite.def` で学習していて、パターンの先頭の列が同じ 2 つのルールの間に、別のルールがあるもの | 具体的なルールを一般的なルールより前に書き、モデルを学習し直す。[学習](#学習)を参照 |

## 途中で切れた辞書

v7.5 は、`dict.valsidx`、`dict.vals`、`dict.wordsidx`、`dict.words` のどれかが、ダウンロードやコピーが止まって途中で切れた辞書も読み込み、誤ったトークンを返していました。未知語だけになったり、詳細が `*` や `UNK` になったりします。v7.6 は、この 4 つのファイルを互いに照らし、途中で切れたファイルがあれば、その名前を含むエラーにします（[#1768](https://github.com/lindera/lindera/issues/1768)）。どの言語でも同じで、ディレクトリの辞書でも、ファイルの中身から読み込んだ辞書でも同じです。v7.5.0 の IPADIC の `dict.vals` を半分に切ったときは、次のようになります。

```bash
echo "日本語の形態素解析を行うことができます。" | lindera tokenize --dict /path/to/lindera-ipadic
```

v7.5 は、誤ったトークンを返します。ほとんどに詳細がありません（`日本語` が分かれ、`日本` の読みは `*` です）。

```text
日本	名詞,一般,*,*,*,*,*,*,*
語	名詞,一般,*,*,*,*,*,*,*
の	助詞,連体化,*,*,*,*,の,ノ,ノ
形態	名詞,一般,*,*,*,*,*,*,*
...
```

v7.6 は、エラーで止まります。

```text
Error: LinderaError { kind: Parse, source: failed to build tokenizer: LinderaError(kind=Deserialize, source=dict.vals is cut or damaged: it has 196063 entries, but dict.valsidx counts 392126) }
```

辞書をダウンロードし直すか、コピーし直してください。`matrix.mtx`、`char_def.bin`、`unk.bin` のエラーも、ファイル名を含むようになりました。これまでは、デコーダーのメッセージだけのものがありました。エラーの種類は、これまでどおり `Deserialize` です。

この検査は、ファイルの両端の数バイトしか読まないので、辞書の読み込みは今までと同じ速さです。ファイルの大きさが変わらない壊れは見つけません。何を照らすかは、[DictionaryLoader / FSDictionaryLoader](./lindera-dictionary/architecture.md#dictionaryloader--fsdictionaryloader) を見てください。

## Python

Lindera が送出するのは、`LinderaValueError`（`ValueError` でもある）か `LinderaIOError`（`OSError` でもある）になりました。どちらも、例外になった `lindera.LinderaError` の一種です（[#1775](https://github.com/lindera/lindera/issues/1775)）。v7.5 は、ふつうの `ValueError` か `IOError` を送出していました。

```python
import lindera

try:
    lindera.load_dictionary("/nonexistent/lindera-ipadic")
except ValueError as e:
    print(type(e).__name__, type(e) is ValueError)
```

| v7.5 | v7.6 |
| --- | --- |
| `ValueError True` | `LinderaValueError False` |

`except ValueError` と `except IOError` は、v7.5 と同じエラーを捕まえます。`type(e) is ValueError` のようにクラスそのものを比べるコードや、クラスの名前を表示するコードには、新しい名前が見えます。[エラーハンドリング](./lindera-python/tokenizer_api.md#エラーハンドリング)を参照してください。

サブモジュールを `import lindera.trainer` のように名前で import できるようになり、`FieldDefinition` の `description` を省けるようになりました。辞書をファイルの中身から読み込む関数は、[メモリ上の辞書](./lindera-python/dictionary_management.md#メモリ上の辞書)にあります。

## Node.js

スキーマのフィールドの型の名前は、`FieldType` と `FieldDefinition` になりました。v7.5 の名前の `JsFieldType` と `JsFieldDefinition` は、値としても型としても動きますが、非推奨です。v8.0.0 で削除します。

```javascript
// v7.5
const { JsFieldType } = require("lindera");

// v7.6
const { FieldType } = require("lindera");
```

辞書をファイルの中身から読み込む関数は、[メモリ上の辞書](./lindera-nodejs/dictionary_management.md#メモリ上の辞書)にあります。

## WebAssembly

`loadDictionaryFromBytes` は、ファイル名ごとに中身を持つオブジェクトを 1 つ受け取るようになりました（[#1751](https://github.com/lindera/lindera/issues/1751)）。`loadDictionaryFiles` の結果をそのまま渡せます。

```javascript
// v7.5
const files = await loadDictionaryFiles("ipadic");
const dictionary = loadDictionaryFromBytes(
    files.metadata, files.dictTrie, files.dictValsIdx, files.dictVals,
    files.dictWordsIdx, files.dictWords, files.matrixMtx, files.charDef, files.unk,
);

// v7.6
const dictionary = loadDictionaryFromBytes(await loadDictionaryFiles("ipadic"));
```

ファイルを 1 つずつ引数で渡す形も動きますが、コンソールに警告を 1 回出します。この形は v8.0.0 で削除します。この形が受け取る、`loadDictionaryFiles` の結果の `dictTrie` などのプロパティも、同じく削除します。

```text
Warning: loadDictionaryFromBytes with an argument for each file is deprecated and will be removed in v8.0.0; pass one object with the content of each file by its name, such as the result of loadDictionaryFiles
```

v7.5 のプログラムに影響しうる点が 3 つあります。

- `loadDictionaryFiles` の結果は、各配列を、ファイル名と v7.5 のプロパティの 2 つの名前で持ちます。そのため、`worker.postMessage(files, Object.values(files).map((f) => f.buffer))` では同じバッファが 2 回並び、エラーになります。[OPFS 辞書ストレージ](./lindera-wasm/opfs.md#dictionaryfiles)にあるように、先にバッファを `Set` に入れてください。
- `DictionaryFiles` を自分で作る TypeScript のプログラムでは、新しい 9 個のプロパティが足りません。
- これらの関数のエラーの文面は、`Failed to load dictionary from bytes:` か `Failed to load user dictionary from bytes:` で始まります。これまでは `metadata:` や `user_dict csv:` などで始まっていました。

ユーザー辞書を読み込む関数は、`Uint8Array` か `ArrayBuffer` を受け取ります。v7.5 は `ArrayBuffer` をエラーにせず空のファイルとして読んだので、ユーザー辞書が効いていませんでした。これからは効きます。数の配列は、v7.5 と同じく受け取ります。

`lindera-wasm/opfs` は、辞書の保存の仕方を変えました（[#1777](https://github.com/lindera/lindera/issues/1777)）。プログラムを直す必要はありません。

- `hasDictionary()` が `true` を返すのは、9 個のファイルが中身ごとそろった辞書だけです。タブを閉じたときなど、保存が途中で終わった辞書には `false` を返すので、文書の例は辞書をダウンロードし直します。v7.5 は `true` を返し、訪れるたびに辞書の読み込みに失敗していました。
- `downloadDictionary()` は、新しい辞書を保存する直前に、同じ名前の辞書を消します。そのため、保存領域が足りないときなど、保存に失敗したり途中で終わったりすると、古い辞書も残りません。HTTP のエラーや壊れたアーカイブのように、その前にダウンロードが失敗したときは残ります。どんなときも古い辞書を残すには、新しい辞書を別の名前でダウンロードしてください。
- `listDictionaries()` は、保存が途中で終わった辞書を挙げません。`loadDictionaryFiles()` は、その辞書を、無い辞書のエラーで拒否します。`removeDictionary()` では消せます。
- 2 つのタブが、同時に辞書を保存・読み込み・削除することはなくなりました。片方が、もう片方を待ちます。
- `hasDictionary()` は 9 個のファイルを開くので、IPADIC では 0.2〜0.3 ms だったものが 1.1〜2.1 ms かかります。

## C と Java

`embed-cjk` でビルドしたライブラリには、IPADIC、ko-dic、Jieba が埋め込まれています。v7.5 では、C の `lindera_has_feature` と Java の `Lindera.hasFeature` が、そうしたライブラリでも `embed-ipadic`、`embed-ko-dic`、`embed-jieba` に `false` を返していました。これからは `true` を返します。`false` のときに辞書をほかから取っていたプログラムは、埋め込みの辞書を使うようになります。[C の feature](./lindera-c/installation.md) を参照してください。

辞書をファイルの中身から読み込む関数は、[C](./lindera-c/dictionary_management.md#メモリ上の辞書)、[Go](./lindera-go/dictionary_management.md#メモリ上の辞書)、[.NET](./lindera-dotnet/dictionary_management.md#メモリ上の辞書)、[Java](./lindera-java/dictionary_management.md#メモリ上の辞書) の辞書のページにあります。`LINDERA_ABI_VERSION` は、v7.5 と同じく 2 です。C の API には関数を足しただけで、今あるものは変わっていません。

## Ruby

`Lindera::Dictionary`、`UserDictionary`、`FieldType`、`FieldDefinition`、`FilteredText` には `new` がありません。v7.5 では、これらの `new` が空のオブジェクトを返すことがあり、そのメソッドは動きませんでした。これからは `TypeError` を送出します。これらのオブジェクトは、`Lindera.load_dictionary` や `Schema#get_field_by_name` のように、それを返す関数やメソッドから得てください。

## 学習

`rewrite.def` の各セクションのルールは、ファイルの順に試し、最初に一致したルールを適用するようになりました。MeCab と同じです（[#1775](https://github.com/lindera/lindera/issues/1775)）。v7.5 は、パターンの先頭の列が同じルールを、そのうち最初のルールの位置でまとめて試していたので、ファイルで上にあるルールより先に適用されるルールがありました。

リリースの辞書は変わらず、`resources/training/` から学習したモデルも変わりません。自作の `rewrite.def` で、先頭の列が同じ 2 つのルールの間に別のルールがあると、モデルの文脈が変わることがあります。具体的なルールを一般的なルールより前に書き、モデルを学習し直してください。[素性書き換えルール](./development/training_pipeline.md#6-素性書き換えルール-rewritedef)を参照してください。

## Rust

`lindera::dictionary` に、4 つの関数が加わりました。`load_dictionary_from_bytes`、`load_user_dictionary_from_bytes`、`load_user_dictionary_from_bytes_for`、`load_user_dictionary_bin_from_bytes` です。[メモリ上の辞書](./lindera/segmenter.md#メモリ上の辞書)を参照してください。

`PrefixDictionary::load` は、組にならないファイルや、空の詳細を渡すとエラーを返します。`PrefixDictionary::from_word_entry_map` は、これまでどおり詳細の無い辞書を作ります。`Metadata::load` に空のデータを渡すと、JSON でないほかのデータと同じく、種類 `Deserialize` のエラーになります。これまでは種類 `Io` でした。ディレクトリの空の `metadata.json` は、これまでどおりに失敗します。

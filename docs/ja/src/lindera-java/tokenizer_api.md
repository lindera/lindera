# トークナイザー API

パッケージ `dev.lindera` のクラスです。ネイティブライブラリのメモリを持つクラスは `AutoCloseable` で（[寿命](../lindera-java.md#寿命)を参照）、ほかは値です。

## Dictionary

| メンバー | すること |
| --- | --- |
| `static Dictionary load(String uri)` | 辞書を読み込む。ビルド済みの辞書を持つディレクトリか、`embedded://<name>` |
| `String name()`、`String encoding()` | 辞書のメタデータの名前と符号化方式 |
| `void close()` | 解放する。それで作ったトークナイザーは、必要なものを持ち続ける |

## UserDictionary

| メンバー | すること |
| --- | --- |
| `static UserDictionary loadFor(String uri, Dictionary dictionary)` | ユーザー辞書（語の CSV ファイルか、ビルド済みのユーザー辞書）を、辞書のメタデータで読み込む |
| `void close()` | 解放する。それで作ったトークナイザーは写しを持つ |

## Penalty と Mode

`Penalty` は、decompose モードのペナルティの 4 つの数のレコードです。`Penalty.defaults()` は、指定しないときにライブラリが使うペナルティ `Penalty(2, 3000, 7, 1700)` です。負のしきい値は `IllegalArgumentException` になります。

`Mode` は値です。`Mode.NORMAL`、`Mode.DECOMPOSE`（既定のペナルティ）、`Mode.decomposeWith(Penalty)`、そして `normal` か `decompose` を読む `Mode.parse(String)` があります。ほかの名前は、種類 `INVALID_ARGUMENT` の `LinderaException` になります。`isDecompose()` と `penalty()` で中身が分かります。2 つのモードは、どちらも normal か、どちらも decompose で同じペナルティのときに等しくなります。

decompose モードでは、IPADIC は漢字の長い語を分けます。

```java
try (TokenizerBuilder builder = new TokenizerBuilder()
        .setDictionary("embedded://ipadic")
        .setMode(Mode.DECOMPOSE);
    Tokenizer tokenizer = builder.build()) {
  tokenizer.tokenize("関西国際空港限定トートバッグ");
  // 関西 / 国際 / 空港 / 限定 / トートバッグ
}
```

## TokenizerBuilder

### 作ることと閉じること

`new TokenizerBuilder()` は既定の設定か、環境変数 `LINDERA_CONFIG_FILE` が指す設定ファイルの設定を持ちます。`TokenizerBuilder.fromFile(Path)` は YAML の設定ファイルの設定を持ちます。`close()` が解放します。ビルダーが作ったトークナイザーは、ビルダーを必要としません。

### 設定

各セッターはビルダーを返します。

| セッター | 設定するもの |
| --- | --- |
| `setDictionary(String uri)` | 辞書 |
| `setUserDictionary(String uri)` | ユーザー辞書。トークナイザーが、辞書のメタデータで読み込む |
| `setMode(Mode mode)` | モード |
| `setKeepWhitespace(boolean)` | 空白をトークンとして残すか |
| `setSkipWhitespace(boolean)`、`resetSkipWhitespace()` | 語の間の空白を飛ばすか、または辞書の既定 |
| `setBreakCharacters(String)`、`resetBreakCharacters()` | 語を区切る文字、または辞書の既定 |
| `setSpacePenaltyJson(String json)` | 空白のペナルティの JSON。`true`、`false`、`null`、規則を持つオブジェクト |
| `appendCharacterFilter(...)`、`appendTokenFilter(...)` | フィルター（[テキスト処理パイプライン](./text_processing_pipeline.md)） |

### 組み立て

`build()` は設定でトークナイザーを作り、ビルダーはさらに作れます。辞書を読み込めないときや、フィルターを作れないときは `LinderaException` を投げます。

## Tokenizer

### 辞書からのトークナイザー

`Tokenizer.create(Dictionary)` と `Tokenizer.create(Dictionary, TokenizerOptions)` は、読み込んだ辞書からフィルターのないトークナイザーを作ります。`TokenizerOptions.builder()` で、モード、ユーザー辞書、空白のペナルティを設定します。

```java
try (Dictionary dictionary = Dictionary.load("/path/to/lindera-ipadic");
    UserDictionary user = UserDictionary.loadFor("/path/to/userdic.csv", dictionary);
    Tokenizer tokenizer = Tokenizer.create(dictionary, TokenizerOptions.builder()
        .mode(Mode.DECOMPOSE)
        .userDictionary(user)
        .build())) {
  // ...
}
```

### トークナイズ

`tokenize(String text)` は、テキストのトークンを変更できないリストで返します。

### ほかの形

| メソッド | 返すもの |
| --- | --- |
| `tokenizeSurfaces(String text)` | トークンの表層と位置（`SurfaceToken`）。辞書の詳細を含まず、ライブラリはそれを読みません |
| `tokenizeNBest(String text, int n)`、`tokenizeNBest(String text, int n, NBestOptions)` | 上位 N 個のトークナイズ。最良のものが先（`NBestResult`） |
| `tokenizeBatch(List<String> texts)`、`BatchOptions` 付き | 各テキストのトークン |
| `tokenizeSurfacesBatch(List<String> texts)`、`BatchOptions` 付き | 各テキストのトークンの表層 |
| `tokenizeNBestBatch(List<String> texts, int n)`、`NBestOptions` と `BatchOptions` 付き | 各テキストの上位 N 個のトークナイズ |

`NBestOptions.builder()` では、区切り方が重ならない結果だけにする `unique(true)` と、最良より超えた分がそれより大きい結果を除く `costThreshold(long)` を設定します。`BatchOptions.builder().maxThreads(int)` は、一括の処理が動くライブラリのスレッドの数を設定します。既定の 0 は、システムのプロセッサの数です。一括の処理は、そのスレッドを持つライブラリの最初のトークナイザーで動くので、1 つのトークナイザーの一括の処理は順番に動きます。

一括の処理のスレッドは、テキストをトークナイズし、各テキストのトークンを Java のライブラリが読むバイト列に詰めます。そのあとトークンを Java の値にする処理は、呼び出したスレッドで 1 テキストずつ進むので、一括はたくさんのテキストをトークナイズするいちばん速い方法ではありません。144 文字のテキスト 1,024 個を 32 プロセッサーで処理し、各トークンの表層と詳細を読んだとき、`tokenizeBatch` は約 25 ms、1 スレッドで `tokenize` を 1,024 回呼んだときは約 40 ms、1 つのトークナイザーを 16 スレッドから `tokenize` で呼んだときは約 5.4 ms でした。たくさんのテキストには、1 つの `Tokenizer` を複数のスレッドで共有する方法を使ってください。

### Token

| メンバー | 中身 |
| --- | --- |
| `surface()` | 表層 |
| `start()`、`end()` | Java の文字列での範囲（UTF-16 のコード単位） |
| `byteStart()`、`byteEnd()` | テキストの UTF-8 での範囲 |
| `position()`、`positionLength()` | 位置と、トークンがまたがる位置の数 |
| `wordId()` | 辞書の語の ID。符号なし 32 ビットの数を `long` で |
| `isUnknown()` | 辞書がその語を持たないか |
| `details()` | 辞書の語の詳細 |
| `dependency()` | トークンフィルター `japanese_dependency` が書いたもの、または空 |

### SurfaceToken と NBestResult

`SurfaceToken` は、トークンの表層と 4 つの位置のレコードです。`NBestResult` は、結果のトークンとコスト（小さいほど良い）のレコードです。

### Dependency

`Dependency` は、文の番号、文の中でのトークンの文節の番号、係り先の文節の番号（文の最後の文節では空）、文節の中でのトークンの役割（`BunsetsuRole`: `HEAD`、`FUNCTION`、`HEAD_FUNCTION`、`OTHER`）、判断のスコアのレコードです。

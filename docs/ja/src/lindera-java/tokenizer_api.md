# トークナイザー API

パッケージ `dev.lindera` のクラスです。ネイティブライブラリのメモリを持つクラスは `AutoCloseable` で（[寿命](../lindera-java.md#寿命)を参照）、ほかは値です。

## Dictionary

| メンバー | すること |
| --- | --- |
| `static Dictionary load(String uri)` | 辞書を読み込む。ビルド済みの辞書を持つディレクトリか、`embedded://<name>` |
| `static Dictionary loadFromBytes(Map<String, byte[]> files)` | 辞書を、ファイルの中身から読み込む。jar のリソースに入れたファイルなどに使う（[辞書管理](./dictionary_management.md#メモリ上の辞書)） |
| `String name()`、`String encoding()` | 辞書のメタデータの名前と符号化方式 |
| `void close()` | 解放する。それで作ったトークナイザーは、必要なものを持ち続ける |

## UserDictionary

| メンバー | すること |
| --- | --- |
| `static UserDictionary loadFor(String uri, Dictionary dictionary)` | ユーザー辞書（語の CSV ファイルか、ビルド済みのユーザー辞書）を、辞書のメタデータで読み込む |
| `static UserDictionary loadFromBytesFor(byte[] csv, Dictionary dictionary)`、`static UserDictionary loadFromBytes(byte[] csv, Metadata metadata)`、`static UserDictionary loadBinFromBytes(byte[] bin)` | ユーザー辞書を、ファイルの中身から読み込む（[辞書管理](./dictionary_management.md#メモリ上の辞書)） |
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

`TokenizerBuilder.fromConfig(Map<String, ?>)` は、[設定ファイル](../lindera-analysis/configuration.md)と同じ内容の `Map` からビルダーを作ります。環境変数は読みません。どのキーも省略でき、`Map.of()` を渡すと、何も設定していないビルダーになります。ライブラリの中では、環境によってトークンが変わらないように、`new TokenizerBuilder()` ではなくこれを使ってください。

```java
TokenizerBuilder builder = TokenizerBuilder.fromConfig(Map.of(
    "segmenter", Map.of("mode", "normal", "dictionary", "embedded://ipadic"),
    "token_filters", List.of(Map.of("kind", "lowercase"))));
```

`TokenizerBuilder.fromConfig(String)` は、同じ内容を JSON のオブジェクトで受け取ります。設定か、その中の `segmenter` がオブジェクトでないときは、`LinderaException` を投げます。辞書・モード・フィルターの間違いは、`build()` が報告します。綴りの違うキーなど、そのほかの間違いは、標準エラー出力（Android ではログ、logcat）に警告が出ます。詳しくは[コードで渡す設定](../lindera-analysis/configuration.md#コードで渡す設定)と[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

### 設定

各セッターはビルダーを返します。

| セッター | 設定するもの |
| --- | --- |
| `setDictionary(String uri)` | 辞書。`build` が読み込む |
| `setDictionary(Dictionary dictionary)` | 読み込んだ辞書。前に設定したものを置き換える |
| `setUserDictionary(String uri)` | ユーザー辞書。トークナイザーが、辞書のメタデータで読み込む |
| `setUserDictionary(UserDictionary userDictionary)` | 読み込んだユーザー辞書。前に設定したものを置き換える。ビルダーの辞書のために読み込んだものを渡す |
| `setMode(Mode mode)` | モード |
| `setKeepWhitespace(boolean)` | 空白をトークンとして残すか |
| `setSkipWhitespace(boolean)`、`resetSkipWhitespace()` | 語の間の空白を飛ばすか、または辞書の既定 |
| `setBreakCharacters(String)`、`resetBreakCharacters()` | 区切り文字。既定はどの辞書でも `・`。未知語は、区切り文字とほかの文字の境目をまたがない。decompose モードでは、辞書の語もまたがない。空のテキストを渡すと、この規則は無効になる |
| `setSpacePenalty(boolean enabled)`、`setSpacePenalty(@Nullable Map<String, ?> penalty)` | 空白のペナルティ（韓国語）。`false` はなし、`true` は辞書が持つ規則、`Map` はプログラムの規則で、下の JSON と同じ形。null は辞書の既定 |
| `setSpacePenaltyJson(String json)` | 同じものを JSON で。`true`、`false`、`{"rules":[{"pos":["JKS"],"cost":6000}]}` のようなオブジェクト。`null` と空のテキストは辞書の既定 |
| `appendCharacterFilter(String kind)`、`appendTokenFilter(String kind)` | 引数のないフィルターを、名前で足す（[テキスト処理パイプライン](./text_processing_pipeline.md)） |
| `appendCharacterFilter(String kind, String argsJson)`、`appendTokenFilter(String kind, String argsJson)` | 同じことを、引数の JSON のオブジェクトを付けて |
| `appendCharacterFilter(String kind, Map<String, ?> args)`、`appendTokenFilter(String kind, Map<String, ?> args)` | 同じことを、引数の値を付けて |
| `appendCharacterFilter(CharacterFilter filter)`、`appendTokenFilter(TokenFilter filter)` | オブジェクトとして作った[文字フィルター](#characterfilter)か[トークンフィルター](#tokenfilter)を足す |

渡したオブジェクトは、ビルダーやトークナイザーより先に閉じても、ほかのビルダーに渡してもかまいません。

### 組み立て

`build()` は設定でトークナイザーを作り、ビルダーはさらに作れます。辞書を読み込めないときや、フィルターを作れないときは `LinderaException` を投げます。

## Tokenizer

### 辞書からのトークナイザー

`Tokenizer.create(Dictionary)` と `Tokenizer.create(Dictionary, TokenizerOptions)` は、読み込んだ辞書からフィルターのないトークナイザーを作ります。`TokenizerOptions.builder()` で、モード、ユーザー辞書、空白のペナルティ（`setSpacePenalty` と同じ値を取る `spacePenalty` か、`spacePenaltyJson`。最後に設定したものが有効）を設定します。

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
| `static Builder builder(String surface, int start, int end, int position)` | プログラムがトークンを作るビルダー。[トークンフィルター](#tokenfilter)に渡すときに使う |

### SurfaceToken と NBestResult

`SurfaceToken` は、トークンの表層と 4 つの位置のレコードです。`NBestResult` は、結果のトークンとコスト（小さいほど良い）のレコードです。

### Dependency

`Dependency` は、文の番号、文の中でのトークンの文節の番号、係り先の文節の番号（文の最後の文節では空）、文節の中でのトークンの役割（`BunsetsuRole`: `HEAD`、`FUNCTION`、`HEAD_FUNCTION`、`OTHER`）、判断のスコアのレコードです。

## CharacterFilter

単独で使える文字フィルターです。組み合わせて使うプログラムの例は、[フィルターを単独で使う](./text_processing_pipeline.md#フィルターを単独で使う)にあります。

| メンバー | すること |
| --- | --- |
| `static CharacterFilter create(String kind)`、`create(String kind, String argsJson)`、`create(String kind, Map<String, ?> args)` | 名前と引数からフィルターを作る。どちらも `appendCharacterFilter` に渡すものと同じ |
| `FilteredText apply(String text)` | フィルターをテキストに適用する |
| `void close()` | フィルターを解放する |

文字フィルターでない名前と、フィルターが処理できない引数は、フィルターを作るときに `LinderaException` になります。フィルターが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

フィルターは、作った後に変わりません。1 つのフィルターを、いくつのテキストにも、同時に複数のスレッドからも、複数のビルダーでも使えます。

### FilteredText

文字フィルターをテキストに適用した結果です。Java の値なので、閉じるものはなく、元のフィルターも必要としません。

| メンバー | 中身 |
| --- | --- |
| `text()` | フィルターを適用したテキスト |
| `correctStartOffset(int offset)` | `text()` でのトークンの始まりが、フィルターを適用する前のテキストのどこに当たるか。どちらも、トークンの `start()` と同じく Java の文字列の添字。負の位置は 0、末尾より後ろの位置は末尾として扱う |
| `correctEndOffset(int offset)` | 同じことを、トークンの終わりを直すときに使う |

```java
FilteredText filtered = normalize.apply("㍿の本");
// The end of 株式会社, and that of ㍿.
int end = "株式会社".length();
System.out.println(filtered.text() + " " + end + " " + filtered.correctEndOffset(end));
```

これは `株式会社の本 4 1` を出力します。`株式会社` は適用した後のテキストの最初の 4 文字、`㍿` は適用する前のテキストの最初の 1 文字です。2 つのメソッドの結果が違うのは、次の 2 つの場合です。フィルターが 1 文字の代わりに書いた文字の間の位置は、`correctStartOffset` では元の文字の始まり、`correctEndOffset` では終わりになります。たとえば `株式会社` の途中の位置 2 は、`㍿` の始まりの 0 と、終わりの 1 です。フィルターが文字を消したところは、`correctStartOffset` では消した文字の後ろ、`correctEndOffset` では前になります（[トークンの始まりと終わり](../concepts/filters_in_each_language.md#トークンの始まりと終わり)を参照）。

## TokenFilter

単独で使えるトークンフィルターです。`CharacterFilter` と同じく、作った後に変わりません。

| メンバー | すること |
| --- | --- |
| `static TokenFilter create(String kind)`、`create(String kind, String argsJson)`、`create(String kind, Map<String, ?> args)` | 名前と引数からフィルターを作る。どちらも `appendTokenFilter` に渡すものと同じ |
| `List<Token> apply(List<Token> tokens, Dictionary dictionary)` | テキストの順に並んだトークンにフィルターを適用し、結果のトークンを返す |
| `void close()` | フィルターを解放する |

トークンフィルターでない名前と、フィルターが処理できない引数は、フィルターを作るときに `LinderaException` になります。`japanese_dependency` の `model` のようなファイルを読み込めないときも同じです。

`dictionary` は、トークンの辞書です。フィルターは、詳細の欄の名前を決めるスキーマと、辞書の名前を読みます。語は引きません。渡したトークンは変わらず、返されるトークンは、渡したトークンと何も共有しません。

渡すトークンは、トークナイザーの結果でも、プログラムが作ったトークンでもかまいません。

```java
List<Token> tokens = List.of(
    Token.builder("東京", 0, 2, 0).details(List.of("名詞", "固有名詞", "地域", "一般")).build(),
    Token.builder("は", 2, 3, 1).details(List.of("助詞", "係助詞", "*", "*")).build());
List<Token> filtered = stopTags.apply(tokens, dictionary);
```

`stopTags` がタグ `助詞,係助詞` の `japanese_stop_tags` のとき、`東京` だけが残ります。プログラムがトークンを作るときの規則は、次のとおりです。

- `Token.builder` には、表層、始まり、終わり、位置を渡す。`positionLength`（設定しなければ 1）、`details`、`wordId`、`unknown`、`dependency` は、ビルダーで設定できる
- 数は負にしない。`positionLength` は 1 以上にし、終わりは始まりより小さくしない。フィルターは、位置が表層の長さと合わなくても、そのまま引き継ぐ
- `byteStart()` と `byteEnd()` は -1 になる。プログラムが UTF-8 での位置を渡さないためである。そのトークンからフィルターが作ったトークンでも -1 になる

この規則に反するトークンがあると、`apply` は種類 `INVALID_ARGUMENT` の `LinderaException` を投げます。ビルダーの `wordId` は、符号なし 32 ビットに入らない数に `IllegalArgumentException` を投げます。

# トークナイザー API

パッケージ `Lindera` のうち、トークナイズに使う型です。辞書、ユーザー辞書、モード、ビルダー、トークナイザー、トークンがあります。寿命、位置、エラー、スレッドといった共通の決まりは [Lindera .NET](../lindera-dotnet.md) にあります。

メソッドに渡せて、渡さなくてもよいものは、オプションの型（`TokenizerOptions`、`NBestOptions`、`BatchOptions`）で渡します。プロパティは `init` だけで設定でき、設定しなければライブラリの既定です。null を渡すと、すべて既定です。

## バージョンと feature

| `LinderaLibrary` のメンバー | 返すもの |
| --- | --- |
| `Version` | プログラムが使うライブラリの版 |
| `PackageVersion` | パッケージの版（対応する Lindera の版） |
| `HasFeature(string name)` | ライブラリがある feature（`"train"`、`"dependency"`、`"embed-ipadic"` など）付きでビルドされたか |

## Dictionary

| メンバー | すること |
| --- | --- |
| `static Dictionary Load(string uri)` | 辞書を読み込む。ビルド済みの辞書のディレクトリのパスか、ライブラリが埋め込んだ辞書の `embedded://<name>` |
| `static Dictionary LoadFromBytes(IReadOnlyDictionary<string, byte[]> files)` | 辞書を、ファイルの中身から読み込む。プログラムがリソースとして埋め込んだファイルなどに使う（[辞書管理](./dictionary_management.md#メモリ上の辞書)） |
| `Name`、`Encoding` | 辞書のメタデータにある名前とエンコーディング |
| `GetMetadata()` | 辞書のメタデータの写し（[辞書管理](./dictionary_management.md#metadata)） |
| `Dispose()` | 辞書を解放する |

存在しないパスは種類 `IO`、ライブラリが持たない埋め込みの辞書は種類 `Dictionary` の `LinderaException` になります。

## UserDictionary

| メンバー | すること |
| --- | --- |
| `static UserDictionary LoadFor(string uri, Dictionary dictionary)` | 辞書に合わせてユーザー辞書を読み込む。語の CSV ファイル（辞書のメタデータでビルドする）か、ビルド済みのユーザー辞書のパス。語の文脈 ID を、辞書の連接表と照らし合わせる |
| `static UserDictionary Load(string uri, Metadata metadata)` | ユーザー辞書をメタデータで読み込む。CSV の文脈 ID は照らし合わせない（[辞書管理](./dictionary_management.md#ユーザー辞書のビルド)） |
| `static UserDictionary LoadFromBytesFor(byte[] csv, Dictionary dictionary)`、`static UserDictionary LoadFromBytes(byte[] csv, Metadata metadata)`、`static UserDictionary LoadBinFromBytes(byte[] bin)` | ユーザー辞書を、ファイルの中身から読み込む（[辞書管理](./dictionary_management.md#メモリ上の辞書)） |
| `Dispose()` | ユーザー辞書を解放する |

ユーザー辞書を使って作ったトークナイザーは、その写しを持ちます。そのため、ユーザー辞書はトークナイザーより先に破棄できます。

## Penalty と Mode

`Mode` はトークナイザーのモードです。辞書の語をそのまま使う normal モードと、長い語をそれを作る短い語に分けることを好む decompose モードがあります。`Penalty` は decompose モードのペナルティで、しきい値より長い語にかけるコストを、漢字の語とそれ以外の語で別々に持ちます。

| メンバー | 返すもの |
| --- | --- |
| `Mode.Normal` | normal モード。`Mode` の既定値でもある |
| `Mode.Decompose` | ライブラリの既定のペナルティを持つ decompose モード |
| `Mode.DecomposeWith(Penalty penalty)` | ペナルティを指定した decompose モード |
| `Mode.Parse(string name)` | 名前（`normal` か `decompose`）が表すモード。読み取りはライブラリが行い、ほかの名前は種類 `InvalidArgument` の `LinderaException` |
| `IsNormal`、`IsDecompose` | どちらのモードか |
| `Penalty` | decompose モードのペナルティ（`Mode.Decompose` ならライブラリの既定）。normal モードは null |
| `ToString()` | ライブラリがモードに付ける名前 |
| `Equals`、`==`、`!=` | 2 つのモードが同じか。ライブラリが比べる（どちらも normal か、どちらも同じペナルティの decompose） |
| `Penalty.Default` | ライブラリの既定のペナルティ |

```csharp
Mode mode = Mode.Parse("decompose");
Console.WriteLine($"{mode} {mode.Penalty}");
Penalty shortKatakana = Penalty.Default with { OtherPenaltyLengthThreshold = 4, OtherPenaltyLengthPenalty = 3000 };
Mode custom = Mode.DecomposeWith(shortKatakana);
Console.WriteLine(custom == Mode.Decompose);
```

次のように表示します：

```text
decompose Penalty { KanjiPenaltyLengthThreshold = 2, KanjiPenaltyLengthPenalty = 3000, OtherPenaltyLengthThreshold = 7, OtherPenaltyLengthPenalty = 1700 }
False
```

モードは値で、ライブラリのものを何も持ちません。しきい値が負のペナルティは、モードを使うところ（`SetMode`、`Tokenizer.Create`）で `ArgumentOutOfRangeException` になります。

IPADIC で `関西国際空港限定トートバッグ` は、normal モードで `関西国際空港` / `限定` / `トートバッグ`、decompose モードで `関西` / `国際` / `空港` / `限定` / `トートバッグ`、上のペナルティ `shortKatakana` で `関西` / `国際` / `空港` / `限定` / `トー` / `トバッグ` になります。

## TokenizerBuilder

### 作成と破棄

| メンバー | すること |
| --- | --- |
| `new TokenizerBuilder()` | ライブラリの既定の設定（normal モード、フィルタなし、辞書は未設定）か、環境変数 [`LINDERA_CONFIG_FILE`](../getting_started/environment_variables.md#lindera_config_file) が指すファイルの設定のビルダー |
| `static TokenizerBuilder FromFile(string path)` | 設定ファイル（YAML か JSON）の設定のビルダー。Lindera の CLI と同じ読み方 |
| `static TokenizerBuilder FromConfig(IReadOnlyDictionary<string, object?> config)` | 値で渡した設定のビルダー。環境変数は読まない |
| `static TokenizerBuilder FromConfig(string configJson)` | 同じ設定を JSON のオブジェクトで渡す |
| `Dispose()` | ビルダーを解放する。ビルダーが作ったトークナイザーは、ビルダーを必要としない |

設定の内容は、[設定ファイル](../lindera-analysis/configuration.md)と同じです。どのキーも省略でき、空の辞書か `"{}"` を渡すと、何も設定していないビルダーになります。ライブラリの中では、環境によってトークンが変わらないように、`new TokenizerBuilder()` ではなく `FromConfig` を使ってください。

```csharp
using TokenizerBuilder builder = TokenizerBuilder.FromConfig(new Dictionary<string, object?>
{
    ["segmenter"] = new Dictionary<string, object?> { ["mode"] = "normal", ["dictionary"] = "embedded://ipadic" },
    ["token_filters"] = new[] { new Dictionary<string, object?> { ["kind"] = "lowercase" } },
});
```

設定か、その中の `segmenter` がオブジェクトでないときは、`LinderaException` を投げます。辞書・モード・フィルタの間違いは、`Build` が報告します。綴りの違うキーなど、そのほかの間違いは、標準エラー出力に警告が出ます。詳しくは[コードで渡す設定](../lindera-analysis/configuration.md#コードで渡す設定)と[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

### 設定

設定のメソッドはビルダーを返すので、続けて書けます。ライブラリが値を断ると、その場で例外を投げます。

| メソッド | 設定するもの |
| --- | --- |
| `SetMode(Mode mode)` | モード |
| `SetDictionary(string uri)` | 辞書。`Build` が読み込む |
| `SetDictionary(Dictionary dictionary)` | 読み込んだ辞書。前に設定した辞書を置き換える |
| `SetUserDictionary(string uri)` | ユーザー辞書。CSV ファイルかビルド済みのユーザー辞書のパスで、`Build` が読み込む |
| `SetUserDictionary(UserDictionary userDictionary)` | 読み込んだユーザー辞書。前に設定したユーザー辞書を置き換える。ビルダーの辞書に合わせて読み込んだものを渡す |
| `SetSpacePenalty(bool enabled)`、`SetSpacePenalty(IReadOnlyDictionary<string, object?>? penalty)` | 左の空白のペナルティ（韓国語）。`false` はなし、`true` は辞書が持つ規則、値の辞書はプログラムが決める規則（形は下の JSON と同じ）。null は辞書の既定 |
| `SetSpacePenaltyJson(string json)` | 同じ設定を JSON で。`false`、`true`、または `{"rules":[{"pos":["JKS"],"cost":6000}]}` のようなオブジェクト。`null` か空の文字列は辞書の既定 |
| `SetKeepWhitespace(bool keep)` | トークンがテキストの空白を残すか |
| `SetSkipWhitespace(bool skip)`、`ResetSkipWhitespace()` | トークナイズの前に空白を飛ばすか（辞書の既定の代わり） |
| `SetBreakCharacters(string characters)`、`ResetBreakCharacters()` | 未知語の連なりを区切る文字 |
| `AppendCharacterFilter(string kind, string? argsJson = null)`、`AppendTokenFilter(string kind, string? argsJson = null)` | フィルタを名前で足す。引数は JSON のオブジェクト（[テキスト処理パイプライン](./text_processing_pipeline.md)） |
| `AppendCharacterFilter(string kind, IReadOnlyDictionary<string, object?> args)`、`AppendTokenFilter(string kind, IReadOnlyDictionary<string, object?> args)` | 同じことを、引数を値で渡してする |
| `AppendCharacterFilter(CharacterFilter filter)`、`AppendTokenFilter(TokenFilter filter)` | オブジェクトとして作った[文字フィルタ](#characterfilter)か[トークンフィルタ](#tokenfilter)を足す |

渡したオブジェクトは、ビルダーやトークナイザーより先に破棄しても、ほかのビルダーに渡してもかまいません。

### ビルド

`Build()` は、辞書とユーザー辞書を読み込み、フィルタを作り、`Tokenizer` を返します。ビルダーは、もう一度ビルドすることも、設定を変えることもできます。辞書が未設定、辞書を読み込めない、フィルタをその引数で作れない、のどれも `LinderaException` になります。

## Tokenizer

### 辞書からのトークナイザー

`Tokenizer.Create(Dictionary dictionary, TokenizerOptions? options = null)` は、読み込んだ辞書からビルダーを使わずにトークナイザーを作ります。オプションは、モード（`Mode`）、ユーザー辞書（`UserDictionary`）、左の空白のペナルティ（`SpacePenalty` か `SpacePenaltyJson`）です。`SpacePenalty` には、`SetSpacePenalty` に渡すものと同じ `bool` か値の辞書を渡します。2 つを同時には設定できません。トークナイザーは辞書とユーザー辞書から必要なものを取るので、どちらもトークナイザーより先に破棄できます。フィルタは持ちません。フィルタ付きのトークナイザーはビルダーで作ります。

```csharp
using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
using UserDictionary userDictionary = UserDictionary.LoadFor(userDictionaryFile, dictionary);
using Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions
{
    Mode = Mode.Decompose,
    UserDictionary = userDictionary,
});
Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("東京スカイツリーは関西国際空港の東です").Select(t => t.Surface)));
```

リポジトリのユーザー辞書（`resources/user_dict/ipadic_simple_userdic.csv`）で、次のように表示します：

```text
東京スカイツリー / は / 関西 / 国際 / 空港 / の / 東 / です
```

### トークナイズ

`Tokenize(string text)` は、テキストのトークンを、テキストの順に .NET の値で返します。トークンの無いテキストは、何も返しません。

### そのほかの形

| メソッド | 返すもの |
| --- | --- |
| `TokenizeSurfaces(string text)` | トークンの表層だけ（`SurfaceToken`）と位置。詳細は持たない。品詞が要らず語だけが要るプログラムのための速い方法 |
| `TokenizeNBest(string text, int n, NBestOptions? options = null)` | 上位 `n` 個までのトークナイズ（`NBestResult`）を、良い順に、それぞれのコストとともに。`Unique` は前のものと語の境界が同じトークナイズを除き、`CostThreshold` は最良のコストにその値を足したより高いものを除く |
| `TokenizeBatch(IReadOnlyList<string> texts, BatchOptions? options = null)` | 各テキストのトークンを、テキストの順に。各テキストについて `Tokenize` が返すもの |
| `TokenizeSurfacesBatch(IReadOnlyList<string> texts, BatchOptions? options = null)` | 各テキストの表層 |
| `TokenizeNBestBatch(IReadOnlyList<string> texts, int n, NBestOptions? nbest = null, BatchOptions? options = null)` | 各テキストの上位 N 個のトークナイズ |

複数のテキストをトークナイズするメソッドは、ライブラリのスレッドで動きます。`MaxThreads` はその数で、既定の 0 はシステムが示すスレッド数です。1 つのトークナイザーの、複数のテキストをトークナイズする呼び出しは、ライブラリのトークナイザー 1 つの上で順番に進みます（そのトークナイザーがスレッドを持ち続けるため）。1 つのテキストでの失敗は、呼び出し全体の失敗になります（テキストの順で最初に失敗したもの）。負の `n` や `MaxThreads` は `ArgumentOutOfRangeException` です。

一括は、たくさんのテキストをトークナイズするいちばん速い方法ではありません。各テキストのトークンを .NET の値にする処理が、呼び出したスレッドで 1 テキストずつ進むためです。144 文字のテキスト 1,024 個を 32 プロセッサーで処理したとき、`TokenizeBatch` は約 27 ms、1 スレッドで `Tokenize` を 1,024 回呼んだときは約 25 ms、1 つのトークナイザーを 16 スレッドから `Tokenize` で呼んだときは約 3.5 ms でした。たくさんのテキストには、1 つの `Tokenizer` を複数のスレッドで共有する方法を使ってください。

```csharp
foreach (SurfaceToken surface in tokenizer.TokenizeSurfaces("関西国際空港限定トートバッグ"))
{
    Console.WriteLine($"{surface.Surface} {surface.Start}..{surface.End}");
}

foreach (NBestResult result in tokenizer.TokenizeNBest("すもももももももものうち", 2))
{
    Console.WriteLine($"{result.Cost} {string.Join(" / ", result.Tokens.Select(t => t.Surface))}");
}

string[] texts = ["東京都に住む", "関西国際空港"];
IReadOnlyList<IReadOnlyList<Token>> batch = tokenizer.TokenizeBatch(texts, new BatchOptions { MaxThreads = 2 });
for (int i = 0; i < texts.Length; i++)
{
    Console.WriteLine($"{texts[i]}: {batch[i].Count} tokens");
}
```

IPADIC で、表層は `関西国際空港 0..6`、`限定 6..8`、`トートバッグ 8..14`、`すもももももももものうち` の最良のトークナイズは `すもも` / `も` / `もも` / `も` / `もも` / `の` / `うち`、一括の結果はトークン 4 個と 1 個です。

### Token

| プロパティ | 内容 |
| --- | --- |
| `Surface` | 表層形。フィルタの後のトークンのテキスト |
| `Start`、`End` | テキストの中でのトークンの範囲。.NET の文字列の添字（[位置](../lindera-dotnet.md#位置)） |
| `ByteStart`、`ByteEnd` | テキストの UTF-8 の中でのトークンの範囲。ライブラリが返すもの |
| `Position` | トークンの中での位置（0 から） |
| `PositionLength` | トークンが占める位置の数。ふつうは 1 で、トークンフィルタが複数のトークンから作ったトークンと、部分と一緒に残したトークンでは 2 以上になる |
| `Details` | 辞書での語の項目（品詞、読みなど）。最初に読んだときに文字列になる |
| `WordId` | 辞書での語の ID |
| `IsUnknown` | 語が辞書に無いか |
| `Dependency` | トークンの文節と係り先。トークンフィルタ `japanese_dependency` が書かなければ null |

[トークンフィルタ](#tokenfilter)に渡すトークンは、プログラムが作ることもできます。

### SurfaceToken と NBestResult

`SurfaceToken` は値で、`Token` と同じ `Surface`、`Start`、`End`、`ByteStart`、`ByteEnd` を持ちます。`NBestResult` は、トークナイズのトークン（`Tokens`）とコスト（`Cost`、低いほど良い）を持ちます。各トークナイズのトークンは、自分の詳細のバイト列だけを持ち、ほかのトークナイズのものは持ちません。

### Dependency

`Dependency` は、トークンフィルタ `japanese_dependency` が書く値です：

| プロパティ | 内容 |
| --- | --- |
| `Score` | 文節を係り先につないだ判断のスコア |
| `Sentence` | テキストの中での文の番号（0 から） |
| `Bunsetsu` | 文の中でのトークンの文節の番号（0 から） |
| `Head` | 係り先の文節の番号。文の最後の文節は null |
| `Role` | 文節の中でのトークンの役割：`BunsetsuRole.Head`、`Function`、`HeadFunction`、`Other` |

`LinderaNames.Of(BunsetsuRole role)` は、ライブラリが役割に付ける名前（`head` など）です。

## CharacterFilter

単独で使える文字フィルタです。組み合わせて使うプログラムの例は、[フィルタを単独で使う](./text_processing_pipeline.md#フィルタを単独で使う)にあります。

| メンバー | すること |
| --- | --- |
| `new CharacterFilter(string kind, string? argsJson = null)`、`new CharacterFilter(string kind, IReadOnlyDictionary<string, object?> args)` | 名前と引数からフィルタを作る。どちらも `AppendCharacterFilter` に渡すものと同じ |
| `Apply(string text)` | フィルタをテキストに適用し、`FilteredText` を返す |
| `Dispose()` | フィルタを解放する |

文字フィルタに無い名前と、フィルタが処理できない引数は、フィルタを作るときに `LinderaException` になります。フィルタが知らない引数など、一部の誤りは、v7 では警告が出て無視され、v8.0.0 ではエラーになります。[設定の書き間違い](../lindera-analysis/configuration.md#設定の書き間違い)を参照してください。

フィルタは、作った後に変わりません。1 つのフィルタを、いくつのテキストにも、同時に複数のスレッドからも、複数のビルダーでも使えます。

### FilteredText

文字フィルタをテキストに適用した結果です。.NET の値なので、破棄するものはなく、元のフィルタも必要としません。

| メンバー | 内容 |
| --- | --- |
| `Text` | フィルタを適用したテキスト |
| `CorrectStartOffset(int offset)` | `Text` でのトークンの始まりが、フィルタを適用する前のテキストのどこに当たるか。どちらも、トークンの `Start` と同じく .NET の文字列の添字。負の位置は 0、末尾より後ろの位置は末尾として扱う |
| `CorrectEndOffset(int offset)` | 同じことを、トークンの終わりを直すときに使う |

```csharp
FilteredText filtered = normalize.Apply("㍿の本");
// The end of 株式会社, and that of ㍿.
int end = "株式会社".Length;
Console.WriteLine($"{filtered.Text} {end} {filtered.CorrectEndOffset(end)}");
```

これは `株式会社の本 4 1` を表示します。`株式会社` は適用した後のテキストの最初の 4 文字、`㍿` は適用する前のテキストの最初の 1 文字です。2 つのメソッドの結果が違うのは、次の 2 つの場合です。フィルタが 1 文字の代わりに書いた文字の間の位置は、`CorrectStartOffset` では元の文字の始まり、`CorrectEndOffset` では終わりになります。たとえば `株式会社` の途中の位置 2 は、`㍿` の始まりの 0 と、終わりの 1 です。フィルタが文字を消したところは、`CorrectStartOffset` では消した文字の後ろ、`CorrectEndOffset` では前になります（[トークンの始まりと終わり](../concepts/filters_in_each_language.md#トークンの始まりと終わり)を参照）。

## TokenFilter

単独で使えるトークンフィルタです。`CharacterFilter` と同じく、作った後に変わりません。

| メンバー | すること |
| --- | --- |
| `new TokenFilter(string kind, string? argsJson = null)`、`new TokenFilter(string kind, IReadOnlyDictionary<string, object?> args)` | 名前と引数からフィルタを作る。どちらも `AppendTokenFilter` に渡すものと同じ |
| `Apply(IReadOnlyList<Token> tokens, Dictionary dictionary)` | テキストの順に並んだトークンにフィルタを適用し、結果のトークンを返す |
| `Dispose()` | フィルタを解放する |

トークンフィルタに無い名前と、フィルタが処理できない引数は、フィルタを作るときに `LinderaException` になります。`japanese_dependency` の `model` のようなファイルを読み込めないときも同じです。

`dictionary` は、トークンの辞書です。フィルタは、詳細情報のフィールドの名前を決めるスキーマと、辞書の名前を読みます。語は引きません。渡したトークンは変わらず、返されるトークンは、渡したトークンと何も共有しません。

渡すトークンは、トークナイザーの結果でも、プログラムが作ったトークンでもかまいません：

```csharp
Token[] tokens =
[
    new("東京", 0, 2, 0) { Details = ["名詞", "固有名詞", "地域", "一般"] },
    new("は", 2, 3, 1) { Details = ["助詞", "係助詞", "*", "*"] },
];
IReadOnlyList<Token> filtered = stopTags.Apply(tokens, dictionary);
```

`stopTags` がタグ `助詞,係助詞` の `japanese_stop_tags` のとき、`東京` だけが残ります。プログラムがトークンを作るときの規則は、次のとおりです。

- コンストラクターには、表層形、始まり、終わり、位置を渡す。`PositionLength`（設定しなければ 1）、`Details`、`WordId`、`IsUnknown`、`Dependency` は、初期化子で設定できる
- 数は負にしない。`PositionLength` は 1 以上にし、`End` は `Start` より小さくしない。フィルタは、位置が表層形の長さと合わなくても、そのまま引き継ぐ
- `ByteStart` と `ByteEnd` は -1 になる。プログラムが UTF-8 での位置を渡さないためである。そのトークンからフィルタが作ったトークンでも -1 になる

この規則に反するトークンや、`Role` が定数のどれでもないトークンがあると、`Apply` は種類 `InvalidArgument` の `LinderaException` を投げます。

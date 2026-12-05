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
| `Name`、`Encoding` | 辞書のメタデータにある名前とエンコーディング |
| `GetMetadata()` | 辞書のメタデータの写し（[辞書管理](./dictionary_management.md#metadata)） |
| `Dispose()` | 辞書を解放する |

存在しないパスは種類 `IO`、ライブラリが持たない埋め込みの辞書は種類 `Dictionary` の `LinderaException` になります。

## UserDictionary

| メンバー | すること |
| --- | --- |
| `static UserDictionary LoadFor(string uri, Dictionary dictionary)` | 辞書に合わせてユーザー辞書を読み込む。語の CSV ファイル（辞書のメタデータでビルドする）か、ビルド済みのユーザー辞書のパス。語の文脈 ID を、辞書の連接表と照らし合わせる |
| `static UserDictionary Load(string uri, Metadata metadata)` | ユーザー辞書をメタデータで読み込む。CSV の文脈 ID は照らし合わせない（[辞書管理](./dictionary_management.md#ユーザー辞書のビルド)） |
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
| `new TokenizerBuilder()` | ライブラリの既定の設定（normal モード、フィルタなし、辞書は未設定）のビルダー |
| `static TokenizerBuilder FromFile(string path)` | 設定ファイル（YAML か JSON）の設定のビルダー。Lindera の CLI と同じ読み方 |
| `Dispose()` | ビルダーを解放する。ビルダーが作ったトークナイザーは、ビルダーを必要としない |

### 設定

設定のメソッドはビルダーを返すので、続けて書けます。ライブラリが値を断ると、その場で例外を投げます。

| メソッド | 設定するもの |
| --- | --- |
| `SetMode(Mode mode)` | モード |
| `SetDictionary(string uri)` | 辞書。`Build` が読み込む |
| `SetUserDictionary(string uri)` | ユーザー辞書。CSV ファイルかビルド済みのユーザー辞書のパスで、`Build` が読み込む |
| `SetSpacePenaltyJson(string json)` | 左の空白のペナルティ（韓国語）を JSON で。`false` はなし、`true` は辞書が持つ規則、`{"rules":[{"pos":["JKS"],"cost":6000}]}` のようなオブジェクトはその規則。`null` か空の文字列は辞書の既定 |
| `SetKeepWhitespace(bool keep)` | トークンがテキストの空白を残すか |
| `SetSkipWhitespace(bool skip)`、`ResetSkipWhitespace()` | トークナイズの前に空白を飛ばすか（辞書の既定の代わり） |
| `SetBreakCharacters(string characters)`、`ResetBreakCharacters()` | 未知語の連なりを区切る文字 |
| `AppendCharacterFilter(string kind, string? argsJson = null)`、`AppendTokenFilter(string kind, string? argsJson = null)` | フィルタを名前で足す。引数は JSON のオブジェクト（[テキスト処理パイプライン](./text_processing_pipeline.md)） |

### ビルド

`Build()` は、辞書とユーザー辞書を読み込み、フィルタを作り、`Tokenizer` を返します。ビルダーは、もう一度ビルドすることも、設定を変えることもできます。辞書が未設定、辞書を読み込めない、フィルタをその引数で作れない、のどれも `LinderaException` になります。

## Tokenizer

### 辞書からのトークナイザー

`Tokenizer.Create(Dictionary dictionary, TokenizerOptions? options = null)` は、読み込んだ辞書からビルダーを使わずにトークナイザーを作ります。オプションは、モード（`Mode`）、ユーザー辞書（`UserDictionary`）、左の空白のペナルティ（`SpacePenaltyJson`）です。トークナイザーは辞書とユーザー辞書から必要なものを取るので、どちらもトークナイザーより先に破棄できます。フィルタは持ちません。フィルタ付きのトークナイザーはビルダーで作ります。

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

一括は、たくさんのテキストをトークナイズするいちばん速い方法ではありません。ライブラリが、各テキストの結果を呼び出したスレッドでまとめるためです（[issue 1559](https://github.com/lindera/lindera/issues/1559)）。1,380 文字のテキスト 1,024 個を 32 プロセッサーで処理したとき、`TokenizeBatch` は毎秒約 2,000 個、1 つのトークナイザーを 16 スレッドから `Tokenize` で呼んだときは毎秒約 18,000 個でした。たくさんのテキストには、1 つの `Tokenizer` を複数のスレッドで共有する方法を使ってください。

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
| `Details` | 辞書での語の項目（品詞、読みなど）。最初に読んだときに文字列になる |
| `WordId` | 辞書での語の ID |
| `IsUnknown` | 語が辞書に無いか |
| `Dependency` | トークンの文節と係り先。トークンフィルタ `japanese_dependency` が書かなければ null |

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

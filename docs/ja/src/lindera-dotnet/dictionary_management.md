# 辞書管理

パッケージ `Lindera` の、辞書そのものを扱う型です。辞書とユーザー辞書のビルド、メモリからの読み込み、辞書のメタデータ、スキーマを扱います。トークナイザーのための辞書の読み込みは、[トークナイザー API](./tokenizer_api.md#dictionary) にあります。型に共通する決まり（寿命、エラー、スレッド）は、[Lindera .NET](../lindera-dotnet.md#パッケージの仕組み) にあります。

## 辞書のビルド

| メンバー | すること |
| --- | --- |
| `DictionaryBuilder.Build(string inputDir, string outputDir, Metadata metadata, BuildOptions? options = null)` | ソースファイルから辞書をビルドする |
| `BuildOptions.ContextIdFreqFile` | 文脈 ID の頻度表のパス。デフォルトは無し |

`DictionaryBuilder.Build` は、`lindera dictionary build` と同じように、ソースファイルから辞書をビルドします。`inputDir` はソースファイル（CSV のレキシコン、`matrix.def`、`char.def`、`unk.def`）のディレクトリで、`outputDir` は辞書を書き出すディレクトリです。このディレクトリは、無ければ作られます。`metadata` は、ソースファイルの読み方を決めます。ふつうは、辞書の `metadata.json` から `Metadata.Load` で読み込みます。

`ContextIdFreqFile` は、文脈 ID の頻度表（辞書クレートの `context_id_freq.txt` など）をビルドに渡します。頻度表は、メタデータが `connection_id_mapping` を有効にしているときだけ読まれます。ko-dic と UniDic の `metadata.json` が、これを有効にしています。このときビルドは、連接表の文脈 ID を、参照される頻度の順に付け替えます。頻度には頻度表の件数を使い、頻度表が無ければエントリの件数を使います。付け替えで変わるのはトークナイズの速さで、結果は変わりません。

呼び出しは、ソースのディレクトリか頻度表を読めないとき、種類が `IO` の `LinderaException` を投げます。メッセージは `Failed to build dictionary:` で始まります。

次の例は、メタデータを読み、辞書をビルドして読み込み、その辞書でテキストをトークナイズします。リポジトリの `resources/connection_id_mapping` には、テスト用の小さな辞書のソースがあります。エントリは `東京` の 1 つです：

```csharp
// The metadata says how the source files are read: their
// encoding and the fields of their rows.
using Metadata metadata = Metadata.Load(Path.Combine(source, "metadata.json"));
using (Schema schema = metadata.GetDictionarySchema())
{
    Console.WriteLine($"{metadata.Name} {metadata.Encoding} {schema.FieldCount}");
}

DictionaryBuilder.Build(Path.Combine(source, "source"), output, metadata);

// The directory that was written is a dictionary like any other.
using Dictionary dictionary = Dictionary.Load(output);
using Tokenizer tokenizer = Tokenizer.Create(dictionary);
foreach (Token token in tokenizer.Tokenize("東京都"))
{
    Console.WriteLine($"{token.Surface}\t{string.Join(',', token.Details)}");
}
Console.WriteLine("EOS");
```

期待される出力：

```text
connection_id_mapping UTF-8 13
東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
都	名詞,一般,*,*,*,*,*,*,*
EOS
```

## ユーザー辞書のビルド

| メンバー | すること |
| --- | --- |
| `DictionaryBuilder.BuildUserDictionaryFor(string inputFile, string outputFile, Dictionary dictionary)` | 辞書に対して、CSV ファイルからユーザー辞書をビルドし、ファイルに書き出す |
| `DictionaryBuilder.BuildUserDictionary(string inputFile, string outputFile, Metadata metadata)` | 同じことを、メタデータで行う |
| `UserDictionary.Load(string uri, Metadata metadata)` | ユーザー辞書をメタデータで読み込む |

`BuildUserDictionaryFor` と `BuildUserDictionary` は、CSV ファイル `inputFile` からユーザー辞書をビルドし、`outputFile` に書き出します。ユーザー辞書を読み込むメソッドは、ファイルの読み方を拡張子で決めるので、`outputFile` は `.bin` で終わる名前にします。書き出す先のディレクトリは、無ければ作られます。

| メソッド | ビルドに使うもの | 行の文脈 ID |
| --- | --- | --- |
| `BuildUserDictionaryFor` | `dictionary` のメタデータ | CSV をビルドするときに、辞書の連接表と照合する。連接表の外の行があると、種類が `Parse` の `LinderaException` を投げ、メッセージに行と表層形が入り（`line 2 (surface: '東武スカイツリーライン')`）、ファイルは書かれない |
| `BuildUserDictionary` | `metadata` | ここでは照合しない。トークナイザーが、そのユーザー辞書で作られるときに照合し、連接表の外のエントリを単語 ID で示す |

どちらも、CSV を読めないとき、種類が `IO` の `LinderaException` を投げます。メッセージは `Failed to build user dictionary:` で始まります。

`UserDictionary.Load` は、ユーザー辞書（`.csv` か `.bin` のファイル）をメタデータで読み込みます。[`UserDictionary.LoadFor`](./tokenizer_api.md#userdictionary) が辞書に対して読み込むのと対になるメソッドです。`BuildUserDictionary` と同じく、CSV の文脈 ID は照合しません。読み込んだ辞書があるときは、名前が `For` で終わる 2 つのメソッドを使います：

```csharp
// The file that is written ends with .bin: a user dictionary is
// loaded by what its name ends with.
string bin = Path.Combine(directory, "userdic.bin");
DictionaryBuilder.BuildUserDictionaryFor(csv, bin, dictionary);
using UserDictionary userDictionary = UserDictionary.LoadFor(bin, dictionary);
```

## メモリ上の辞書

この節のメソッドを使うには、7.5.0 より後のリリースが必要です。

| メソッド | すること |
| --- | --- |
| `Dictionary.LoadFromBytes(IReadOnlyDictionary<string, byte[]> files)` | 辞書を、ファイルの中身から読み込む |
| `UserDictionary.LoadFromBytesFor(byte[] csv, Dictionary dictionary)` | CSV ファイルの中身から、辞書に合わせてユーザー辞書を読み込む |
| `UserDictionary.LoadFromBytes(byte[] csv, Metadata metadata)` | 同じことを、メタデータでする |
| `UserDictionary.LoadBinFromBytes(byte[] bin)` | `.bin` ファイルの中身から、ユーザー辞書を読み込む |

辞書のファイルはあっても、それを置いたディレクトリが無いプログラムがあります。ファイルがリソースとしてプログラムに埋め込まれている場合や、アーカイブやオブジェクトストレージの中にある場合です。`Dictionary.LoadFromBytes` は、ビルド済みの辞書のディレクトリでの名前をキーにして、各ファイルの中身を受け取ります。名前は `metadata.json`、`char_def.bin`、`matrix.mtx`、`dict.trie`、`dict.valsidx`、`dict.vals`、`dict.wordsidx`、`dict.words`、`unk.bin` です。`NOTICE.txt` などのほかのファイルは無視されるので、ディレクトリのファイルをすべて渡せます。

次のプログラムは `lindera-dotnet/examples/Embed/Program.cs` です。アセンブリのリソースからファイルを読み、辞書を読み込んで、テキストをトークナイズします：

```csharp
// Tokenizes a text with a dictionary that is embedded in the program, and
// prints each token with its details, one per line.
//
//     Embed [<text>]
//
// The files of a built dictionary are resources of the program, which
// Embed.csproj puts there when the program is compiled: it then needs no
// file for the dictionary when it runs.

using System.Reflection;
using Lindera;

string text = args.Length > 0 ? args[0] : "関西国際空港限定トートバッグ";

try
{
    using Dictionary dictionary = LoadDictionary("dictionary/");

    // The dictionary is one like any other.
    using Tokenizer tokenizer = Tokenizer.Create(dictionary);
    foreach (Token token in tokenizer.Tokenize(text))
    {
        Console.WriteLine($"{token.Surface}\t{string.Join(',', token.Details)}");
    }
    Console.WriteLine("EOS");
    return 0;
}
catch (LinderaException e)
{
    Console.Error.WriteLine($"{e.Kind}: {e.Message}");
    return 1;
}

// Loads a dictionary from the resources of the program whose names start with
// a prefix.
static Dictionary LoadDictionary(string prefix)
{
    // The content of each file by its name, without the prefix. The files a
    // dictionary does not have, such as NOTICE.txt, are ignored.
    var files = new Dictionary<string, byte[]>();
    Assembly assembly = Assembly.GetExecutingAssembly();
    foreach (string resource in assembly.GetManifestResourceNames())
    {
        if (resource.StartsWith(prefix, StringComparison.Ordinal))
        {
            using Stream stream = assembly.GetManifestResourceStream(resource)!;
            byte[] content = new byte[stream.Length];
            stream.ReadExactly(content);
            files[resource[prefix.Length..]] = content;
        }
    }
    return Dictionary.LoadFromBytes(files);
}
```

パッケージを追加したコンソールプロジェクト（[インストール](./installation.md)を参照）に、このプログラムを置きます。プロジェクトファイルには、`Embed.csproj` にある次の行を足します。ディレクトリのファイルを、それぞれの名前で埋め込む設定です：

```xml
  <!-- The files of the dictionary are resources of the program, each by its
       name. DictionaryDirectory is where they are when it is compiled. -->
  <PropertyGroup>
    <DictionaryDirectory Condition="'$(DictionaryDirectory)' == ''">dictionary</DictionaryDirectory>
  </PropertyGroup>
  <ItemGroup>
    <EmbeddedResource Include="$(DictionaryDirectory)/*" LogicalName="dictionary/%(Filename)%(Extension)" />
  </ItemGroup>
```

プロパティ `DictionaryDirectory` を指定しないと、プロジェクトファイルの隣の `dictionary` を使います。辞書のディレクトリを指定して実行します：

```bash
dotnet run -p:DictionaryDirectory=/path/to/lindera-ipadic
```

期待される出力：

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

辞書はアセンブリの中にあるので、実行するときに辞書のファイルは要りません。単一ファイルや Native AOT で publish したプログラムでも同じです。

ビルドがファイルを埋め込み直すのは、前回のビルドより新しいファイルがあるときだけです。`unzip` で展開したファイルの日時はアーカイブの中の日時なので、前回のビルドより古いことがあります。辞書のファイルを置き換えたら、プログラム全体をビルドし直してください：

```bash
dotnet build --no-incremental -p:DictionaryDirectory=/path/to/lindera-ipadic
```

ライブラリは中身をコピーします。メソッドが返ったら、プログラムは中身を書き換えることも、手放すこともできます。

ディレクトリがある場合は [`Dictionary.Load`](./tokenizer_api.md#dictionary) を使ってください。大きなファイルをメモリマップするので、使う部分だけが読み込まれます。バイト列から読み込んだ辞書は、全体がメモリに載ります。v7.5.0 の IPADIC の辞書では 47.5 MB です。呼び出しの間は、プログラムが渡す中身もメモリにあります。上のプログラムでは、リソースからコピーしたものです。この辞書を使って Linux（x86_64）で測ると、使うメモリの最大値は、上のプログラムで約 178 MB、ディレクトリから辞書を読み込む[クイックスタート](./quickstart.md)のプログラムで約 38 MB でした。

ユーザー辞書は 1 つのファイルで、形式ごとにメソッドがあります：

| メソッド | 読み込むもの | 行の文脈 ID |
| --- | --- | --- |
| `UserDictionary.LoadFromBytesFor` | CSV ファイルの中身。`dictionary` のメタデータでビルドする | 辞書の連接表と照らし合わせる。例外のメッセージに、行と表層形が入る |
| `UserDictionary.LoadFromBytes` | CSV ファイルの中身。`metadata` でビルドする | ここでは照らし合わせない。そのユーザー辞書でトークナイザーを作るときに照らし合わせる |
| `UserDictionary.LoadBinFromBytes` | `BuildUserDictionaryFor` か `BuildUserDictionary` が書き出した `.bin` ファイルの中身 | ここでは照らし合わせない。そのユーザー辞書でトークナイザーを作るときに照らし合わせる |

```csharp
byte[] csv = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n"u8.ToArray();
using UserDictionary userDictionary = UserDictionary.LoadFromBytesFor(csv, dictionary);
```

ライブラリは、これらの中身も、必要な分をコピーします。

| 例外 | どんなとき |
| --- | --- |
| `ArgumentNullException` | 引数か、ファイルの中身が null。中身のときは、メッセージにファイルの名前が入る |
| `ArgumentException` | ファイルの名前に、対になっていないサロゲートがある（UTF-8 にできない） |
| `ObjectDisposedException` | `dictionary` か `metadata` が破棄されている |
| 種類が `Dictionary` の `LinderaException` | 辞書のファイルが足りない。メッセージに、その名前が入る |
| 種類が `Parse` の `LinderaException` | 辞書の[フォーマットバージョン](../lindera-dictionary/architecture.md#辞書フォーマットバージョン)が、ライブラリの読めるものと違う。または、中身を読めない（辞書のファイルが途中で切れている、ユーザー辞書の CSV でない、など）。辞書のファイルのときは、メッセージにその名前が入る |
| 種類が `Build` の `LinderaException` | ユーザー辞書の CSV に、同じ表層形の行が 255 行を超えてある |

これらの `LinderaException` のメッセージは、`Failed to load dictionary from bytes:` か `Failed to load user dictionary from bytes:` で始まります。

## Metadata

辞書のメタデータです。辞書の `metadata.json` の内容にあたります。

| メンバー | すること |
| --- | --- |
| `new Metadata()` | デフォルトの値のメタデータを作る |
| `static Metadata Load(string path)` | 辞書の `metadata.json` のような JSON ファイルから、メタデータを読み込む |
| `Dictionary.GetMetadata()` | 読み込んだ辞書のメタデータの写し |
| `Dispose()` | メタデータを解放する |

`Metadata.Load` は、ファイルを読めないときは種類が `IO` の、中身がメタデータの JSON でないときは種類が `Parse` の `LinderaException` を投げます。辞書のメタデータは写しです。辞書はその写しを必要とせず、写しより先に破棄できます。

それぞれの値は、読み書きできるプロパティです：

| プロパティ | 型 | デフォルト | 内容 |
| --- | --- | --- | --- |
| `Name` | `string` | `default` | 辞書の名前 |
| `Encoding` | `string` | `UTF-8` | ソースファイルの文字エンコーディング |
| `DefaultWordCost` | `short` | -10000 | コストを持たない、ユーザー辞書の簡易形式のエントリのコスト |
| `DefaultLeftContextId` | `ushort` | 1288 | ユーザー辞書の簡易形式のエントリの左文脈 ID |
| `DefaultRightContextId` | `ushort` | 1288 | ユーザー辞書の簡易形式のエントリの右文脈 ID |
| `DefaultFieldValue` | `string` | `*` | ユーザー辞書の簡易形式のエントリに無いフィールドの値 |
| `FlexibleCsv` | `bool` | `false` | CSV ファイルの行ごとに列の数が違ってもよいか |
| `SkipInvalidCostOrId` | `bool` | `false` | コストか文脈 ID が不正な行を、ビルドが失敗せずに読み飛ばすか |

```csharp
using var metadata = new Metadata();
Console.WriteLine($"{metadata.Name} {metadata.Encoding} {metadata.DefaultWordCost}");

metadata.Name = "my-dictionary";
metadata.DefaultWordCost = -5000;
Console.WriteLine($"{metadata.Name} {metadata.DefaultWordCost}");

// The schema of the user dictionaries: the fields of a simple entry.
using Schema schema = metadata.GetUserDictionarySchema();
Console.WriteLine(string.Join(' ', schema.Fields));
```

```text
default UTF-8 -10000
my-dictionary -5000
surface reading pronunciation
```

メタデータの 2 つのスキーマと、メタデータが同梱する左側空白ペナルティのルールは、次のメンバーで扱います：

| メンバー | すること |
| --- | --- |
| `GetDictionarySchema()` | 辞書のスキーマ（レキシコンの行のフィールド）の写し |
| `SetDictionarySchema(Schema schema)` | 辞書のスキーマを設定する。メタデータがその写しを持つ |
| `GetUserDictionarySchema()` | ユーザー辞書のスキーマ（簡易形式のエントリのフィールド。デフォルトは `surface`、`reading`、`pronunciation`）の写し |
| `SetUserDictionarySchema(Schema schema)` | ユーザー辞書のスキーマを設定する。メタデータがその写しを持つ |
| `SpacePenaltyJson` | メタデータが同梱する左側空白ペナルティのルール。JSON のテキストか null |

読み出したスキーマは新しい `Schema` で、呼び出し側が破棄します。メタデータは自分の写しを持つので、設定に使ったスキーマはすぐに破棄できます。

`SpacePenaltyJson` は、ルールを JSON のテキスト（`{"rules":[{"pos":["JKS"],"cost":6000}]}`）で返します。[`SetSpacePenaltyJson`](./tokenizer_api.md#設定) と `TokenizerOptions.SpacePenaltyJson` に渡せる形です。ko-dic 以外のメタデータのように、ルールの無いメタデータでは null です。

ファイルから読み込んだメタデータは、ここでは設定できない設定も保持します。左側空白ペナルティのルール、`skip_whitespace`、`connection_id_mapping`、`skip_invalid_encoding`、ソースファイルの形式です。そのメタデータでビルドした辞書は、`lindera dictionary build` がビルドするのと同じ辞書になります。

1 つのメタデータを、複数のスレッドで共有できます。呼び出しは順番に処理され、メタデータを使ってビルドや読み込みをする呼び出しは、値を設定する呼び出しが終わるのを待ちます。

## Schema

辞書のスキーマです。エントリのフィールドの名前を、CSV の列の順に持ちます。スキーマは、作った後は変わらず、複数のスレッドから同時に使えます。

| メンバー | すること |
| --- | --- |
| `new Schema(IEnumerable<string> fields)` | フィールドの名前からスキーマを作る。スキーマは名前の写しを持つ |
| `static Schema CreateDefault()` | デフォルトのスキーマを作る |
| `Dispose()` | スキーマを解放する |

デフォルトのスキーマは、13 個のフィールドを持ちます。フィールドは `surface`、`left_context_id`、`right_context_id`、`cost`、`major_pos`、`pos_detail_1`、`pos_detail_2`、`pos_detail_3`、`conjugation_type`、`conjugation_form`、`base_form`、`reading`、`pronunciation` です。

スキーマの最初の 4 つのフィールドは、名前が何であっても、表層形、左文脈 ID、右文脈 ID、コストです。その後のフィールドは、辞書ごとのカスタムフィールドで、トークンが詳細情報として返すものです。

| メンバー | 戻り値 |
| --- | --- |
| `FieldCount` | フィールドの数 |
| `Fields` | フィールドの名前 |
| `CustomFields` | 最初の 4 つより後のフィールドの名前 |
| `NameAt(int index)` | 指定した位置のフィールドの名前。スキーマに無い位置には null |
| `IndexOf(string name)` | その名前のフィールドの位置。スキーマにその名前のフィールドが無ければ null |
| `Field(string name)` | その名前のフィールドの定義（`FieldDefinition`）。スキーマにその名前のフィールドが無ければ null |
| `ValidateRecord(IReadOnlyList<string> record)` | 1 つのエントリ（CSV の 1 行）の値を、スキーマと照合する |

```csharp
using var schema = new Schema(["surface", "left_context_id", "right_context_id", "cost", "pos", "reading"]);
// The fields after the first four are what a token gives as its
// details.
Console.WriteLine(string.Join(' ', schema.CustomFields));
Console.WriteLine(schema.IndexOf("reading"));

if (schema.Field("cost") is FieldDefinition field)
{
    Console.WriteLine($"{field.Index} {field.Name} {field.Type} {LinderaNames.Of(field.Type)}");
}

// A row of a CSV is checked against the schema.
try
{
    schema.ValidateRecord(["東京", "1", "2"]);
}
catch (LinderaException e)
{
    Console.WriteLine($"{e.Kind}: {e.Message}");
}
```

```text
pos reading
5
3 cost Cost cost
Validation: CSV row has 3 fields but schema requires 6 fields
```

`ValidateRecord` は、値の数がスキーマのフィールドの数より少ないときと、スキーマのフィールドの値が空のとき（`Field reading is missing or empty`）に、種類が `Validation` の `LinderaException` を投げます。文脈 ID とコストは、空白だけの値も認めません。スキーマのフィールドより後ろの値は、照合しません。

## FieldDefinition と FieldType

`FieldDefinition` は、スキーマの 1 つのフィールドの定義で、値です：

| プロパティ | 型 | 内容 |
| --- | --- | --- |
| `Index` | `int` | スキーマの中でのフィールドの位置。0 から数える |
| `Name` | `string` | フィールドの名前 |
| `Type` | `FieldType` | フィールドの種類 |
| `Description` | `string?` | フィールドの説明。スキーマが返す定義には、説明が無い（null） |

`FieldType` は次の値のどれかで、`LinderaNames.Of(FieldType)` がライブラリの付ける名前を返します：

| 値 | 名前 | フィールド |
| --- | --- | --- |
| `FieldType.Surface` | `surface` | 1 つ目。語の表層形 |
| `FieldType.LeftContextId` | `left_context_id` | 2 つ目。左文脈 ID |
| `FieldType.RightContextId` | `right_context_id` | 3 つ目。右文脈 ID |
| `FieldType.Cost` | `cost` | 4 つ目。語のコスト |
| `FieldType.Custom` | `custom` | 4 つ目より後のすべてのフィールド |

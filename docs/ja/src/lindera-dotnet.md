# Lindera .NET

Lindera .NET は、Lindera 形態素解析エンジンの .NET バインディングです。nuget.org のパッケージ `Lindera` が、Lindera の C の API（[Lindera C](./lindera-c.md)）をソース生成の P/Invoke で呼び出します。C#、F# などの .NET の言語から使えます。

> [!NOTE]
> このバインディングは、呼び出す C の API（[Lindera C](./lindera-c.md)）と同じく実験的です。C の API のすべてを持ち、トークナイズ、辞書のメタデータとスキーマの読み書き、辞書のビルド、コーパスからの辞書の学習、係り受けのモデルの学習ができます。トークナイズは、ビルダーか読み込んだ辞書から、モード、ユーザー辞書、文字フィルタ、トークンフィルタを使ってでき、表層だけ、上位 N 個、複数のテキストを 1 回の呼び出しで、という形もあります。

## 特徴

- **多言語対応**: 日本語（IPADIC、IPADIC NEologd、UniDic、JUMAN、SudachiDict）、韓国語（ko-dic）、中国語（CC-CEDICT、Jieba）のテキストをトークナイズ
- **モードとユーザー辞書**: normal モードと、ペナルティ付きの decompose モード。辞書の語に、プログラムが語を足せる
- **N-best と一括のトークナイズ**: テキストの上位 N 個のトークナイズと、複数のテキストを 1 回の呼び出しでライブラリのスレッドに任せるトークナイズ
- **辞書管理**: 辞書とユーザー辞書をソースファイルからビルドし、プログラムのリソースなどのメモリから読み込み、辞書のメタデータとスキーマを読む
- **学習**: アノテーション付きコーパスから辞書を学習する。設定は `lindera dictionary train` と同じ。係り受けのモデルの区切りと解析器も学習する
- **テキスト処理パイプライン**: 文字フィルタとトークンフィルタを組み合わせる。引数は .NET の値か JSON で渡す。フィルタを単独で適用することもできる
- **係り受け解析**: トークンフィルタ `japanese_dependency` が、各トークンの文節と係り先を書き込む
- **.NET の値としてのトークン**: トークナイズの結果はオブジェクトのリストで返り、破棄するものがない。位置は .NET の文字列の添字で引ける
- **スレッドでの並列処理**: 複数のスレッドが、1 つのトークナイザーで同時にトークナイズできる
- **1 つのパッケージ**: Linux・macOS・Windows の x64 と arm64 のネイティブライブラリをパッケージに含む。Native AOT とトリミングに対応

## パッケージとライブラリ

パッケージは、[Lindera C](./lindera-c.md) のライブラリをプラットフォームごとに `runtimes/<rid>/native/` に持ち、.NET はプログラムが動くマシンのものを読み込みます（[インストール](./lindera-dotnet/installation.md)）。パッケージの版は Lindera の版で、同じ版のライブラリを持ちます。

パッケージのアセンブリは `Lindera.DotNet.dll` で、名前空間は `Lindera` です。`Lindera.dll` にしないのは、ファイル名の大文字と小文字を区別しない Windows では、それがライブラリのファイル `lindera.dll` と同じ名前になるためです。ランタイムを指定して publish したプログラムは、この 2 つを同じディレクトリに持ちます。

パッケージは .NET 10 を対象にし、.NET 10 以降で動きます。

## パッケージの仕組み

### 寿命

`Tokenizer`、`TokenizerBuilder`、`CharacterFilter`、`TokenFilter`、`Dictionary`、`UserDictionary`、`Metadata`、`Schema` はライブラリのメモリを持ち、`Dispose` がそれを解放します。`using` を使うと、スコープの終わりで破棄されます。破棄しなかったものはガベージコレクターが見つけたときに解放されますが、ガベージコレクターにはライブラリのメモリが見えないので、たくさん作るプログラムは破棄してください。`Dispose` の後の呼び出しは `ObjectDisposedException` を投げ、2 回目の `Dispose` は何もしません。

結果のトークンは .NET の値です。文字フィルタが返す `FilteredText` も同じです。ライブラリの結果は `Tokenize` が戻る前に解放されます。トークンの詳細（`Details`）は、最初に読まれたときに文字列になります。それまでのあいだ、トークンはそのテキストのトークンのバイト列を持ちます。このバイト列は、1 回の呼び出しのトークンで共有します。

### 位置

トークンの `Start` と `End` は .NET の文字列の添字（UTF-16 のコード単位）で、`ByteStart` と `ByteEnd` は、ライブラリが返す UTF-8 での位置です。`text[token.Start..token.End]` は、トークナイズしたテキストの中でのトークンの範囲です。フィルタが表層を書き換えない限り（小文字化、正規化、読みなど）、表層と一致します。文字フィルタが範囲を置き換えると、位置が文字の途中を指すことがあります。そのときは、始まりをその文字の先頭に、終わりをその文字の末尾に動かします。

### エラー

ライブラリの失敗は `LinderaException` で、失敗の種類（`Kind`）とライブラリのメッセージ（`Message`）を持ちます：

| 種類 | 意味 |
| --- | --- |
| `InvalidArgument` | 引数が正しくない |
| `Dictionary` | 辞書が見つからない、読み込めない、または解決できない |
| `Build` | トークナイザーなどの部品を作れない |
| `IO` | 入出力に失敗した |
| `Parse` | データを解析または復号できない |
| `Validation` | スキーマやレコードが正しくない |
| `Runtime` | ほかの種類に当たらない失敗 |
| `Panic` | ライブラリが panic した（ライブラリのバグ） |
| `IncompatibleLibrary` | 読み込んだライブラリがパッケージのものではない（別のインターフェース、または古い版） |

`LinderaNames.Of(LinderaErrorKind kind)` は、ライブラリが種類に付ける名前（`io` など）を返します。ライブラリ自身のエラーではない `IncompatibleLibrary` には null を返します。

```csharp
try
{
    Dictionary.Load("/no/such/dictionary");
}
catch (LinderaException e) when (e.Kind == LinderaErrorKind.IO)
{
    Console.WriteLine(e.Message);
}
```

.NET がライブラリを呼ぶ前に分かる誤りは、.NET の例外を投げます。null の引数は `ArgumentNullException`、対になっていないサロゲートを含む文字列（UTF-8 にできない）は `ArgumentException`、`Dispose` の後は `ObjectDisposedException` です。

### スレッド

複数のスレッドが 1 つの `Tokenizer` で同時にトークナイズでき、呼び出しは並列に進みます。ライブラリのトークナイザーは一度に 1 つの呼び出しにしか応えないので、`Tokenizer` は、辞書を共有する複製を持ちます。空いている複製が無いときに 1 つ作り、その数はプロセッサーの数（トークナイザーを作ったときの `Environment.ProcessorCount`）までです。それを超える呼び出しは、複製が空くのを待ちます。トークナイザーを破棄したときに動いている呼び出しは最後まで進み、複製を待っている呼び出しは `ObjectDisposedException` を投げます。

複数のテキストを 1 回の呼び出しでトークナイズするメソッド（`TokenizeBatch` など）は、ライブラリのスレッドで動きます。そのスレッドを持ち続ける最初のライブラリのトークナイザーの上で動くので、1 つのトークナイザーの一括の呼び出しは順番に進みます。

1 つの `Dictionary`、1 つの `UserDictionary`、1 つの `Schema`、1 つの `CharacterFilter`、1 つの `TokenFilter` は、複数のスレッドから同時に使えます。`TokenizerBuilder` と `Metadata` も共有でき、その呼び出しは順番に進みます。`Mode` と `Penalty` は値で、ライブラリのものを何も持ちません。

### 版

`LinderaLibrary.PackageVersion` はパッケージの版、`LinderaLibrary.Version` はプログラムが使うライブラリの版です。ライブラリのオブジェクトを作る最初の呼び出しで、ライブラリがパッケージの前提のインターフェースを持ち、パッケージより古くないことを確かめます。そうでなければ、種類 `IncompatibleLibrary` の `LinderaException` を投げます。

`LinderaLibrary.HasFeature` は、ライブラリがある feature（`"train"`、`"dependency"`、`"embed-ipadic"` など）付きでビルドされたかを返します。

## ドキュメント

- [インストール](./lindera-dotnet/installation.md) -- パッケージの追加、対応するプラットフォーム、自前のライブラリ
- [クイックスタート](./lindera-dotnet/quickstart.md) -- トークナイズするプログラム
- [トークナイザー API](./lindera-dotnet/tokenizer_api.md) -- 辞書、モード、ビルダー、トークナイザー、トークン
- [辞書管理](./lindera-dotnet/dictionary_management.md) -- 辞書のビルド、メモリからの読み込み、メタデータ、スキーマ
- [テキスト処理パイプライン](./lindera-dotnet/text_processing_pipeline.md) -- 文字フィルタとトークンフィルタ
- [学習](./lindera-dotnet/training.md) -- コーパスからの辞書の学習と、係り受けのモデルの学習

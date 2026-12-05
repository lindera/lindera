# クイックスタート

このガイドでは、Lindera .NET を使用して .NET のプログラムからテキストをトークナイズする方法を紹介します。

## 基本的なトークナイズ

次のプログラムは `lindera-dotnet/examples/Tokenize/Program.cs` です。ビルダーでトークナイザーを作り、テキストをトークナイズして、各トークンを詳細情報と一緒に表示します：

```csharp
// Tokenizes a text and prints each token with its details, one per line, as
// `lindera tokenize` does.
//
//     Tokenize <dictionary> [<text>]
//
// <dictionary> is the path of a directory that holds a built dictionary, or
// "embedded://<name>" for a dictionary the library was built with.

using Lindera;

if (args.Length < 1)
{
    Console.Error.WriteLine("usage: Tokenize <dictionary> [<text>]");
    return 2;
}
string dictionary = args[0];
string text = args.Length > 1 ? args[1] : "関西国際空港限定トートバッグ";

try
{
    // A builder collects the settings; the tokenizer is built from them.
    using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary(dictionary);
    using Tokenizer tokenizer = builder.Build();

    // The tokens are .NET values: there is nothing to free after them.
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
```

パッケージを足したコンソールのプロジェクト（[インストール](./installation.md)を参照）に置き、辞書のパスを付けて実行します：

```bash
dotnet new console -o Tokenize
cd Tokenize
dotnet add package Lindera
# Program.cs を上のプログラムで置き換える
dotnet run -- /path/to/lindera-ipadic
```

> **注意:** ビルド済みの辞書を [GitHub Releases](https://github.com/lindera/lindera/releases) からダウンロードし、展開したディレクトリのパスを指定してください。

期待される出力：

```text
関西国際空港    名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定    名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ    名詞,一般,*,*,*,*,*,*,*
EOS
```

2 つ目の引数はテキストです：

```bash
dotnet run -- /path/to/lindera-ipadic 東京都に住む
```

```text
東京    名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー
都      名詞,接尾,地域,*,*,*,都,ト,ト
に      助詞,格助詞,一般,*,*,*,に,ニ,ニ
住む    動詞,自立,*,*,五段・マ行,基本形,住む,スム,スム
EOS
```

## プログラムがしていること

1. **トークナイザーを作る。** ビルダーが設定（ここでは辞書だけ）を集め、`Build` が辞書を読み込んでトークナイザーを作ります。ビルダーの設定のメソッドは、ライブラリが値を断るとその場で例外を投げます。辞書を読み込めないときは `Build` が例外を投げます。
2. **トークナイズする。** `Tokenize` は、トークンを .NET の値のリストで返します。ライブラリの結果は `Tokenize` が戻る前に解放されるので、トークンの後に解放するものはありません。
3. **トークナイザーとビルダーを破棄する。** `using` が `Dispose` を呼び、それぞれが持つライブラリのメモリを解放します。

ライブラリの失敗は `LinderaException` です。プログラムは、失敗の種類とライブラリのメッセージを表示します：

```text
Parse: LinderaError(kind=Parse, source=failed to build tokenizer: LinderaError(kind=Io, source=Dictionary path does not exist: /no/such/dictionary))
```

## トークンのプロパティ

トークンは、テキストの中での位置と、辞書での語の項目を持ちます：

```csharp
Token token = tokens[0];
Console.WriteLine($"Surface: {token.Surface}");
Console.WriteLine($"Range: {token.Start} {token.End}");
Console.WriteLine($"Byte range: {token.ByteStart} {token.ByteEnd}");
Console.WriteLine($"Position: {token.Position}");
Console.WriteLine($"Unknown: {token.IsUnknown}");
Console.WriteLine($"Details: {token.Details.Count}");
Console.WriteLine($"Part of speech: {token.Details[0]}");
```

IPADIC で `東京都` の最初のトークンについて、次のように表示します：

```text
Surface: 東京
Range: 0 2
Byte range: 0 6
Position: 0
Unknown: False
Details: 9
Part of speech: 名詞
```

`WordId` は辞書での語の ID で、`Dependency` はトークンフィルタ `japanese_dependency` が書いた係り受けです（フィルタが無ければ null）。

`Start` と `End` は .NET の文字列の添字です。基本多言語面の外の文字は 2 つのコード単位を使います。`ByteStart` と `ByteEnd` は UTF-8 での位置です：

```csharp
string text = "😀東京";
foreach (Token token in tokenizer.Tokenize(text))
{
    Console.WriteLine($"{text[token.Start..token.End]} {token.Start}..{token.End} bytes {token.ByteStart}..{token.ByteEnd}");
}
```

```text
😀 0..2 bytes 0..4
東京 2..4 bytes 4..10
```

## フィルタ

文字フィルタとトークンフィルタは、名前でビルダーに追加します。引数は JSON のオブジェクトで渡すか、省きます：

```csharp
using TokenizerBuilder builder = new TokenizerBuilder()
    .SetDictionary("embedded://ipadic")
    .AppendCharacterFilter("unicode_normalize", """{"kind": "nfkc"}""")
    .AppendTokenFilter("lowercase");
using Tokenizer tokenizer = builder.Build();
```

この 2 つで、`ＬＩＮＤＥＲＡ` は 1 つのトークン `lindera` になります（`embedded://ipadic` はライブラリが埋め込んだ辞書を指します。パッケージのライブラリでは、ディレクトリのパスを渡します）。

## スレッド

1 つのトークナイザーが、プログラムの複数のスレッドに応えます。`Tokenize` の呼び出しは並列に進み、スレッドごとにトークナイザーを作り直す必要はありません：

```csharp
using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary("embedded://ipadic");
using Tokenizer tokenizer = builder.Build();
Parallel.For(0, texts.Length, i =>
{
    counts[i] = tokenizer.Tokenize(texts[i]).Count;
});
```

[Lindera .NET](../lindera-dotnet.md#スレッド) を参照してください。

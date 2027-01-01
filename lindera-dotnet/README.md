# lindera-dotnet

.NET bindings for [Lindera](https://github.com/lindera/lindera), a morphological analysis engine for CJK text.

## Overview

lindera-dotnet is the package `Lindera`, over the C API of Lindera ([lindera-c](https://github.com/lindera/lindera/tree/main/lindera-c)), which it calls through source-generated P/Invoke. C#, F# and the other .NET languages use it.

- **Multi-language Support**: Japanese (IPADIC, IPADIC-NEologd, UniDic, JUMAN, SudachiDict), Korean (ko-dic), Chinese (CC-CEDICT, Jieba)
- **Modes and User Dictionaries**: the normal mode and the decompose mode with its penalty, and words a program adds to a dictionary
- **N-best Results and Batches**: the N best tokenizations of a text, and several texts in one call
- **Character Filters and Token Filters**: appended to a builder by name, with their arguments as .NET values or as JSON, or made as objects and applied on their own
- **Tokens as .NET Values**: a tokenization returns a list of objects, with nothing to dispose, and offsets that index the .NET string
- **Threads in Parallel**: threads tokenize with one tokenizer at the same time
- **One Package**: the native library of each platform is in the package; Native AOT and trimming are supported

The binding is experimental, as the C API it calls is.

## Requirements

- .NET 10 or later
- Linux (glibc 2.34 or later), macOS or Windows, on x64 or arm64

## Install

From 7.4.0, the package has a version for each release of Lindera:

```bash
dotnet add package Lindera
```

The package has the native library for each platform; .NET finds the one of the machine, with nothing to set. [Installation](https://lindera.github.io/lindera/lindera-dotnet/installation.html) has the platforms, and how to use a library of one's own (`LINDERA_LIBRARY_FILE`).

## Dictionary

Pre-built dictionaries are available from [GitHub Releases](https://github.com/lindera/lindera/releases).
Download a dictionary archive (e.g. `lindera-ipadic-*.zip`) and extract it: the archive holds one directory (`lindera-ipadic`), which is the path a program passes.

A program can also embed the files of the directory as resources, and load the dictionary from them with `Dictionary.LoadFromBytes` (in a release after 7.5.0), as [`examples/Embed`](https://github.com/lindera/lindera/tree/main/lindera-dotnet/examples/Embed) does. See [Dictionaries in memory](https://lindera.github.io/lindera/lindera-dotnet/dictionary_management.html#dictionaries-in-memory).

## Usage

[`examples/Tokenize/Program.cs`](https://github.com/lindera/lindera/blob/main/lindera-dotnet/examples/Tokenize/Program.cs) builds a tokenizer, tokenizes a text and prints the tokens:

```bash
dotnet run -- /path/to/lindera-ipadic
```

```text
関西国際空港	名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー
限定	名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ
トートバッグ	名詞,一般,*,*,*,*,*,*,*
EOS
```

The calls of the program:

```csharp
// A builder collects the settings; the tokenizer is built from them.
using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary(dictionary);
using Tokenizer tokenizer = builder.Build();

// The tokens are .NET values: there is nothing to free after them.
foreach (Token token in tokenizer.Tokenize(text))
{
    Console.WriteLine($"{token.Surface}\t{string.Join(',', token.Details)}");
}
Console.WriteLine("EOS");
```

A failure of the library is a `LinderaException`, with its kind:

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

## Development

From the root of the repository:

```bash
make format-lindera-dotnet   # dotnet format
make lint-lindera-dotnet     # fail when dotnet format would change a file
make test-lindera-dotnet     # the build, the tests and the package, against the library cargo-c installs
```

## Documentation

- [Lindera .NET](https://lindera.github.io/lindera/lindera-dotnet.html)
- [Installation](https://lindera.github.io/lindera/lindera-dotnet/installation.html)
- [Quick Start](https://lindera.github.io/lindera/lindera-dotnet/quickstart.html)
- [Tokenizer API](https://lindera.github.io/lindera/lindera-dotnet/tokenizer_api.html)
- [Text Processing Pipeline](https://lindera.github.io/lindera/lindera-dotnet/text_processing_pipeline.html)

## License

MIT

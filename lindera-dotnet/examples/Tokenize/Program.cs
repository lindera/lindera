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

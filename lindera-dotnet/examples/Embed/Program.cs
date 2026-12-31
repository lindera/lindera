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

namespace Lindera.Tests;

/// <summary>A collection whose tests do not run in parallel with the others: they redirect the console.</summary>
[CollectionDefinition(nameof(RedirectsTheConsole), DisableParallelization = true)]
public sealed class RedirectsTheConsole;

/// <summary>
/// The code the pages of the documentation show, run with its output
/// checked. <see cref="DocsTests"/> checks that each block of C# of the pages
/// is lines of this file or of the example of the Quick Start.
/// </summary>
[Collection(nameof(RedirectsTheConsole))]
public class DocsExamplesTests
{
    /// <summary>What the code wrote to the console.</summary>
    private static string Printed(Action code)
    {
        TextWriter original = Console.Out;
        using var output = new StringWriter { NewLine = "\n" };
        Console.SetOut(output);
        try
        {
            code();
        }
        finally
        {
            Console.SetOut(original);
        }
        return output.ToString();
    }

    [Fact]
    public void The_properties_of_a_token()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        IReadOnlyList<Token> tokens = tokenizer.Tokenize("東京都");
        string printed = Printed(() =>
        {
            Token token = tokens[0];
            Console.WriteLine($"Surface: {token.Surface}");
            Console.WriteLine($"Range: {token.Start} {token.End}");
            Console.WriteLine($"Byte range: {token.ByteStart} {token.ByteEnd}");
            Console.WriteLine($"Position: {token.Position}");
            Console.WriteLine($"Unknown: {token.IsUnknown}");
            Console.WriteLine($"Details: {token.Details.Count}");
            Console.WriteLine($"Part of speech: {token.Details[0]}");
        });
        Assert.Equal(
            """
            Surface: 東京
            Range: 0 2
            Byte range: 0 6
            Position: 0
            Unknown: False
            Details: 9
            Part of speech: 名詞

            """.ReplaceLineEndings("\n"),
            printed);
    }

    [Fact]
    public void The_offsets_index_the_string()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        string printed = Printed(() =>
        {
            string text = "😀東京";
            foreach (Token token in tokenizer.Tokenize(text))
            {
                Console.WriteLine($"{text[token.Start..token.End]} {token.Start}..{token.End} bytes {token.ByteStart}..{token.ByteEnd}");
            }
        });
        Assert.Equal("😀 0..2 bytes 0..4\n東京 2..4 bytes 4..10\n", printed);
    }

    [Fact]
    public void A_tokenizer_with_filters()
    {
        IReadOnlyList<Token> tokens;
        {
            using TokenizerBuilder builder = new TokenizerBuilder()
                .SetDictionary("embedded://ipadic")
                .AppendCharacterFilter("unicode_normalize", """{"kind": "nfkc"}""")
                .AppendTokenFilter("lowercase");
            using Tokenizer tokenizer = builder.Build();
            tokens = tokenizer.Tokenize("ＬＩＮＤＥＲＡ");
        }
        Token token = Assert.Single(tokens);
        Assert.Equal("lindera", token.Surface);
    }

    [Fact]
    public void A_failure_of_the_library()
    {
        string printed = Printed(() =>
        {
            try
            {
                Dictionary.Load("/no/such/dictionary");
            }
            catch (LinderaException e) when (e.Kind == LinderaErrorKind.IO)
            {
                Console.WriteLine(e.Message);
            }
        });
        Assert.StartsWith("Failed to load dictionary from '/no/such/dictionary': ", printed, StringComparison.Ordinal);
    }

    [Fact]
    public void Threads_share_one_tokenizer()
    {
        string[] texts = ["東京都に住む", "関西国際空港限定トートバッグ"];
        int[] counts = new int[texts.Length];
        {
            using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary("embedded://ipadic");
            using Tokenizer tokenizer = builder.Build();
            Parallel.For(0, texts.Length, i =>
            {
                counts[i] = tokenizer.Tokenize(texts[i]).Count;
            });
        }
        Assert.Equal([4, 3], counts);
    }
}

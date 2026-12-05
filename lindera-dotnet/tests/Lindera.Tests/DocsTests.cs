using System.Text.RegularExpressions;

namespace Lindera.Tests;

/// <summary>
/// The C# code of the documentation is code that is compiled and run: each
/// <c>csharp</c> block of the pages of the chapter, in English and in
/// Japanese, and of the README is the example of the Quick Start
/// (examples/Tokenize/Program.cs) or lines of <see cref="DocsExamplesTests"/>,
/// whose output the tests check. A page that shows code of its own would show
/// code nothing checks. (As lindera-go/docs_test.go.)
/// </summary>
public partial class DocsTests
{
    /// <summary>The lines of a text, each without the space around it: how a page indents code is not what the test compares.</summary>
    private static string[] TrimmedLines(string text) =>
        text.ReplaceLineEndings("\n").Split('\n').Select(l => l.Trim()).ToArray();

    /// <summary>Whether the lines of a block follow each other somewhere in the lines of a source.</summary>
    private static bool HasLines(string[] source, string[] block)
    {
        for (int start = 0; start + block.Length <= source.Length; start++)
        {
            if (source.AsSpan(start, block.Length).SequenceEqual(block))
            {
                return true;
            }
        }
        return false;
    }

    [GeneratedRegex("```csharp\n(.*?)\n```", RegexOptions.Singleline)]
    private static partial Regex CSharpBlock();

    [Fact]
    public void The_documentation_quotes_code_that_runs()
    {
        string program = File.ReadAllText(TestSupport.RepositoryFile("lindera-dotnet", "examples", "Tokenize", "Program.cs")).ReplaceLineEndings("\n");
        string examples = File.ReadAllText(TestSupport.RepositoryFile("lindera-dotnet", "tests", "Lindera.Tests", "DocsExamplesTests.cs"));
        string[][] sources = [TrimmedLines(program), TrimmedLines(examples)];

        var pages = new List<string> { TestSupport.RepositoryFile("lindera-dotnet", "README.md") };
        foreach (string book in new[] { Path.Combine("docs", "src"), Path.Combine("docs", "ja", "src") })
        {
            pages.Add(TestSupport.RepositoryFile(book, "lindera-dotnet.md"));
            string[] chapter = Directory.GetFiles(TestSupport.RepositoryFile(book, "lindera-dotnet"), "*.md");
            Assert.True(chapter.Length >= 2, $"{book}/lindera-dotnet has {chapter.Length} pages");
            pages.AddRange(chapter);
        }

        int blocks = 0;
        int whole = 0;
        foreach (string page in pages)
        {
            string text = File.ReadAllText(page).ReplaceLineEndings("\n");
            foreach (Match match in CSharpBlock().Matches(text))
            {
                blocks++;
                string code = match.Groups[1].Value;
                string[] block = TrimmedLines(code);
                Assert.True(
                    sources.Any(source => HasLines(source, block)),
                    $"{page} has C# code that is neither of examples/Tokenize/Program.cs nor of DocsExamplesTests.cs:\n{code}");
                if (code.Trim() == program.Trim())
                {
                    whole++;
                }
            }
        }
        // The Quick Start of each language shows the whole program.
        Assert.True(whole == 2, $"{whole} pages show the whole of examples/Tokenize/Program.cs, want 2 (the Quick Start in English and in Japanese)");
        Assert.True(blocks >= 10, $"the pages have {blocks} blocks of C#: the test did not find the pages it expects");
    }
}

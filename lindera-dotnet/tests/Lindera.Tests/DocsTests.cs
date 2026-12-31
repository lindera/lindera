using System.Text.RegularExpressions;

namespace Lindera.Tests;

/// <summary>
/// The C# code of the documentation is code that is compiled and run: each
/// <c>csharp</c> block of the pages of the chapter, in English and in
/// Japanese, and of the README is an example (the Program.cs of
/// examples/Tokenize and of examples/Embed) or lines of
/// <see cref="DocsExamplesTests"/>, whose output the tests check. Each
/// <c>xml</c> block is lines of examples/Embed/Embed.csproj. A page that
/// shows code of its own would show code nothing checks. (As
/// lindera-go/docs_test.go.)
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

    [GeneratedRegex("```(csharp|xml)\n(.*?)\n```", RegexOptions.Singleline)]
    private static partial Regex CodeBlock();

    /// <summary>The text of a file of an example.</summary>
    private static string Example(string name, string file) =>
        File.ReadAllText(TestSupport.RepositoryFile("lindera-dotnet", "examples", name, file)).ReplaceLineEndings("\n");

    [Fact]
    public void The_documentation_quotes_code_that_runs()
    {
        // The programs, with the page of each language that shows the whole.
        (string Program, string Page)[] programs =
        [
            (Example("Tokenize", "Program.cs"), "quickstart.md"),
            (Example("Embed", "Program.cs"), "dictionary_management.md"),
        ];
        string examples = File.ReadAllText(TestSupport.RepositoryFile("lindera-dotnet", "tests", "Lindera.Tests", "DocsExamplesTests.cs"));
        string[][] sources = [.. programs.Select(p => TrimmedLines(p.Program)), TrimmedLines(examples)];
        string[] project = TrimmedLines(Example("Embed", "Embed.csproj"));

        var pages = new List<string> { TestSupport.RepositoryFile("lindera-dotnet", "README.md") };
        foreach (string book in new[] { Path.Combine("docs", "src"), Path.Combine("docs", "ja", "src") })
        {
            pages.Add(TestSupport.RepositoryFile(book, "lindera-dotnet.md"));
            string[] chapter = Directory.GetFiles(TestSupport.RepositoryFile(book, "lindera-dotnet"), "*.md");
            Assert.True(chapter.Length >= 2, $"{book}/lindera-dotnet has {chapter.Length} pages");
            pages.AddRange(chapter);
        }

        int blocks = 0;
        int projects = 0;
        var whole = new List<string>();
        foreach (string page in pages)
        {
            string text = File.ReadAllText(page).ReplaceLineEndings("\n");
            foreach (Match match in CodeBlock().Matches(text))
            {
                string code = match.Groups[2].Value;
                string[] block = TrimmedLines(code);
                if (match.Groups[1].Value == "xml")
                {
                    projects++;
                    Assert.True(HasLines(project, block), $"{page} has lines of a project that are not of examples/Embed/Embed.csproj:\n{code}");
                    continue;
                }
                blocks++;
                Assert.True(
                    sources.Any(source => HasLines(source, block)),
                    $"{page} has C# code that is neither of a Program.cs of the examples nor of DocsExamplesTests.cs:\n{code}");
                whole.AddRange(programs.Where(p => code.Trim() == p.Program.Trim()).Select(p => $"{p.Page} in {Path.GetFileName(page)}"));
            }
        }
        // English and Japanese.
        Assert.Equal(programs.SelectMany(p => Enumerable.Repeat($"{p.Page} in {p.Page}", 2)).Order(StringComparer.Ordinal), whole.Order(StringComparer.Ordinal));
        Assert.True(projects == 2, $"{projects} pages show the lines of examples/Embed/Embed.csproj, want 2 (in English and in Japanese)");
        Assert.True(blocks >= 10, $"the pages have {blocks} blocks of C#: the test did not find the pages it expects");
    }
}

using System.Diagnostics;
using System.Reflection;
using System.Runtime.Loader;

namespace Lindera.Tests;

/// <summary>
/// The example that has a dictionary embedded (examples/Embed): it is compiled
/// as a program of a user is, and run. (As in lindera-go/from_bytes_test.go.)
/// </summary>
[Collection(nameof(RedirectsTheConsole))]
public sealed class EmbedExampleTests(DictionaryFixture small) : IClassFixture<DictionaryFixture>
{
    private const string Text = "東京都";

    /// <summary>Compiles examples/Embed with a dictionary embedded, and gives the assembly. What the build writes goes to a directory of the test.</summary>
    private static byte[] Compiled(string output, string dictionaryDirectory)
    {
        var start = new ProcessStartInfo(Environment.GetEnvironmentVariable("DOTNET") is { Length: > 0 } dotnet ? dotnet : "dotnet")
        {
            RedirectStandardOutput = true,
            RedirectStandardError = true,
        };
        foreach (string argument in new[]
        {
            "build", TestSupport.RepositoryFile("lindera-dotnet", "examples", "Embed", "Embed.csproj"),
            // No MSBuild that outlives the build, and keeps its files open.
            "-nodeReuse:false",
            // The build of the solution ran the analyzers.
            "-p:RunAnalyzers=false", "-p:UseAppHost=false",
            $"-p:ArtifactsPath={output}",
            $"-p:DictionaryDirectory={dictionaryDirectory}",
        })
        {
            start.ArgumentList.Add(argument);
        }
        using Process build = Process.Start(start)!;
        Task<string> error = build.StandardError.ReadToEndAsync(TestContext.Current.CancellationToken);
        string printed = build.StandardOutput.ReadToEnd();
        build.WaitForExit();
        Assert.True(build.ExitCode == 0, $"the example does not compile:\n{printed}\n{error.Result}");
        return File.ReadAllBytes(Assert.Single(Directory.GetFiles(Path.Combine(output, "bin"), "Embed.dll", SearchOption.AllDirectories)));
    }

    /// <summary>Runs a program in this process, with the package and the library of the tests: what it returns, and what it wrote.</summary>
    private static (int Code, string Output, string Error) Run(byte[] program, params string[] args)
    {
        var context = new AssemblyLoadContext("Embed", isCollectible: true);
        (TextWriter originalOutput, TextWriter originalError) = (Console.Out, Console.Error);
        using var output = new StringWriter { NewLine = "\n" };
        using var error = new StringWriter { NewLine = "\n" };
        Console.SetOut(output);
        Console.SetError(error);
        try
        {
            Assembly assembly = context.LoadFromStream(new MemoryStream(program));
            int code = (int)assembly.EntryPoint!.Invoke(null, [args])!;
            return (code, output.ToString(), error.ToString());
        }
        finally
        {
            Console.SetOut(originalOutput);
            Console.SetError(originalError);
            context.Unload();
        }
    }

    [Fact]
    public void The_example_loads_a_dictionary_that_is_embedded_in_it()
    {
        DirectoryInfo temp = Directory.CreateTempSubdirectory("lindera-dotnet-");
        try
        {
            using Dictionary dictionary = Dictionary.Load(small.Path);
            using Tokenizer tokenizer = Tokenizer.Create(dictionary);
            string expected = string.Concat(tokenizer.Tokenize(Text).Select(t => $"{t.Surface}\t{string.Join(',', t.Details)}\n")) + "EOS\n";

            string output = Path.Combine(temp.FullName, "artifacts");
            byte[] program = Compiled(output, small.Path);
            Assert.Equal((0, expected, ""), Run(program, Text));

            // As it is in the repository, without a dictionary, it compiles,
            // and says what is missing.
            program = Compiled(output, Path.Combine(temp.FullName, "no-such-directory"));
            (int code, string printed, string error) = Run(program, Text);
            Assert.Equal((1, ""), (code, printed));
            Assert.StartsWith("Dictionary: Failed to load dictionary from bytes: ", error, StringComparison.Ordinal);
            Assert.Contains("have no metadata.json", error, StringComparison.Ordinal);
        }
        finally
        {
            temp.Delete(recursive: true);
        }
    }
}

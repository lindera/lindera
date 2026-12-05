using System.Reflection;

namespace Lindera.Tests;

/// <summary>A collection of tests that run alone: they read the resident memory of the process.</summary>
[CollectionDefinition(nameof(MeasuresTheMemory), DisableParallelization = true)]
public sealed class MeasuresTheMemory;

/// <summary>What the tests share: the files of the repository, and tokenizers of the embedded IPADIC.</summary>
internal static class TestSupport
{
    /// <summary>The root of the repository, which the build of the tests wrote into the assembly.</summary>
    internal static string RepositoryRoot { get; } =
        typeof(TestSupport).Assembly.GetCustomAttributes<AssemblyMetadataAttribute>()
            .Single(a => a.Key == "RepositoryRoot").Value!;

    /// <summary>A path under the root of the repository.</summary>
    internal static string RepositoryFile(params string[] parts) => Path.Combine([RepositoryRoot, .. parts]);

    /// <summary>The model of the tests of the token filter japanese_dependency.</summary>
    internal static string DependencyModel => RepositoryFile("resources", "dependency", "test_model_ipadic.bin");

    /// <summary>A builder with the embedded IPADIC; the library of the tests has it.</summary>
    internal static TokenizerBuilder IpadicBuilder() => new TokenizerBuilder().SetDictionary("embedded://ipadic");

    /// <summary>A tokenizer of the embedded IPADIC, without filters.</summary>
    internal static Tokenizer IpadicTokenizer()
    {
        using TokenizerBuilder builder = IpadicBuilder();
        return builder.Build();
    }
}

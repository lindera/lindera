using System.Collections.Concurrent;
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

    /// <summary>
    /// Runs an action on threads of its own, which start it together, and
    /// returns when all are done. Parallel.For is not for a test that needs
    /// calls at the same time: it takes the threads of the thread pool, where
    /// the other tests run, and makes all the calls on one thread while they
    /// have them all (#1753).
    /// </summary>
    internal static void OnThreads(int threads, Action<int> action)
    {
        using var start = new Barrier(threads);
        var failures = new ConcurrentQueue<Exception>();
        Thread[] running = [.. Enumerable.Range(0, threads).Select(i => new Thread(() =>
        {
            start.SignalAndWait();
            try
            {
                action(i);
            }
            catch (Exception e)
            {
                failures.Enqueue(e);
            }
        }))];
        foreach (Thread thread in running)
        {
            thread.Start();
        }
        foreach (Thread thread in running)
        {
            thread.Join();
        }
        if (!failures.IsEmpty)
        {
            throw new AggregateException(failures);
        }
    }

    /// <summary>A tokenizer of the embedded IPADIC, without filters.</summary>
    internal static Tokenizer IpadicTokenizer()
    {
        using TokenizerBuilder builder = IpadicBuilder();
        return builder.Build();
    }
}

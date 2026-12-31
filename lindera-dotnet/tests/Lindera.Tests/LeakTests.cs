using System.Globalization;

namespace Lindera.Tests;

/// <summary>
/// The memory of the library is not seen by the garbage collector of .NET:
/// an object the package forgets to free stays for good. These tests call
/// what makes such objects many times, and fail when the resident memory of
/// the process has grown by what the objects would take if none were freed.
/// They read it from /proc, so they run on Linux. (As in
/// lindera-go/leak_linux_test.go.)
/// </summary>
/// <remarks>
/// What is compared is the growth of the resident memory less that of the
/// memory the garbage collector holds: how much of its heap the collector
/// keeps differs between versions of .NET (.NET 11 kept tens of MiB more
/// than .NET 10), and is not memory of the library. The tests run alone, so
/// that the other tests do not grow the memory meanwhile.
/// </remarks>
[Collection(nameof(MeasuresTheMemory))]
public class LeakTests
{
    private const long Mebibyte = 1 << 20;

    private static long ResidentMemory()
    {
        string[] fields = File.ReadAllText("/proc/self/statm").Split(' ', StringSplitOptions.RemoveEmptyEntries);
        return long.Parse(fields[1], CultureInfo.InvariantCulture) * Environment.SystemPageSize;
    }

    private static void Collect()
    {
        for (int i = 0; i < 3; i++)
        {
            GC.Collect();
            GC.WaitForPendingFinalizers();
        }
        GC.Collect();
    }

    /// <summary>The memory the garbage collector holds for its heap.</summary>
    private static long CollectorMemory() => GC.GetGCMemoryInfo().TotalCommittedBytes;

    /// <summary>
    /// How much the resident memory grows over the calls, less the growth of
    /// the memory of the garbage collector. A tenth as many calls run first,
    /// which make what is made once.
    /// </summary>
    private static long Growth(int calls, Action call)
    {
        for (int i = 0; i < calls / 10; i++)
        {
            call();
        }
        Collect();
        long before = ResidentMemory();
        long collectorBefore = CollectorMemory();
        for (int i = 0; i < calls; i++)
        {
            call();
        }
        Collect();
        long collectorGrowth = Math.Max(0, CollectorMemory() - collectorBefore);
        return ResidentMemory() - before - collectorGrowth;
    }

    private static void SkipUnlessLinux()
    {
        if (!OperatingSystem.IsLinux())
        {
            Assert.Skip("the resident memory is read from /proc");
        }
    }

    [Fact]
    public void The_result_of_each_tokenization_is_freed()
    {
        SkipUnlessLinux();
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        string text = string.Concat(Enumerable.Repeat("東京都に住んでいます。すもももももももものうち。", 6));
        long grown = Growth(20000, () => tokenizer.Tokenize(text));
        Assert.True(grown < 32 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 20000 calls of Tokenize: the results are not freed");
    }

    [Fact]
    public void The_error_of_each_failure_is_freed()
    {
        SkipUnlessLinux();
        // An error that is not freed takes about 200 bytes: 400000 of them
        // grow the memory by about 80 MiB.
        long grown = Growth(400000, () =>
        {
            try
            {
                Dictionary.Load("/no/such/dictionary");
            }
            catch (LinderaException)
            {
            }
        });
        Assert.True(grown < 32 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 400000 failures: the errors are not freed");
    }

    [Fact]
    public void Disposed_builders_and_tokenizers_are_freed()
    {
        SkipUnlessLinux();
        long grown = Growth(2000, () =>
        {
            using TokenizerBuilder builder = TestSupport.IpadicBuilder().AppendTokenFilter("japanese_stop_tags", """{"tags": ["助詞"]}""");
            using Tokenizer tokenizer = builder.Build();
            tokenizer.Tokenize("東京");
        });
        Assert.True(grown < 64 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 2000 builders and tokenizers: they are not freed");
    }

    [Fact]
    public void Objects_that_are_not_disposed_are_freed_by_the_garbage_collector()
    {
        SkipUnlessLinux();
        // The garbage collector does not see the memory of the library, so
        // it would let many objects wait for their finalizers, and the peak
        // would stay in the resident memory. Collecting every 50 calls keeps
        // the peak to 50 objects: the memory then stays flat if the
        // finalizers free them, and grows if they do not.
        int calls = 0;
        long grown = Growth(2000, () =>
        {
            TokenizerBuilder builder = TestSupport.IpadicBuilder().AppendTokenFilter("japanese_stop_tags", """{"tags": ["助詞"]}""");
            Tokenizer tokenizer = builder.Build();
            tokenizer.Tokenize("東京");
            if (++calls % 50 == 0)
            {
                Collect();
            }
        });
        Assert.True(grown < 64 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 2000 builders and tokenizers left to the garbage collector: they are not freed");
    }

    [Fact]
    public void The_results_of_the_other_forms_are_freed()
    {
        SkipUnlessLinux();
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        string text = string.Concat(Enumerable.Repeat("すもももももももものうち。", 6));
        string[] texts = [text, text, text, text];
        long grown = Growth(3000, () =>
        {
            tokenizer.TokenizeSurfaces(text);
            tokenizer.TokenizeNBest(text, 3);
            tokenizer.TokenizeBatch(texts, new BatchOptions { MaxThreads = 1 });
            tokenizer.TokenizeSurfacesBatch(texts, new BatchOptions { MaxThreads = 1 });
            tokenizer.TokenizeNBestBatch(texts, 2, options: new BatchOptions { MaxThreads = 1 });
        });
        Assert.True(grown < 32 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 3000 rounds of the other forms: their results are not freed");
    }

    [Fact]
    public void Modes_and_penalties_are_freed()
    {
        SkipUnlessLinux();
        Mode custom = Mode.DecomposeWith(new Penalty(2, 3000, 4, 1700));
        long grown = Growth(200000, () =>
        {
            _ = custom.Equals(Mode.Decompose);
            _ = Mode.Decompose.Penalty;
            _ = Penalty.Default;
            _ = Mode.Decompose.ToString();
        });
        Assert.True(grown < 32 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 200000 rounds of modes: the modes or the penalties are not freed");
    }

    [Fact]
    public void Penalties_are_freed()
    {
        // A penalty of the library is a few tens of bytes: 2000000 of them
        // grow the memory by about 90 MiB when they are not freed.
        SkipUnlessLinux();
        long grown = Growth(2000000, () => _ = Penalty.Default);
        Assert.True(grown < 32 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 2000000 penalties: they are not freed");
    }

    [Fact]
    public void User_dictionaries_and_tokenizers_made_from_a_dictionary_are_freed()
    {
        SkipUnlessLinux();
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        string file = TestSupport.RepositoryFile("resources", "user_dict", "ipadic_simple_userdic.csv");
        long grown = Growth(2000, () =>
        {
            using UserDictionary user = UserDictionary.LoadFor(file, dictionary);
            using Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions { Mode = Mode.Decompose, UserDictionary = user });
            tokenizer.Tokenize("東京スカイツリー");
        });
        Assert.True(grown < 64 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 2000 user dictionaries and tokenizers: they are not freed");
    }

    [Fact]
    public void Dictionaries_from_bytes_are_freed()
    {
        // A dictionary from bytes has all its files in memory: the small one
        // takes about half a MiB.
        SkipUnlessLinux();
        using var small = new DictionaryFixture();
        Dictionary<string, byte[]> files = small.Files();
        long grown = Growth(600, () => Dictionary.LoadFromBytes(files).Dispose());
        Assert.True(grown < 128 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 600 dictionaries: they are not freed");
    }

    [Fact]
    public void User_dictionaries_from_bytes_are_freed()
    {
        // Each user dictionary takes about 70 KiB: those of one method alone
        // grow the memory by about 20 MiB when they are not freed.
        SkipUnlessLinux();
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using Metadata metadata = dictionary.GetMetadata();
        string file = Path.GetTempFileName();
        DictionaryBuilder.BuildUserDictionaryFor(BuildTests.UserDictionaryFile, file, dictionary);
        byte[] bin = File.ReadAllBytes(file);
        File.Delete(file);
        byte[] csv = File.ReadAllBytes(BuildTests.UserDictionaryFile);
        long grown = Growth(300, () =>
        {
            UserDictionary.LoadFromBytesFor(csv, dictionary).Dispose();
            UserDictionary.LoadFromBytes(csv, metadata).Dispose();
            UserDictionary.LoadBinFromBytes(bin).Dispose();
        });
        Assert.True(grown < 10 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 300 rounds of user dictionaries: they are not freed");
    }

    /// <summary>What the filters give is freed, and so is the copy of the tokens a token filter is given, after a success and after a failure.</summary>
    [Fact]
    public void The_results_of_the_filters_are_freed()
    {
        SkipUnlessLinux();
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using Tokenizer tokenizer = Tokenizer.Create(dictionary);
        using var normalize = new CharacterFilter("unicode_normalize", """{"kind": "nfkc"}""");
        using var lowercase = new TokenFilter("lowercase");
        string text = string.Concat(Enumerable.Repeat("㍿リンデラの本を読んだ。", 20));
        IReadOnlyList<Token> tokens = tokenizer.Tokenize(text);
        // The last token cannot be one, which fails the whole call.
        Token[] wrong = [.. tokens, new Token("a", 1, 0, 0)];
        // One whose string has no UTF-8, which fails while the copy is made.
        Token[] lone = [.. tokens, new Token("\uD800", 0, 1, 0)];
        foreach ((string name, int calls, Action call) in new (string, int, Action)[]
        {
            ("CharacterFilter.Apply", 60000, () => normalize.Apply(text)),
            ("TokenFilter.Apply", 6000, () => lowercase.Apply(tokens, dictionary)),
            ("TokenFilter.Apply of a token that cannot be", 6000, () => Assert.Throws<LinderaException>(() => lowercase.Apply(wrong, dictionary))),
            ("TokenFilter.Apply of a string without UTF-8", 6000, () => Assert.Throws<ArgumentException>(() => lowercase.Apply(lone, dictionary))),
        })
        {
            long grown = Growth(calls, call);
            Assert.True(grown < 32 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over {calls} calls of {name}: what they make is not freed");
        }
    }

    /// <summary>An argument of a filter that takes some memory: a filter has little of its own, so a leak of small ones would not be seen.</summary>
    private static readonly string LargeText = new('b', 20 << 10);

    private static readonly Dictionary<string, object?> LargeRegex = new() { ["pattern"] = "a+", ["replacement"] = LargeText };
    private static readonly Dictionary<string, object?> LargeStopWords = new() { ["words"] = new[] { LargeText } };

    [Fact]
    public void Disposed_filters_are_freed()
    {
        SkipUnlessLinux();
        foreach ((string name, Func<IDisposable> make) in new (string, Func<IDisposable>)[]
        {
            ("character filters", () => new CharacterFilter("regex", LargeRegex)),
            ("token filters", () => new TokenFilter("stop_words", LargeStopWords)),
        })
        {
            long grown = Growth(4000, () => make().Dispose());
            Assert.True(grown < 32 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 4000 {name}: they are not freed");
        }
    }

    [Fact]
    public void Filters_that_are_not_disposed_are_freed_by_the_garbage_collector()
    {
        SkipUnlessLinux();
        foreach ((string name, Func<IDisposable> make) in new (string, Func<IDisposable>)[]
        {
            ("character filters", () => new CharacterFilter("regex", LargeRegex)),
            ("token filters", () => new TokenFilter("stop_words", LargeStopWords)),
        })
        {
            int calls = 0;
            long grown = Growth(4000, () =>
            {
                make();
                if (++calls % 100 == 0)
                {
                    Collect();
                }
            });
            Assert.True(grown < 32 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 4000 {name} left to the garbage collector: they are not freed");
        }
    }

    private static readonly string[] SchemaNames = ["surface", "left_context_id", "right_context_id", "cost", "part_of_speech", "reading"];

    [Fact]
    public void Disposed_metadata_and_schemas_are_freed()
    {
        SkipUnlessLinux();
        long grown = Growth(30000, () =>
        {
            using var metadata = new Metadata();
            using Schema dictionary = metadata.GetDictionarySchema();
            using Schema user = metadata.GetUserDictionarySchema();
            using var schema = new Schema(SchemaNames);
            using Schema defaults = Schema.CreateDefault();
        });
        Assert.True(grown < 32 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 30000 rounds: the metadata or the schemas are not freed");
    }

    [Fact]
    public void Metadata_and_schemas_that_are_not_disposed_are_freed_by_the_garbage_collector()
    {
        SkipUnlessLinux();
        int calls = 0;
        long grown = Growth(30000, () =>
        {
            var metadata = new Metadata();
            _ = metadata.GetDictionarySchema();
            _ = metadata.GetUserDictionarySchema();
            _ = new Schema(SchemaNames);
            _ = Schema.CreateDefault();
            if (++calls % 500 == 0)
            {
                Collect();
            }
        });
        Assert.True(grown < 32 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 30000 rounds left to the garbage collector: the metadata or the schemas are not freed");
    }

    [Fact]
    public void Metadata_that_are_read_are_freed()
    {
        SkipUnlessLinux();
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        string file = TestSupport.RepositoryFile("resources", "connection_id_mapping", "metadata.json");
        long grown = Growth(20000, () =>
        {
            using Metadata copy = dictionary.GetMetadata();
            using Metadata loaded = Metadata.Load(file);
        });
        Assert.True(grown < 32 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 20000 rounds: the metadata that are read are not freed");
    }

    [Fact]
    public void The_definition_of_a_field_is_freed_after_the_call()
    {
        SkipUnlessLinux();
        using Schema schema = Schema.CreateDefault();
        long grown = Growth(500000, () => _ = schema.Field("conjugation_type"));
        Assert.True(grown < 8 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 500000 calls of Field: the definitions are not freed");
    }

    [Fact]
    public void The_settings_of_a_training_are_freed_after_it()
    {
        SkipUnlessLinux();
        TrainerTests.NeedsTraining();
        // No seed: the training fails after the settings are made and set,
        // before it reads a file.
        TrainFiles files = TrainerTests.Files("model.dat") with { Seed = "", Corpus = "corpus.txt" };
        var options = new TrainOptions
        {
            Lambda = 0.5,
            MaxIterations = 3,
            MaxThreads = 1,
            Regularization = Regularization.ElasticNet,
            ElasticNetL1Ratio = 0.25,
            Eta = 0,
        };
        long grown = Growth(300000, () =>
        {
            try
            {
                Trainer.Train(files, options);
            }
            catch (LinderaException)
            {
            }
        });
        Assert.True(grown < 16 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 300000 calls of Train: the settings are not freed");
    }

    [Fact]
    public void Copies_of_a_tokenizer_are_freed_with_it()
    {
        SkipUnlessLinux();
        if (Environment.ProcessorCount < 2)
        {
            Assert.Skip("one processor: no copy is made");
        }
        string text = string.Concat(Enumerable.Repeat("吾輩は猫である。", 50));
        long grown = Growth(300, () =>
        {
            using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
            Parallel.For(0, 4, new ParallelOptions { MaxDegreeOfParallelism = 4 }, _ => tokenizer.Tokenize(text));
        });
        Assert.True(grown < 64 * Mebibyte, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over 300 tokenizers with copies: the copies are not freed");
    }
}

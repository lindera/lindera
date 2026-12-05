namespace Lindera.Tests;

/// <summary>
/// The metadata of a dictionary. The values are those of the C tests
/// (lindera-c/tests/c/test_metadata.c), as in lindera-go/metadata_test.go.
/// </summary>
public class MetadataTests
{
    /// <summary>A file of the source of a small dictionary of the repository, which has one entry (東京).</summary>
    internal static string FixtureFile(string name) => TestSupport.RepositoryFile("resources", "connection_id_mapping", name);

    /// <summary>The values of a metadata that are no schema.</summary>
    private sealed record Values(
        string Name,
        string Encoding,
        short DefaultWordCost,
        ushort DefaultLeftContextId,
        ushort DefaultRightContextId,
        string DefaultFieldValue,
        bool FlexibleCsv,
        bool SkipInvalidCostOrId,
        string? SpacePenaltyJson);

    private static Values ValuesOf(Metadata m) => new(
        m.Name, m.Encoding, m.DefaultWordCost, m.DefaultLeftContextId, m.DefaultRightContextId,
        m.DefaultFieldValue, m.FlexibleCsv, m.SkipInvalidCostOrId, m.SpacePenaltyJson);

    [Fact]
    public void A_new_metadata_has_the_default_values()
    {
        using var metadata = new Metadata();
        Assert.Equal(new Values("default", "UTF-8", -10000, 1288, 1288, "*", false, false, null), ValuesOf(metadata));
    }

    [Fact]
    public void Each_value_is_set_alone()
    {
        using var metadata = new Metadata();
        Values expected = ValuesOf(metadata);
        (string What, Action Set, Func<Values, Values> Expect)[] cases =
        [
            ("Name", () => metadata.Name = "辞書", v => v with { Name = "辞書" }),
            ("Encoding", () => metadata.Encoding = "EUC-JP", v => v with { Encoding = "EUC-JP" }),
            ("DefaultWordCost", () => metadata.DefaultWordCost = -5000, v => v with { DefaultWordCost = -5000 }),
            ("DefaultLeftContextId", () => metadata.DefaultLeftContextId = 100, v => v with { DefaultLeftContextId = 100 }),
            ("DefaultRightContextId", () => metadata.DefaultRightContextId = 200, v => v with { DefaultRightContextId = 200 }),
            ("DefaultFieldValue", () => metadata.DefaultFieldValue = "N/A", v => v with { DefaultFieldValue = "N/A" }),
            ("FlexibleCsv", () => metadata.FlexibleCsv = true, v => v with { FlexibleCsv = true }),
            ("SkipInvalidCostOrId", () => metadata.SkipInvalidCostOrId = true, v => v with { SkipInvalidCostOrId = true }),
            ("FlexibleCsv false", () => metadata.FlexibleCsv = false, v => v with { FlexibleCsv = false }),
            ("the least cost", () => metadata.DefaultWordCost = short.MinValue, v => v with { DefaultWordCost = short.MinValue }),
            ("the greatest ID", () => metadata.DefaultLeftContextId = ushort.MaxValue, v => v with { DefaultLeftContextId = ushort.MaxValue }),
        ];
        foreach ((string what, Action set, Func<Values, Values> expect) in cases)
        {
            set();
            expected = expect(expected);
            Assert.True(expected == ValuesOf(metadata), $"after {what}: {ValuesOf(metadata)}, expected {expected}");
        }
    }

    [Fact]
    public void The_schemas_are_read_as_copies()
    {
        using var metadata = new Metadata();
        string[] userDefault = ["surface", "reading", "pronunciation"];
        string[] names = ["surface", "left_context_id", "right_context_id", "cost", "pos"];

        using Schema before = metadata.GetDictionarySchema();
        Assert.Equal(SchemaTests.DefaultFields, before.Fields);
        using (Schema user = metadata.GetUserDictionarySchema())
        {
            Assert.Equal(userDefault, user.Fields);
        }

        using (var schema = new Schema(names))
        {
            metadata.SetDictionarySchema(schema);
        }
        // The metadata has a copy of the schema it was given.
        using (Schema after = metadata.GetDictionarySchema())
        {
            Assert.Equal(names, after.Fields);
        }
        // The copy that was read before is as it was, and so is the other schema.
        Assert.Equal(13, before.FieldCount);
        using (Schema user = metadata.GetUserDictionarySchema())
        {
            Assert.Equal(userDefault, user.Fields);
        }

        using (var schema = new Schema(names[..2]))
        {
            metadata.SetUserDictionarySchema(schema);
        }
        using (Schema user = metadata.GetUserDictionarySchema())
        {
            Assert.Equal(names[..2], user.Fields);
        }
        using (Schema dictionary = metadata.GetDictionarySchema())
        {
            Assert.Equal(names, dictionary.Fields);
        }
    }

    [Fact]
    public void A_metadata_is_read_from_a_file()
    {
        using Metadata metadata = Metadata.Load(FixtureFile("metadata.json"));
        Assert.Equal("connection_id_mapping", metadata.Name);
        Assert.Equal(0, metadata.DefaultLeftContextId);
        using (Schema schema = metadata.GetDictionarySchema())
        {
            Assert.Equal("part_of_speech", schema.NameAt(4));
        }
        using (Schema user = metadata.GetUserDictionarySchema())
        {
            Assert.Equal(["surface", "part_of_speech", "reading"], user.Fields);
        }
        Assert.Null(metadata.SpacePenaltyJson);

        // The metadata of ko-dic ships left-space penalty rules, which are
        // what a tokenizer takes.
        using Metadata koDic = Metadata.Load(TestSupport.RepositoryFile("lindera-ko-dic", "metadata.json"));
        string rules = koDic.SpacePenaltyJson!;
        Assert.StartsWith("""{"rules":[""", rules, StringComparison.Ordinal);
        using (TokenizerBuilder builder = TestSupport.IpadicBuilder().SetSpacePenaltyJson(rules))
        using (Tokenizer tokenizer = builder.Build())
        {
            Assert.NotEmpty(tokenizer.Tokenize("東京"));
        }
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using (Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions { SpacePenaltyJson = rules }))
        {
            Assert.NotEmpty(tokenizer.Tokenize("東京"));
        }
    }

    [Fact]
    public void A_file_that_is_no_metadata()
    {
        var e = Assert.Throws<LinderaException>(() => Metadata.Load("/no/such/metadata.json"));
        Assert.Equal(LinderaErrorKind.IO, e.Kind);
        e = Assert.Throws<LinderaException>(() => Metadata.Load(FixtureFile("context_id_freq.txt")));
        Assert.Equal(LinderaErrorKind.Parse, e.Kind);
        Assert.Throws<ArgumentNullException>(() => Metadata.Load(null!));
    }

    [Fact]
    public void The_metadata_of_a_dictionary_is_a_copy()
    {
        Metadata metadata;
        string name;
        string encoding;
        using (Dictionary dictionary = Dictionary.Load("embedded://ipadic"))
        {
            metadata = dictionary.GetMetadata();
            name = dictionary.Name;
            encoding = dictionary.Encoding;
        }
        // The metadata outlives the dictionary.
        using (metadata)
        {
            Assert.Equal("ipadic", name);
            Assert.Equal(name, metadata.Name);
            Assert.Equal(encoding, metadata.Encoding);
            using Schema schema = metadata.GetDictionarySchema();
            Assert.Equal(13, schema.FieldCount);
        }

        var disposed = Dictionary.Load("embedded://ipadic");
        disposed.Dispose();
        Assert.Throws<ObjectDisposedException>(() => disposed.GetMetadata());
    }

    [Fact]
    public void The_arguments_that_are_refused()
    {
        using var metadata = new Metadata();
        Assert.Throws<ArgumentNullException>(() => metadata.Name = null!);
        Assert.Throws<ArgumentNullException>(() => metadata.Encoding = null!);
        Assert.Throws<ArgumentNullException>(() => metadata.DefaultFieldValue = null!);
        Assert.Throws<ArgumentNullException>(() => metadata.SetDictionarySchema(null!));
        Assert.Throws<ArgumentNullException>(() => metadata.SetUserDictionarySchema(null!));
        Assert.Equal("default", metadata.Name);
    }

    [Fact]
    public void A_metadata_that_is_disposed()
    {
        var metadata = new Metadata();
        metadata.Dispose();
        metadata.Dispose();
        // The exception names the metadata, not the handle inside it.
        Assert.Equal(typeof(Metadata).FullName, Assert.Throws<ObjectDisposedException>(() => metadata.Name).ObjectName);
        Assert.Throws<ObjectDisposedException>(() => metadata.Name = "x");
        Assert.Throws<ObjectDisposedException>(() => metadata.DefaultWordCost);
        Assert.Throws<ObjectDisposedException>(() => metadata.FlexibleCsv = true);
        Assert.Throws<ObjectDisposedException>(() => metadata.SpacePenaltyJson);
        Assert.Throws<ObjectDisposedException>(() => metadata.GetDictionarySchema());
        Assert.Throws<ObjectDisposedException>(() => metadata.GetUserDictionarySchema());
        using Schema schema = Schema.CreateDefault();
        Assert.Throws<ObjectDisposedException>(() => metadata.SetDictionarySchema(schema));
        Assert.Throws<ObjectDisposedException>(() => UserDictionary.Load(BuildTests.UserDictionaryFile, metadata));
        Assert.Throws<ObjectDisposedException>(() => DictionaryBuilder.BuildUserDictionary(BuildTests.UserDictionaryFile, Path.Combine(Path.GetTempPath(), "never.bin"), metadata));
    }

    [Fact]
    public async Task Threads_that_set_and_read_a_metadata_take_turns()
    {
        // The library lends the name until it is set again: a read that does
        // not take its turn copies a name that was freed, and gets bytes of
        // another one.
        using var metadata = new Metadata();
        string a = new('a', 4096);
        string b = new('b', 4096);
        metadata.Name = a;
        using var stop = new CancellationTokenSource(TimeSpan.FromSeconds(2));
        int torn = 0;
        Task Writer(string name) => Task.Run(() =>
        {
            while (!stop.IsCancellationRequested)
            {
                metadata.Name = name;
            }
        });
        Task Reader() => Task.Run(() =>
        {
            while (!stop.IsCancellationRequested)
            {
                string name = metadata.Name;
                if (name != a && name != b)
                {
                    Interlocked.Increment(ref torn);
                }
            }
        });
        await Task.WhenAll(Writer(a), Writer(b), Reader(), Reader());
        Assert.Equal(0, torn);
    }
}

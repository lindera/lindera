namespace Lindera.Tests;

/// <summary>
/// Building a dictionary and a user dictionary, and loading what was built.
/// The dictionary is built from resources/connection_id_mapping, the source
/// of a dictionary with one entry (東京). The values are those of the C tests
/// (lindera-c/tests/c/test_build.c), as in lindera-go/build_test.go.
/// </summary>
public sealed class BuildTests : IDisposable
{
    /// <summary>The user dictionary of the tests of the other bindings.</summary>
    internal static string UserDictionaryFile => TestSupport.RepositoryFile("resources", "user_dict", "ipadic_simple_userdic.csv");

    private readonly DirectoryInfo directory = Directory.CreateTempSubdirectory("lindera-dotnet-");

    public void Dispose() => directory.Delete(recursive: true);

    private string Temp(params string[] parts) => Path.Combine([directory.FullName, .. parts]);

    /// <summary>Builds the dictionary of the fixture into a directory that the build makes.</summary>
    private string BuiltDictionary(string name, BuildOptions? options = null)
    {
        string output = Temp(name, "made", "dictionary");
        using Metadata metadata = Metadata.Load(MetadataTests.FixtureFile("metadata.json"));
        DictionaryBuilder.Build(MetadataTests.FixtureFile("source"), output, metadata, options);
        return output;
    }

    public static TheoryData<string> Histograms => ["none", "empty", "fixture", "options without one"];

    [Theory]
    [MemberData(nameof(Histograms))]
    public void A_dictionary_is_built_from_its_source(string histogram)
    {
        BuildOptions? options = histogram switch
        {
            "empty" => new BuildOptions { ContextIdFreqFile = "" },
            "fixture" => new BuildOptions { ContextIdFreqFile = MetadataTests.FixtureFile("context_id_freq.txt") },
            "options without one" => new BuildOptions(),
            _ => null,
        };
        using Dictionary dictionary = Dictionary.Load(BuiltDictionary(histogram, options));
        Assert.Equal("connection_id_mapping", dictionary.Name);
        using Tokenizer tokenizer = Tokenizer.Create(dictionary);
        // The entry of the dictionary, and a word that is not in it.
        Assert.Equal(["東京"], tokenizer.Tokenize("東京").Select(t => t.Surface));
        IReadOnlyList<Token> tokens = tokenizer.Tokenize("東京都");
        Assert.Equal(["東京", "都"], tokens.Select(t => t.Surface));
        Assert.Equal("名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ", string.Join(",", tokens[0].Details));

        // The metadata of the dictionary that was built is the one it was built with.
        using Metadata metadata = dictionary.GetMetadata();
        Assert.Equal("connection_id_mapping", metadata.Name);
        Assert.Equal("UTF-8", metadata.Encoding);
        using Schema schema = metadata.GetDictionarySchema();
        Assert.Equal(13, schema.FieldCount);
        Assert.Equal("part_of_speech", schema.NameAt(4));
    }

    [Fact]
    public void A_dictionary_that_does_not_build()
    {
        string source = MetadataTests.FixtureFile("source");
        using Metadata metadata = Metadata.Load(MetadataTests.FixtureFile("metadata.json"));

        // A source that is not there.
        var e = Assert.Throws<LinderaException>(() => DictionaryBuilder.Build(Path.Combine(source, "no-such-source"), Temp("no-source"), metadata));
        Assert.Equal(LinderaErrorKind.IO, e.Kind);
        Assert.StartsWith("Failed to build dictionary: ", e.Message, StringComparison.Ordinal);
        // A histogram that is not there.
        e = Assert.Throws<LinderaException>(() => DictionaryBuilder.Build(source, Temp("no-histogram"), metadata,
            new BuildOptions { ContextIdFreqFile = Temp("no-such-histogram.txt") }));
        Assert.Equal(LinderaErrorKind.IO, e.Kind);

        Assert.Throws<ArgumentNullException>(() => DictionaryBuilder.Build(null!, Temp("x"), metadata));
        Assert.Throws<ArgumentNullException>(() => DictionaryBuilder.Build(source, null!, metadata));
        Assert.Throws<ArgumentNullException>(() => DictionaryBuilder.Build(source, Temp("x"), null!));
        var disposed = new Metadata();
        disposed.Dispose();
        Assert.Throws<ObjectDisposedException>(() => DictionaryBuilder.Build(source, Temp("x"), disposed));
    }

    /// <summary>The first token of the word the user dictionary adds to IPADIC, with a user dictionary or none.</summary>
    private static Token FirstTokenOfTheWord(Dictionary dictionary, UserDictionary? user)
    {
        using Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions { UserDictionary = user });
        return tokenizer.Tokenize("東京スカイツリー")[0];
    }

    private static void AssertTheWord(Dictionary dictionary, UserDictionary user)
    {
        Token first = FirstTokenOfTheWord(dictionary, user);
        Assert.Equal("東京スカイツリー", first.Surface);
        Assert.Equal("カスタム名詞", first.Details[0]);
    }

    [Fact]
    public void A_user_dictionary_is_built_for_a_dictionary()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        Assert.NotEqual("東京スカイツリー", FirstTokenOfTheWord(dictionary, null).Surface);

        // Into a directory that the build makes.
        string bin = Temp("for-ipadic", "userdic.bin");
        DictionaryBuilder.BuildUserDictionaryFor(UserDictionaryFile, bin, dictionary);
        using (UserDictionary user = UserDictionary.LoadFor(bin, dictionary))
        {
            AssertTheWord(dictionary, user);
        }

        // A row outside the connection matrix fails the build, with the line
        // and the surface, and no file is written.
        string outside = Temp("outside.csv");
        File.WriteAllText(outside,
            "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n" +
            "東武スカイツリーライン,5000,5000,1000,カスタム名詞,*,*,*,*,*,東武スカイツリーライン,トウブスカイツリーライン,トウブスカイツリーライン\n");
        string notWritten = Temp("outside.bin");
        var e = Assert.Throws<LinderaException>(() => DictionaryBuilder.BuildUserDictionaryFor(outside, notWritten, dictionary));
        Assert.Equal(LinderaErrorKind.Parse, e.Kind);
        Assert.Contains("line 2 (surface: '東武スカイツリーライン')", e.Message, StringComparison.Ordinal);
        Assert.False(File.Exists(notWritten));

        // A CSV that is not there, the arguments, and a dictionary that is disposed.
        e = Assert.Throws<LinderaException>(() => DictionaryBuilder.BuildUserDictionaryFor("/no/such/userdic.csv", Temp("no-csv.bin"), dictionary));
        Assert.Equal(LinderaErrorKind.IO, e.Kind);
        Assert.Throws<ArgumentNullException>(() => DictionaryBuilder.BuildUserDictionaryFor(null!, Temp("x.bin"), dictionary));
        Assert.Throws<ArgumentNullException>(() => DictionaryBuilder.BuildUserDictionaryFor(UserDictionaryFile, null!, dictionary));
        Assert.Throws<ArgumentNullException>(() => DictionaryBuilder.BuildUserDictionaryFor(UserDictionaryFile, Temp("x.bin"), null!));
        var disposed = Dictionary.Load("embedded://ipadic");
        disposed.Dispose();
        Assert.Throws<ObjectDisposedException>(() => DictionaryBuilder.BuildUserDictionaryFor(UserDictionaryFile, Temp("disposed.bin"), disposed));
    }

    [Fact]
    public void A_user_dictionary_is_built_and_loaded_with_a_metadata()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using Metadata metadata = dictionary.GetMetadata();

        // The CSV, loaded with the metadata of the dictionary.
        using (UserDictionary fromCsv = UserDictionary.Load(UserDictionaryFile, metadata))
        {
            AssertTheWord(dictionary, fromCsv);
        }

        // Built with the metadata, and loaded with it.
        string bin = Temp("with-metadata", "userdic.bin");
        DictionaryBuilder.BuildUserDictionary(UserDictionaryFile, bin, metadata);
        using (UserDictionary fromBin = UserDictionary.Load(bin, metadata))
        {
            AssertTheWord(dictionary, fromBin);
        }

        // The context IDs of a CSV are not checked when it is loaded with a
        // metadata: a tokenizer checks them when it is made with it.
        string outside = Temp("outside.csv");
        File.WriteAllText(outside,
            "東武スカイツリーライン,5000,5000,1000,カスタム名詞,*,*,*,*,*,東武スカイツリーライン,トウブスカイツリーライン,トウブスカイツリーライン\n");
        using (UserDictionary loaded = UserDictionary.Load(outside, metadata))
        {
            Assert.Throws<LinderaException>(() => Tokenizer.Create(dictionary, new TokenizerOptions { UserDictionary = loaded }));
        }

        // A file that is not there, and the arguments.
        var e = Assert.Throws<LinderaException>(() => UserDictionary.Load("/no/such/userdic.csv", metadata));
        Assert.Equal(LinderaErrorKind.IO, e.Kind);
        e = Assert.Throws<LinderaException>(() => DictionaryBuilder.BuildUserDictionary("/no/such/userdic.csv", Temp("no-csv.bin"), metadata));
        Assert.Equal(LinderaErrorKind.IO, e.Kind);
        Assert.StartsWith("Failed to build user dictionary: ", e.Message, StringComparison.Ordinal);
        Assert.Throws<ArgumentNullException>(() => UserDictionary.Load(null!, metadata));
        Assert.Throws<ArgumentNullException>(() => UserDictionary.Load(UserDictionaryFile, null!));
        Assert.Throws<ArgumentNullException>(() => DictionaryBuilder.BuildUserDictionary(null!, Temp("x.bin"), metadata));
        Assert.Throws<ArgumentNullException>(() => DictionaryBuilder.BuildUserDictionary(UserDictionaryFile, null!, metadata));
        Assert.Throws<ArgumentNullException>(() => DictionaryBuilder.BuildUserDictionary(UserDictionaryFile, Temp("x.bin"), null!));
    }

    [Fact]
    public void A_user_dictionary_with_a_metadata_of_its_own_schema()
    {
        // A metadata of one's own says what the columns of a simple entry are.
        using var metadata = new Metadata();
        using (var schema = new Schema(["surface", "reading", "pos"]))
        {
            metadata.SetUserDictionarySchema(schema);
        }
        string csv = Temp("own.csv");
        File.WriteAllText(csv, "東京スカイツリー,トウキョウスカイツリー,カスタム名詞\n");
        string bin = Temp("own.bin");
        DictionaryBuilder.BuildUserDictionary(csv, bin, metadata);
        Assert.True(new FileInfo(bin).Length > 0);
    }
}

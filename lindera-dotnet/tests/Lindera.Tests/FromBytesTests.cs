using System.Runtime.CompilerServices;
using System.Text;
using System.Text.RegularExpressions;
using Lindera.Interop;

namespace Lindera.Tests;

/// <summary>A dictionary with one entry (東京), built once from resources/connection_id_mapping.</summary>
public sealed class DictionaryFixture : IDisposable
{
    private readonly DirectoryInfo temp = Directory.CreateTempSubdirectory("lindera-dotnet-");

    public DictionaryFixture()
    {
        Path = System.IO.Path.Combine(temp.FullName, "dictionary");
        using Metadata metadata = Metadata.Load(MetadataTests.FixtureFile("metadata.json"));
        DictionaryBuilder.Build(MetadataTests.FixtureFile("source"), Path, metadata);
    }

    /// <summary>The directory of the dictionary.</summary>
    public string Path { get; }

    /// <summary>The content of each of its files by its name, in arrays of the caller's own.</summary>
    public Dictionary<string, byte[]> Files() =>
        Directory.GetFiles(Path).ToDictionary(f => System.IO.Path.GetFileName(f), File.ReadAllBytes, StringComparer.Ordinal);

    public void Dispose() => temp.Delete(recursive: true);
}

/// <summary>
/// Loading a dictionary and a user dictionary from the contents of their
/// files. What is loaded is compared with what the methods that take a path
/// load. (As in lindera-go/from_bytes_test.go.)
/// </summary>
public sealed partial class FromBytesTests(DictionaryFixture small) : IClassFixture<DictionaryFixture>
{
    private const string Text = "東京都";
    private const string UserText = "東京スカイツリーの最寄り駅";

    /// <summary>The files a dictionary is loaded from.</summary>
    private static readonly string[] DictionaryFiles =
    [
        "metadata.json", "char_def.bin", "matrix.mtx", "dict.trie", "dict.valsidx",
        "dict.vals", "dict.wordsidx", "dict.words", "unk.bin",
    ];

    /// <summary>All that a token has, to compare tokens by.</summary>
    private static string[] Tokens(Dictionary dictionary, string text, UserDictionary? user = null)
    {
        using Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions { UserDictionary = user });
        return [.. tokenizer.Tokenize(text).Select(t =>
            $"{t.Surface} {t.Start}-{t.End} {t.ByteStart}-{t.ByteEnd} {t.Position} {t.WordId} {t.IsUnknown} {string.Join(',', t.Details)}")];
    }

    /// <summary>The files, with one of them changed, or without it (null).</summary>
    private Dictionary<string, byte[]> Changed(string name, byte[]? content)
    {
        Dictionary<string, byte[]> files = small.Files();
        if (content is null)
        {
            Assert.True(files.Remove(name));
        }
        else
        {
            files[name] = content;
        }
        return files;
    }

    // ── Dictionaries ────────────────────────────────────────────────────

    [Theory]
    [InlineData(false)]
    [InlineData(true)]
    public void A_dictionary_is_loaded_from_the_contents_of_its_files(bool withOthers)
    {
        using Dictionary fromDirectory = Dictionary.Load(small.Path);
        string[] expected = Tokens(fromDirectory, Text);
        Assert.Equal(["東京", "都"], expected.Select(t => t.Split(' ')[0]));

        Dictionary<string, byte[]> files = small.Files();
        Assert.Equal(DictionaryFiles.Order(StringComparer.Ordinal), files.Keys.Order(StringComparer.Ordinal));
        if (withOthers)
        {
            // Files that a dictionary does not have are ignored, whatever
            // they are named and hold.
            files["NOTICE.txt"] = "a notice"u8.ToArray();
            files["empty"] = [];
            files[""] = "a file without a name"u8.ToArray();
            files["辞書.txt"] = [0xff];
        }

        using Dictionary dictionary = Dictionary.LoadFromBytes(files);
        // The contents are the program's again.
        foreach (byte[] content in files.Values)
        {
            Array.Clear(content);
        }
        files.Clear();

        Assert.Equal("connection_id_mapping", dictionary.Name);
        Assert.Equal("UTF-8", dictionary.Encoding);
        Assert.Equal(expected, Tokens(dictionary, Text));
        using Metadata metadata = dictionary.GetMetadata();
        using Metadata metadataFromDirectory = fromDirectory.GetMetadata();
        using Schema schema = metadata.GetDictionarySchema();
        using Schema schemaFromDirectory = metadataFromDirectory.GetDictionarySchema();
        Assert.Equal(schemaFromDirectory.Fields, schema.Fields);

        dictionary.Dispose();
        Assert.Throws<ObjectDisposedException>(() => Tokenizer.Create(dictionary));
    }

    private static LinderaException LoadFails(IReadOnlyDictionary<string, byte[]> files, LinderaErrorKind kind)
    {
        var e = Assert.Throws<LinderaException>(() => Dictionary.LoadFromBytes(files));
        Assert.Equal(kind, e.Kind);
        Assert.StartsWith("Failed to load dictionary from bytes: ", e.Message, StringComparison.Ordinal);
        return e;
    }

    [Fact]
    public void A_file_that_is_missing_is_named()
    {
        foreach (string name in DictionaryFiles)
        {
            LinderaException e = LoadFails(Changed(name, null), LinderaErrorKind.Dictionary);
            Assert.Contains($"have no {name}", e.Message, StringComparison.Ordinal);
        }
        LoadFails(new Dictionary<string, byte[]>(), LinderaErrorKind.Dictionary);
    }

    [GeneratedRegex("""
        "format_version":\s*\d+
        """)]
    private static partial Regex FormatVersion();

    [Fact]
    public void A_dictionary_that_cannot_be_read_is_refused()
    {
        // Another format version: the message says which.
        string metadata = Encoding.UTF8.GetString(small.Files()["metadata.json"]);
        Assert.Single(FormatVersion().Matches(metadata));
        string other = FormatVersion().Replace(metadata, "\"format_version\": 9999");
        LinderaException e = LoadFails(Changed("metadata.json", Encoding.UTF8.GetBytes(other)), LinderaErrorKind.Parse);
        Assert.Contains("format version 9999", e.Message, StringComparison.Ordinal);

        // Contents that are not those of the files.
        LoadFails(Changed("metadata.json", "no JSON"u8.ToArray()), LinderaErrorKind.Parse);
        LoadFails(Changed("metadata.json", []), LinderaErrorKind.Parse);
    }

    [Fact]
    public void The_files_that_are_no_files_are_refused_before_the_library()
    {
        var none = Assert.Throws<ArgumentNullException>(() => Dictionary.LoadFromBytes(null!));
        Assert.Equal("files", none.ParamName);

        // The messages have the name of the file: the files have no order.
        Dictionary<string, byte[]> files = small.Files();
        files["dict.trie"] = null!;
        none = Assert.Throws<ArgumentNullException>(() => Dictionary.LoadFromBytes(files));
        Assert.Equal("files", none.ParamName);
        Assert.Contains("'dict.trie'", none.Message, StringComparison.Ordinal);

        var lone = Assert.Throws<ArgumentException>(() => Dictionary.LoadFromBytes(Changed("dict\uD800", [1])));
        Assert.Equal("files", lone.ParamName);
        Assert.Contains("'dict\uD800'", lone.Message, StringComparison.Ordinal);
    }

    // ── The contents during the call and after it ───────────────────────

    [Fact]
    public unsafe void The_contents_stay_where_they_are_during_a_call()
    {
        // Small arrays, new, with others between them that are garbage: a
        // collection that compacts moves them, unless they are pinned.
        var files = new Dictionary<string, byte[]>();
        for (int i = 0; i < 100; i++)
        {
            files[$"file {i}"] = Encoding.UTF8.GetBytes($"content {i}");
            _ = new byte[1000];
        }
        using var arg = new FilesArg(files, nameof(files));
        GC.Collect(GC.MaxGeneration, GCCollectionMode.Forced, blocking: true, compacting: true);

        Assert.Equal(files.Count, arg.Files.Length);
        foreach (LinderaFile file in arg.Files)
        {
            string name = Encoding.UTF8.GetString(file.Name.Ptr, (int)file.Name.Len);
            byte[] content = files[name];
            Assert.Equal((nuint)content.Length, file.ContentLen);
            Assert.True(file.Content == Unsafe.AsPointer(ref content[0]), $"{name} is not where the library reads it");
            Assert.Equal($"content {name["file ".Length..]}", Encoding.UTF8.GetString(file.Content, (int)file.ContentLen));
        }
    }

    /// <summary>Loads a dictionary from contents nothing else holds, in a method of its own, so that no local keeps them.</summary>
    [MethodImpl(MethodImplOptions.NoInlining)]
    private WeakReference[] LoadAndLetGo(Action<Dictionary<string, byte[]>> change, Type? failure)
    {
        Dictionary<string, byte[]> files = small.Files();
        change(files);
        WeakReference[] contents = [.. files.Values.Where(c => c is not null).Select(c => new WeakReference(c))];
        Exception? e = Record.Exception(() => Dictionary.LoadFromBytes(files).Dispose());
        Assert.Equal(failure, e?.GetType());
        return contents;
    }

    [Fact]
    public void The_contents_are_let_go_of_after_a_call()
    {
        // The files are given to the library in the order they are added: the
        // two that are refused come last, when the others are pinned.
        foreach ((string what, Action<Dictionary<string, byte[]>> change, Type? failure) in new (string, Action<Dictionary<string, byte[]>>, Type?)[]
        {
            ("a dictionary that is loaded", _ => { }, null),
            ("a file that is missing", f => f.Remove("unk.bin"), typeof(LinderaException)),
            ("a content that is null", f => f["null"] = null!, typeof(ArgumentNullException)),
            ("a name without UTF-8", f => f["\uD800"] = [1], typeof(ArgumentException)),
        })
        {
            WeakReference[] contents = LoadAndLetGo(change, failure);
            Assert.True(contents.Length >= DictionaryFiles.Length - 1);
            GC.Collect();
            GC.WaitForPendingFinalizers();
            GC.Collect();
            Assert.True(contents.All(c => !c.IsAlive), $"{what}: {contents.Count(c => c.IsAlive)} of {contents.Length} contents are still held");
        }
    }

    // ── User dictionaries ───────────────────────────────────────────────

    /// <summary>A CSV whose second line is outside the connection matrix of IPADIC.</summary>
    private static readonly byte[] Outside = Encoding.UTF8.GetBytes(
        "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n" +
        "東武スカイツリーライン,5000,5000,1000,カスタム名詞,*,*,*,*,*,東武スカイツリーライン,トウブスカイツリーライン,トウブスカイツリーライン\n");

    [Fact]
    public void A_user_dictionary_is_loaded_from_the_content_of_its_file()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using Metadata metadata = dictionary.GetMetadata();
        string bin = Path.Combine(small.Path, "..", "userdic.bin");
        DictionaryBuilder.BuildUserDictionaryFor(BuildTests.UserDictionaryFile, bin, dictionary);

        string[] expected;
        using (UserDictionary fromPath = UserDictionary.LoadFor(BuildTests.UserDictionaryFile, dictionary))
        {
            expected = Tokens(dictionary, UserText, fromPath);
        }
        Assert.StartsWith("東京スカイツリー ", expected[0], StringComparison.Ordinal);
        Assert.Contains("カスタム名詞", expected[0], StringComparison.Ordinal);

        foreach ((string file, Func<byte[], UserDictionary> load) in new (string, Func<byte[], UserDictionary>)[]
        {
            (BuildTests.UserDictionaryFile, csv => UserDictionary.LoadFromBytesFor(csv, dictionary)),
            (BuildTests.UserDictionaryFile, csv => UserDictionary.LoadFromBytes(csv, metadata)),
            (bin, UserDictionary.LoadBinFromBytes),
        })
        {
            byte[] content = File.ReadAllBytes(file);
            using UserDictionary user = load(content);
            // The content is the program's again.
            Array.Clear(content);
            Assert.Equal(expected, Tokens(dictionary, UserText, user));
        }

        // A CSV without a line is a user dictionary without a word, as a file
        // that is empty is.
        string[] without = Tokens(dictionary, UserText);
        Assert.NotEqual(expected, without);
        using UserDictionary forDictionary = UserDictionary.LoadFromBytesFor([], dictionary);
        Assert.Equal(without, Tokens(dictionary, UserText, forDictionary));
        using UserDictionary withMetadata = UserDictionary.LoadFromBytes([], metadata);
        Assert.Equal(without, Tokens(dictionary, UserText, withMetadata));
    }

    private static LinderaException UserLoadFails(Action load, LinderaErrorKind kind)
    {
        var e = Assert.Throws<LinderaException>(load);
        Assert.Equal(kind, e.Kind);
        Assert.StartsWith("Failed to load user dictionary from bytes: ", e.Message, StringComparison.Ordinal);
        return e;
    }

    [Fact]
    public void A_user_dictionary_that_does_not_build_is_refused()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using Metadata metadata = dictionary.GetMetadata();

        // The dictionary refuses a line outside its connection matrix, and
        // names it; with a metadata, the tokenizer does.
        LinderaException e = UserLoadFails(() => UserDictionary.LoadFromBytesFor(Outside, dictionary), LinderaErrorKind.Parse);
        Assert.Contains("line 2 (surface: '東武スカイツリーライン')", e.Message, StringComparison.Ordinal);
        using (UserDictionary user = UserDictionary.LoadFromBytes(Outside, metadata))
        {
            Assert.Throws<LinderaException>(() => Tokenizer.Create(dictionary, new TokenizerOptions { UserDictionary = user }));
        }

        // More lines with one surface than a user dictionary can hold.
        byte[] many = Encoding.UTF8.GetBytes(string.Concat(Enumerable.Range(0, 256).Select(i => $"東京スカイツリー,カスタム名詞,ヨミ{i}\n")));
        UserLoadFails(() => UserDictionary.LoadFromBytesFor(many, dictionary), LinderaErrorKind.Build);
        UserLoadFails(() => UserDictionary.LoadFromBytes(many, metadata), LinderaErrorKind.Build);

        // Contents that are not those of a .bin.
        UserLoadFails(() => UserDictionary.LoadBinFromBytes(Outside), LinderaErrorKind.Parse);
        UserLoadFails(() => UserDictionary.LoadBinFromBytes([]), LinderaErrorKind.Parse);
    }

    [Fact]
    public void Null_and_disposed_arguments_of_a_user_dictionary_are_refused()
    {
        Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        Metadata metadata = dictionary.GetMetadata();
        Assert.Equal("csv", Assert.Throws<ArgumentNullException>(() => UserDictionary.LoadFromBytesFor(null!, dictionary)).ParamName);
        Assert.Equal("dictionary", Assert.Throws<ArgumentNullException>(() => UserDictionary.LoadFromBytesFor(Outside, null!)).ParamName);
        Assert.Equal("csv", Assert.Throws<ArgumentNullException>(() => UserDictionary.LoadFromBytes(null!, metadata)).ParamName);
        Assert.Equal("metadata", Assert.Throws<ArgumentNullException>(() => UserDictionary.LoadFromBytes(Outside, null!)).ParamName);
        Assert.Equal("bin", Assert.Throws<ArgumentNullException>(() => UserDictionary.LoadBinFromBytes(null!)).ParamName);
        dictionary.Dispose();
        metadata.Dispose();
        Assert.Throws<ObjectDisposedException>(() => UserDictionary.LoadFromBytesFor(Outside, dictionary));
        Assert.Throws<ObjectDisposedException>(() => UserDictionary.LoadFromBytes(Outside, metadata));
    }
}

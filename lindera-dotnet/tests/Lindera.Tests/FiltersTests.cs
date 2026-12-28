using System.Collections.Frozen;
using System.Globalization;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace Lindera.Tests;

/// <summary>
/// The filters as objects of their own (#1707). The shared cases are those
/// every binding runs, written from the results of the tokenizer of Rust
/// (lindera-binding/tests/filter_cases.json).
/// </summary>
public class FiltersTests
{
    // ── The shared cases ────────────────────────────────────────────────────

    /// <summary>The file of the cases, with the paths of this checkout.</summary>
    private static readonly JsonElement Shared = JsonElement.Parse(
        File.ReadAllText(TestSupport.RepositoryFile("lindera-binding", "tests", "filter_cases.json"))
            .Replace("$ROOT", TestSupport.RepositoryRoot.TrimEnd('/', '\\').Replace('\\', '/'), StringComparison.Ordinal));

    /// <summary>The cases for IPADIC, by their names: those of ko-dic need a dictionary the library of the tests does not have.</summary>
    private static readonly Dictionary<string, JsonElement> CasesByName = Shared.GetProperty("cases").EnumerateArray()
        .Where(c => c.GetProperty("dictionary").GetString() == "embedded://ipadic")
        .ToDictionary(c => c.GetProperty("name").GetString()!);

    public static TheoryData<string> SharedCases => [.. CasesByName.Keys];

    /// <summary>A token as text: everything a program can read of it, but the UTF-8 offsets.</summary>
    private static string Described(Token t) => Described(
        t.Surface, t.Start, t.End, t.Position, t.PositionLength, t.WordId, t.IsUnknown, t.Details,
        t.Dependency is { } d ? (d.Score, d.Sentence, d.Bunsetsu, d.Head, LinderaNames.Of(d.Role)) : null);

    private static string Described(
        string surface, int start, int end, int position, int positionLength, uint wordId, bool isUnknown, IEnumerable<string> details,
        (double Score, int Sentence, int Bunsetsu, int? Head, string Role)? dependency) =>
        string.Create(CultureInfo.InvariantCulture,
            $"{surface} [{start}, {end}) at {position}+{positionLength}, {wordId} {isUnknown} ({string.Join(',', details)}) {dependency}");

    /// <summary>A token with its UTF-8 offsets as text.</summary>
    private static string InBoth(Token t) => $"{Described(t)} bytes [{t.ByteStart}, {t.ByteEnd})";

    private static string Expected(JsonElement token, bool withBytes)
    {
        JsonElement dependency = token.GetProperty("dependency");
        string described = Described(
            token.GetProperty("surface").GetString()!, token.GetProperty("start").GetInt32(), token.GetProperty("end").GetInt32(),
            token.GetProperty("position").GetInt32(), token.GetProperty("position_length").GetInt32(),
            token.GetProperty("word_id").GetUInt32(), token.GetProperty("is_unknown").GetBoolean(),
            token.GetProperty("details").EnumerateArray().Select(d => d.GetString()!),
            dependency.ValueKind == JsonValueKind.Null ? null : (
                dependency.GetProperty("score").GetDouble(), dependency.GetProperty("sentence").GetInt32(), dependency.GetProperty("bunsetsu").GetInt32(),
                dependency.GetProperty("head") is { ValueKind: not JsonValueKind.Null } head ? head.GetInt32() : null,
                dependency.GetProperty("role").GetString()!));
        return withBytes ? $"{described} bytes [{token.GetProperty("byte_start")}, {token.GetProperty("byte_end")})" : described;
    }

    /// <summary>The filters of a case, each with its name and its arguments as .NET values.</summary>
    private static List<(string Kind, Dictionary<string, object?> Args)> FiltersOf(JsonElement shared, string property) =>
        shared.GetProperty(property).EnumerateArray()
            .Select(f => (f.GetProperty("kind").GetString()!, f.GetProperty("args").EnumerateObject().ToDictionary(p => p.Name, p => (object?)p.Value)))
            .ToList();

    /// <summary>A token as a program makes it, from what it can read of another.</summary>
    private static Token Remade(Token t) => new(t.Surface, t.Start, t.End, t.Position)
    {
        PositionLength = t.PositionLength,
        WordId = t.WordId,
        IsUnknown = t.IsUnknown,
        Details = t.Details,
        Dependency = t.Dependency,
    };

    [Fact]
    public void The_shared_cases_are_there() => Assert.True(CasesByName.Count >= 30, $"{CasesByName.Count} shared cases");

    /// <summary>Each shared case gives its tokens in four ways: with the filters applied one by one, with the filters appended to a builder as objects, with the filters appended by their names, and with the settings and the filters as one configuration.</summary>
    [Theory]
    [MemberData(nameof(SharedCases))]
    public void A_shared_case(string name)
    {
        JsonElement shared = CasesByName[name];
        string original = shared.GetProperty("text").GetString()!;
        string uri = shared.GetProperty("dictionary").GetString()!;
        string? userUri = shared.GetProperty("user_dictionary").GetString();
        Mode mode = Mode.Parse(shared.GetProperty("mode").GetString()!);
        List<(string Kind, Dictionary<string, object?> Args)> characterFilters = FiltersOf(shared, "character_filters");
        List<(string Kind, Dictionary<string, object?> Args)> tokenFilters = FiltersOf(shared, "token_filters");
        string[] expected = [.. shared.GetProperty("tokens").EnumerateArray().Select(t => Expected(t, withBytes: false))];
        string[] expectedInBoth = [.. shared.GetProperty("tokens").EnumerateArray().Select(t => Expected(t, withBytes: true))];
        using Dictionary dictionary = Dictionary.Load(uri);
        using UserDictionary? userDictionary = userUri is null ? null : UserDictionary.LoadFor(userUri, dictionary);

        // By hand, on the tokens of a tokenizer and on those a program makes.
        string text = original;
        var texts = new Stack<FilteredText>();
        foreach ((string kind, Dictionary<string, object?> args) in characterFilters)
        {
            using var filter = new CharacterFilter(kind, args);
            texts.Push(filter.Apply(text));
            text = texts.Peek().Text;
        }
        Assert.Equal(shared.GetProperty("filtered_text").GetString(), text);
        IReadOnlyList<Token> tokens;
        using (Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions { Mode = mode, UserDictionary = userDictionary }))
        {
            tokens = tokenizer.Tokenize(text);
        }
        IReadOnlyList<Token> made = [.. tokens.Select(Remade)];
        foreach ((string kind, Dictionary<string, object?> args) in tokenFilters)
        {
            using var filter = new TokenFilter(kind, args);
            string[] given = [.. tokens.Select(InBoth)];
            IReadOnlyList<Token> filtered = filter.Apply(tokens, dictionary);
            Assert.Equal(given, tokens.Select(InBoth));
            tokens = filtered;
            made = filter.Apply(made, dictionary);
        }
        string Corrected(Token t)
        {
            (int start, int end) = (t.Start, t.End);
            foreach (FilteredText filtered in texts)
            {
                (start, end) = (filtered.CorrectStartOffset(start), filtered.CorrectEndOffset(end));
            }
            return Described(new Token(t.Surface, start, end, t.Position)
            {
                PositionLength = t.PositionLength,
                WordId = t.WordId,
                IsUnknown = t.IsUnknown,
                Details = t.Details,
                Dependency = t.Dependency,
            });
        }
        Assert.Equal(expected, tokens.Select(Corrected));
        Assert.Equal(expected, made.Select(Corrected));
        Assert.All(made, t => Assert.Equal((-1, -1), (t.ByteStart, t.ByteEnd)));
        if (characterFilters.Count == 0)
        {
            Assert.Equal(expectedInBoth, tokens.Select(InBoth));
        }

        // In a tokenizer, as objects and by name.
        using TokenizerBuilder objects = new TokenizerBuilder().SetDictionary(dictionary).SetMode(mode);
        using TokenizerBuilder names = new TokenizerBuilder().SetDictionary(uri).SetMode(mode);
        if (userDictionary is not null)
        {
            objects.SetUserDictionary(userDictionary);
            names.SetUserDictionary(userUri!);
        }
        foreach ((string kind, Dictionary<string, object?> args) in characterFilters)
        {
            using var filter = new CharacterFilter(kind, args);
            objects.AppendCharacterFilter(filter);
            names.AppendCharacterFilter(kind, args);
        }
        foreach ((string kind, Dictionary<string, object?> args) in tokenFilters)
        {
            using var filter = new TokenFilter(kind, args);
            objects.AppendTokenFilter(filter);
            names.AppendTokenFilter(kind, args);
        }

        // The settings and the filters as one configuration, as values and as JSON.
        static object Listed(List<(string Kind, Dictionary<string, object?> Args)> filters) =>
            filters.Select(f => new Dictionary<string, object?> { ["kind"] = f.Kind, ["args"] = f.Args }).ToList();
        using TokenizerBuilder values = TokenizerBuilder.FromConfig(new Dictionary<string, object?>
        {
            ["segmenter"] = new Dictionary<string, object?> { ["dictionary"] = uri, ["user_dictionary"] = userUri, ["mode"] = shared.GetProperty("mode") },
            ["character_filters"] = Listed(characterFilters),
            ["token_filters"] = Listed(tokenFilters),
        });
        using TokenizerBuilder json = TokenizerBuilder.FromConfig(new JsonObject
        {
            ["segmenter"] = new JsonObject { ["dictionary"] = uri, ["user_dictionary"] = userUri, ["mode"] = shared.GetProperty("mode").GetString() },
            ["character_filters"] = JsonNode.Parse(shared.GetProperty("character_filters").GetRawText()),
            ["token_filters"] = JsonNode.Parse(shared.GetProperty("token_filters").GetRawText()),
        }.ToJsonString());
        foreach (TokenizerBuilder builder in new[] { objects, names, values, json })
        {
            using Tokenizer tokenizer = builder.Build();
            Assert.Equal(expectedInBoth, tokenizer.Tokenize(original).Select(InBoth));
        }
    }

    [Fact]
    public void A_wrong_filter_fails_when_it_is_made()
    {
        JsonElement[] refused = [.. Shared.GetProperty("refused").EnumerateArray()];
        Assert.True(refused.Length >= 10, $"{refused.Length} filters are refused");
        foreach (JsonElement f in refused)
        {
            string kind = f.GetProperty("kind").GetString()!;
            string json = f.GetProperty("args").GetRawText();
            bool character = f.GetProperty("filter").GetString() == "character_filter";
            Assert.True(character || f.GetProperty("filter").GetString() == "token_filter");
            var e = Assert.Throws<LinderaException>(() =>
            {
                using IDisposable made = character ? new CharacterFilter(kind, json) : new TokenFilter(kind, json);
            });
            Assert.Equal(f.GetProperty("message").GetString(), e.Message);
        }

        // A file the arguments name is read when the filter is made.
        var io = Assert.Throws<LinderaException>(() => new TokenFilter("japanese_dependency", new Dictionary<string, object?> { ["model"] = "/no/such.model" }));
        Assert.Equal(LinderaErrorKind.IO, io.Kind);
        Assert.Throws<ArgumentNullException>(() => new CharacterFilter(null!));
        Assert.Throws<ArgumentNullException>(() => new TokenFilter(null!));
        Assert.Throws<ArgumentNullException>(() => new CharacterFilter("mapping", (Dictionary<string, object?>)null!));
        Assert.Throws<ArgumentNullException>(() => new TokenFilter("lowercase", (Dictionary<string, object?>)null!));
    }

    // ── The arguments ───────────────────────────────────────────────────────

    private static readonly string[] Tags = ["助詞,係助詞"];
    private static readonly string[] Tokyo = ["東京"];
    private static readonly string[] Numbers = ["名詞,数"];
    private static readonly string[] Price = ["一〇〇円"];

    public static TheoryData<string, object> TagArguments() => new()
    {
        { "an array", Tags },
        { "a list", new List<string>(Tags) },
        { "a list of objects", new List<object?>(Tags) },
        { "a set", new HashSet<string>(Tags) },
        { "an element of a JSON document", JsonElement.Parse("""["助詞,係助詞"]""") },
        { "a JSON node", JsonNode.Parse("""["助詞,係助詞"]""")! },
        { "an enumerable", Tags.Where(t => t.Length > 0) },
    };

    [Theory]
    [MemberData(nameof(TagArguments), DisableDiscoveryEnumeration = true)]
    public void A_filter_takes_its_arguments_as_values(string name, object tags)
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using Tokenizer tokenizer = Tokenizer.Create(dictionary);
        using var filter = new TokenFilter("japanese_stop_tags", new Dictionary<string, object?> { ["tags"] = tags });
        Assert.True(Tokyo.SequenceEqual(filter.Apply(tokenizer.Tokenize("東京は"), dictionary).Select(t => t.Surface)), name);
    }

    [Fact]
    public void Values_are_written_as_JSON()
    {
        var values = new Dictionary<string, object?>
        {
            ["null"] = null,
            ["text"] = "「\"\\\n\u0001😀",
            ["true"] = true,
            ["integers"] = new object[] { (sbyte)-1, (short)-2, -3, long.MinValue, (byte)1, (ushort)2, 3u, ulong.MaxValue },
            ["numbers"] = new object[] { 0.1f, 1e300, -0.5m },
            ["texts"] = new Dictionary<string, string> { ["a"] = "b" },
            ["objects"] = new Dictionary<string, object?> { ["c"] = new[] { 1, 2 } },
            ["frozen"] = new Dictionary<string, int> { ["d"] = 1 }.ToFrozenDictionary(),
            ["node"] = JsonNode.Parse("""{"e": ["f", 1.5, null, {"g": true}]}"""),
            ["element"] = JsonElement.Parse("""{"h": ["i", 2]}"""),
        };
        JsonNode? expected = JsonNode.Parse(
            """
            {"null": null, "text": "「\"\\\n\u0001😀", "true": true,
             "integers": [-1, -2, -3, -9223372036854775808, 1, 2, 3, 18446744073709551615], "numbers": [0.1, 1E+300, -0.5],
             "texts": {"a": "b"}, "objects": {"c": [1, 2]}, "frozen": {"d": 1},
             "node": {"e": ["f", 1.5, null, {"g": true}]}, "element": {"h": ["i", 2]}}
            """);
        JsonNode? written = JsonNode.Parse(Interop.JsonArgs.Write(values, "values"));
        Assert.True(JsonNode.DeepEquals(expected, written), $"{written}");
        Assert.Equal("{}", Interop.JsonArgs.Write(new Dictionary<string, object?>(), "values"));
    }

    [Fact]
    public void Values_without_JSON_are_refused()
    {
        var loop = new Dictionary<string, object?>();
        loop["loop"] = loop;
        var list = new List<object?>();
        list.Add(list);
        string deep = new string('[', 150) + new string(']', 150);
        foreach (object? value in new object?[]
        {
            new(), double.NaN, float.PositiveInfinity, DateTime.UnixEpoch, 'a', "\uD800", new[] { "\uDC00" }, default(JsonElement),
            new Dictionary<int, string> { [1] = "a" }, new Dictionary<string, string> { ["\uD800"] = "a" }, loop, list,
            JsonElement.Parse("""["\uD800"]"""), JsonNode.Parse("""["\uD800"]"""), JsonValue.Create("\uD800"), new JsonObject { ["\uD800"] = 1 },
            JsonElement.Parse(deep, new JsonDocumentOptions { MaxDepth = 200 }),
            JsonNode.Parse(deep, documentOptions: new JsonDocumentOptions { MaxDepth = 200 }),
        })
        {
            var args = new Dictionary<string, object?> { ["value"] = value };
            Assert.Equal("args", Assert.Throws<ArgumentException>(() => new CharacterFilter("mapping", args)).ParamName);
            Assert.Equal("args", Assert.Throws<ArgumentException>(() => new TokenFilter("lowercase", args)).ParamName);
            using var builder = new TokenizerBuilder();
            Assert.Equal("args", Assert.Throws<ArgumentException>(() => builder.AppendCharacterFilter("mapping", args)).ParamName);
            Assert.Equal("args", Assert.Throws<ArgumentException>(() => builder.AppendTokenFilter("lowercase", args)).ParamName);
            Assert.Equal("penalty", Assert.Throws<ArgumentException>(() => builder.SetSpacePenalty(args)).ParamName);
        }
        Assert.Equal("args", Assert.Throws<ArgumentException>(() => new CharacterFilter("mapping", new Dictionary<string, object?> { ["\uD800"] = 1 })).ParamName);
        Assert.Equal("argsJson", Assert.Throws<ArgumentException>(() => new CharacterFilter("mapping", "\uD800")).ParamName);
        Assert.Equal("kind", Assert.Throws<ArgumentException>(() => new TokenFilter("\uD800")).ParamName);
    }

    [Fact]
    public void The_arguments_can_be_left_out()
    {
        // The calls of the versions before the overloads: null is the JSON
        // text, and not another type.
        using var none = new TokenFilter("lowercase");
        using var nullText = new TokenFilter("lowercase", null);
        using var empty = new TokenFilter("lowercase", new Dictionary<string, object?>());
        using TokenizerBuilder builder = TestSupport.IpadicBuilder().AppendTokenFilter("lowercase").AppendTokenFilter("lowercase", null);
        using Tokenizer tokenizer = builder.Build();
        Assert.Equal("a", Assert.Single(tokenizer.Tokenize("A")).Surface);
        Assert.Throws<ArgumentNullException>(() => builder.SetDictionary(null!));
        Assert.Throws<ArgumentNullException>(() => builder.SetUserDictionary(null!));
        Assert.Throws<ArgumentNullException>(() => builder.AppendCharacterFilter(null!));
        Assert.Throws<ArgumentNullException>(() => builder.AppendTokenFilter(null!));
    }

    // ── Character filters ───────────────────────────────────────────────────

    [Fact]
    public void A_filtered_text_corrects_offsets()
    {
        FilteredText filtered;
        using (var filter = new CharacterFilter("mapping", new Dictionary<string, object?>
        {
            ["mapping"] = new Dictionary<string, string> { ["㍿"] = "株式会社", ["リンデラ"] = "L", ["、"] = "", ["😀"] = "笑" },
        }))
        {
            filtered = filter.Apply("㍿のリンデラ、😀本");
        }
        // It needs neither the filter nor the library.
        Assert.Equal("株式会社のL笑本", filtered.Text);
        Assert.Equal(filtered.Text, filtered.ToString());
        foreach ((int offset, int start, int end) in new[]
        {
            // The ends of 株式会社, which replaced ㍿, and the offsets inside
            // it: a start is the start of ㍿, and an end its end.
            (0, 0, 0), (1, 0, 1), (3, 0, 1), (4, 1, 1),
            // の; then the end of L, which is that of リンデラ, before the
            // comma, which was removed, and the start of 笑, after it.
            (5, 2, 2), (6, 7, 6),
            // The end of 笑, for the two units of 😀; and that of 本.
            (7, 9, 9), (8, 10, 10),
            // Outside of the text.
            (-1, 0, 0), (9, 10, 10), (int.MaxValue, 10, 10), (int.MinValue, 0, 0),
        })
        {
            Assert.True((start, end) == (filtered.CorrectStartOffset(offset), filtered.CorrectEndOffset(offset)),
                $"{offset} is corrected to {filtered.CorrectStartOffset(offset)} and {filtered.CorrectEndOffset(offset)}, want {start} and {end}");
        }

        using var same = new CharacterFilter("mapping", """{"mapping": {"a": "b"}}""");
        FilteredText unchanged = same.Apply("banana");
        Assert.Equal("bbnbnb", unchanged.Text);
        Assert.Equal((4, 6, 0), (unchanged.CorrectStartOffset(4), unchanged.CorrectEndOffset(7), unchanged.CorrectStartOffset(-1)));
        Assert.Equal(("", 0, 0), (same.Apply("").Text, same.Apply("").CorrectStartOffset(3), same.Apply("").CorrectEndOffset(3)));
        Assert.Equal("text", Assert.Throws<ArgumentException>(() => same.Apply("\uD800")).ParamName);
        Assert.Throws<ArgumentNullException>(() => same.Apply(null!));
    }

    public static TheoryData<string, string> CharacterFilters() => new()
    {
        { "unicode_normalize", """{"kind": "nfkc"}""" },
        { "unicode_normalize", """{"kind": "nfkd"}""" },
        { "mapping", """{"mapping": {"リンデラ": "L", "、": "", "読": "yomu", "😀": "笑い"}}""" },
        { "regex", """{"pattern": "\\s+", "replacement": ""}""" },
        { "japanese_iteration_mark", """{"normalize_kanji": true, "normalize_kana": true}""" },
    };

    /// <summary>The offsets are corrected to those a tokenizer with the filter gives, for every kind of filter and at every token.</summary>
    [Theory]
    [MemberData(nameof(CharacterFilters))]
    public void The_offsets_are_corrected_as_a_tokenizer_does(string kind, string args)
    {
        const string text = "㍿リンデラは、㌔㍍の   ﾊﾝｶｸと時々①②③…を　😀と読んだ㌢。";
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using var filter = new CharacterFilter(kind, args);
        FilteredText filtered = filter.Apply(text);
        Assert.NotEqual(text, filtered.Text);
        using Tokenizer plain = Tokenizer.Create(dictionary);
        using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary(dictionary).AppendCharacterFilter(filter);
        using Tokenizer tokenizer = builder.Build();
        Assert.Equal(
            tokenizer.Tokenize(text).Select(t => (t.Surface, t.Start, t.End)),
            plain.Tokenize(filtered.Text).Select(t => (t.Surface, filtered.CorrectStartOffset(t.Start), filtered.CorrectEndOffset(t.End))));
    }

    // ── Token filters ───────────────────────────────────────────────────────

    [Fact]
    public void The_tokens_of_a_program_come_back_with_all_they_have()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using var lowercase = new TokenFilter("lowercase");
        string[] details = ["名詞", "", "固有名詞"];
        Token[] tokens =
        [
            new("ABC", 3, 6, 4)
            {
                PositionLength = 2,
                Details = details,
                WordId = 7,
                IsUnknown = true,
                Dependency = new Dependency(-0.5, 1, 2, 3, BunsetsuRole.HeadFunction),
            },
            new("", 6, 6, 6) { Dependency = new Dependency(1, 0, 0, null, BunsetsuRole.Other) },
            new("😀東京", 6, 10, 7) { Details = ["記号"], WordId = uint.MaxValue },
        ];
        // Setting the details copied them.
        details[0] = "動詞";
        string[] expected =
        [
            "abc [3, 6) at 4+2, 7 True (名詞,,固有名詞) (-0.5, 1, 2, 3, head_function) bytes [-1, -1)",
            " [6, 6) at 6+1, 0 False () (1, 0, 0, , other) bytes [-1, -1)",
            "😀東京 [6, 10) at 7+1, 4294967295 False (記号)  bytes [-1, -1)",
        ];
        IReadOnlyList<Token> filtered = lowercase.Apply(tokens, dictionary);
        Assert.Equal(expected, filtered.Select(InBoth));
        Assert.Equal("ABC", tokens[0].Surface);

        Assert.Empty(lowercase.Apply([], dictionary));
        Token token = new("A", 0, 1, 0);
        Assert.Equal((1, 0u, false, null), (token.PositionLength, token.WordId, token.IsUnknown, token.Dependency));
        Assert.Equal((-1, -1), (token.ByteStart, token.ByteEnd));
        Assert.Empty(token.Details);
        Assert.Throws<ArgumentNullException>(() => new Token(null!, 0, 1, 0));
        Assert.Throws<ArgumentNullException>(() => new Token("a", 0, 1, 0) { Details = null! });
        Assert.Throws<ArgumentNullException>(() => new Token("a", 0, 1, 0) { Details = ["a", null!] });
    }

    [Fact]
    public void The_details_of_a_token_are_the_same_read_or_not()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using Tokenizer tokenizer = Tokenizer.Create(dictionary);
        using var lowercase = new TokenFilter("lowercase");
        const string text = "東京都に住むLinderaと😀";
        IReadOnlyList<Token> unread = tokenizer.Tokenize(text);
        IReadOnlyList<Token> read = tokenizer.Tokenize(text);
        // Every other token of the second list has its details read.
        string[] details = [.. read.Where((_, i) => i % 2 == 0).Select(t => string.Join(',', t.Details))];
        string[] filtered = [.. lowercase.Apply(unread, dictionary).Select(InBoth)];
        Assert.Equal(filtered, lowercase.Apply(read, dictionary).Select(InBoth));
        Assert.Equal(details, unread.Where((_, i) => i % 2 == 0).Select(t => string.Join(',', t.Details)));
        Assert.Equal(filtered.Select(f => f.Replace("lindera", "Lindera", StringComparison.Ordinal)), unread.Select(InBoth));
    }

    /// <summary>
    /// A character that a character filter replaced by several, such as ㎡, can
    /// be two tokens, which overlap in the .NET string and not in UTF-8. A
    /// filter joins them as it does in a tokenizer, and not when a program
    /// made one of them: that one has no offsets in UTF-8.
    /// </summary>
    [Fact]
    public void The_offsets_in_UTF8_say_which_tokens_overlap()
    {
        const string text = "５㎡の庭";
        var args = new Dictionary<string, object?> { ["tags"] = new[] { "名詞,数", "名詞,接尾,助数詞", "名詞,一般" } };
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using var normalize = new CharacterFilter("unicode_normalize", """{"kind": "nfkc"}""");
        using var compound = new TokenFilter("japanese_compound_word", args);
        using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary(dictionary).AppendCharacterFilter(normalize);
        using Tokenizer tokenizer = builder.Build();
        using Tokenizer withBoth = builder.AppendTokenFilter(compound).Build();

        IReadOnlyList<Token> tokens = tokenizer.Tokenize(text);
        Assert.Equal([("5", 0, 1), ("m", 1, 2), ("2", 1, 2), ("の", 2, 3), ("庭", 3, 4)], tokens.Select(t => (t.Surface, t.Start, t.End)));
        IReadOnlyList<Token> joined = compound.Apply(tokens, dictionary);
        Assert.Equal([("5m2", 0, 2), ("の", 2, 3), ("庭", 3, 4)], joined.Select(t => (t.Surface, t.Start, t.End)));
        Assert.Equal(withBoth.Tokenize(text).Select(InBoth), joined.Select(InBoth));

        Token[] made = [tokens[0], Remade(tokens[1]), .. tokens.Skip(2)];
        IReadOnlyList<Token> apart = compound.Apply(made, dictionary);
        Assert.Equal(
            [("5m", 0, 2, -1, -1), ("2", 1, 2, 5, 6), ("の", 2, 3, 6, 9), ("庭", 3, 4, 9, 12)],
            apart.Select(t => (t.Surface, t.Start, t.End, t.ByteStart, t.ByteEnd)));
    }

    public static TheoryData<string, string> WrongTokens() => new()
    {
        { "an end before the start", "token 1 (\"B\") ends at 1, before its start at 2" },
        { "a position length of 0", "token 1 (\"B\") has the position length 0" },
        { "a negative start", "tokens[1].Start is negative: -1" },
        { "a negative end", "tokens[1].End is negative: -2" },
        { "a negative position", "tokens[1].Position is negative: -3" },
        { "a negative position length", "tokens[1].PositionLength is negative: -4" },
        { "a negative sentence", "tokens[1].Dependency.Sentence is negative: -5" },
        { "a negative bunsetsu", "tokens[1].Dependency.Bunsetsu is negative: -6" },
        { "a negative head", "tokens[1].Dependency.Head is negative: -7" },
        { "a role that is none", "tokens[1].dependency->role is not a role: 9" },
    };

    [Theory]
    [MemberData(nameof(WrongTokens))]
    public void A_token_that_cannot_be_one_is_refused(string wrong, string message)
    {
        Token token = wrong switch
        {
            "an end before the start" => new("B", 2, 1, 0),
            "a position length of 0" => new("B", 0, 1, 0) { PositionLength = 0 },
            "a negative start" => new("B", -1, 1, 0),
            "a negative end" => new("B", 0, -2, 0),
            "a negative position" => new("B", 0, 1, -3),
            "a negative position length" => new("B", 0, 1, 0) { PositionLength = -4 },
            "a negative sentence" => new("B", 0, 1, 0) { Dependency = new Dependency(0, -5, 0, 0, BunsetsuRole.Head) },
            "a negative bunsetsu" => new("B", 0, 1, 0) { Dependency = new Dependency(0, 0, -6, 0, BunsetsuRole.Head) },
            "a negative head" => new("B", 0, 1, 0) { Dependency = new Dependency(0, 0, 0, -7, BunsetsuRole.Head) },
            _ => new("B", 0, 1, 0) { Dependency = new Dependency(0, 0, 0, 0, (BunsetsuRole)9) },
        };
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using var lowercase = new TokenFilter("lowercase");
        var e = Assert.Throws<LinderaException>(() => lowercase.Apply([new Token("A", 0, 1, 0), token], dictionary));
        Assert.Equal((LinderaErrorKind.InvalidArgument, message), (e.Kind, e.Message));
        // The filter stays usable.
        Assert.Equal("a", Assert.Single(lowercase.Apply([new Token("A", 0, 1, 0)], dictionary)).Surface);
    }

    [Fact]
    public void The_arguments_of_Apply_are_checked()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using var lowercase = new TokenFilter("lowercase");
        Assert.Throws<ArgumentNullException>(() => lowercase.Apply(null!, dictionary));
        Assert.Throws<ArgumentNullException>(() => lowercase.Apply([], null!));
        Assert.Equal("tokens", Assert.Throws<ArgumentNullException>(() => lowercase.Apply([new Token("A", 0, 1, 0), null!], dictionary)).ParamName);
        foreach (Token token in new Token[] { new("\uD800", 0, 1, 0), new("a", 0, 1, 0) { Details = ["名詞", "\uDC00"] } })
        {
            Assert.Equal("tokens", Assert.Throws<ArgumentException>(() => lowercase.Apply([token], dictionary)).ParamName);
        }
    }

    // ── The builder, and what is disposed ───────────────────────────────────

    [Fact]
    public void What_is_disposed_throws()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        Dictionary closedDictionary = Dictionary.Load("embedded://ipadic");
        UserDictionary closedUserDictionary = UserDictionary.LoadFor(BuildTests.UserDictionaryFile, dictionary);
        var closedCharacterFilter = new CharacterFilter("unicode_normalize", """{"kind": "nfkc"}""");
        var closedTokenFilter = new TokenFilter("lowercase");
        foreach (IDisposable closed in new IDisposable[] { closedDictionary, closedUserDictionary, closedCharacterFilter, closedTokenFilter })
        {
            closed.Dispose();
            // A second call does nothing.
            closed.Dispose();
        }
        using var lowercase = new TokenFilter("lowercase");
        Assert.Throws<ObjectDisposedException>(() => closedCharacterFilter.Apply("a"));
        Assert.Throws<ObjectDisposedException>(() => closedTokenFilter.Apply([], dictionary));
        Assert.Throws<ObjectDisposedException>(() => lowercase.Apply([], closedDictionary));
        using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary(dictionary);
        Assert.Throws<ObjectDisposedException>(() => builder.SetDictionary(closedDictionary));
        Assert.Throws<ObjectDisposedException>(() => builder.SetUserDictionary(closedUserDictionary));
        Assert.Throws<ObjectDisposedException>(() => builder.AppendCharacterFilter(closedCharacterFilter));
        Assert.Throws<ObjectDisposedException>(() => builder.AppendTokenFilter(closedTokenFilter));
        Assert.Throws<ArgumentNullException>(() => builder.SetDictionary((Dictionary)null!));
        Assert.Throws<ArgumentNullException>(() => builder.SetUserDictionary((UserDictionary)null!));
        Assert.Throws<ArgumentNullException>(() => builder.AppendCharacterFilter((CharacterFilter)null!));
        Assert.Throws<ArgumentNullException>(() => builder.AppendTokenFilter((TokenFilter)null!));
        // A call that throws changes nothing.
        using (Tokenizer tokenizer = builder.Build())
        {
            Assert.Equal("Ａ", Assert.Single(tokenizer.Tokenize("Ａ")).Surface);
        }
        TokenizerBuilder closedBuilder = new();
        closedBuilder.Dispose();
        Assert.Throws<ObjectDisposedException>(() => closedBuilder.SetDictionary(dictionary));
        Assert.Throws<ObjectDisposedException>(() => closedBuilder.AppendTokenFilter(lowercase));
    }

    private static Dictionary<string, object?> Mapping(string from, string to) =>
        new() { ["mapping"] = new Dictionary<string, string> { [from] = to } };

    [Fact]
    public void Objects_and_names_run_in_the_order_they_were_appended()
    {
        using var second = new CharacterFilter("mapping", Mapping("b", "c"));
        using var fourth = new TokenFilter("mapping", Mapping("d", "e"));
        using var sixth = new TokenFilter("mapping", Mapping("f", "g"));
        using TokenizerBuilder builder = TestSupport.IpadicBuilder()
            .AppendCharacterFilter("mapping", Mapping("a", "b"))
            .AppendCharacterFilter(second)
            .AppendCharacterFilter("mapping", """{"mapping": {"c": "d"}}""")
            .AppendTokenFilter(fourth)
            .AppendTokenFilter("mapping", Mapping("e", "f"))
            .AppendTokenFilter(sixth);
        using Tokenizer tokenizer = builder.Build();
        Assert.Equal("g", Assert.Single(tokenizer.Tokenize("a")).Surface);
    }

    /// <summary>The builders and the tokenizers do not need the objects, which are disposed before the tokenizers are built and used; and one filter serves several builders.</summary>
    [Fact]
    public void A_builder_does_not_need_the_objects_afterwards()
    {
        var builders = new List<TokenizerBuilder>();
        using (Dictionary dictionary = Dictionary.Load("embedded://ipadic"))
        using (UserDictionary userDictionary = UserDictionary.LoadFor(BuildTests.UserDictionaryFile, dictionary))
        using (var normalize = new CharacterFilter("unicode_normalize", """{"kind": "nfkc"}"""))
        using (var baseForm = new TokenFilter("japanese_base_form"))
        {
            for (int i = 0; i < 2; i++)
            {
                builders.Add(new TokenizerBuilder()
                    .SetDictionary(dictionary)
                    .SetUserDictionary(userDictionary)
                    .AppendCharacterFilter(normalize)
                    .AppendTokenFilter(baseForm));
            }
        }
        foreach (TokenizerBuilder builder in builders)
        {
            using Tokenizer tokenizer = builder.Build();
            builder.Dispose();
            Assert.Equal("株式会社/と/東京スカイツリー/で/読む/だ", string.Join('/', tokenizer.Tokenize("㍿と東京スカイツリーで読んだ")));
        }
    }

    [Fact]
    public void The_dictionary_set_last_counts()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using UserDictionary userDictionary = UserDictionary.LoadFor(BuildTests.UserDictionaryFile, dictionary);
        using TokenizerBuilder builder = new TokenizerBuilder()
            .SetDictionary("/no/such/dictionary")
            .SetDictionary(dictionary)
            .SetUserDictionary("/no/such/user_dictionary.csv")
            .SetUserDictionary(userDictionary);
        using (Tokenizer tokenizer = builder.Build())
        {
            Assert.Equal("東京スカイツリー", Assert.Single(tokenizer.Tokenize("東京スカイツリー")).Surface);
        }
        Assert.Throws<LinderaException>(() => builder.SetUserDictionary("/no/such/user_dictionary.csv").Build());
        builder.SetUserDictionary(userDictionary);
        Assert.Throws<LinderaException>(() => builder.SetDictionary("/no/such/dictionary").Build());
    }

    /// <summary>Threads may apply one filter at the same time, also while it is disposed: a call gives what it gives alone, or throws.</summary>
    [Fact]
    public void Threads_share_a_filter()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        var normalize = new CharacterFilter("unicode_normalize", """{"kind": "nfkc"}""");
        var baseForm = new TokenFilter("japanese_base_form");
        IReadOnlyList<Token> tokens;
        using (Tokenizer tokenizer = Tokenizer.Create(dictionary))
        {
            tokens = tokenizer.Tokenize("本を読んだ");
        }
        const string expected = "本/を/読む/だ";
        const int threads = 8;
        using var started = new CountdownEvent(threads);
        int disposed = 0;
        Thread[] running = [.. Enumerable.Range(0, threads).Select(_ => new Thread(() =>
        {
            for (int i = 0; ; i++)
            {
                try
                {
                    FilteredText filtered = normalize.Apply("㍿");
                    if (filtered.Text != "株式会社" || filtered.CorrectStartOffset(4) != 1
                        || string.Join('/', baseForm.Apply(tokens, dictionary)) != expected)
                    {
                        break;
                    }
                }
                catch (ObjectDisposedException)
                {
                    Interlocked.Increment(ref disposed);
                    break;
                }
                finally
                {
                    if (i == 0)
                    {
                        started.Signal();
                    }
                }
            }
        }))];
        foreach (Thread thread in running)
        {
            thread.Start();
        }
        started.Wait(TestContext.Current.CancellationToken);
        baseForm.Dispose();
        normalize.Dispose();
        foreach (Thread thread in running)
        {
            thread.Join();
        }
        // Every thread went on until the filters were disposed.
        Assert.Equal(threads, disposed);
    }

    // ── The left-space penalty ──────────────────────────────────────────────

    /// <summary>
    /// The left-space penalty as a value is the one of its JSON. The rule is
    /// one IPADIC can show: a particle right after a space costs so much that
    /// は is no longer read as one.
    /// </summary>
    [Fact]
    public void The_space_penalty_as_a_value()
    {
        static bool IsParticle(Tokenizer tokenizer)
        {
            using (tokenizer)
            {
                return tokenizer.Tokenize("私 は 学生 です")[1].Details[0] == "助詞";
            }
        }
        var rules = new Dictionary<string, object?>
        {
            ["rules"] = new[] { new Dictionary<string, object?> { ["pos"] = new[] { "助詞" }, ["cost"] = 30000 } },
        };
        const string json = """{"rules":[{"pos":["助詞"],"cost":30000}]}""";
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        Assert.True(IsParticle(Tokenizer.Create(dictionary)));
        Assert.True(IsParticle(Tokenizer.Create(dictionary, new TokenizerOptions { SpacePenalty = false })));
        Assert.False(IsParticle(Tokenizer.Create(dictionary, new TokenizerOptions { SpacePenalty = rules })));
        Assert.False(IsParticle(Tokenizer.Create(dictionary, new TokenizerOptions { SpacePenaltyJson = json })));
        // Each replaces the penalty that was set before.
        using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary(dictionary);
        Assert.False(IsParticle(builder.SetSpacePenalty(rules).Build()));
        Assert.True(IsParticle(builder.SetSpacePenalty(false).Build()));
        Assert.False(IsParticle(builder.SetSpacePenaltyJson(json).Build()));
        Assert.True(IsParticle(builder.SetSpacePenalty(null).Build()));

        // IPADIC ships no rules, which true requires.
        var fromValue = Assert.Throws<LinderaException>(() => builder.SetSpacePenalty(true).Build());
        var fromJson = Assert.Throws<LinderaException>(() => builder.SetSpacePenaltyJson("true").Build());
        Assert.Equal((fromJson.Kind, fromJson.Message), (fromValue.Kind, fromValue.Message));
        Assert.Equal(LinderaErrorKind.Dictionary,
            Assert.Throws<LinderaException>(() => Tokenizer.Create(dictionary, new TokenizerOptions { SpacePenalty = true })).Kind);
        var wrong = new Dictionary<string, object?> { ["rules"] = 1 };
        Assert.Equal(LinderaErrorKind.InvalidArgument, Assert.Throws<LinderaException>(() => builder.SetSpacePenalty(wrong)).Kind);
        Assert.Equal(LinderaErrorKind.InvalidArgument,
            Assert.Throws<LinderaException>(() => Tokenizer.Create(dictionary, new TokenizerOptions { SpacePenalty = wrong })).Kind);
        foreach (TokenizerOptions options in new TokenizerOptions[]
        {
            new() { SpacePenalty = 1 }, new() { SpacePenalty = json }, new() { SpacePenalty = false, SpacePenaltyJson = "false" },
            new() { SpacePenalty = new Dictionary<string, object?> { ["rules"] = double.NaN } },
        })
        {
            Assert.Equal("options", Assert.Throws<ArgumentException>(() => Tokenizer.Create(dictionary, options)).ParamName);
        }
    }

    [Fact]
    public void A_token_spans_the_positions_of_those_it_was_joined_from()
    {
        using TokenizerBuilder builder = TestSupport.IpadicBuilder()
            .AppendTokenFilter("japanese_compound_word", new Dictionary<string, object?> { ["tags"] = Numbers });
        using Tokenizer tokenizer = builder.Build();
        foreach (IReadOnlyList<Token> tokens in new[]
        {
            tokenizer.Tokenize("一〇〇円"), tokenizer.TokenizeBatch(Price)[0], tokenizer.TokenizeNBest("一〇〇円", 1)[0].Tokens,
        })
        {
            Assert.Equal([("一〇〇", 0, 3), ("円", 3, 1)], tokens.Select(t => (t.Surface, t.Position, t.PositionLength)));
        }
    }
}

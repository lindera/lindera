namespace Lindera.Tests;

/// <summary>
/// Tokenizing a text. The expected values are those of the C tests
/// (lindera-c/tests/c/test_tokenize.c and test_dependency.c), which are what
/// the command line tool prints.
/// </summary>
public class TokenizeTests
{
    [Fact]
    public void The_tokens_of_a_text()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        IReadOnlyList<Token> tokens = tokenizer.Tokenize("関西国際空港限定トートバッグ");

        Assert.Equal(["関西国際空港", "限定", "トートバッグ"], tokens.Select(t => t.Surface));
        Assert.Equal([0, 1, 2], tokens.Select(t => t.Position));
        Assert.Equal([(0, 18), (18, 24), (24, 42)], tokens.Select(t => (t.ByteStart, t.ByteEnd)));
        Assert.Equal([(0, 6), (6, 8), (8, 14)], tokens.Select(t => (t.Start, t.End)));
        Assert.Equal(
            ["名詞", "固有名詞", "組織", "*", "*", "*", "関西国際空港", "カンサイコクサイクウコウ", "カンサイコクサイクーコー"],
            tokens[0].Details);
        Assert.Equal(["名詞", "サ変接続", "*", "*", "*", "*", "限定", "ゲンテイ", "ゲンテイ"], tokens[1].Details);
        Assert.Equal(["名詞", "一般", "*", "*", "*", "*", "*", "*", "*"], tokens[2].Details);
        Assert.Equal([false, false, true], tokens.Select(t => t.IsUnknown));
        Assert.All(tokens, t => Assert.Null(t.Dependency));
        Assert.NotEqual(0u, tokens[0].WordId);
        Assert.Equal("関西国際空港", tokens[0].ToString());
    }

    [Fact]
    public void A_text_without_a_token_gives_none()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        Assert.Empty(tokenizer.Tokenize(""));
    }

    [Fact]
    public void The_offsets_index_the_dotnet_string()
    {
        // An emoji is 4 bytes of UTF-8 and 2 code units of UTF-16.
        const string text = "😀関西国際空港と𠮷野家";
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        IReadOnlyList<Token> tokens = tokenizer.Tokenize(text);

        Assert.Equal(0, tokens[0].Start);
        Assert.Equal(2, tokens[0].End);
        Assert.Equal(4, tokens[0].ByteEnd);
        Assert.All(tokens, t => Assert.Equal(t.Surface, text[t.Start..t.End]));
        Assert.Equal(text.Length, tokens[^1].End);
    }

    [Fact]
    public void The_details_are_read_once_and_are_the_same_list()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        Token token = tokenizer.Tokenize("限定")[0];
        IReadOnlyList<string> first = token.Details;
        Assert.Same(first, token.Details);
        Assert.False(first is string[] array && ReferenceEquals(array, first), "the details are a read-only view");
    }

    [Fact]
    public void Threads_read_the_details_of_the_same_tokens_at_the_same_time()
    {
        // The threads go through the same tokens. The one that is ahead has to
        // read the details, and the others get what it read, which is faster:
        // they catch up with it, and read the next ones at the same time.
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        IReadOnlyList<Token> tokens = tokenizer.Tokenize(string.Concat(Enumerable.Repeat("関西国際空港。", 5_000)));
        var seen = new IReadOnlyList<string>[4][];
        TestSupport.OnThreads(seen.Length, i => seen[i] = [.. tokens.Select(token => token.Details)]);
        Assert.Equal(10_000, seen[0].Length);
        Assert.Equal("関西国際空港", seen[0][0][6]);
        Assert.All(seen, lists => Assert.Equal(0, lists.Zip(seen[0]).Count(pair => !ReferenceEquals(pair.First, pair.Second))));
    }

    [Fact]
    public void The_dependency_of_the_tokens()
    {
        using TokenizerBuilder builder = TestSupport.IpadicBuilder()
            .AppendTokenFilter("japanese_dependency", $$"""{"model": {{System.Text.Json.JsonSerializer.Serialize(TestSupport.DependencyModel)}}}""");
        using Tokenizer tokenizer = builder.Build();

        IReadOnlyList<Token> tokens = tokenizer.Tokenize("彼は本を読んだ。");
        (string, int, int?, BunsetsuRole, double)[] expected =
        [
            ("彼", 0, 1, BunsetsuRole.Head, 1.0),
            ("は", 0, 1, BunsetsuRole.Function, 1.0),
            ("本", 1, 2, BunsetsuRole.Head, 0.0),
            ("を", 1, 2, BunsetsuRole.Function, 0.0),
            ("読ん", 2, null, BunsetsuRole.Head, 0.0),
            ("だ", 2, null, BunsetsuRole.Function, 0.0),
            ("。", 2, null, BunsetsuRole.Other, 0.0),
        ];
        Assert.Equal(expected.Length, tokens.Count);
        for (int i = 0; i < tokens.Count; i++)
        {
            Dependency d = Assert.NotNull(tokens[i].Dependency);
            Assert.Equal(expected[i], (tokens[i].Surface, d.Bunsetsu, d.Head, d.Role, d.Score));
            Assert.Equal(0, d.Sentence);
        }

        // The sentences of a text are numbered, and the bunsetsu of each
        // start at 0.
        tokens = tokenizer.Tokenize("彼は本を読んだ。本を読んだ。");
        Assert.Equal(12, tokens.Count);
        Assert.Equal("本", tokens[7].Surface);
        Assert.Equal((1, 0), (tokens[7].Dependency!.Value.Sentence, tokens[7].Dependency!.Value.Bunsetsu));
    }

    [Fact]
    public void Filters_change_the_tokens()
    {
        using TokenizerBuilder builder = TestSupport.IpadicBuilder()
            .AppendCharacterFilter("unicode_normalize", """{"kind": "nfkc"}""")
            .AppendTokenFilter("japanese_stop_tags", """{"tags": ["助詞,係助詞", "助詞,連体化"]}""");
        using Tokenizer tokenizer = builder.Build();

        // NFKC turns the full-width digits into ASCII, and the particles are
        // gone.
        IReadOnlyList<Token> tokens = tokenizer.Tokenize("１２３は東京の");
        Assert.DoesNotContain(tokens, t => t.Surface is "は" or "の");
        Assert.Contains(tokens, t => t.Surface == "東京");
    }

    [Fact]
    public void Offsets_inside_a_character_are_moved_to_its_bounds()
    {
        // NFKC turns the one character ㌔ (3 bytes) into キロ (6 bytes): the
        // library maps the offsets of the filtered text back into the range
        // of ㌔ in proportion, which can fall inside the character.
        const string text = "㌔メートル";
        using TokenizerBuilder builder = TestSupport.IpadicBuilder()
            .AppendCharacterFilter("unicode_normalize", """{"kind": "nfkc"}""");
        using Tokenizer tokenizer = builder.Build();
        IReadOnlyList<Token> tokens = tokenizer.Tokenize(text);

        Assert.All(tokens, t =>
        {
            Assert.InRange(t.Start, 0, text.Length);
            Assert.InRange(t.End, t.Start, text.Length);
            Assert.False(char.IsLowSurrogate(text[Math.Min(t.Start, text.Length - 1)]));
        });
    }

    [Fact]
    public void The_whitespace_settings_change_the_tokens()
    {
        using TokenizerBuilder builder = TestSupport.IpadicBuilder().SetKeepWhitespace(true);
        using (Tokenizer keeping = builder.Build())
        {
            Assert.Contains(keeping.Tokenize("東京 タワー"), t => t.Surface == " ");
        }
        builder.SetKeepWhitespace(false).SetSkipWhitespace(true).ResetSkipWhitespace();
        builder.SetBreakCharacters("・").ResetBreakCharacters();
        using Tokenizer tokenizer = builder.Build();
        Assert.DoesNotContain(tokenizer.Tokenize("東京 タワー"), t => t.Surface == " ");
    }

    [Fact]
    public void A_configuration_file_makes_a_builder()
    {
        using TokenizerBuilder builder = TokenizerBuilder.FromFile(TestSupport.RepositoryFile("resources", "config", "lindera.yml"));
        using Tokenizer tokenizer = builder.Build();
        // The configuration maps リンデラ to Lindera with a character filter.
        Assert.Contains(tokenizer.Tokenize("リンデラ"), t => t.Surface.Contains("Lindera", StringComparison.Ordinal));

        var e = Assert.Throws<LinderaException>(() => TokenizerBuilder.FromFile(TestSupport.RepositoryFile("resources", "config", "no-such.yml")));
        Assert.NotEmpty(e.Message);
    }

    [Fact]
    public void A_builder_builds_again()
    {
        using TokenizerBuilder builder = TestSupport.IpadicBuilder();
        using Tokenizer first = builder.Build();
        using Tokenizer second = builder.Build();
        Assert.Equal(first.Tokenize("限定").Select(t => t.Surface), second.Tokenize("限定").Select(t => t.Surface));
    }
}

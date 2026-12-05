namespace Lindera.Tests;

/// <summary>
/// The character filters and the token filters of the page of the
/// documentation on the text processing pipeline, one at a time and
/// together, with the texts and the tokens the page gives (IPADIC), which
/// are those of the C tests (lindera-c/tests/c/test_pipeline.c) and of
/// lindera-go/pipeline_test.go. The arguments are the JSON the page shows.
/// </summary>
public class PipelineTests
{
    private const string StopTags = """["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞"]""";

    public static TheoryData<string, (bool Character, string Kind, string? Args)[], string, string> Cases() => new()
    {
        { "no filter, full-width letters", [], "Ｌｉｎｄｅｒａ", "Ｌｉｎｄｅｒａ" },
        { "unicode_normalize", [(true, "unicode_normalize", """{"kind": "nfkc"}""")], "Ｌｉｎｄｅｒａ", "Lindera" },
        { "mapping", [(true, "mapping", """{"mapping": {"リンデラ": "Lindera"}}""")], "リンデラは", "Lindera/は" },
        { "no filter, an iteration mark", [], "時々", "時々" },
        { "japanese_iteration_mark", [(true, "japanese_iteration_mark", """{"normalize_kanji": true, "normalize_kana": true}""")], "時々", "時時" },
        { "lowercase", [(false, "lowercase", null)], "Lindera", "lindera" },
        { "no filter, an inflected word", [], "食べた", "食べ/た" },
        { "japanese_base_form", [(false, "japanese_base_form", null)], "食べた", "食べる/た" },
        { "no filter, particles", [], "東京は晴れです", "東京/は/晴れ/です" },
        { "japanese_stop_tags", [(false, "japanese_stop_tags", $$"""{"tags": {{StopTags}}}""")], "東京は晴れです", "東京/晴れ" },
        { "no filter, parts of speech", [], "形態素解析を行う", "形態素/解析/を/行う" },
        { "japanese_keep_tags", [(false, "japanese_keep_tags", """{"tags": ["名詞,一般"]}""")], "形態素解析を行う", "形態素" },
        { "no filter, a prolonged sound mark", [], "ライブラリー", "ライブラリー" },
        { "japanese_katakana_stem", [(false, "japanese_katakana_stem", """{"min": 3}""")], "ライブラリー", "ライブラリ" },
    };

    [Theory]
    [MemberData(nameof(Cases))]
    public void The_filters_of_the_pipeline_page(string name, (bool Character, string Kind, string? Args)[] filters, string text, string expected)
    {
        using TokenizerBuilder builder = TestSupport.IpadicBuilder();
        foreach ((bool character, string kind, string? args) in filters)
        {
            if (character)
            {
                builder.AppendCharacterFilter(kind, args);
            }
            else
            {
                builder.AppendTokenFilter(kind, args);
            }
        }
        using Tokenizer tokenizer = builder.Build();
        Assert.True(
            expected == string.Join('/', tokenizer.Tokenize(text).Select(t => t.Surface)),
            $"{name}: {text} gives {string.Join('/', tokenizer.Tokenize(text).Select(t => t.Surface))}, want {expected}");
    }

    [Fact]
    public void A_filter_that_rewrites_the_surface_leaves_the_range_of_the_original_text()
    {
        const string text = "Linderaで食べた";
        using TokenizerBuilder builder = TestSupport.IpadicBuilder()
            .AppendTokenFilter("lowercase")
            .AppendTokenFilter("japanese_base_form");
        using Tokenizer tokenizer = builder.Build();
        IReadOnlyList<Token> tokens = tokenizer.Tokenize(text);

        Token lindera = tokens[0];
        Assert.Equal("lindera", lindera.Surface);
        Assert.Equal("Lindera", text[lindera.Start..lindera.End]);
        Token eat = tokens.Single(t => t.Surface == "食べる");
        Assert.Equal("食べ", text[eat.Start..eat.End]);
    }

    [Fact]
    public void A_builder_with_a_mode_and_a_user_dictionary_has_its_filters_too()
    {
        using TokenizerBuilder builder = TestSupport.IpadicBuilder()
            .SetMode(Mode.Decompose)
            .SetUserDictionary(TestSupport.RepositoryFile("resources", "user_dict", "ipadic_simple_userdic.csv"))
            .AppendCharacterFilter("unicode_normalize", """{"kind": "nfkc"}""")
            .AppendTokenFilter("japanese_stop_tags", $$"""{"tags": {{StopTags}}}""");
        using Tokenizer tokenizer = builder.Build();
        // The user dictionary keeps 東京スカイツリー whole, the decompose mode
        // splits 関西国際空港, and the filter removes the particles and です.
        Assert.Equal(
            "東京スカイツリー/関西/国際/空港/東",
            string.Join('/', tokenizer.Tokenize("東京スカイツリーは関西国際空港の東です").Select(t => t.Surface)));
    }
}

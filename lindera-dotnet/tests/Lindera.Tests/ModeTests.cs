namespace Lindera.Tests;

/// <summary>
/// Modes and penalties. The expected values are those of the C tests
/// (lindera-c/tests/c/test_modes.c).
/// </summary>
public class ModeTests
{
    private const string Text = "関西国際空港限定トートバッグ";
    private static readonly string[] NormalWords = ["関西国際空港", "限定", "トートバッグ"];
    private static readonly string[] DecomposeWords = ["関西", "国際", "空港", "限定", "トートバッグ"];
    private static readonly string[] ShortKatakanaWords = ["関西", "国際", "空港", "限定", "トー", "トバッグ"];

    private static string[] Words(Tokenizer tokenizer) => tokenizer.Tokenize(Text).Select(t => t.Surface).ToArray();

    [Fact]
    public void The_default_penalty_of_the_library()
    {
        Assert.Equal(new Penalty(2, 3000, 7, 1700), Penalty.Default);
        Assert.Equal(Penalty.Default, Mode.Decompose.Penalty);
    }

    [Fact]
    public void The_two_modes()
    {
        Assert.True(Mode.Normal.IsNormal);
        Assert.False(Mode.Normal.IsDecompose);
        Assert.Null(Mode.Normal.Penalty);
        Assert.Equal("normal", Mode.Normal.ToString());
        Assert.True(Mode.Decompose.IsDecompose);
        Assert.Equal("decompose", Mode.Decompose.ToString());
        Assert.Equal(Mode.Normal, default);

        var custom = new Penalty(11, -22, 33, 44);
        Mode withPenalty = Mode.DecomposeWith(custom);
        Assert.True(withPenalty.IsDecompose);
        Assert.Equal(custom, withPenalty.Penalty);
        Assert.Equal("decompose", withPenalty.ToString());
    }

    [Fact]
    public void A_mode_is_parsed_by_the_library()
    {
        Assert.Equal(Mode.Normal, Mode.Parse("normal"));
        Assert.Equal(Mode.Decompose, Mode.Parse("decompose"));
        var e = Assert.Throws<LinderaException>(() => Mode.Parse("search"));
        Assert.Equal(LinderaErrorKind.InvalidArgument, e.Kind);
        Assert.Throws<ArgumentNullException>(() => Mode.Parse(null!));
    }

    [Fact]
    public void Modes_are_compared_by_the_library()
    {
        Mode custom = Mode.DecomposeWith(new Penalty(2, 3000, 4, 1700));
        Assert.Equal(Mode.Decompose, Mode.DecomposeWith(Penalty.Default));
        Assert.NotEqual(Mode.Decompose, custom);
        Assert.NotEqual(Mode.Decompose, Mode.Normal);
        Assert.True(Mode.Decompose == Mode.Parse("decompose"));
        Assert.True(Mode.Normal != Mode.Decompose);
        Assert.Equal(Mode.Decompose.GetHashCode(), custom.GetHashCode());

        // A penalty that is not valid, which the library cannot make, equals
        // the modes with the same penalty alone.
        Mode invalid = Mode.DecomposeWith(new Penalty(-1, 0, 0, 0));
        Assert.True(invalid.Equals(invalid));
        Assert.True(invalid == Mode.DecomposeWith(new Penalty(-1, 0, 0, 0)));
        Assert.False(invalid.Equals(Mode.Decompose));
        Assert.False(Mode.Decompose.Equals(invalid));
        Assert.False(Mode.Decompose.Equals((object)"decompose"));
    }

    [Fact]
    public void A_builder_tokenizes_in_its_mode()
    {
        using (Tokenizer normal = TestSupport.IpadicTokenizer())
        {
            Assert.Equal(NormalWords, Words(normal));
        }
        using TokenizerBuilder builder = TestSupport.IpadicBuilder().SetMode(Mode.Decompose);
        using (Tokenizer decompose = builder.Build())
        {
            Assert.Equal(DecomposeWords, Words(decompose));
        }
        builder.SetMode(Mode.Normal);
        using Tokenizer again = builder.Build();
        Assert.Equal(NormalWords, Words(again));
    }

    [Fact]
    public void A_tokenizer_made_from_a_dictionary_tokenizes_in_its_mode()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        Penalty shortKatakana = Penalty.Default with { OtherPenaltyLengthThreshold = 4, OtherPenaltyLengthPenalty = 3000 };
        Penalty none = shortKatakana with { KanjiPenaltyLengthPenalty = 0, OtherPenaltyLengthPenalty = 0 };

        (Mode, string[])[] cases =
        [
            (Mode.Normal, NormalWords),
            (Mode.Decompose, DecomposeWords),
            (Mode.DecomposeWith(shortKatakana), ShortKatakanaWords),
            // Without length penalties the decompose mode keeps the compound
            // whole, as the normal mode does.
            (Mode.DecomposeWith(none), NormalWords),
        ];
        foreach ((Mode mode, string[] words) in cases)
        {
            using Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions { Mode = mode });
            Assert.Equal(words, Words(tokenizer));
        }
        using Tokenizer byDefault = Tokenizer.Create(dictionary);
        Assert.Equal(NormalWords, Words(byDefault));
    }

    [Fact]
    public void A_penalty_with_a_negative_threshold_is_refused_where_it_is_used()
    {
        Mode invalid = Mode.DecomposeWith(new Penalty(2, 3000, -1, 1700));
        using TokenizerBuilder builder = TestSupport.IpadicBuilder();
        Assert.Throws<ArgumentOutOfRangeException>(() => builder.SetMode(invalid));
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        Assert.Throws<ArgumentOutOfRangeException>(() => Tokenizer.Create(dictionary, new TokenizerOptions { Mode = invalid }));
    }
}

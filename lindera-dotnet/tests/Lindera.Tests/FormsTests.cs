namespace Lindera.Tests;

/// <summary>
/// The other forms of tokenizing: the surfaces alone, the N best
/// tokenizations, and several texts in one call. The expected values are
/// those of the C tests (lindera-c/tests/c/test_forms.c).
/// </summary>
public class FormsTests
{
    private static readonly string[] Texts = ["関西国際空港限定トートバッグ", "", "すもももももももものうち", "東京都に住む"];
    private static readonly int[] TokenCounts = [3, 0, 7, 4];

    private static string[] Surfaces(IEnumerable<Token> tokens) => tokens.Select(t => t.Surface).ToArray();

    [Fact]
    public void The_surfaces_are_those_of_the_tokens()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        IReadOnlyList<SurfaceToken> surfaces = tokenizer.TokenizeSurfaces("関西国際空港限定トートバッグ");
        Assert.Equal(3, surfaces.Count);
        Assert.Equal(new SurfaceToken("関西国際空港", 0, 6, 0, 18), surfaces[0]);
        Assert.Equal(new SurfaceToken("トートバッグ", 8, 14, 24, 42), surfaces[2]);

        IReadOnlyList<Token> tokens = tokenizer.Tokenize("😀関西国際空港");
        IReadOnlyList<SurfaceToken> withEmoji = tokenizer.TokenizeSurfaces("😀関西国際空港");
        Assert.Equal(tokens.Select(t => (t.Surface, t.Start, t.End, t.ByteStart, t.ByteEnd)), withEmoji.Select(s => (s.Surface, s.Start, s.End, s.ByteStart, s.ByteEnd)));
        Assert.Empty(tokenizer.TokenizeSurfaces(""));
    }

    [Fact]
    public void The_N_best_tokenizations_the_best_first()
    {
        const string text = "すもももももももものうち";
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        IReadOnlyList<NBestResult> nbest = tokenizer.TokenizeNBest(text, 3);
        Assert.Equal(3, nbest.Count);
        Assert.True(nbest[0].Cost <= nbest[1].Cost && nbest[1].Cost <= nbest[2].Cost);
        // The first is what Tokenize gives, details included.
        IReadOnlyList<Token> best = tokenizer.Tokenize(text);
        Assert.Equal(Surfaces(best), Surfaces(nbest[0].Tokens));
        Assert.Equal(best.Select(t => string.Join(',', t.Details)), nbest[0].Tokens.Select(t => string.Join(',', t.Details)));
        // The second is another tokenization of the same text.
        Assert.Equal(36, nbest[1].Tokens[^1].ByteEnd);
        Assert.Equal(text.Length, nbest[1].Tokens[^1].End);

        // With a threshold of 0, only the tokenizations as cheap as the best.
        IReadOnlyList<NBestResult> cheapest = tokenizer.TokenizeNBest(text, 5, new NBestOptions { CostThreshold = 0 });
        Assert.InRange(cheapest.Count, 1, 4);
        Assert.All(cheapest, r => Assert.Equal(nbest[0].Cost, r.Cost));

        // Unique leaves out a tokenization with the boundaries of one before.
        IReadOnlyList<NBestResult> unique = tokenizer.TokenizeNBest(text, 10, new NBestOptions { Unique = true });
        Assert.Equal(unique.Count, unique.Select(r => string.Join('|', Surfaces(r.Tokens))).Distinct().Count());

        Assert.Empty(tokenizer.TokenizeNBest(text, 0));
        Assert.Throws<ArgumentOutOfRangeException>(() => tokenizer.TokenizeNBest(text, -1));
    }

    [Fact]
    public void A_batch_gives_for_each_text_what_the_text_gives_alone()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        foreach (int threads in new[] { 0, 1, 2 })
        {
            var options = new BatchOptions { MaxThreads = threads };
            IReadOnlyList<IReadOnlyList<Token>> batch = tokenizer.TokenizeBatch(Texts, options);
            Assert.Equal(Texts.Length, batch.Count);
            for (int i = 0; i < Texts.Length; i++)
            {
                Assert.Equal(TokenCounts[i], batch[i].Count);
                IReadOnlyList<Token> alone = tokenizer.Tokenize(Texts[i]);
                Assert.Equal(alone.Select(t => (t.Surface, t.Start, t.End, t.ByteStart, t.ByteEnd, string.Join(',', t.Details))),
                    batch[i].Select(t => (t.Surface, t.Start, t.End, t.ByteStart, t.ByteEnd, string.Join(',', t.Details))));
            }
        }

        IReadOnlyList<IReadOnlyList<SurfaceToken>> surfaces = tokenizer.TokenizeSurfacesBatch(Texts);
        Assert.Equal(TokenCounts, surfaces.Select(s => s.Count));
        Assert.Equal("限定", surfaces[0][1].Surface);
        Assert.Equal("東京", surfaces[3][0].Surface);
        Assert.Empty(surfaces[1]);

        IReadOnlyList<IReadOnlyList<NBestResult>> nbest = tokenizer.TokenizeNBestBatch(Texts, 2);
        Assert.Equal(Texts.Length, nbest.Count);
        for (int i = 0; i < Texts.Length; i++)
        {
            if (TokenCounts[i] > 0)
            {
                Assert.Equal(TokenCounts[i], nbest[i][0].Tokens.Count);
            }
        }
        Assert.Equal("すもも", nbest[2][0].Tokens[0].Surface);
        IReadOnlyList<IReadOnlyList<NBestResult>> cheapest = tokenizer.TokenizeNBestBatch(Texts, 5, new NBestOptions { CostThreshold = 0, Unique = true }, new BatchOptions { MaxThreads = 1 });
        Assert.All(cheapest[2], r => Assert.Equal(nbest[2][0].Cost, r.Cost));
    }

    [Fact]
    public void The_offsets_of_each_text_of_a_batch_are_those_of_that_text()
    {
        // Characters of 1, 3 and 4 bytes of UTF-8, at other places in each
        // text: the UTF-16 offsets of a text depend on its own characters.
        string[] texts = ["Lindera東京", "😀😀東京都", "東京とLindera", "abc"];
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        IReadOnlyList<IReadOnlyList<Token>> batch = tokenizer.TokenizeBatch(texts);
        IReadOnlyList<IReadOnlyList<SurfaceToken>> surfaces = tokenizer.TokenizeSurfacesBatch(texts);
        IReadOnlyList<IReadOnlyList<NBestResult>> nbest = tokenizer.TokenizeNBestBatch(texts, 1);
        for (int i = 0; i < texts.Length; i++)
        {
            (string, int, int)[] alone = tokenizer.Tokenize(texts[i]).Select(t => (t.Surface, t.Start, t.End)).ToArray();
            Assert.Equal(alone, batch[i].Select(t => (t.Surface, t.Start, t.End)));
            Assert.Equal(alone, surfaces[i].Select(s => (s.Surface, s.Start, s.End)));
            Assert.Equal(alone, nbest[i][0].Tokens.Select(t => (t.Surface, t.Start, t.End)));
            Assert.All(batch[i], t => Assert.Equal(t.Surface, texts[i][t.Start..t.End]));
        }
    }

    [Fact]
    public void A_batch_of_no_text_gives_none()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        Assert.Empty(tokenizer.TokenizeBatch([]));
        Assert.Empty(tokenizer.TokenizeSurfacesBatch([]));
        Assert.Empty(tokenizer.TokenizeNBestBatch([], 3));
    }

    [Fact]
    public void The_arguments_of_a_batch_are_checked_before_the_library()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        Assert.Throws<ArgumentNullException>(() => tokenizer.TokenizeBatch(null!));
        Assert.Throws<ArgumentNullException>(() => tokenizer.TokenizeBatch(["東京", null!]));
        var e = Assert.Throws<ArgumentException>(() => tokenizer.TokenizeSurfacesBatch(["東京", "\uD800"]));
        Assert.Equal("texts", e.ParamName);
        Assert.Throws<ArgumentOutOfRangeException>(() => tokenizer.TokenizeBatch(Texts, new BatchOptions { MaxThreads = -1 }));
        Assert.Throws<ArgumentOutOfRangeException>(() => tokenizer.TokenizeNBestBatch(Texts, -1));
        // The batch did not keep its turn after a refused call.
        Assert.Equal(Texts.Length, tokenizer.TokenizeBatch(Texts).Count);
    }

    [Fact]
    public void Batches_of_threads_take_turns_on_the_first_handle()
    {
        // The library makes threads of its own for the batches of a tokenizer
        // of the library, with a copy of the user dictionary for each: the
        // batches run on the first handle, and make no copy.
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        int threads = Math.Max(4, Environment.ProcessorCount);
        TestSupport.OnThreads(threads, _ =>
        {
            for (int i = 0; i < 2; i++)
            {
                IReadOnlyList<IReadOnlyList<Token>> batch = tokenizer.TokenizeBatch(Texts, new BatchOptions { MaxThreads = 2 });
                Assert.Equal(TokenCounts, batch.Select(b => b.Count));
            }
        });
        Assert.Equal(1, tokenizer.CopyCount);
    }

    [Fact]
    public void A_batch_after_Dispose_throws()
    {
        Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        tokenizer.Dispose();
        Assert.Throws<ObjectDisposedException>(() => tokenizer.TokenizeBatch(Texts));
        Assert.Throws<ObjectDisposedException>(() => tokenizer.TokenizeSurfaces("東京"));
        Assert.Throws<ObjectDisposedException>(() => tokenizer.TokenizeNBest("東京", 2));
    }
}

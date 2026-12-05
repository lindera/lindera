namespace Lindera.Tests;

/// <summary>A collection whose tests do not run in parallel with the others: they redirect the console.</summary>
[CollectionDefinition(nameof(RedirectsTheConsole), DisableParallelization = true)]
public sealed class RedirectsTheConsole;

/// <summary>
/// The code the pages of the documentation show, run with its output
/// checked. <see cref="DocsTests"/> checks that each block of C# of the pages
/// is lines of this file or of the example of the Quick Start.
/// </summary>
[Collection(nameof(RedirectsTheConsole))]
public class DocsExamplesTests
{
    /// <summary>What the code wrote to the console.</summary>
    private static string Printed(Action code)
    {
        TextWriter original = Console.Out;
        using var output = new StringWriter { NewLine = "\n" };
        Console.SetOut(output);
        try
        {
            code();
        }
        finally
        {
            Console.SetOut(original);
        }
        return output.ToString();
    }

    [Fact]
    public void The_properties_of_a_token()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        IReadOnlyList<Token> tokens = tokenizer.Tokenize("東京都");
        string printed = Printed(() =>
        {
            Token token = tokens[0];
            Console.WriteLine($"Surface: {token.Surface}");
            Console.WriteLine($"Range: {token.Start} {token.End}");
            Console.WriteLine($"Byte range: {token.ByteStart} {token.ByteEnd}");
            Console.WriteLine($"Position: {token.Position}");
            Console.WriteLine($"Unknown: {token.IsUnknown}");
            Console.WriteLine($"Details: {token.Details.Count}");
            Console.WriteLine($"Part of speech: {token.Details[0]}");
        });
        Assert.Equal(
            """
            Surface: 東京
            Range: 0 2
            Byte range: 0 6
            Position: 0
            Unknown: False
            Details: 9
            Part of speech: 名詞

            """.ReplaceLineEndings("\n"),
            printed);
    }

    [Fact]
    public void The_offsets_index_the_string()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        string printed = Printed(() =>
        {
            string text = "😀東京";
            foreach (Token token in tokenizer.Tokenize(text))
            {
                Console.WriteLine($"{text[token.Start..token.End]} {token.Start}..{token.End} bytes {token.ByteStart}..{token.ByteEnd}");
            }
        });
        Assert.Equal("😀 0..2 bytes 0..4\n東京 2..4 bytes 4..10\n", printed);
    }

    [Fact]
    public void A_tokenizer_with_filters()
    {
        IReadOnlyList<Token> tokens;
        {
            using TokenizerBuilder builder = new TokenizerBuilder()
                .SetDictionary("embedded://ipadic")
                .AppendCharacterFilter("unicode_normalize", """{"kind": "nfkc"}""")
                .AppendTokenFilter("lowercase");
            using Tokenizer tokenizer = builder.Build();
            tokens = tokenizer.Tokenize("ＬＩＮＤＥＲＡ");
        }
        Token token = Assert.Single(tokens);
        Assert.Equal("lindera", token.Surface);
    }

    [Fact]
    public void A_failure_of_the_library()
    {
        string printed = Printed(() =>
        {
            try
            {
                Dictionary.Load("/no/such/dictionary");
            }
            catch (LinderaException e) when (e.Kind == LinderaErrorKind.IO)
            {
                Console.WriteLine(e.Message);
            }
        });
        Assert.StartsWith("Failed to load dictionary from '/no/such/dictionary': ", printed, StringComparison.Ordinal);
    }

    [Fact]
    public void Threads_share_one_tokenizer()
    {
        string[] texts = ["東京都に住む", "関西国際空港限定トートバッグ"];
        int[] counts = new int[texts.Length];
        {
            using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary("embedded://ipadic");
            using Tokenizer tokenizer = builder.Build();
            Parallel.For(0, texts.Length, i =>
            {
                counts[i] = tokenizer.Tokenize(texts[i]).Count;
            });
        }
        Assert.Equal([4, 3], counts);
    }

    // ── Tokenizer API ───────────────────────────────────────────────────

    [Fact]
    public void A_tokenizer_from_a_dictionary_with_a_mode_and_a_user_dictionary()
    {
        string userDictionaryFile = TestSupport.RepositoryFile("resources", "user_dict", "ipadic_simple_userdic.csv");
        string printed = Printed(() =>
        {
            using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
            using UserDictionary userDictionary = UserDictionary.LoadFor(userDictionaryFile, dictionary);
            using Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions
            {
                Mode = Mode.Decompose,
                UserDictionary = userDictionary,
            });
            Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("東京スカイツリーは関西国際空港の東です").Select(t => t.Surface)));
        });
        Assert.Equal("東京スカイツリー / は / 関西 / 国際 / 空港 / の / 東 / です\n", printed);
    }

    [Fact]
    public void The_modes_and_their_penalty()
    {
        string printed = Printed(() =>
        {
            Mode mode = Mode.Parse("decompose");
            Console.WriteLine($"{mode} {mode.Penalty}");
            Penalty shortKatakana = Penalty.Default with { OtherPenaltyLengthThreshold = 4, OtherPenaltyLengthPenalty = 3000 };
            Mode custom = Mode.DecomposeWith(shortKatakana);
            Console.WriteLine(custom == Mode.Decompose);
        });
        Assert.Equal(
            "decompose Penalty { KanjiPenaltyLengthThreshold = 2, KanjiPenaltyLengthPenalty = 3000, OtherPenaltyLengthThreshold = 7, OtherPenaltyLengthPenalty = 1700 }\nFalse\n",
            printed);
    }

    [Fact]
    public void The_surfaces_the_N_best_tokenizations_and_a_batch()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        string printed = Printed(() =>
        {
            foreach (SurfaceToken surface in tokenizer.TokenizeSurfaces("関西国際空港限定トートバッグ"))
            {
                Console.WriteLine($"{surface.Surface} {surface.Start}..{surface.End}");
            }

            foreach (NBestResult result in tokenizer.TokenizeNBest("すもももももももものうち", 2))
            {
                Console.WriteLine($"{result.Cost} {string.Join(" / ", result.Tokens.Select(t => t.Surface))}");
            }

            string[] texts = ["東京都に住む", "関西国際空港"];
            IReadOnlyList<IReadOnlyList<Token>> batch = tokenizer.TokenizeBatch(texts, new BatchOptions { MaxThreads = 2 });
            for (int i = 0; i < texts.Length; i++)
            {
                Console.WriteLine($"{texts[i]}: {batch[i].Count} tokens");
            }
        });
        string[] lines = printed.Split('\n', StringSplitOptions.RemoveEmptyEntries);
        Assert.Equal(["関西国際空港 0..6", "限定 6..8", "トートバッグ 8..14"], lines[..3]);
        Assert.EndsWith(" すもも / も / もも / も / もも / の / うち", lines[3], StringComparison.Ordinal);
        Assert.Equal(["東京都に住む: 4 tokens", "関西国際空港: 1 tokens"], lines[5..]);
    }

    // ── Text Processing Pipeline ────────────────────────────────────────

    [Fact]
    public void A_token_filter_with_its_arguments()
    {
        string printed = Printed(() =>
        {
            using TokenizerBuilder builder = new TokenizerBuilder()
                .SetDictionary("embedded://ipadic")
                .AppendTokenFilter("japanese_stop_tags", """{"tags": ["助詞,係助詞", "助動詞"]}""");
            using Tokenizer tokenizer = builder.Build();
            Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("東京は晴れです").Select(t => t.Surface)));
        });
        Assert.Equal("東京 / 晴れ\n", printed);
    }

    [Fact]
    public void Arguments_built_with_System_Text_Json()
    {
        string printed = Printed(() =>
        {
            string args = System.Text.Json.JsonSerializer.Serialize(new Dictionary<string, string[]>
            {
                ["tags"] = ["助詞,係助詞", "助動詞"],
            });
            using TokenizerBuilder builder = new TokenizerBuilder()
                .SetDictionary("embedded://ipadic")
                .AppendTokenFilter("japanese_stop_tags", args);
            using Tokenizer tokenizer = builder.Build();
            Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("東京は晴れです").Select(t => t.Surface)));
        });
        Assert.Equal("東京 / 晴れ\n", printed);
    }
    [Fact]
    public void The_complete_pipeline()
    {
        string printed = Printed(() =>
        {
            using TokenizerBuilder builder = new TokenizerBuilder()
                .SetDictionary("embedded://ipadic")
                // Full-width letters become half-width (NFKC).
                .AppendCharacterFilter("unicode_normalize", """{"kind": "nfkc"}""")
                // Iteration marks become the characters they repeat.
                .AppendCharacterFilter("japanese_iteration_mark", """{"normalize_kanji": true, "normalize_kana": true}""")
                // An inflected word becomes its base form.
                .AppendTokenFilter("japanese_base_form")
                // Particles, auxiliary verbs and punctuation are removed.
                .AppendTokenFilter("japanese_stop_tags", """
                    {"tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"]}
                    """)
                // Letters become lower case.
                .AppendTokenFilter("lowercase");
            using Tokenizer tokenizer = builder.Build();

            foreach (Token token in tokenizer.Tokenize("Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。"))
            {
                Console.WriteLine($"{token.Surface}\t{string.Join(',', token.Details)}");
            }
            Console.WriteLine("EOS");
        });
        Assert.Equal(
            """
            lindera	名詞,固有名詞,組織,*,*,*,*,*,*
            形態素	名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ
            解析	名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ
            行う	動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ
            ライブラリ	名詞,一般,*,*,*,*,ライブラリ,ライブラリ,ライブラリ
            EOS

            """.ReplaceLineEndings("\n"),
            printed);
    }
}

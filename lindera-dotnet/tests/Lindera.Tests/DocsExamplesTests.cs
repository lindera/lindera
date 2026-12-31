// The code of a page is read on its own, so an array is written where it is
// used.
#pragma warning disable CA1861

namespace Lindera.Tests;

/// <summary>A collection whose tests do not run in parallel with the others: they redirect the console.</summary>
[CollectionDefinition(nameof(RedirectsTheConsole), DisableParallelization = true)]
public sealed class RedirectsTheConsole;

/// <summary>
/// The code the pages of the documentation show, run with its output
/// checked. <see cref="DocsTests"/> checks that each block of C# of the pages
/// is lines of this file or of an example.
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
    public void A_builder_from_a_configuration()
    {
        using TokenizerBuilder builder = TokenizerBuilder.FromConfig(new Dictionary<string, object?>
        {
            ["segmenter"] = new Dictionary<string, object?> { ["mode"] = "normal", ["dictionary"] = "embedded://ipadic" },
            ["token_filters"] = new[] { new Dictionary<string, object?> { ["kind"] = "lowercase" } },
        });
        using Tokenizer tokenizer = builder.Build();
        Assert.Equal(["lindera", "を", "使う"], tokenizer.Tokenize("Linderaを使う").Select(t => t.Surface));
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
    public void Filters_as_objects()
    {
        string printed = Printed(() =>
        {
            using var normalize = new CharacterFilter("unicode_normalize", """{"kind": "nfkc"}""");
            using var stopTags = new TokenFilter("japanese_stop_tags", """{"tags": ["助詞,連体化"]}""");

            using TokenizerBuilder builder = new TokenizerBuilder()
                .SetDictionary("embedded://ipadic")
                .AppendCharacterFilter(normalize)
                .AppendTokenFilter(stopTags);
            using Tokenizer tokenizer = builder.Build();
            Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("㍿の本").Select(t => t.Surface)));
        });
        Assert.Equal("株式会社 / 本\n", printed);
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
    public void Arguments_as_values()
    {
        string printed = Printed(() =>
        {
            using TokenizerBuilder builder = new TokenizerBuilder()
                .SetDictionary("embedded://ipadic")
                .AppendTokenFilter("japanese_stop_tags", new Dictionary<string, object?>
                {
                    ["tags"] = new[] { "助詞,係助詞", "助動詞" },
                });
            using Tokenizer tokenizer = builder.Build();
            Console.WriteLine(string.Join(" / ", tokenizer.Tokenize("東京は晴れです").Select(t => t.Surface)));
        });
        Assert.Equal("東京 / 晴れ\n", printed);
    }

    [Fact]
    public void Filters_on_their_own()
    {
        string printed = Printed(() =>
        {
            using Dictionary dictionary = Dictionary.Load("embedded://ipadic");

            using var normalize = new CharacterFilter("unicode_normalize", new Dictionary<string, object?> { ["kind"] = "nfkc" });
            using var baseForm = new TokenFilter("japanese_base_form");
            using var stopTags = new TokenFilter("japanese_stop_tags", new Dictionary<string, object?>
            {
                ["tags"] = new[] { "助詞,連体化", "助詞,格助詞,一般", "助動詞", "記号,句点" },
            });

            // The character filter runs on the text, a tokenizer without
            // filters splits it, and the token filters run on the tokens.
            string text = "㍿リンデラの本を読んだ。";
            FilteredText filtered = normalize.Apply(text);
            using Tokenizer tokenizer = Tokenizer.Create(dictionary);
            IReadOnlyList<Token> tokens = tokenizer.Tokenize(filtered.Text);
            tokens = baseForm.Apply(tokens, dictionary);
            tokens = stopTags.Apply(tokens, dictionary);

            // The offsets of the tokens are those of the filtered text.
            foreach (Token token in tokens)
            {
                int start = filtered.CorrectStartOffset(token.Start);
                int end = filtered.CorrectEndOffset(token.End);
                Console.WriteLine($"{token.Surface}\t{start}-{end}\t{text[start..end]}");
            }

            // The tokenizer corrects the offsets itself.
            using TokenizerBuilder builder = new TokenizerBuilder()
                .SetDictionary(dictionary)
                .AppendCharacterFilter(normalize)
                .AppendTokenFilter(baseForm)
                .AppendTokenFilter(stopTags);
            using Tokenizer analyzer = builder.Build();
            foreach (Token token in analyzer.Tokenize(text))
            {
                Console.WriteLine($"{token.Surface}\t{token.Start}-{token.End}");
            }
        });
        Assert.Equal(
            """
            株式会社	0-1	㍿
            リンデラ	1-5	リンデラ
            本	6-7	本
            読む	8-10	読ん
            株式会社	0-1
            リンデラ	1-5
            本	6-7
            読む	8-10

            """.ReplaceLineEndings("\n"),
            printed);
    }

    [Fact]
    public void An_offset_that_is_corrected()
    {
        using var normalize = new CharacterFilter("unicode_normalize", """{"kind": "nfkc"}""");
        string printed = Printed(() =>
        {
            FilteredText filtered = normalize.Apply("㍿の本");
            // The end of 株式会社, and that of ㍿.
            int end = "株式会社".Length;
            Console.WriteLine($"{filtered.Text} {end} {filtered.CorrectEndOffset(end)}");
        });
        Assert.Equal("株式会社の本 4 1\n", printed);
        // What the page says of the offset 2.
        FilteredText filtered = normalize.Apply("㍿の本");
        Assert.Equal((0, 1), (filtered.CorrectStartOffset(2), filtered.CorrectEndOffset(2)));
    }

    [Fact]
    public void Tokens_a_program_makes()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using var stopTags = new TokenFilter("japanese_stop_tags", """{"tags": ["助詞,係助詞"]}""");
        {
            Token[] tokens =
            [
                new("東京", 0, 2, 0) { Details = ["名詞", "固有名詞", "地域", "一般"] },
                new("は", 2, 3, 1) { Details = ["助詞", "係助詞", "*", "*"] },
            ];
            IReadOnlyList<Token> filtered = stopTags.Apply(tokens, dictionary);
            Assert.Equal("東京", Assert.Single(filtered).Surface);
        }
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

    // ── Dictionary Management ───────────────────────────────────────────

    [Fact]
    public void A_dictionary_built_from_its_source()
    {
        // The source of a small dictionary of the repository, with one entry.
        string source = TestSupport.RepositoryFile("resources", "connection_id_mapping");
        DirectoryInfo temp = Directory.CreateTempSubdirectory("lindera-dotnet-");
        string output = Path.Combine(temp.FullName, "dictionary");
        try
        {
            string printed = Printed(() =>
            {
                // The metadata says how the source files are read: their
                // encoding and the fields of their rows.
                using Metadata metadata = Metadata.Load(Path.Combine(source, "metadata.json"));
                using (Schema schema = metadata.GetDictionarySchema())
                {
                    Console.WriteLine($"{metadata.Name} {metadata.Encoding} {schema.FieldCount}");
                }

                DictionaryBuilder.Build(Path.Combine(source, "source"), output, metadata);

                // The directory that was written is a dictionary like any other.
                using Dictionary dictionary = Dictionary.Load(output);
                using Tokenizer tokenizer = Tokenizer.Create(dictionary);
                foreach (Token token in tokenizer.Tokenize("東京都"))
                {
                    Console.WriteLine($"{token.Surface}\t{string.Join(',', token.Details)}");
                }
                Console.WriteLine("EOS");
            });
            Assert.Equal(
                """
                connection_id_mapping UTF-8 13
                東京	名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
                都	名詞,一般,*,*,*,*,*,*,*
                EOS

                """.ReplaceLineEndings("\n"),
                printed);
        }
        finally
        {
            temp.Delete(recursive: true);
        }
    }

    [Fact]
    public void A_user_dictionary_built_for_a_dictionary()
    {
        string csv = TestSupport.RepositoryFile("resources", "user_dict", "ipadic_simple_userdic.csv");
        DirectoryInfo temp = Directory.CreateTempSubdirectory("lindera-dotnet-");
        string directory = temp.FullName;
        try
        {
            using Dictionary dictionary = Dictionary.Load("embedded://ipadic");

            // The file that is written ends with .bin: a user dictionary is
            // loaded by what its name ends with.
            string bin = Path.Combine(directory, "userdic.bin");
            DictionaryBuilder.BuildUserDictionaryFor(csv, bin, dictionary);
            using UserDictionary userDictionary = UserDictionary.LoadFor(bin, dictionary);

            using Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions { UserDictionary = userDictionary });
            Assert.Equal("東京スカイツリー", tokenizer.Tokenize("東京スカイツリーの最寄り駅")[0].Surface);
        }
        finally
        {
            temp.Delete(recursive: true);
        }
    }

    [Fact]
    public void A_user_dictionary_from_memory()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");

        byte[] csv = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n"u8.ToArray();
        using UserDictionary userDictionary = UserDictionary.LoadFromBytesFor(csv, dictionary);

        using Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions { UserDictionary = userDictionary });
        Token token = tokenizer.Tokenize("東京スカイツリーの最寄り駅")[0];
        Assert.Equal("東京スカイツリー", token.Surface);
        Assert.Equal("カスタム名詞", token.Details[0]);
    }

    [Fact]
    public void The_values_of_a_metadata()
    {
        string printed = Printed(() =>
        {
            using var metadata = new Metadata();
            Console.WriteLine($"{metadata.Name} {metadata.Encoding} {metadata.DefaultWordCost}");

            metadata.Name = "my-dictionary";
            metadata.DefaultWordCost = -5000;
            Console.WriteLine($"{metadata.Name} {metadata.DefaultWordCost}");

            // The schema of the user dictionaries: the fields of a simple entry.
            using Schema schema = metadata.GetUserDictionarySchema();
            Console.WriteLine(string.Join(' ', schema.Fields));
        });
        Assert.Equal("default UTF-8 -10000\nmy-dictionary -5000\nsurface reading pronunciation\n", printed);
    }

    [Fact]
    public void The_fields_of_a_schema()
    {
        string printed = Printed(() =>
        {
            using var schema = new Schema(["surface", "left_context_id", "right_context_id", "cost", "pos", "reading"]);
            // The fields after the first four are what a token gives as its
            // details.
            Console.WriteLine(string.Join(' ', schema.CustomFields));
            Console.WriteLine(schema.IndexOf("reading"));

            if (schema.Field("cost") is FieldDefinition field)
            {
                Console.WriteLine($"{field.Index} {field.Name} {field.Type} {LinderaNames.Of(field.Type)}");
            }

            // A row of a CSV is checked against the schema.
            try
            {
                schema.ValidateRecord(["東京", "1", "2"]);
            }
            catch (LinderaException e)
            {
                Console.WriteLine($"{e.Kind}: {e.Message}");
            }
        });
        Assert.Equal(
            "pos reading\n5\n3 cost Cost cost\nValidation: CSV row has 3 fields but schema requires 6 fields\n",
            printed);
    }

    // ── Training ────────────────────────────────────────────────────────

    [Fact]
    public void From_a_corpus_to_a_tokenizer()
    {
        TrainerTests.NeedsTraining();
        // The files of a small training of the repository.
        string training = TestSupport.RepositoryFile("resources", "training");
        DirectoryInfo temp = Directory.CreateTempSubdirectory("lindera-dotnet-");
        string output = temp.FullName;
        try
        {
            string printed = Printed(() =>
            {
                // The training writes its progress to the standard output and
                // to the standard error of the process.
                string model = Path.Combine(output, "model.dat");
                Trainer.Train(new TrainFiles
                {
                    Seed = Path.Combine(training, "seed.csv"),
                    Corpus = Path.Combine(training, "corpus.txt"),
                    CharDef = Path.Combine(training, "char.def"),
                    UnkDef = Path.Combine(training, "unk.def"),
                    FeatureDef = Path.Combine(training, "feature.def"),
                    RewriteDef = Path.Combine(training, "rewrite.def"),
                    Output = model,
                }, new TrainOptions { MaxThreads = 1 });

                // The source files of a dictionary, with the metadata.json,
                // which the export updates with the values of the model.
                string source = Path.Combine(output, "source");
                Trainer.ExportModel(model, source, new ExportOptions { MetadataFile = Path.Combine(training, "metadata.json") });

                string dictionary = Path.Combine(output, "dictionary");
                using (Metadata metadata = Metadata.Load(Path.Combine(source, "metadata.json")))
                {
                    DictionaryBuilder.Build(source, dictionary, metadata);
                }

                using TokenizerBuilder builder = new TokenizerBuilder().SetDictionary(dictionary);
                using Tokenizer tokenizer = builder.Build();
                foreach (Token token in tokenizer.Tokenize("これは外国人参政権です。"))
                {
                    Console.WriteLine($"{token.Surface}\t{string.Join(',', token.Details)}");
                }
                Console.WriteLine("EOS");
            });
            Assert.Equal(
                """
                これ	名詞,代名詞,一般,*,*,*,これ,コレ,コレ
                は	助詞,係助詞,*,*,*,*,は,ハ,ワ
                外国	名詞,一般,*,*,*,*,外国,ガイコク,ガイコク
                人	名詞,接尾,一般,*,*,*,人,ジン,ジン
                参政	名詞,サ変接続,*,*,*,*,参政,サンセイ,サンセイ
                権	名詞,接尾,一般,*,*,*,権,ケン,ケン
                です	助動詞,*,*,*,特殊・デス,基本形,です,デス,デス
                。	記号,句点,*,*,*,*,。,。,。
                EOS

                """.ReplaceLineEndings("\n"),
                printed);
        }
        finally
        {
            temp.Delete(recursive: true);
        }
    }

    [Fact]
    public void From_training_data_to_the_dependencies_of_a_text()
    {
        TrainerTests.NeedsTraining();
        // The training data of the tests of the bindings, with the features
        // of IPADIC.
        string training = TestSupport.RepositoryFile("resources", "dependency", "training", "train.lattice");
        DirectoryInfo temp = Directory.CreateTempSubdirectory("lindera-dotnet-");
        string output = temp.FullName;
        try
        {
            string printed = Printed(() =>
            {
                // The training of the chunker writes a model file with the
                // chunker alone, and the training of the parser adds the
                // parser to it. The trainings write their summaries to the
                // standard error of the process.
                string chunker = Path.Combine(output, "chunker.bin");
                Trainer.TrainChunker(training, chunker, new ChunkerTrainOptions { MaxThreads = 1 });
                string model = Path.Combine(output, "model.bin");
                Trainer.TrainParser(training, model, new ParserTrainOptions { Chunker = chunker });

                using TokenizerBuilder builder = new TokenizerBuilder()
                    .SetDictionary("embedded://ipadic")
                    .AppendTokenFilter("japanese_dependency", $$"""{"model": {{System.Text.Json.JsonSerializer.Serialize(model)}}}""");
                using Tokenizer tokenizer = builder.Build();
                // Each token: its surface, the number of its bunsetsu, the
                // number of the bunsetsu that one depends on (- for the
                // last), and its role.
                foreach (Token token in tokenizer.Tokenize("彼は本を読んだ。"))
                {
                    Dependency dependency = token.Dependency!.Value;
                    Console.WriteLine($"{token.Surface}\t{dependency.Bunsetsu}\t{(dependency.Head is int head ? $"{head}" : "-")}\t{LinderaNames.Of(dependency.Role)}");
                }
            });
            Assert.Equal(
                """
                彼	0	2	head
                は	0	2	function
                本	1	2	head
                を	1	2	function
                読ん	2	-	head
                だ	2	-	function
                。	2	-	other

                """.ReplaceLineEndings("\n"),
                printed);
        }
        finally
        {
            temp.Delete(recursive: true);
        }
    }
}

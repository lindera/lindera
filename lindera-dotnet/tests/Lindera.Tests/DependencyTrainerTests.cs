namespace Lindera.Tests;

/// <summary>
/// Training a dependency model: the chunker and the parser, on the training
/// data of the tests of the bindings (resources/dependency/training), as in
/// lindera-go/dependency_trainer_test.go.
/// </summary>
public sealed class DependencyTrainerTests : IDisposable
{
    private readonly DirectoryInfo directory = Directory.CreateTempSubdirectory("lindera-dotnet-");

    public void Dispose() => directory.Delete(recursive: true);

    /// <summary>A new path in the directory of the test.</summary>
    private string Temp(string name) => Path.Combine(directory.FullName, $"{Guid.NewGuid():N}-{name}");

    /// <summary>The training data of the tests of the bindings.</summary>
    private static string Training => TestSupport.RepositoryFile("resources", "dependency", "training", "train.lattice");

    /// <summary>The bytes of a chunker trained on one thread with the options.</summary>
    private byte[] Chunker(ChunkerTrainOptions? options = null)
    {
        string output = Temp("chunker.bin");
        Trainer.TrainChunker(Training, output, (options ?? new ChunkerTrainOptions()) with { MaxThreads = 1 });
        return File.ReadAllBytes(output);
    }

    /// <summary>The bytes of a parser trained with the options.</summary>
    private byte[] Parser(ParserTrainOptions? options = null)
    {
        string output = Temp("model.bin");
        Trainer.TrainParser(Training, output, options);
        return File.ReadAllBytes(output);
    }

    [Fact]
    public void A_chunker_and_a_parser_make_a_model_the_token_filter_reads()
    {
        TrainerTests.NeedsTraining();
        if (!LinderaLibrary.HasFeature("dependency"))
        {
            Assert.Skip("the library has no feature dependency");
        }
        string chunker = Temp("chunker.bin");
        string model = Temp("model.bin");
        Trainer.TrainChunker(Training, chunker, new ChunkerTrainOptions { MaxThreads = 1 });
        Trainer.TrainParser(Training, model, new ParserTrainOptions { Chunker = chunker });

        using TokenizerBuilder builder = TestSupport.IpadicBuilder()
            .AppendTokenFilter("japanese_dependency", $$"""{"model": {{System.Text.Json.JsonSerializer.Serialize(model)}}}""");
        using Tokenizer tokenizer = builder.Build();
        IReadOnlyList<Token> tokens = tokenizer.Tokenize("彼は本を読んだ。");
        Assert.NotEmpty(tokens);
        Assert.All(tokens, token => Assert.NotNull(token.Dependency));
    }

    [Fact]
    public void The_same_options_give_the_same_bytes_and_another_seed_others()
    {
        TrainerTests.NeedsTraining();
        byte[] first = Parser(new ParserTrainOptions { Seed = 1 });
        Assert.Equal(first, Parser(new ParserTrainOptions { Seed = 1 }));
        Assert.NotEqual(first, Parser(new ParserTrainOptions { Seed = 7 }));
    }

    /// <summary>
    /// Each setting reaches the training: alone (or with the settings it
    /// needs), it gives a model file other than the one without it.
    /// </summary>
    [Fact]
    public void Each_setting_reaches_the_training()
    {
        TrainerTests.NeedsTraining();
        string template = Temp("template.txt");
        File.WriteAllText(template, "U00:%x[-1,0]\nU01:%x[0,0]\nU02:%x[1,0]\nU10:%x[0,1]\nB\n");
        byte[] defaults = Chunker();
        (string Name, ChunkerTrainOptions Options)[] chunkers =
        [
            ("Dictionary", new() { Dictionary = "unidic" }),
            ("Template", new() { Template = template }),
            ("Columns", new() { Columns = "pos,surface,cform" }),
            ("Regularization", new() { Regularization = Regularization.L2 }),
            ("Lambda", new() { Lambda = 0.05 }),
            ("MaxIterations", new() { MaxIterations = 3 }),
            ("Eta", new() { Eta = 0.05 }),
            ("SentencesOnly", new() { SentencesOnly = true }),
        ];
        foreach ((string name, ChunkerTrainOptions options) in chunkers)
        {
            Assert.False(defaults.AsSpan().SequenceEqual(Chunker(options)), $"the chunker trained with {name} is the one of the defaults");
        }

        string chunker = Temp("chunker.bin");
        File.WriteAllBytes(chunker, defaults);
        var pa = new ParserTrainOptions { Algorithm = ParserAlgorithm.PassiveAggressive };
        var exact = pa with { Pairs = ParserPairs.Exact, Quantization = ParserQuantization.F32 };
        (string Name, ParserTrainOptions Base, ParserTrainOptions With)[] parsers =
        [
            ("Features", new(), new() { Features = "source,target,distance" }),
            ("Algorithm", new(), pa),
            ("Bits", new(), new() { Bits = 10 }),
            ("Seed", new(), new() { Seed = 7 }),
            ("Quantization", new(), new() { Quantization = ParserQuantization.I16 }),
            ("MinCount", new(), new() { MinCount = 2 }),
            ("Chunker", new(), new() { Chunker = chunker }),
            ("Cost", pa, pa with { Cost = 0.0002 }),
            ("Iterations", pa, pa with { Iterations = 1 }),
            ("Averaged", pa, pa with { Averaged = true }),
            ("Pairs", pa, pa with { Pairs = ParserPairs.Exact }),
            ("MinSupport", exact, exact with { MinSupport = 2 }),
            ("PairThreshold", exact, exact with { PairThreshold = 0.01 }),
        ];
        foreach ((string name, ParserTrainOptions without, ParserTrainOptions with) in parsers)
        {
            Assert.False(Parser(without).AsSpan().SequenceEqual(Parser(with)), $"the parser trained with {name} is the one without it");
        }
    }

    /// <summary>A setting out of its range throws, with the message that names it, and writes no model.</summary>
    [Fact]
    public void A_setting_out_of_its_range_throws()
    {
        TrainerTests.NeedsTraining();
        string output = Temp("model.bin");
        (ChunkerTrainOptions Options, string Message)[] chunkers =
        [
            (new() { Dictionary = "jumandic" }, "there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic, unidic-cwj, unidic-csj"),
            (new() { Columns = "surface,color" }, "unknown column `color`: expected surface, pos, ctype, cform or base"),
            (new() { Regularization = Regularization.ElasticNet }, "regularization must be 'l1' or 'l2', got 'elasticnet'"),
            (new() { Lambda = -0.5 }, "lambda must be a finite number >= 0, got -0.5"),
            (new() { MaxIterations = 0 }, "max_iterations must be an integer between 1 and 18446744073709551615, got 0"),
            (new() { Eta = -1 }, "eta must be a finite number >= 0, got -1"),
        ];
        foreach ((ChunkerTrainOptions options, string message) in chunkers)
        {
            var e = Assert.Throws<LinderaException>(() => Trainer.TrainChunker(Training, output, options));
            Assert.Equal(LinderaErrorKind.InvalidArgument, e.Kind);
            Assert.Equal(message, e.Message);
        }
        (ParserTrainOptions Options, string Message)[] parsers =
        [
            (new() { Dictionary = "jumandic" }, "there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic, unidic-cwj, unidic-csj"),
            (new() { Cost = 0 }, "cost must be a finite number > 0, got 0"),
            (new() { Iterations = 0 }, "iterations must be an integer between 1 and 4294967295, got 0"),
            (new() { Bits = 31 }, "bits must be an integer from 1 to 30, got 31"),
            (new() { PairThreshold = -0.5 }, "pair_threshold must be a finite number >= 0, got -0.5"),
        ];
        foreach ((ParserTrainOptions options, string message) in parsers)
        {
            var e = Assert.Throws<LinderaException>(() => Trainer.TrainParser(Training, output, options));
            Assert.Equal(LinderaErrorKind.InvalidArgument, e.Kind);
            Assert.Equal(message, e.Message);
        }
        // What .NET tells before the library is called.
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.TrainChunker(Training, output, new ChunkerTrainOptions { MaxIterations = -1 }));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.TrainChunker(Training, output, new ChunkerTrainOptions { MaxThreads = -1 }));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.TrainChunker(Training, output, new ChunkerTrainOptions { Regularization = (Regularization)7 }));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.TrainParser(Training, output, new ParserTrainOptions { MinSupport = -1 }));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.TrainParser(Training, output, new ParserTrainOptions { Algorithm = (ParserAlgorithm)7 }));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.TrainParser(Training, output, new ParserTrainOptions { Pairs = (ParserPairs)7 }));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.TrainParser(Training, output, new ParserTrainOptions { Quantization = (ParserQuantization)7 }));
        Assert.Throws<ArgumentNullException>(() => Trainer.TrainChunker(null!, output));
        Assert.Throws<ArgumentNullException>(() => Trainer.TrainParser(Training, null!));
        Assert.False(File.Exists(output));
    }

    /// <summary>A training that cannot start or end throws, with the kind of what failed.</summary>
    [Fact]
    public void A_training_that_fails_says_why()
    {
        TrainerTests.NeedsTraining();
        var e = Assert.Throws<LinderaException>(() => Trainer.TrainChunker(Training, ""));
        Assert.Equal(LinderaErrorKind.InvalidArgument, e.Kind);
        Assert.Equal("output is not set", e.Message);

        string missing = Temp("missing.lattice");
        e = Assert.Throws<LinderaException>(() => Trainer.TrainChunker(missing, Temp("chunker.bin")));
        Assert.Equal(LinderaErrorKind.IO, e.Kind);
        Assert.StartsWith($"cannot open {missing}: ", e.Message);

        string parserOnly = Temp("parser.bin");
        Trainer.TrainParser(Training, parserOnly);
        e = Assert.Throws<LinderaException>(() => Trainer.TrainParser(Training, Temp("model.bin"), new ParserTrainOptions { Chunker = parserOnly }));
        Assert.Equal(LinderaErrorKind.InvalidArgument, e.Kind);
        Assert.Equal($"{parserOnly}: the model has no chunker", e.Message);
    }
}

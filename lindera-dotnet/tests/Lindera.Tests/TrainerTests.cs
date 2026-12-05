namespace Lindera.Tests;

/// <summary>
/// Training a model, exporting the source files of a dictionary from it, and
/// building the dictionary. The files are those of resources/training, and
/// the text and the tokens of the dictionary that is trained are those of
/// the C tests (lindera-c/tests/c/test_training.c), as in
/// lindera-go/trainer_test.go.
/// </summary>
public sealed class TrainerTests : IDisposable
{
    private readonly DirectoryInfo directory = Directory.CreateTempSubdirectory("lindera-dotnet-");

    public void Dispose() => directory.Delete(recursive: true);

    private string Temp(params string[] parts) => Path.Combine([directory.FullName, .. parts]);

    /// <summary>A file of the small training of the repository.</summary>
    internal static string TrainingFile(string name) => TestSupport.RepositoryFile("resources", "training", name);

    /// <summary>Skips a test with a library that was built without the feature train.</summary>
    internal static void NeedsTraining()
    {
        if (!LinderaLibrary.HasFeature("train"))
        {
            Assert.Skip("the library has no feature train");
        }
    }

    /// <summary>The six files of the small training, and a model to write.</summary>
    internal static TrainFiles Files(string model) => new()
    {
        Seed = TrainingFile("seed.csv"),
        Corpus = TrainingFile("corpus.txt"),
        CharDef = TrainingFile("char.def"),
        UnkDef = TrainingFile("unk.def"),
        FeatureDef = TrainingFile("feature.def"),
        RewriteDef = TrainingFile("rewrite.def"),
        Output = model,
    };

    /// <summary>Trains the small training on one thread, into a directory that the training makes, and returns the model.</summary>
    private string Trained()
    {
        string model = Temp("models", "model.dat");
        Trainer.Train(Files(model), new TrainOptions { MaxThreads = 1 });
        return model;
    }

    [Fact]
    public void A_model_is_trained_exported_and_built()
    {
        NeedsTraining();
        string model = Trained();

        // The source files of a dictionary, with a metadata.json.
        string source = Temp("source");
        Trainer.ExportModel(model, source, new ExportOptions { MetadataFile = TrainingFile("metadata.json") });
        foreach (string name in new[] { "lex.csv", "matrix.def", "unk.def", "char.def", "feature.def", "rewrite.def", "left-id.def", "right-id.def", "metadata.json" })
        {
            Assert.True(File.Exists(Path.Combine(source, name)), $"the export did not write {name}");
        }
        // And without one.
        string without = Temp("source-without-metadata");
        Trainer.ExportModel(model, without);
        Assert.False(File.Exists(Path.Combine(without, "metadata.json")));
        Assert.True(File.Exists(Path.Combine(without, "lex.csv")));

        // The files build into a dictionary, which tokenizes the corpus.
        string output = Temp("dictionary");
        using (Metadata metadata = Metadata.Load(Path.Combine(source, "metadata.json")))
        {
            DictionaryBuilder.Build(source, output, metadata);
        }
        using Dictionary dictionary = Dictionary.Load(output);
        using Tokenizer tokenizer = Tokenizer.Create(dictionary);
        IReadOnlyList<Token> tokens = tokenizer.Tokenize("これは外国人参政権です。");
        Assert.Equal(["これ", "は", "外国", "人", "参政", "権", "です", "。"], tokens.Select(t => t.Surface));
        Assert.Equal("名詞", tokens[2].Details[0]);
    }

    [Fact]
    public void Each_option_reaches_the_library()
    {
        NeedsTraining();
        string model = Temp("model.dat");
        TrainFiles files = Files(model);
        // A value out of its range fails the training, with the range in the message.
        (TrainOptions Options, string Message)[] cases =
        [
            (new TrainOptions { Lambda = -0.5 }, "lambda must be a finite number >= 0, got -0.5"),
            (new TrainOptions { MaxIterations = 0 }, "max_iter must be an integer between 1 and 18446744073709551615, got 0"),
            (new TrainOptions { ElasticNetL1Ratio = 1.5 }, "elastic_net_l1_ratio must be a number between 0 and 1, got 1.5"),
            (new TrainOptions { Eta = -1 }, "eta must be a finite number >= 0, got -1"),
        ];
        foreach ((TrainOptions options, string message) in cases)
        {
            var e = Assert.Throws<LinderaException>(() => Trainer.Train(files, options));
            Assert.Equal(LinderaErrorKind.InvalidArgument, e.Kind);
            Assert.Equal(message, e.Message);
        }
        Assert.False(File.Exists(model), "a training that failed wrote the model");

        // What .NET refuses before the library sees it.
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.Train(files, new TrainOptions { MaxIterations = -1 }));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.Train(files, new TrainOptions { MaxThreads = -1 }));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.Train(files, new TrainOptions { Regularization = (Regularization)7 }));

        // Every value in its range trains.
        Trainer.Train(files, new TrainOptions
        {
            Lambda = 0.25,
            MaxIterations = 7,
            MaxThreads = 1,
            Regularization = Regularization.ElasticNet,
            ElasticNetL1Ratio = 1,
            Eta = 0,
        });
        Assert.True(new FileInfo(model).Length > 0);
    }

    public static TheoryData<Regularization> Regularizations => [Regularization.L1, Regularization.L2, Regularization.ElasticNet];

    [Theory]
    [MemberData(nameof(Regularizations))]
    public void Each_type_of_regularization_trains(Regularization regularization)
    {
        NeedsTraining();
        string model = Temp($"{regularization}.dat");
        Trainer.Train(Files(model), new TrainOptions { Regularization = regularization, MaxIterations = 1, MaxThreads = 1 });
        Assert.True(new FileInfo(model).Length > 0);
    }

    [Fact]
    public void Each_type_of_regularization_is_the_one_given()
    {
        NeedsTraining();
        // The model records the type it was trained with, so the three types
        // give three models; a type given to the library as another gives
        // the model of that other.
        var models = new Dictionary<Regularization, byte[]>();
        foreach (Regularization regularization in Regularizations)
        {
            string model = Temp($"{regularization}-compared.dat");
            Trainer.Train(Files(model), new TrainOptions { Regularization = regularization, MaxIterations = 3, MaxThreads = 1 });
            models[regularization] = File.ReadAllBytes(model);
        }
        Assert.False(models[Regularization.L1].AsSpan().SequenceEqual(models[Regularization.L2]), "L1 and L2 gave the same model");
        Assert.False(models[Regularization.L1].AsSpan().SequenceEqual(models[Regularization.ElasticNet]), "L1 and Elastic Net gave the same model");
        Assert.False(models[Regularization.L2].AsSpan().SequenceEqual(models[Regularization.ElasticNet]), "L2 and Elastic Net gave the same model");

        // A training gives the same model twice, so the difference is the type.
        string again = Temp("L2-again.dat");
        Trainer.Train(Files(again), new TrainOptions { Regularization = Regularization.L2, MaxIterations = 3, MaxThreads = 1 });
        Assert.True(models[Regularization.L2].AsSpan().SequenceEqual(File.ReadAllBytes(again)), "two trainings of L2 gave different models");
    }

    [Fact]
    public void A_training_without_its_files()
    {
        NeedsTraining();
        TrainFiles files = Files(Temp("model.dat"));
        // No file is given.
        var e = Assert.Throws<LinderaException>(() => Trainer.Train(new TrainFiles
        {
            Seed = null!,
            Corpus = null!,
            CharDef = null!,
            UnkDef = null!,
            FeatureDef = null!,
            RewriteDef = null!,
            Output = null!,
        }));
        Assert.Equal(LinderaErrorKind.InvalidArgument, e.Kind);
        Assert.Equal("seed is not set", e.Message);
        // Each file is needed.
        (string Name, TrainFiles Without)[] cases =
        [
            ("corpus", files with { Corpus = "" }),
            ("char_def", files with { CharDef = "" }),
            ("unk_def", files with { UnkDef = "" }),
            ("feature_def", files with { FeatureDef = "" }),
            ("rewrite_def", files with { RewriteDef = "" }),
            ("output", files with { Output = "" }),
        ];
        foreach ((string name, TrainFiles without) in cases)
        {
            e = Assert.Throws<LinderaException>(() => Trainer.Train(without));
            Assert.Equal(LinderaErrorKind.InvalidArgument, e.Kind);
            Assert.Equal($"{name} is not set", e.Message);
        }
        // A corpus that is not there.
        e = Assert.Throws<LinderaException>(() => Trainer.Train(files with { Corpus = "/no/such/corpus.txt" }));
        Assert.Equal(LinderaErrorKind.IO, e.Kind);
        Assert.Equal("corpus file does not exist: /no/such/corpus.txt", e.Message);

        Assert.Throws<ArgumentNullException>(() => Trainer.Train(null!));
    }

    [Fact]
    public void An_export_that_fails()
    {
        NeedsTraining();
        // A model that is not there, and a file that is no model.
        var e = Assert.Throws<LinderaException>(() => Trainer.ExportModel("/no/such/model.dat", Temp("not-exported")));
        Assert.Equal(LinderaErrorKind.IO, e.Kind);
        Assert.Equal("Model file does not exist: /no/such/model.dat", e.Message);
        e = Assert.Throws<LinderaException>(() => Trainer.ExportModel(TrainingFile("seed.csv"), Temp("not-exported")));
        Assert.Equal(LinderaErrorKind.Runtime, e.Kind);
        // A metadata that is not there.
        e = Assert.Throws<LinderaException>(() => Trainer.ExportModel(Trained(), Temp("no-metadata"), new ExportOptions { MetadataFile = "/no/such/metadata.json" }));
        Assert.Equal(LinderaErrorKind.IO, e.Kind);

        Assert.Throws<ArgumentNullException>(() => Trainer.ExportModel(null!, Temp("x")));
        Assert.Throws<ArgumentNullException>(() => Trainer.ExportModel(TrainingFile("seed.csv"), null!));
    }
}

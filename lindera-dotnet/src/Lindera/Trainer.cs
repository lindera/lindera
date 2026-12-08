using Lindera.Interop;

namespace Lindera;

/// <summary>
/// Trains a dictionary from an annotated corpus, as
/// <c>lindera dictionary train</c> and <c>lindera dictionary export</c> do:
/// <see cref="Train"/> writes a model, <see cref="ExportModel"/> writes the
/// source files of a dictionary from it, and
/// <see cref="DictionaryBuilder.Build"/> builds the dictionary. Trains the
/// chunker and the parser of a dependency model too, as
/// <c>lindera dependency train-chunker</c> and <c>train-parser</c> do:
/// <see cref="TrainChunker"/> and <see cref="TrainParser"/>.
/// </summary>
/// <remarks>
/// The library needs the feature <c>train</c>
/// (<see cref="LinderaLibrary.HasFeature"/>); without it, every method throws
/// <see cref="LinderaException"/> of the kind
/// <see cref="LinderaErrorKind.Runtime"/>. The library writes the progress to
/// the standard output and the standard error of the process.
/// </remarks>
public static partial class Trainer
{
    /// <summary>
    /// Trains a model (a CRF) from a seed lexicon and an annotated corpus, and
    /// writes it to <see cref="TrainFiles.Output"/>. The call returns when the
    /// training is over.
    /// </summary>
    /// <param name="files">The files the training reads and writes, every one of which is needed.</param>
    /// <param name="options">How the training regularizes and stops; null is the defaults of the library.</param>
    /// <exception cref="ArgumentNullException"><paramref name="files"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException">A negative maximum number of iterations or of threads, or a regularization that is no value of <see cref="Regularization"/>.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.InvalidArgument"/> when a file is
    /// not given (null or empty) or a setting is out of its range (the
    /// message has the range), <see cref="LinderaErrorKind.IO"/> when an
    /// input file does not exist or the model cannot be written, and
    /// <see cref="LinderaErrorKind.Runtime"/> when the files cannot be loaded
    /// or the training fails.
    /// </exception>
    public static void Train(TrainFiles files, TrainOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(files);
        options ??= new TrainOptions();
        // What .NET can tell comes first, before the library is called.
        if (options.MaxIterations is int iterations)
        {
            ArgumentOutOfRangeException.ThrowIfNegative(iterations, nameof(options));
        }
        ArgumentOutOfRangeException.ThrowIfNegative(options.MaxThreads, nameof(options));
        string? regularization = options.Regularization is { } r ? NameOf(r) : null;
        LinderaLibrary.EnsureCompatible();

        using TrainerConfigHandle config = Native.lindera_trainer_config_new();
        if (config.IsInvalid)
        {
            throw Penalty.NoObject("settings of a training");
        }
        SetPath(config, InputFile.Seed, files.Seed);
        SetPath(config, InputFile.Corpus, files.Corpus);
        SetPath(config, InputFile.CharDef, files.CharDef);
        SetPath(config, InputFile.UnkDef, files.UnkDef);
        SetPath(config, InputFile.FeatureDef, files.FeatureDef);
        SetPath(config, InputFile.RewriteDef, files.RewriteDef);
        SetPath(config, InputFile.Output, files.Output);

        uint status;
        nint error;
        if (options.Lambda is double lambda)
        {
            status = Native.lindera_trainer_config_set_lambda(config, lambda, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.MaxIterations is int maxIterations)
        {
            status = Native.lindera_trainer_config_set_max_iter(config, (ulong)maxIterations, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.MaxThreads != 0)
        {
            status = Native.lindera_trainer_config_set_max_threads(config, (nuint)options.MaxThreads, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (regularization is not null)
        {
            using var name = new Utf8Arg(regularization, nameof(options));
            unsafe
            {
                fixed (byte* p = name)
                {
                    status = Native.lindera_trainer_config_set_regularization(config, p, name.Length, out error);
                }
            }
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.ElasticNetL1Ratio is double ratio)
        {
            status = Native.lindera_trainer_config_set_elastic_net_l1_ratio(config, ratio, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.Eta is double eta)
        {
            status = Native.lindera_trainer_config_set_eta(config, eta, out error);
            LinderaException.ThrowIfFailed(status, error);
        }

        status = Native.lindera_trainer_train(config, out error);
        LinderaException.ThrowIfFailed(status, error);
    }

    /// <summary>
    /// Writes the source files of a dictionary from a model that
    /// <see cref="Train"/> wrote, into a directory: <c>lex.csv</c>,
    /// <c>matrix.def</c>, <c>unk.def</c>, <c>char.def</c>,
    /// <c>feature.def</c>, <c>rewrite.def</c>, <c>left-id.def</c> and
    /// <c>right-id.def</c>, and the <c>metadata.json</c> of
    /// <see cref="ExportOptions.MetadataFile"/>.
    /// <see cref="DictionaryBuilder.Build"/> builds a dictionary from them.
    /// The library lists the files it wrote on the standard output.
    /// </summary>
    /// <param name="model">The model file.</param>
    /// <param name="outputDir">The directory to write the files to.</param>
    /// <param name="options">The <c>metadata.json</c> to write with them; null for none.</param>
    /// <exception cref="ArgumentNullException"><paramref name="model"/> or <paramref name="outputDir"/> is null.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.IO"/> when the model or the
    /// metadata does not exist, and <see cref="LinderaErrorKind.Runtime"/>
    /// when the file is no model or the files cannot be written.
    /// </exception>
    public static void ExportModel(string model, string outputDir, ExportOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(model);
        ArgumentNullException.ThrowIfNull(outputDir);
        LinderaLibrary.EnsureCompatible();
        using var modelArg = new Utf8Arg(model, nameof(model));
        using var outputArg = new Utf8Arg(outputDir, nameof(outputDir));
        using var metadataArg = new Utf8Arg(options?.MetadataFile, nameof(options));
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* m = modelArg)
            fixed (byte* o = outputArg)
            fixed (byte* d = metadataArg)
            {
                status = Native.lindera_trainer_export(m, modelArg.Length, o, outputArg.Length, d, metadataArg.Length, out error);
            }
        }
        LinderaException.ThrowIfFailed(status, error);
    }

    /// <summary>The name the library takes for a type of regularization.</summary>
    private static string NameOf(Regularization regularization) => regularization switch
    {
        Lindera.Regularization.L1 => "l1",
        Lindera.Regularization.L2 => "l2",
        Lindera.Regularization.ElasticNet => "elasticnet",
        _ => throw new ArgumentOutOfRangeException(nameof(regularization), regularization, "No type of regularization has this value."),
    };

    private enum InputFile
    {
        Seed,
        Corpus,
        CharDef,
        UnkDef,
        FeatureDef,
        RewriteDef,
        Output,
    }

    /// <summary>Sets a file of the settings; null is no file, which the library refuses when it trains.</summary>
    private static void SetPath(TrainerConfigHandle config, InputFile file, string? path)
    {
        using var arg = new Utf8Arg(path, "files");
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = file switch
                {
                    InputFile.Seed => Native.lindera_trainer_config_set_seed(config, p, arg.Length, out error),
                    InputFile.Corpus => Native.lindera_trainer_config_set_corpus(config, p, arg.Length, out error),
                    InputFile.CharDef => Native.lindera_trainer_config_set_char_def(config, p, arg.Length, out error),
                    InputFile.UnkDef => Native.lindera_trainer_config_set_unk_def(config, p, arg.Length, out error),
                    InputFile.FeatureDef => Native.lindera_trainer_config_set_feature_def(config, p, arg.Length, out error),
                    InputFile.RewriteDef => Native.lindera_trainer_config_set_rewrite_def(config, p, arg.Length, out error),
                    _ => Native.lindera_trainer_config_set_output(config, p, arg.Length, out error),
                };
            }
        }
        LinderaException.ThrowIfFailed(status, error);
    }
}

/// <summary>The files a training reads and writes (<see cref="Trainer.Train"/>). Every one is needed.</summary>
public sealed record TrainFiles
{
    /// <summary>The seed lexicon: the words the dictionary starts from, as CSV.</summary>
    public required string Seed { get; init; }

    /// <summary>The training corpus: text annotated with its words and their features.</summary>
    public required string Corpus { get; init; }

    /// <summary>The character definition (<c>char.def</c>).</summary>
    public required string CharDef { get; init; }

    /// <summary>The unknown word definition (<c>unk.def</c>).</summary>
    public required string UnkDef { get; init; }

    /// <summary>The feature definition (<c>feature.def</c>): the templates of the features the model learns.</summary>
    public required string FeatureDef { get; init; }

    /// <summary>The rewrite rules (<c>rewrite.def</c>).</summary>
    public required string RewriteDef { get; init; }

    /// <summary>The model file the training writes. Its directory is made if it is not there.</summary>
    public required string Output { get; init; }
}

/// <summary>How a training regularizes and stops (<see cref="Trainer.Train"/>); a property that is not set leaves the default of the library.</summary>
public sealed record TrainOptions
{
    /// <summary>
    /// The regularization coefficient: a finite number, 0 or more; 1.0 by
    /// default. 0 disables regularization for every type. With L2, MeCab's
    /// <c>-c C</c> is <c>1 / C</c>, so 1.0 is MeCab's <c>-c 1.0</c>.
    /// </summary>
    public double? Lambda { get; init; }

    /// <summary>The maximum number of iterations: 1 or more; 100 by default. Training stops earlier once the objective converges (<see cref="Eta"/>).</summary>
    public int? MaxIterations { get; init; }

    /// <summary>The number of threads; 0, the default, is as many as the machine has CPUs.</summary>
    public int MaxThreads { get; init; }

    /// <summary>The type of regularization; <see cref="Lindera.Regularization.L2"/> by default.</summary>
    public Regularization? Regularization { get; init; }

    /// <summary>
    /// The L1 ratio of Elastic Net regularization: a number between 0 and 1;
    /// 0.5 by default. 0 uses only L2, 1 only L1. It is used only with
    /// <see cref="Lindera.Regularization.ElasticNet"/>.
    /// </summary>
    public double? ElasticNetL1Ratio { get; init; }

    /// <summary>
    /// The tolerance of the convergence test: a finite number, 0 or more;
    /// 5e-5 by default. Training stops before the maximum number of
    /// iterations once the relative change of the objective stays below it
    /// for 3 iterations in a row. 0 disables the test.
    /// </summary>
    public double? Eta { get; init; }
}

/// <summary>A type of regularization of a training.</summary>
public enum Regularization
{
    /// <summary>L1 regularization, which makes the weights of many features 0.</summary>
    L1,

    /// <summary>L2 regularization, the default.</summary>
    L2,

    /// <summary>Elastic Net: L1 and L2 mixed by <see cref="TrainOptions.ElasticNetL1Ratio"/>.</summary>
    ElasticNet,
}

/// <summary>What <see cref="Trainer.ExportModel"/> writes with the source files.</summary>
public sealed record ExportOptions
{
    /// <summary>
    /// The path of a <c>metadata.json</c>, which the export updates with the
    /// values of the model (the default word cost, and a section
    /// <c>model_info</c> that records what the model was trained with) and
    /// writes with the other files, so that the directory builds into a
    /// dictionary as it is; none by default.
    /// </summary>
    public string? MetadataFile { get; init; }
}

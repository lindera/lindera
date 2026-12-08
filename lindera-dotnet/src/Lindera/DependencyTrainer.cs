using Lindera.Interop;

namespace Lindera;

public static partial class Trainer
{
    /// <summary>
    /// Trains the chunker of a dependency model on training data in the
    /// lattice format, and writes a model file with the chunker alone, as
    /// <c>lindera dependency train-chunker</c> does: the same training data
    /// and options give the same model file. <see cref="TrainParser"/> then
    /// adds a parser to it. The call returns when the training is over.
    /// </summary>
    /// <remarks>
    /// The library writes a line for each iteration of the optimizer and the
    /// summary of the command to the standard error of the process.
    /// </remarks>
    /// <param name="input">The training data, with the bunsetsu of every sentence.</param>
    /// <param name="output">The model file to write.</param>
    /// <param name="options">The settings of the training; null is the defaults of the command.</param>
    /// <exception cref="ArgumentNullException"><paramref name="input"/> or <paramref name="output"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException">A negative maximum number of iterations or of threads, or a regularization that is no value of <see cref="Regularization"/>.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.InvalidArgument"/> when a path is
    /// empty, a setting is out of its range (the message names it) or the
    /// template cannot be parsed, <see cref="LinderaErrorKind.IO"/> when a
    /// file cannot be opened, read or written, and
    /// <see cref="LinderaErrorKind.Runtime"/> when the training data cannot be
    /// trained on, and with a library that was built without the feature
    /// <c>train</c>.
    /// </exception>
    public static void TrainChunker(string input, string output, ChunkerTrainOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(input);
        ArgumentNullException.ThrowIfNull(output);
        options ??= new ChunkerTrainOptions();
        // What .NET can tell comes first, before the library is called.
        if (options.MaxIterations is int iterations)
        {
            ArgumentOutOfRangeException.ThrowIfNegative(iterations, nameof(options));
        }
        ArgumentOutOfRangeException.ThrowIfNegative(options.MaxThreads, nameof(options));
        string? regularization = options.Regularization is { } r ? NameOf(r) : null;
        LinderaLibrary.EnsureCompatible();

        using ChunkerTrainerConfigHandle config = Native.lindera_chunker_trainer_config_new();
        if (config.IsInvalid)
        {
            throw Penalty.NoObject("settings of the training of a chunker");
        }
        SetText(config, ChunkerText.Input, input, nameof(input));
        SetText(config, ChunkerText.Output, output, nameof(output));
        SetText(config, ChunkerText.Template, options.Template, nameof(options));
        SetText(config, ChunkerText.Dictionary, options.Dictionary, nameof(options));
        SetText(config, ChunkerText.Columns, options.Columns, nameof(options));
        SetText(config, ChunkerText.Regularization, regularization, nameof(options));

        uint status;
        nint error;
        if (options.Lambda is double lambda)
        {
            status = Native.lindera_chunker_trainer_config_set_lambda(config, lambda, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.MaxIterations is int maxIterations)
        {
            status = Native.lindera_chunker_trainer_config_set_max_iterations(config, (ulong)maxIterations, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.Eta is double eta)
        {
            status = Native.lindera_chunker_trainer_config_set_eta(config, eta, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.MaxThreads != 0)
        {
            status = Native.lindera_chunker_trainer_config_set_threads(config, (nuint)options.MaxThreads, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.SentencesOnly)
        {
            status = Native.lindera_chunker_trainer_config_set_sentences_only(config, 1, out error);
            LinderaException.ThrowIfFailed(status, error);
        }

        status = Native.lindera_chunker_trainer_train(config, out error);
        LinderaException.ThrowIfFailed(status, error);
    }

    /// <summary>
    /// Trains the parser of a dependency model on training data in the
    /// lattice format, and writes it to a model file, as
    /// <c>lindera dependency train-parser</c> does: the same training data
    /// and options give the same model file. With
    /// <see cref="ParserTrainOptions.Chunker"/>, the model file starts from
    /// the one of a chunker, as the token filter <c>japanese_dependency</c>
    /// needs; without it, it has the parser alone. The call returns when the
    /// training is over.
    /// </summary>
    /// <remarks>
    /// The library writes the summary of the command to the standard error
    /// of the process.
    /// </remarks>
    /// <param name="input">The training data, with the head of every bunsetsu.</param>
    /// <param name="output">The model file to write.</param>
    /// <param name="options">The settings of the training; null is the defaults of the command.</param>
    /// <exception cref="ArgumentNullException"><paramref name="input"/> or <paramref name="output"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException">A negative count, or an algorithm, a table of pairs or a quantization that is no value of its enumeration.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.InvalidArgument"/> when a path is
    /// empty, a setting is out of its range (the message names it), or the
    /// model file of the chunker is for another dictionary or has no chunker,
    /// <see cref="LinderaErrorKind.IO"/> when a file cannot be opened, read or
    /// written, and <see cref="LinderaErrorKind.Runtime"/> when the training
    /// data cannot be trained on, and with a library that was built without
    /// the feature <c>train</c>.
    /// </exception>
    public static void TrainParser(string input, string output, ParserTrainOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(input);
        ArgumentNullException.ThrowIfNull(output);
        options ??= new ParserTrainOptions();
        // What .NET can tell comes first, before the library is called.
        foreach (int? count in new[] { options.Iterations, options.MinSupport, options.Bits, options.MinCount })
        {
            if (count is int n)
            {
                ArgumentOutOfRangeException.ThrowIfNegative(n, nameof(options));
            }
        }
        string? algorithm = options.Algorithm is { } a ? NameOf(a) : null;
        string? pairs = options.Pairs is { } p ? NameOf(p) : null;
        string? quantization = options.Quantization is { } q ? NameOf(q) : null;
        LinderaLibrary.EnsureCompatible();

        using ParserTrainerConfigHandle config = Native.lindera_parser_trainer_config_new();
        if (config.IsInvalid)
        {
            throw Penalty.NoObject("settings of the training of a parser");
        }
        SetText(config, ParserText.Input, input, nameof(input));
        SetText(config, ParserText.Output, output, nameof(output));
        SetText(config, ParserText.Chunker, options.Chunker, nameof(options));
        SetText(config, ParserText.Dictionary, options.Dictionary, nameof(options));
        SetText(config, ParserText.Features, options.Features, nameof(options));
        SetText(config, ParserText.Algorithm, algorithm, nameof(options));
        SetText(config, ParserText.Pairs, pairs, nameof(options));
        SetText(config, ParserText.Quantization, quantization, nameof(options));

        uint status;
        nint error;
        if (options.Cost is double cost)
        {
            status = Native.lindera_parser_trainer_config_set_cost(config, cost, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.Iterations is int iterations)
        {
            status = Native.lindera_parser_trainer_config_set_iterations(config, (uint)iterations, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.Averaged)
        {
            status = Native.lindera_parser_trainer_config_set_averaged(config, 1, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.MinSupport is int minSupport)
        {
            status = Native.lindera_parser_trainer_config_set_min_support(config, (uint)minSupport, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.Bits is int bits)
        {
            status = Native.lindera_parser_trainer_config_set_bits(config, (uint)bits, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.MinCount is int minCount)
        {
            status = Native.lindera_parser_trainer_config_set_min_count(config, (uint)minCount, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.PairThreshold is double pairThreshold)
        {
            status = Native.lindera_parser_trainer_config_set_pair_threshold(config, pairThreshold, out error);
            LinderaException.ThrowIfFailed(status, error);
        }
        if (options.Seed is ulong seed)
        {
            status = Native.lindera_parser_trainer_config_set_seed(config, seed, out error);
            LinderaException.ThrowIfFailed(status, error);
        }

        status = Native.lindera_parser_trainer_train(config, out error);
        LinderaException.ThrowIfFailed(status, error);
    }

    /// <summary>The name the library takes for an algorithm of the training of a parser.</summary>
    private static string NameOf(ParserAlgorithm algorithm) => algorithm switch
    {
        ParserAlgorithm.DualCoordinateDescent => "dcd",
        ParserAlgorithm.PassiveAggressive => "pa",
        _ => throw new ArgumentOutOfRangeException(nameof(algorithm), algorithm, "No algorithm has this value."),
    };

    /// <summary>The name the library takes for a table of the pairs of features.</summary>
    private static string NameOf(ParserPairs pairs) => pairs switch
    {
        ParserPairs.Hashed => "hashed",
        ParserPairs.Exact => "exact",
        _ => throw new ArgumentOutOfRangeException(nameof(pairs), pairs, "No table of pairs has this value."),
    };

    /// <summary>The name the library takes for a quantization of the weights of a parser.</summary>
    private static string NameOf(ParserQuantization quantization) => quantization switch
    {
        ParserQuantization.I8 => "i8",
        ParserQuantization.I16 => "i16",
        ParserQuantization.F32 => "f32",
        _ => throw new ArgumentOutOfRangeException(nameof(quantization), quantization, "No quantization has this value."),
    };

    private enum ChunkerText
    {
        Input,
        Output,
        Template,
        Dictionary,
        Columns,
        Regularization,
    }

    private enum ParserText
    {
        Input,
        Output,
        Chunker,
        Dictionary,
        Features,
        Algorithm,
        Pairs,
        Quantization,
    }

    /// <summary>Sets a text of the settings of a chunker; null leaves the default.</summary>
    private static void SetText(ChunkerTrainerConfigHandle config, ChunkerText setting, string? value, string parameterName)
    {
        if (value is null && setting is not (ChunkerText.Input or ChunkerText.Output))
        {
            return;
        }
        using var arg = new Utf8Arg(value, parameterName);
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = setting switch
                {
                    ChunkerText.Input => Native.lindera_chunker_trainer_config_set_input(config, p, arg.Length, out error),
                    ChunkerText.Output => Native.lindera_chunker_trainer_config_set_output(config, p, arg.Length, out error),
                    ChunkerText.Template => Native.lindera_chunker_trainer_config_set_template(config, p, arg.Length, out error),
                    ChunkerText.Dictionary => Native.lindera_chunker_trainer_config_set_dictionary(config, p, arg.Length, out error),
                    ChunkerText.Columns => Native.lindera_chunker_trainer_config_set_columns(config, p, arg.Length, out error),
                    _ => Native.lindera_chunker_trainer_config_set_regularization(config, p, arg.Length, out error),
                };
            }
        }
        LinderaException.ThrowIfFailed(status, error);
    }

    /// <summary>Sets a text of the settings of a parser; null leaves the default.</summary>
    private static void SetText(ParserTrainerConfigHandle config, ParserText setting, string? value, string parameterName)
    {
        if (value is null && setting is not (ParserText.Input or ParserText.Output))
        {
            return;
        }
        using var arg = new Utf8Arg(value, parameterName);
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = setting switch
                {
                    ParserText.Input => Native.lindera_parser_trainer_config_set_input(config, p, arg.Length, out error),
                    ParserText.Output => Native.lindera_parser_trainer_config_set_output(config, p, arg.Length, out error),
                    ParserText.Chunker => Native.lindera_parser_trainer_config_set_chunker(config, p, arg.Length, out error),
                    ParserText.Dictionary => Native.lindera_parser_trainer_config_set_dictionary(config, p, arg.Length, out error),
                    ParserText.Features => Native.lindera_parser_trainer_config_set_features(config, p, arg.Length, out error),
                    ParserText.Algorithm => Native.lindera_parser_trainer_config_set_algorithm(config, p, arg.Length, out error),
                    ParserText.Pairs => Native.lindera_parser_trainer_config_set_pairs(config, p, arg.Length, out error),
                    _ => Native.lindera_parser_trainer_config_set_quantization(config, p, arg.Length, out error),
                };
            }
        }
        LinderaException.ThrowIfFailed(status, error);
    }
}

/// <summary>
/// The settings of the training of a chunker
/// (<see cref="Trainer.TrainChunker"/>): the options of
/// <c>lindera dependency train-chunker</c>. A property that is not set leaves
/// the default of the command.
/// </summary>
public sealed record ChunkerTrainOptions
{
    /// <summary>
    /// The dictionary the model is for, whose schema and defaults the
    /// training takes: <c>ipadic</c> (the default), <c>unidic</c>,
    /// <c>unidic-cwj</c> or <c>unidic-csj</c>, in lower case.
    /// </summary>
    public string? Dictionary { get; init; }

    /// <summary>A file with the template of the features, in the format of CRF++; the one of the dictionary by default.</summary>
    public string? Template { get; init; }

    /// <summary>
    /// The columns the template reads, as <c>surface,pos,cform</c>:
    /// <c>surface</c>, <c>pos</c>, <c>ctype</c>, <c>cform</c> and
    /// <c>base</c>; those of the dictionary by default.
    /// </summary>
    public string? Columns { get; init; }

    /// <summary>
    /// The type of regularization: <see cref="Lindera.Regularization.L1"/>
    /// (the default) or <see cref="Lindera.Regularization.L2"/>; the training
    /// of a chunker takes no <see cref="Lindera.Regularization.ElasticNet"/>.
    /// </summary>
    public Regularization? Regularization { get; init; }

    /// <summary>
    /// The regularization coefficient: a finite number, 0 or more; the one of
    /// the dictionary by default (0.5 for IPADIC, 0.25 for the three UniDic
    /// dictionaries).
    /// </summary>
    public double? Lambda { get; init; }

    /// <summary>The largest number of iterations: 1 or more; 1000 by default.</summary>
    public int? MaxIterations { get; init; }

    /// <summary>
    /// The tolerance of the convergence test: a finite number, 0 or more;
    /// 5e-5 by default. 0 turns the test off.
    /// </summary>
    public double? Eta { get; init; }

    /// <summary>The number of threads; 0, the default, is as many as the machine has CPUs. The model does not depend on it.</summary>
    public int MaxThreads { get; init; }

    /// <summary>Whether the training reads the sentences alone, without the texts that do not end as a sentence, which it makes from them by default.</summary>
    public bool SentencesOnly { get; init; }
}

/// <summary>
/// The settings of the training of a parser
/// (<see cref="Trainer.TrainParser"/>): the options of
/// <c>lindera dependency train-parser</c>. A property that is not set leaves
/// the default of the command.
/// </summary>
public sealed record ParserTrainOptions
{
    /// <summary>
    /// The model file of a chunker for the same dictionary, which the model
    /// file the training writes starts from; none by default, for a model
    /// file with the parser alone.
    /// </summary>
    public string? Chunker { get; init; }

    /// <summary>The dictionary the model is for, as <see cref="ChunkerTrainOptions.Dictionary"/>.</summary>
    public string? Dictionary { get; init; }

    /// <summary>
    /// The groups of features, separated by commas: <c>distance</c>,
    /// <c>source</c>, <c>target</c>, <c>left</c>, <c>right</c>,
    /// <c>children</c>, <c>gap</c>, <c>after</c> and <c>agree</c>; every group
    /// but <c>agree</c> by default.
    /// </summary>
    public string? Features { get; init; }

    /// <summary>The algorithm; <see cref="ParserAlgorithm.DualCoordinateDescent"/> by default.</summary>
    public ParserAlgorithm? Algorithm { get; init; }

    /// <summary>
    /// The most one training decision adds to the weights: a finite number
    /// above 0; the one of the algorithm by default (0.0015 for
    /// <see cref="ParserAlgorithm.DualCoordinateDescent"/>, 0.001 for
    /// <see cref="ParserAlgorithm.PassiveAggressive"/>).
    /// </summary>
    public double? Cost { get; init; }

    /// <summary>For <see cref="ParserAlgorithm.PassiveAggressive"/>: the passes over the training decisions, 1 or more; 10 by default.</summary>
    public int? Iterations { get; init; }

    /// <summary>For <see cref="ParserAlgorithm.PassiveAggressive"/>: whether the weights are averaged after every decision.</summary>
    public bool Averaged { get; init; }

    /// <summary>The table of the weights of the pairs of features; <see cref="ParserPairs.Hashed"/> by default.</summary>
    public ParserPairs? Pairs { get; init; }

    /// <summary>For <see cref="ParserPairs.Exact"/>: the training decisions a pair has to be in to get a weight; 1 by default.</summary>
    public int? MinSupport { get; init; }

    /// <summary>For <see cref="ParserPairs.Hashed"/>: the bits of the table, which has 2^bits weights, 1 to 30; 22 by default.</summary>
    public int? Bits { get; init; }

    /// <summary>The training decisions a feature has to be in to be used; 1 by default.</summary>
    public int? MinCount { get; init; }

    /// <summary>For <see cref="ParserPairs.Exact"/>: a pair whose weight is closer to 0 is left out; a finite number, 0 or more; 0 by default.</summary>
    public double? PairThreshold { get; init; }

    /// <summary>How the weights are written in the model file; <see cref="ParserQuantization.I8"/> by default.</summary>
    public ParserQuantization? Quantization { get; init; }

    /// <summary>For <see cref="ParserAlgorithm.DualCoordinateDescent"/>: the seed of the order of the training decisions; 1 by default.</summary>
    public ulong? Seed { get; init; }
}

/// <summary>The algorithm of the training of a parser.</summary>
public enum ParserAlgorithm
{
    /// <summary>Dual coordinate descent on a support vector machine, as CaboCha trains: the default.</summary>
    DualCoordinateDescent,

    /// <summary>Passive-aggressive training, as J.DepP trains.</summary>
    PassiveAggressive,
}

/// <summary>The table of the weights of the pairs of features of a parser.</summary>
public enum ParserPairs
{
    /// <summary>A table of a fixed size the pairs share (<see cref="ParserTrainOptions.Bits"/>): the default.</summary>
    Hashed,

    /// <summary>A weight for every pair (<see cref="ParserTrainOptions.MinSupport"/>, <see cref="ParserTrainOptions.PairThreshold"/>).</summary>
    Exact,
}

/// <summary>How the weights of a parser are written in its model file.</summary>
public enum ParserQuantization
{
    /// <summary>Each weight in 1 byte, as a whole number times a scale: the default.</summary>
    I8,

    /// <summary>Each weight in 2 bytes, as a whole number times a scale.</summary>
    I16,

    /// <summary>Each weight as it is, in 4 bytes.</summary>
    F32,
}

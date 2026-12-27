using Lindera.Interop;

namespace Lindera;

// What a method can be told and does not need is in an options type, whose
// properties are init-only and default to what the library does: adding a
// property later keeps the programs built against an earlier version
// working, which adding a parameter with a default value does not.

/// <summary>The settings of <see cref="Tokenizer.Create"/>.</summary>
public sealed record TokenizerOptions
{
    /// <summary>The mode; the normal mode by default.</summary>
    public Mode Mode { get; init; }

    /// <summary>A user dictionary, of which the tokenizer keeps a copy; none by default.</summary>
    public UserDictionary? UserDictionary { get; init; }

    /// <summary>
    /// The left-space penalty (Korean), as JSON: <c>false</c> for none,
    /// <c>true</c> for the rules the dictionary ships, or an object with
    /// rules, such as <c>{"rules":[{"pos":["JKS"],"cost":6000}]}</c>. Null,
    /// the default, is the rules of the dictionary, if it ships any.
    /// </summary>
    public string? SpacePenaltyJson { get; init; }

    /// <summary>
    /// The left-space penalty (Korean), as a value instead of the JSON of
    /// <see cref="SpacePenaltyJson"/>, of which one can be set: a
    /// <see cref="bool"/>, or the rules as a dictionary, as
    /// <see cref="TokenizerBuilder.SetSpacePenalty(IReadOnlyDictionary{string, object?}?)"/>
    /// takes them. Null, the default, is the rules of the dictionary, if it
    /// ships any.
    /// </summary>
    public object? SpacePenalty { get; init; }

    /// <summary>The left-space penalty as JSON, whichever of the two is set.</summary>
    /// <exception cref="ArgumentException">Both are set, or <see cref="SpacePenalty"/> is not a value that says a penalty.</exception>
    internal string? SpacePenaltyText(string parameterName) => SpacePenalty switch
    {
        null => SpacePenaltyJson,
        _ when SpacePenaltyJson is not null =>
            throw new ArgumentException($"{nameof(SpacePenalty)} and {nameof(SpacePenaltyJson)} are both set.", parameterName),
        bool enabled => JsonArgs.Of(enabled),
        IReadOnlyDictionary<string, object?> rules => JsonArgs.Write(rules, parameterName),
        _ => throw new ArgumentException(
            $"{nameof(SpacePenalty)} is neither a bool nor a dictionary of strings to objects: {SpacePenalty.GetType()}.", parameterName),
    };
}

/// <summary>The settings of <see cref="Tokenizer.TokenizeNBest"/> and <see cref="Tokenizer.TokenizeNBestBatch"/>.</summary>
public sealed record NBestOptions
{
    /// <summary>Whether a tokenization whose word boundaries are those of one before it is left out.</summary>
    public bool Unique { get; init; }

    /// <summary>When set, the tokenizations that cost more than the best one plus this are left out.</summary>
    public long? CostThreshold { get; init; }
}

/// <summary>The settings of <see cref="DictionaryBuilder.Build"/>.</summary>
public sealed record BuildOptions
{
    /// <summary>
    /// The path of a histogram of the context IDs, such as the
    /// <c>context_id_freq.txt</c> of a dictionary; none by default, and for
    /// an empty path. It is read
    /// only when the metadata turns <c>connection_id_mapping</c> on, as the
    /// <c>metadata.json</c> of ko-dic and of UniDic does: the build then
    /// relabels the context IDs of the connection matrix by how often they
    /// are read, by the counts of the histogram or, without one, by the count
    /// of the entries. The relabelling changes the speed of tokenizing, never
    /// its result.
    /// </summary>
    public string? ContextIdFreqFile { get; init; }
}

/// <summary>The settings of the methods that tokenize several texts in one call.</summary>
public sealed record BatchOptions
{
    /// <summary>
    /// The number of threads of the library the texts are tokenized on; 0,
    /// the default, is the number of threads the system reports.
    /// </summary>
    public int MaxThreads { get; init; }
}

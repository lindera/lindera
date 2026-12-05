using Lindera.Interop;

namespace Lindera;

/// <summary>
/// The penalty of the decompose mode: how much a word longer than a threshold
/// costs, for the words of kanji and for the others. The higher the cost, the
/// more the decompose mode prefers the shorter words a long word is made of.
/// </summary>
/// <param name="KanjiPenaltyLengthThreshold">The length, in characters, beyond which a word of kanji costs more.</param>
/// <param name="KanjiPenaltyLengthPenalty">What a word of kanji beyond that length costs.</param>
/// <param name="OtherPenaltyLengthThreshold">The length, in characters, beyond which another word costs more.</param>
/// <param name="OtherPenaltyLengthPenalty">What another word beyond that length costs.</param>
public readonly record struct Penalty(
    int KanjiPenaltyLengthThreshold,
    int KanjiPenaltyLengthPenalty,
    int OtherPenaltyLengthThreshold,
    int OtherPenaltyLengthPenalty)
{
    /// <summary>The default penalty of the library.</summary>
    /// <exception cref="LinderaException">The library gave no penalty.</exception>
    public static Penalty Default
    {
        get
        {
            LinderaLibrary.EnsureCompatible();
            using PenaltyHandle handle = Native.lindera_penalty_new();
            if (handle.IsInvalid)
            {
                throw NoObject("penalty");
            }
            return Of(handle);
        }
    }

    /// <summary>The penalty of a penalty of the library.</summary>
    internal static Penalty Of(PenaltyHandle handle) => new(
        checked((int)Native.lindera_penalty_kanji_penalty_length_threshold(handle)),
        Native.lindera_penalty_kanji_penalty_length_penalty(handle),
        checked((int)Native.lindera_penalty_other_penalty_length_threshold(handle)),
        Native.lindera_penalty_other_penalty_length_penalty(handle));

    /// <summary>A penalty of the library with these values, which the caller disposes.</summary>
    /// <exception cref="ArgumentOutOfRangeException">A threshold is negative.</exception>
    internal PenaltyHandle ToHandle(string parameterName)
    {
        if (KanjiPenaltyLengthThreshold < 0 || OtherPenaltyLengthThreshold < 0)
        {
            throw new ArgumentOutOfRangeException(parameterName, this, "A threshold of the penalty is negative.");
        }
        PenaltyHandle handle = Native.lindera_penalty_new();
        if (handle.IsInvalid)
        {
            handle.Dispose();
            throw NoObject("penalty");
        }
        try
        {
            uint status = Native.lindera_penalty_set_kanji_penalty_length_threshold(handle, (nuint)KanjiPenaltyLengthThreshold, out nint error);
            LinderaException.ThrowIfFailed(status, error);
            status = Native.lindera_penalty_set_kanji_penalty_length_penalty(handle, KanjiPenaltyLengthPenalty, out error);
            LinderaException.ThrowIfFailed(status, error);
            status = Native.lindera_penalty_set_other_penalty_length_threshold(handle, (nuint)OtherPenaltyLengthThreshold, out error);
            LinderaException.ThrowIfFailed(status, error);
            status = Native.lindera_penalty_set_other_penalty_length_penalty(handle, OtherPenaltyLengthPenalty, out error);
            LinderaException.ThrowIfFailed(status, error);
            return handle;
        }
        catch
        {
            handle.Dispose();
            throw;
        }
    }

    /// <summary>The failure of a function of the library that returns an object and no status, and returned none: it does so when the library panics.</summary>
    internal static LinderaException NoObject(string what) =>
        new(LinderaErrorKind.Panic, $"The library gave no {what}.");
}

/// <summary>
/// The mode of a tokenizer: the normal mode, which takes the words of the
/// dictionary as they are, or the decompose mode, which prefers the shorter
/// words a long word is made of, with its <see cref="Lindera.Penalty"/>.
/// </summary>
/// <remarks>
/// A mode is a value, which holds nothing of the library: the default value
/// is the normal mode. The library tells its name, parses one and compares
/// two, so a mode means what it means to the library.
/// </remarks>
public readonly struct Mode : IEquatable<Mode>
{
    private readonly bool decompose;

    // The penalty a decompose mode was made with; null for the default of
    // the library.
    private readonly Penalty? penalty;

    private Mode(bool decompose, Penalty? penalty)
    {
        this.decompose = decompose;
        this.penalty = penalty;
    }

    /// <summary>The normal mode: the words of the dictionary as they are.</summary>
    public static Mode Normal => default;

    /// <summary>The decompose mode with the default penalty of the library.</summary>
    public static Mode Decompose => new(decompose: true, penalty: null);

    /// <summary>
    /// The decompose mode with a penalty. A penalty with a negative threshold
    /// is refused where the mode is used.
    /// </summary>
    public static Mode DecomposeWith(Penalty penalty) => new(decompose: true, penalty);

    /// <summary>Whether the mode is the normal mode.</summary>
    public bool IsNormal => !decompose;

    /// <summary>Whether the mode is the decompose mode.</summary>
    public bool IsDecompose => decompose;

    /// <summary>
    /// The penalty of a decompose mode: the one it was made with, or the
    /// default of the library; null for the normal mode.
    /// </summary>
    public Penalty? Penalty => !decompose ? null : penalty ?? DefaultPenalty();

    /// <summary>The penalty of the decompose mode of the library with its default penalty.</summary>
    private static Penalty DefaultPenalty()
    {
        LinderaLibrary.EnsureCompatible();
        using ModeHandle mode = Native.lindera_mode_decompose_default(0);
        if (mode.IsInvalid)
        {
            throw Lindera.Penalty.NoObject("mode");
        }
        using PenaltyHandle handle = Native.lindera_mode_penalty(mode);
        if (handle.IsInvalid)
        {
            throw Lindera.Penalty.NoObject("penalty");
        }
        return Lindera.Penalty.Of(handle);
    }

    /// <summary>
    /// The mode a name stands for: <c>normal</c>, or <c>decompose</c> (with
    /// the default penalty), as the library reads it.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="name"/> is null.</exception>
    /// <exception cref="LinderaException">The kind <see cref="LinderaErrorKind.InvalidArgument"/> for another name.</exception>
    public static Mode Parse(string name)
    {
        ArgumentNullException.ThrowIfNull(name);
        LinderaLibrary.EnsureCompatible();
        using var arg = new Utf8Arg(name, nameof(name));
        uint status;
        ModeHandle handle;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = Native.lindera_mode_from_str(p, arg.Length, out handle, out error);
            }
        }
        using (handle)
        {
            LinderaException.ThrowIfFailed(status, error);
            if (Native.lindera_mode_is_normal(handle) != 0)
            {
                return Normal;
            }
            if (Native.lindera_mode_is_decompose(handle) != 0)
            {
                return Decompose;
            }
        }
        throw new LinderaException(LinderaErrorKind.Runtime, $"The library made a mode the package does not know for the name {name}.");
    }

    /// <summary>The name the library gives the mode: <c>normal</c> or <c>decompose</c>.</summary>
    public override string ToString()
    {
        LinderaLibrary.EnsureCompatible();
        using ModeHandle handle = decompose ? Native.lindera_mode_decompose_default(0) : Native.lindera_mode_normal();
        unsafe
        {
            return handle.IsInvalid ? string.Empty : Utf8Arg.FromStatic(Native.lindera_mode_name(handle)) ?? string.Empty;
        }
    }

    /// <summary>
    /// Whether two modes are the same, as the library compares them: both
    /// normal, or both decompose with the same penalty (a mode with the
    /// default penalty equals one made with the same values). A mode whose
    /// penalty is not valid, which the library cannot make, equals the modes
    /// made with the same penalty, and no other.
    /// </summary>
    public bool Equals(Mode other)
    {
        if (decompose != other.decompose)
        {
            return false;
        }
        if (!decompose)
        {
            return true;
        }
        try
        {
            using ModeHandle a = ToHandle(nameof(other));
            using ModeHandle b = other.ToHandle(nameof(other));
            return Native.lindera_mode_equals(a, b) != 0;
        }
        catch (ArgumentOutOfRangeException)
        {
            return penalty == other.penalty;
        }
    }

    /// <inheritdoc/>
    public override bool Equals(object? obj) => obj is Mode other && Equals(other);

    /// <inheritdoc/>
    public override int GetHashCode() => decompose.GetHashCode();

    /// <summary>Whether two modes are the same.</summary>
    public static bool operator ==(Mode left, Mode right) => left.Equals(right);

    /// <summary>Whether two modes are not the same.</summary>
    public static bool operator !=(Mode left, Mode right) => !left.Equals(right);

    /// <summary>The mode of the library the value stands for, which the caller disposes.</summary>
    /// <exception cref="ArgumentOutOfRangeException">The penalty has a negative threshold.</exception>
    /// <exception cref="LinderaException">The library made no mode.</exception>
    internal ModeHandle ToHandle(string parameterName)
    {
        ModeHandle handle;
        if (!decompose)
        {
            handle = Native.lindera_mode_normal();
        }
        else if (penalty is null)
        {
            handle = Native.lindera_mode_decompose_default(0);
        }
        else
        {
            using PenaltyHandle p = penalty.Value.ToHandle(parameterName);
            handle = Native.lindera_mode_decompose(p);
        }
        if (handle.IsInvalid)
        {
            // No mode is the normal mode for a tokenizer, which would then
            // tokenize in another mode than the one asked for.
            handle.Dispose();
            throw Lindera.Penalty.NoObject("mode");
        }
        return handle;
    }
}

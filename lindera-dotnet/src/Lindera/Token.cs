using System.Collections.ObjectModel;
using Lindera.Interop;

namespace Lindera;

/// <summary>A token of a text.</summary>
/// <remarks>
/// <para>
/// The details (<see cref="Details"/>) are made strings when they are first
/// read: until then the token keeps the bytes of the tokens of its text,
/// which the tokens of one call share. A program that keeps a few tokens of
/// a long text, and not their details, can read them, or drop the tokens.
/// </para>
/// <para>Threads may read one token at the same time.</para>
/// </remarks>
public sealed class Token
{
    // The bytes the details are read from, until they are read; then null.
    private TokenBytes? bytes;
    private readonly int firstDetail;
    private readonly int detailCount;
    private ReadOnlyCollection<string>? details;

    internal Token(
        string surface,
        int start,
        int end,
        int byteStart,
        int byteEnd,
        int position,
        TokenBytes bytes,
        int firstDetail,
        int detailCount,
        uint wordId,
        bool isUnknown,
        Dependency? dependency)
    {
        Surface = surface;
        Start = start;
        End = end;
        ByteStart = byteStart;
        ByteEnd = byteEnd;
        Position = position;
        this.bytes = bytes;
        this.firstDetail = firstDetail;
        this.detailCount = detailCount;
        WordId = wordId;
        IsUnknown = isUnknown;
        Dependency = dependency;
    }

    /// <summary>The surface form: the text of the token, after the filters.</summary>
    public string Surface { get; }

    /// <summary>
    /// Where the token starts in the text that was tokenized, as an index of
    /// the .NET string (UTF-16 code units).
    /// </summary>
    /// <remarks>
    /// <c>text[Start..End]</c> is the range of the token in the original
    /// text, which is its surface unless a filter rewrote the surface
    /// (lowercase, normalization, readings). An offset the library gives
    /// inside a character, which a character filter can make, is moved to
    /// the start of that character.
    /// </remarks>
    public int Start { get; }

    /// <summary>
    /// Where the token ends in the text that was tokenized (exclusive), as an
    /// index of the .NET string. An offset inside a character is moved to
    /// the end of that character.
    /// </summary>
    public int End { get; }

    /// <summary>Where the token starts in the UTF-8 of the text, in bytes, as the library gives it.</summary>
    public int ByteStart { get; }

    /// <summary>Where the token ends in the UTF-8 of the text (exclusive), in bytes.</summary>
    public int ByteEnd { get; }

    /// <summary>The position of the token among the tokens, from 0.</summary>
    public int Position { get; }

    /// <summary>The ID of the word in the dictionary.</summary>
    public uint WordId { get; }

    /// <summary>Whether the word is not in the dictionary.</summary>
    public bool IsUnknown { get; }

    /// <summary>
    /// The bunsetsu of the token and what it depends on, or null unless the
    /// token filter <c>japanese_dependency</c> wrote it.
    /// </summary>
    public Dependency? Dependency { get; }

    /// <summary>
    /// The details: the fields of the word in the dictionary (the part of
    /// speech, the reading and so on).
    /// </summary>
    public IReadOnlyList<string> Details
    {
        get
        {
            ReadOnlyCollection<string>? read = Volatile.Read(ref details);
            if (read is not null)
            {
                return read;
            }
            TokenBytes? from = Volatile.Read(ref bytes);
            if (from is null)
            {
                // Another thread read them, and let the bytes go after it
                // stored them.
                return Volatile.Read(ref details)!;
            }
            read = Array.AsReadOnly(from.Strings(firstDetail, detailCount));
            read = Interlocked.CompareExchange(ref details, read, null) ?? read;
            Volatile.Write(ref bytes, null);
            return read;
        }
    }

    /// <inheritdoc/>
    public override string ToString() => Surface;
}

/// <summary>
/// A token without its details: its surface form and where it is in the
/// text. <see cref="Tokenizer.TokenizeSurfaces"/> gives them.
/// </summary>
/// <param name="Surface">The surface form: the text of the token, after the filters.</param>
/// <param name="Start">Where the token starts in the text, as an index of the .NET string (as <see cref="Token.Start"/>).</param>
/// <param name="End">Where the token ends in the text (exclusive), as an index of the .NET string.</param>
/// <param name="ByteStart">Where the token starts in the UTF-8 of the text, in bytes.</param>
/// <param name="ByteEnd">Where the token ends in the UTF-8 of the text (exclusive), in bytes.</param>
public readonly record struct SurfaceToken(string Surface, int Start, int End, int ByteStart, int ByteEnd);

/// <summary>One of the N best tokenizations of a text. <see cref="Tokenizer.TokenizeNBest"/> gives them, the best first.</summary>
/// <param name="Tokens">The tokens of this tokenization.</param>
/// <param name="Cost">Its cost: the lower, the better.</param>
public sealed record NBestResult(IReadOnlyList<Token> Tokens, long Cost);

/// <summary>The bunsetsu of a token and what that bunsetsu depends on, which the token filter <c>japanese_dependency</c> writes.</summary>
/// <param name="Score">The score of the decision that attached the bunsetsu to its head.</param>
/// <param name="Sentence">The number of the sentence in the text, from 0.</param>
/// <param name="Bunsetsu">The number of the bunsetsu of the token in its sentence, from 0.</param>
/// <param name="Head">The number of the bunsetsu that one depends on, or null for the last bunsetsu of a sentence.</param>
/// <param name="Role">What the token is in its bunsetsu.</param>
public readonly record struct Dependency(double Score, int Sentence, int Bunsetsu, int? Head, BunsetsuRole Role);

/// <summary>What a token is in its bunsetsu.</summary>
public enum BunsetsuRole
{
    /// <summary>The head: the content word the bunsetsu is about.</summary>
    Head = 0,

    /// <summary>The function word that says how the bunsetsu relates to its head.</summary>
    Function = 1,

    /// <summary>A token that is both.</summary>
    HeadFunction = 2,

    /// <summary>Any other token.</summary>
    Other = 3,
}

/// <summary>The names the library gives the values of its enumerations.</summary>
public static class LinderaNames
{
    /// <summary>The name the library gives a role, such as <c>head</c>, and <c>unknown</c> for a value it does not have.</summary>
    public static string Of(BunsetsuRole role)
    {
        unsafe
        {
            return Utf8Arg.FromStatic(Native.lindera_bunsetsu_role_name((uint)role)) ?? "unknown";
        }
    }

    /// <summary>The name the library gives a field type, such as <c>left_context_id</c>, and <c>unknown</c> for a value it does not have.</summary>
    public static string Of(FieldType fieldType)
    {
        unsafe
        {
            return Utf8Arg.FromStatic(Native.lindera_field_type_name((uint)fieldType)) ?? "unknown";
        }
    }

    /// <summary>The name the library gives the status of a kind of failure, such as <c>io</c>; null for <see cref="LinderaErrorKind.IncompatibleLibrary"/>, which is not a status of the library.</summary>
    public static string? Of(LinderaErrorKind kind)
    {
        if (kind == LinderaErrorKind.IncompatibleLibrary)
        {
            return null;
        }
        unsafe
        {
            return Utf8Arg.FromStatic(Native.lindera_status_name((uint)kind));
        }
    }
}

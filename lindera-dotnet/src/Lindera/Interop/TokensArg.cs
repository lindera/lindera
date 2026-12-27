using System.Runtime.InteropServices;
using System.Text;

namespace Lindera.Interop;

/// <summary>
/// Tokens as the arrays a token filter of the C API takes, for the duration
/// of a call: one block of native memory that holds the tokens, their UTF-16
/// offsets, their details, their dependencies and the UTF-8 of every string.
/// <see cref="Dispose"/> frees it.
/// </summary>
/// <remarks>
/// The details of a token of the library that a program has not read are
/// copied as the bytes they are, and stay unread. Every write is through a
/// span, so that a list another thread changes meanwhile fails the call and
/// does not write outside the block.
/// </remarks>
internal unsafe ref struct TokensArg
{
    private void* block;
    private Span<LinderaStr> details;
    private Span<LinderaTokenDependency> dependencies;
    private Span<byte> bytes;

    /// <summary>Copies the tokens into the block.</summary>
    /// <exception cref="ArgumentNullException">The list or one of its tokens is null.</exception>
    /// <exception cref="ArgumentException">A string of a token has a lone surrogate, which has no UTF-8, or the strings are too long for one call.</exception>
    /// <exception cref="LinderaException">A number of a token is negative.</exception>
    public TokensArg(IReadOnlyList<Token> list, string parameterName)
    {
        ArgumentNullException.ThrowIfNull(list, parameterName);
        int count = list.Count;
        Count = (nuint)count;
        if (count == 0)
        {
            return;
        }

        int detailCount = 0, dependencyCount = 0;
        long byteCount = 0;
        for (int i = 0; i < count; i++)
        {
            Token token = list[i] ?? throw new ArgumentNullException(parameterName, $"The token {i} is null.");
            Check(i, token);
            detailCount = checked(detailCount + token.DetailCount);
            dependencyCount += token.Dependency.HasValue ? 1 : 0;
            byteCount += MaxByteCount(token.Surface) + token.DetailsMaxByteCount();
        }
        if (byteCount > Array.MaxLength)
        {
            throw new ArgumentException("The strings of the tokens are too long for one call.", parameterName);
        }

        // The structs are aligned to the size of a pointer or to 8 bytes: the
        // dependencies, which hold a double, come first, and each array can
        // start where the one before it ends.
        nuint dependenciesSize = (nuint)dependencyCount * (nuint)sizeof(LinderaTokenDependency);
        nuint tokensSize = Count * (nuint)sizeof(LinderaToken);
        nuint rangesSize = Count * (nuint)sizeof(LinderaUtf16Range);
        nuint detailsSize = (nuint)detailCount * (nuint)sizeof(LinderaStr);
        block = NativeMemory.Alloc(checked(dependenciesSize + tokensSize + rangesSize + detailsSize + (nuint)byteCount));
        byte* at = (byte*)block;
        dependencies = new Span<LinderaTokenDependency>(at, dependencyCount);
        Tokens = (LinderaToken*)(at += dependenciesSize);
        Ranges = (LinderaUtf16Range*)(at += tokensSize);
        details = new Span<LinderaStr>(at += rangesSize, detailCount);
        bytes = new Span<byte>(at + detailsSize, (int)byteCount);
        try
        {
            for (int i = 0; i < count; i++)
            {
                Tokens[i] = Take(list[i]);
                Ranges[i] = new LinderaUtf16Range { Start = (nuint)list[i].Start, End = (nuint)list[i].End };
            }
        }
        catch (EncoderFallbackException e)
        {
            Dispose();
            throw new ArgumentException("A string of a token has a lone surrogate, which has no UTF-8.", parameterName, e);
        }
        catch
        {
            Dispose();
            throw;
        }
    }

    /// <summary>The tokens; null for none.</summary>
    public LinderaToken* Tokens { get; private set; }

    /// <summary>The UTF-16 offsets of each token; null for no token.</summary>
    public LinderaUtf16Range* Ranges { get; private set; }

    /// <summary>The number of tokens.</summary>
    public nuint Count { get; private set; }

    /// <summary>Frees the block.</summary>
    public void Dispose()
    {
        NativeMemory.Free(block);
        block = null;
        Tokens = null;
        Ranges = null;
        Count = 0;
    }

    /// <summary>The most bytes a string takes in UTF-8.</summary>
    internal static long MaxByteCount(string text) => 3L * text.Length;

    /// <summary>
    /// Checks the numbers of a token a program made, of which the library has
    /// no negative ones. The library checks the rest.
    /// </summary>
    private static void Check(int index, Token token)
    {
        CheckNumber(index, nameof(Token.Start), token.Start);
        CheckNumber(index, nameof(Token.End), token.End);
        CheckNumber(index, nameof(Token.Position), token.Position);
        CheckNumber(index, nameof(Token.PositionLength), token.PositionLength);
        if (token.Dependency is { } dependency)
        {
            CheckNumber(index, "Dependency.Sentence", dependency.Sentence);
            CheckNumber(index, "Dependency.Bunsetsu", dependency.Bunsetsu);
            CheckNumber(index, "Dependency.Head", dependency.Head ?? 0);
        }
    }

    private static void CheckNumber(int index, string name, int value)
    {
        if (value < 0)
        {
            throw new LinderaException(LinderaErrorKind.InvalidArgument, $"tokens[{index}].{name} is negative: {value}");
        }
    }

    /// <summary>A token as the library takes it, whose arrays and strings are the next ones of the block.</summary>
    private LinderaToken Take(Token token)
    {
        // Both are known, or none is.
        bool known = token.ByteStart >= 0 && token.ByteEnd >= 0;
        var taken = new LinderaToken
        {
            Surface = Take(token.Surface),
            ByteStart = known ? (nuint)token.ByteStart : Native.NoOffset,
            ByteEnd = known ? (nuint)token.ByteEnd : Native.NoOffset,
            Position = (nuint)token.Position,
            PositionLength = (nuint)token.PositionLength,
            WordId = token.WordId,
            Flags = token.IsUnknown ? Native.TokenFlagUnknown : 0,
        };
        if (token.DetailCount > 0)
        {
            Span<LinderaStr> own = details[..token.DetailCount];
            details = details[own.Length..];
            // The bytes the token still has, or the strings that were read.
            TokenBytes? unread = token.UnreadDetails(out int first);
            for (int i = 0; i < own.Length; i++)
            {
                own[i] = unread is null ? Take(token.Details[i]) : Take(unread.Utf8(first + i));
            }
            taken.Details = Pointer(own);
            taken.DetailsLen = (nuint)own.Length;
        }
        if (token.Dependency is { } dependency)
        {
            dependencies[0] = new LinderaTokenDependency
            {
                Score = dependency.Score,
                Sentence = (uint)dependency.Sentence,
                Bunsetsu = (uint)dependency.Bunsetsu,
                Head = dependency.Head is { } head ? (uint)head : Native.NoHead,
                Role = (uint)dependency.Role,
            };
            taken.Dependency = Pointer(dependencies);
            dependencies = dependencies[1..];
        }
        return taken;
    }

    private LinderaStr Take(string text) => Taken(Utf8Arg.Strict.GetBytes(text, bytes));

    private LinderaStr Take(ReadOnlySpan<byte> utf8)
    {
        utf8.CopyTo(bytes);
        return Taken(utf8.Length);
    }

    /// <summary>The next bytes of the block, which were just written, as a string.</summary>
    private LinderaStr Taken(int length)
    {
        var taken = new LinderaStr { Ptr = Pointer(bytes), Len = (nuint)length };
        bytes = bytes[length..];
        return taken;
    }

    /// <summary>The address of a span of the block, which the garbage collector does not move.</summary>
    private static T* Pointer<T>(Span<T> span) where T : unmanaged => (T*)System.Runtime.CompilerServices.Unsafe.AsPointer(ref MemoryMarshal.GetReference(span));
}

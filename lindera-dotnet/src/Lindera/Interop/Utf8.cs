using System.Buffers;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace Lindera.Interop;

/// <summary>
/// A .NET string encoded as UTF-8 into a pooled buffer, for the duration of a
/// call: the C API takes text as a pointer and a length. <c>fixed</c> pins
/// it, and <see cref="Dispose"/> returns the buffer.
/// </summary>
/// <example>
/// <code>
/// using var uri = new Utf8Arg(text, nameof(text));
/// fixed (byte* p = uri) { Native.f(p, uri.Length, ...); }
/// </code>
/// </example>
internal ref struct Utf8Arg
{
    /// <summary>
    /// UTF-8 that refuses a string with a lone surrogate, which has no UTF-8,
    /// instead of replacing it: the C API would tokenize a text that is not
    /// the one it was given.
    /// </summary>
    internal static readonly UTF8Encoding Strict = new(encoderShouldEmitUTF8Identifier: false, throwOnInvalidBytes: true);

    private byte[]? rented;

    /// <summary>Encodes a string; null is no text (a null pointer and a length of 0).</summary>
    /// <exception cref="ArgumentException">The string has a lone surrogate.</exception>
    public Utf8Arg(string? value, string parameterName)
    {
        if (value is null)
        {
            rented = null;
            Length = 0;
            return;
        }
        rented = ArrayPool<byte>.Shared.Rent(Math.Max(1, Strict.GetMaxByteCount(value.Length)));
        try
        {
            Length = (nuint)Strict.GetBytes(value, rented);
        }
        catch (EncoderFallbackException e)
        {
            ArrayPool<byte>.Shared.Return(rented);
            rented = null;
            throw new ArgumentException("The string has a lone surrogate, which has no UTF-8.", parameterName, e);
        }
    }

    /// <summary>The number of bytes.</summary>
    public nuint Length { get; private set; }

    /// <summary>The bytes, while the struct is alive.</summary>
    public readonly ReadOnlySpan<byte> Bytes => rented is null ? default : rented.AsSpan(0, (int)Length);

    /// <summary>The first byte, which <c>fixed</c> pins; a null pointer for no text.</summary>
    public readonly ref readonly byte GetPinnableReference() =>
        ref rented is null ? ref Unsafe.NullRef<byte>() : ref rented[0];

    /// <summary>Returns the buffer to the pool.</summary>
    public void Dispose()
    {
        if (rented is not null)
        {
            ArrayPool<byte>.Shared.Return(rented);
            rented = null;
            Length = 0;
        }
    }

    /// <summary>A string of the library, copied into a .NET string.</summary>
    internal static unsafe string ToManaged(LinderaStr s) =>
        s.Ptr is null || s.Len == 0 ? string.Empty : Encoding.UTF8.GetString(s.Ptr, checked((int)s.Len));

    /// <summary>A static string of the library (a NUL-terminated <c>const char *</c>), or null.</summary>
    internal static unsafe string? FromStatic(byte* s) =>
        s is null ? null : Encoding.UTF8.GetString(MemoryMarshal.CreateReadOnlySpanFromNullTerminated(s));
}

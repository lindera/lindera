using System.Buffers;
using System.Text;

namespace Lindera.Interop;

/// <summary>
/// The texts of a batch, encoded as UTF-8 one after the other into one pooled
/// buffer, with where each one is: the C API takes them as an array of
/// pointers and lengths into that buffer. <see cref="Dispose"/> returns the
/// buffer.
/// </summary>
internal sealed class Utf8Texts : IDisposable
{
    private byte[]? buffer;
    private readonly int[] starts;
    private readonly int[] lengths;

    /// <summary>Encodes the texts.</summary>
    /// <exception cref="ArgumentNullException">The list or one of its texts is null.</exception>
    /// <exception cref="ArgumentException">A text has a lone surrogate, which has no UTF-8.</exception>
    public Utf8Texts(IReadOnlyList<string> texts, string parameterName)
    {
        ArgumentNullException.ThrowIfNull(texts, parameterName);
        Count = texts.Count;
        starts = new int[Count];
        lengths = new int[Count];
        long size = 0;
        for (int i = 0; i < Count; i++)
        {
            string text = texts[i] ?? throw new ArgumentNullException(parameterName, $"The text {i} is null.");
            size += Utf8Arg.Strict.GetMaxByteCount(text.Length);
        }
        buffer = ArrayPool<byte>.Shared.Rent((int)Math.Max(1, Math.Min(size, Array.MaxLength)));
        int at = 0;
        try
        {
            for (int i = 0; i < Count; i++)
            {
                starts[i] = at;
                lengths[i] = Utf8Arg.Strict.GetBytes(texts[i], buffer.AsSpan(at));
                at += lengths[i];
            }
        }
        catch (EncoderFallbackException e)
        {
            Dispose();
            throw new ArgumentException("A text has a lone surrogate, which has no UTF-8.", parameterName, e);
        }
        catch (ArgumentException e)
        {
            // The buffer is too small: the texts are longer than an array can hold.
            Dispose();
            throw new ArgumentException("The texts are too long for one call.", parameterName, e);
        }
    }

    /// <summary>The number of texts.</summary>
    public int Count { get; }

    /// <summary>The buffer, which <c>fixed</c> pins for the call.</summary>
    public byte[] Buffer => buffer ?? throw new ObjectDisposedException(nameof(Utf8Texts));

    /// <summary>Where the text <paramref name="i"/> starts in the buffer.</summary>
    public int Start(int i) => starts[i];

    /// <summary>The number of bytes of the text <paramref name="i"/>.</summary>
    public int Length(int i) => lengths[i];

    /// <summary>The UTF-8 of the text <paramref name="i"/>.</summary>
    public ReadOnlySpan<byte> Text(int i) => Buffer.AsSpan(starts[i], lengths[i]);

    /// <summary>Returns the buffer to the pool.</summary>
    public void Dispose()
    {
        if (buffer is not null)
        {
            ArrayPool<byte>.Shared.Return(buffer);
            buffer = null;
        }
    }

    /// <summary>
    /// Runs a call that reads the texts as an array of strings, pinned while
    /// it runs: null, with a count of 0, for no text.
    /// </summary>
    public unsafe T Call<T>(StringsCall<T> call)
    {
        var strings = new LinderaStr[Count];
        fixed (byte* first = Buffer)
        fixed (LinderaStr* array = strings)
        {
            for (int i = 0; i < Count; i++)
            {
                strings[i].Ptr = first + starts[i];
                strings[i].Len = (nuint)lengths[i];
            }
            return call(array, (nuint)Count);
        }
    }
}

/// <summary>A call of the C API that reads an array of strings.</summary>
internal unsafe delegate T StringsCall<T>(LinderaStr* strings, nuint count);

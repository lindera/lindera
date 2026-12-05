using System.Text;

namespace Lindera.Interop;

/// <summary>
/// The bytes of the details of the tokens of one list of a result, copied
/// out of the result, and where each detail is in them: the tokens make a
/// detail a string when it is read.
/// </summary>
internal sealed class TokenBytes(byte[] bytes, int[] places)
{
    /// <summary>The strings of <paramref name="count"/> details from the detail number <paramref name="first"/>.</summary>
    internal string[] Strings(int first, int count)
    {
        if (count == 0)
        {
            return [];
        }
        var strings = new string[count];
        for (int i = 0; i < count; i++)
        {
            int at = places[2 * (first + i)];
            int length = places[2 * (first + i) + 1];
            strings[i] = Encoding.UTF8.GetString(bytes, at, length);
        }
        return strings;
    }
}

/// <summary>Copies a list of a result of the C API into .NET values, before the result is freed.</summary>
internal static unsafe class TokenCopier
{
    /// <summary>
    /// Copies the tokens of a text. The bytes of their details are copied
    /// once, with the place of each detail; the surfaces are made strings,
    /// and the UTF-8 offsets are mapped to UTF-16 offsets of the text.
    /// </summary>
    /// <param name="list">The tokens, from a result that is not freed yet.</param>
    /// <param name="text">The UTF-8 the library tokenized.</param>
    /// <exception cref="LinderaException">A string of the result is outside its block of bytes, which the library does not give.</exception>
    internal static Token[] Tokens(in LinderaTokens list, ReadOnlySpan<byte> text)
    {
        int n = checked((int)list.Len);
        if (n == 0)
        {
            return [];
        }

        // The run of bytes the details of the list cover, inside the block
        // of the whole result, and the number of details.
        byte* baseAddress = list.Arena.Ptr;
        nuint limit = list.Arena.Len;
        nuint lo = limit, hi = 0;
        int detailTotal = 0;
        for (int i = 0; i < n; i++)
        {
            LinderaToken* t = &list.Tokens[i];
            CheckInside(t->Surface, baseAddress, limit);
            int count = checked((int)t->DetailsLen);
            for (int d = 0; d < count; d++)
            {
                LinderaStr s = t->Details[d];
                CheckInside(s, baseAddress, limit);
                if (s.Len > 0)
                {
                    nuint start = (nuint)(s.Ptr - baseAddress);
                    lo = Math.Min(lo, start);
                    hi = Math.Max(hi, start + s.Len);
                }
            }
            detailTotal = checked(detailTotal + count);
        }
        byte[] copied = hi > lo ? new ReadOnlySpan<byte>(baseAddress + lo, checked((int)(hi - lo))).ToArray() : [];
        int[] places = new int[checked(2 * detailTotal)];
        var bytes = new TokenBytes(copied, places);

        var offsets = new Utf16Offsets(text);
        var tokens = new Token[n];
        int next = 0;
        for (int i = 0; i < n; i++)
        {
            LinderaToken* t = &list.Tokens[i];
            int first = next;
            int count = (int)t->DetailsLen;
            for (int d = 0; d < count; d++)
            {
                LinderaStr s = t->Details[d];
                places[2 * next] = s.Len == 0 ? 0 : (int)((nuint)(s.Ptr - baseAddress) - lo);
                places[2 * next + 1] = (int)s.Len;
                next++;
            }
            int byteStart = checked((int)t->ByteStart);
            int byteEnd = checked((int)t->ByteEnd);
            int start = offsets.Start(byteStart);
            int end = Math.Max(start, offsets.End(byteEnd));
            tokens[i] = new Token(
                Utf8Arg.ToManaged(t->Surface),
                start,
                end,
                byteStart,
                byteEnd,
                checked((int)t->Position),
                bytes,
                first,
                count,
                t->WordId,
                (t->Flags & Native.TokenFlagUnknown) != 0,
                t->Dependency is null ? null : DependencyOf(t->Dependency));
        }
        return tokens;
    }

    /// <summary>Copies the surfaces of a text, with their UTF-16 offsets.</summary>
    /// <param name="list">The surfaces, from a result that is not freed yet.</param>
    /// <param name="text">The UTF-8 the library tokenized.</param>
    internal static SurfaceToken[] Surfaces(in LinderaSurfaces list, ReadOnlySpan<byte> text)
    {
        int n = checked((int)list.Len);
        if (n == 0)
        {
            return [];
        }
        var offsets = new Utf16Offsets(text);
        var surfaces = new SurfaceToken[n];
        for (int i = 0; i < n; i++)
        {
            LinderaSurface* s = &list.Surfaces[i];
            CheckInside(s->Surface, list.Arena.Ptr, list.Arena.Len);
            int byteStart = checked((int)s->ByteStart);
            int byteEnd = checked((int)s->ByteEnd);
            int start = offsets.Start(byteStart);
            int end = Math.Max(start, offsets.End(byteEnd));
            surfaces[i] = new SurfaceToken(Utf8Arg.ToManaged(s->Surface), start, end, byteStart, byteEnd);
        }
        return surfaces;
    }

    /// <summary>Copies the N best tokenizations of a text: the bytes of the details of each are copied apart, so that the tokens of one do not keep those of the others.</summary>
    /// <param name="list">The tokenizations, from a result that is not freed yet.</param>
    /// <param name="text">The UTF-8 the library tokenized.</param>
    internal static NBestResult[] NBest(in LinderaNbest list, ReadOnlySpan<byte> text)
    {
        int n = checked((int)list.Len);
        if (n == 0)
        {
            return [];
        }
        var results = new NBestResult[n];
        for (int i = 0; i < n; i++)
        {
            LinderaNbestResult* r = &list.Results[i];
            results[i] = new NBestResult(Tokens(r->Tokens, text), r->Cost);
        }
        return results;
    }

    private static Dependency DependencyOf(LinderaTokenDependency* d) => new(
        d->Score,
        checked((int)d->Sentence),
        checked((int)d->Bunsetsu),
        d->Head == Native.NoHead ? null : checked((int)d->Head),
        (BunsetsuRole)d->Role);

    private static void CheckInside(LinderaStr s, byte* baseAddress, nuint limit)
    {
        if (s.Len == 0)
        {
            return;
        }
        if (s.Ptr < baseAddress || (nuint)(s.Ptr - baseAddress) > limit || s.Len > limit - (nuint)(s.Ptr - baseAddress))
        {
            throw new LinderaException(LinderaErrorKind.Runtime, "A string of the result is outside the block of its bytes.");
        }
    }
}

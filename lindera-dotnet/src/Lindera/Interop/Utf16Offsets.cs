using System.Text;

namespace Lindera.Interop;

/// <summary>
/// Maps the UTF-8 offsets of the tokens of one text to UTF-16 offsets, the
/// indexes of the .NET string.
/// </summary>
/// <remarks>
/// <para>
/// While the offsets go forward, which they do for most texts, it counts
/// the characters from the previous offset: one pass over the text in all.
/// The offsets of tokens can go back (filters that give fragments the same
/// span, or pairs of tokens that overlap): at the first one that does, it
/// makes a table of the UTF-16 offset of every UTF-8 offset of the text, once.
/// </para>
/// <para>
/// A character filter that replaced a range can give an offset inside a
/// character: a start is moved to the start of that character, and an end
/// to its end. An offset past the text is the end of the text.
/// </para>
/// </remarks>
internal ref struct Utf16Offsets(ReadOnlySpan<byte> text)
{
    private readonly ReadOnlySpan<byte> text = text;
    private int bytePosition;
    private int charPosition;
    private int[]? table;

    /// <summary>The UTF-16 offset of the start of a token.</summary>
    public int Start(int byteOffset) => Map(Boundary(byteOffset, forward: false));

    /// <summary>The UTF-16 offset of the end of a token.</summary>
    public int End(int byteOffset) => Map(Boundary(byteOffset, forward: true));

    /// <summary>Whether the mapping went to the table (for tests).</summary>
    internal readonly bool UsesTable => table is not null;

    private readonly int Boundary(int offset, bool forward)
    {
        if (offset <= 0)
        {
            return 0;
        }
        if (offset >= text.Length)
        {
            return text.Length;
        }
        // A continuation byte of UTF-8 is 10xxxxxx: the offset is inside a
        // character.
        if (forward)
        {
            while (offset < text.Length && (text[offset] & 0xC0) == 0x80)
            {
                offset++;
            }
        }
        else
        {
            while (offset > 0 && (text[offset] & 0xC0) == 0x80)
            {
                offset--;
            }
        }
        return offset;
    }

    private int Map(int offset)
    {
        if (table is not null)
        {
            return table[offset];
        }
        if (offset >= bytePosition)
        {
            charPosition += Encoding.UTF8.GetCharCount(text[bytePosition..offset]);
            bytePosition = offset;
            return charPosition;
        }
        table = MakeTable(text);
        return table[offset];
    }

    /// <summary>The UTF-16 offset of every UTF-8 offset that starts a character, and of the end.</summary>
    private static int[] MakeTable(ReadOnlySpan<byte> text)
    {
        var table = new int[text.Length + 1];
        int chars = 0;
        int at = 0;
        while (at < text.Length)
        {
            System.Buffers.OperationStatus status = System.Text.Rune.DecodeFromUtf8(text[at..], out System.Text.Rune rune, out int consumed);
            if (status != System.Buffers.OperationStatus.Done)
            {
                // The text was encoded by this package, so it is valid UTF-8;
                // a byte that is not counts as one character.
                consumed = Math.Max(1, consumed);
                rune = System.Text.Rune.ReplacementChar;
            }
            for (int i = 0; i < consumed; i++)
            {
                table[at + i] = chars;
            }
            chars += rune.Utf16SequenceLength;
            at += consumed;
        }
        table[text.Length] = chars;
        return table;
    }
}

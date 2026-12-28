using Lindera.Interop;

namespace Lindera;

/// <summary>
/// What a character filter made of a text. <see cref="CharacterFilter.Apply"/>
/// gives one. It holds nothing of the library.
/// </summary>
/// <remarks>
/// After several character filters, correct an offset with the text of the
/// last one first.
/// </remarks>
public sealed class FilteredText
{
    // How the offsets are corrected, by their offsets in the filtered text;
    // empty for a filter that changed no offset.
    private readonly Correction[] corrections;

    internal unsafe FilteredText(string text, in LinderaOffsetCorrections list)
    {
        Text = text;
        int count = checked((int)list.Len);
        if (count == 0 || (count == 1 && list.Corrections[0] is { Offset: 0, Start: 0, End: 0 }))
        {
            corrections = [];
            return;
        }
        corrections = new Correction[count];
        for (int i = 0; i < count; i++)
        {
            LinderaOffsetCorrection c = list.Corrections[i];
            corrections[i] = new Correction(checked((int)c.Offset), checked((int)c.Start), checked((int)c.End));
        }
    }

    /// <summary>The filtered text.</summary>
    public string Text { get; }

    /// <summary>
    /// Where the start of a token of <see cref="Text"/> is in the text before
    /// the filter, as a tokenizer with the filter corrects the
    /// <see cref="Token.Start"/> of its tokens. Both are indexes of .NET
    /// strings (UTF-16 code units).
    /// </summary>
    /// <remarks>
    /// Where the filter deleted characters, it is the offset after them, as
    /// the token starts after them, and an offset between the characters the
    /// filter wrote for one character is the start of that character.
    /// <see cref="CorrectEndOffset"/> gives the offset before the deleted
    /// characters and the end of the character, and the same as this method
    /// for every other offset. A negative offset is taken as 0, and one past
    /// the end of <see cref="Text"/> as the end.
    /// </remarks>
    public int CorrectStartOffset(int offset)
    {
        offset = Math.Clamp(offset, 0, Text.Length);
        return Find(offset) is { } c ? c.Start + (offset - c.Offset) : offset;
    }

    /// <summary>
    /// Where the end of a token of <see cref="Text"/> is in the text before
    /// the filter, as a tokenizer with the filter corrects the
    /// <see cref="Token.End"/> of its tokens.
    /// </summary>
    /// <remarks>
    /// Where the filter deleted characters, it is the offset before them, and
    /// an offset between the characters the filter wrote for one character is
    /// the end of that character. The rest is as in
    /// <see cref="CorrectStartOffset"/>. Where the filter deleted characters,
    /// the end of an empty range comes out before its start; a tokenizer
    /// takes the start for both.
    /// </remarks>
    public int CorrectEndOffset(int offset)
    {
        offset = Math.Clamp(offset, 0, Text.Length);
        return Find(offset) is { } c ? c.End + (offset - c.Offset) : offset;
    }

    /// <inheritdoc/>
    public override string ToString() => Text;

    /// <summary>The last correction whose offset is not greater, or null when no offset is corrected.</summary>
    private Correction? Find(int offset)
    {
        int low = 0;
        int high = corrections.Length;
        while (low < high)
        {
            int middle = low + ((high - low) / 2);
            if (corrections[middle].Offset <= offset)
            {
                low = middle + 1;
            }
            else
            {
                high = middle;
            }
        }
        return low == 0 ? null : corrections[low - 1];
    }

    /// <summary>From where on the offsets are corrected by one difference: an offset in the filtered text, and that offset in the text before the filter, for the start of a token and for the end of one.</summary>
    private readonly record struct Correction(int Offset, int Start, int End);
}

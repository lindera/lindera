using System.Text;
using Lindera.Interop;

namespace Lindera.Tests;

/// <summary>The mapping from UTF-8 offsets to UTF-16 offsets, which the tokens of a text go through.</summary>
public class Utf16OffsetsTests
{
    // "a😀bé" is a (1 byte), 😀 (4 bytes, 2 code units), b (1), é (2 bytes, 1 code unit).
    private static readonly byte[] Text = Encoding.UTF8.GetBytes("a😀bé");

    [Fact]
    public void Offsets_that_go_forward_are_counted_on()
    {
        var offsets = new Utf16Offsets(Text);
        Assert.Equal(0, offsets.Start(0));
        Assert.Equal(1, offsets.End(1));
        Assert.Equal(1, offsets.Start(1));
        Assert.Equal(3, offsets.End(5));
        Assert.Equal(4, offsets.End(6));
        Assert.Equal(5, offsets.End(8));
        Assert.False(offsets.UsesTable);
    }

    [Fact]
    public void An_offset_that_goes_back_is_read_from_a_table()
    {
        var offsets = new Utf16Offsets(Text);
        Assert.Equal(4, offsets.Start(6));
        Assert.Equal(1, offsets.Start(1));
        Assert.True(offsets.UsesTable);
        Assert.Equal(3, offsets.End(5));
        Assert.Equal(0, offsets.Start(0));
        Assert.Equal(5, offsets.End(8));
    }

    [Fact]
    public void An_offset_inside_a_character_is_moved_to_its_bounds()
    {
        var forward = new Utf16Offsets(Text);
        // Bytes 2 and 3 are inside the emoji, which is bytes 1 to 5.
        Assert.Equal(1, forward.Start(2));
        Assert.Equal(3, forward.End(3));

        var table = new Utf16Offsets(Text);
        Assert.Equal(4, table.Start(6));
        Assert.Equal(1, table.Start(3));
        Assert.True(table.UsesTable);
        Assert.Equal(3, table.End(2));
        // Byte 7 is inside é.
        Assert.Equal(4, table.Start(7));
        Assert.Equal(5, table.End(7));
    }

    [Fact]
    public void Offsets_out_of_the_text_are_its_bounds()
    {
        var offsets = new Utf16Offsets(Text);
        Assert.Equal(0, offsets.Start(-1));
        Assert.Equal(5, offsets.End(100));
    }
}

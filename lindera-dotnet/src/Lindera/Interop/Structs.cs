using System.Runtime.InteropServices;

namespace Lindera.Interop;

/// <summary>A <c>LinderaStr</c>: <see cref="Len"/> bytes of UTF-8 at <see cref="Ptr"/>, without a NUL.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaStr
{
    public byte* Ptr;
    public nuint Len;
}

/// <summary>A <c>LinderaStrs</c>: <see cref="Len"/> strings at <see cref="Ptr"/>, lent by the object they were read from.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaStrs
{
    public LinderaStr* Ptr;
    public nuint Len;
}

/// <summary>A <c>LinderaFile</c>: the name of a file, and <see cref="ContentLen"/> bytes at <see cref="Content"/>.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaFile
{
    public LinderaStr Name;
    public byte* Content;
    public nuint ContentLen;
}

/// <summary>A <c>LinderaTokenDependency</c>.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LinderaTokenDependency
{
    public double Score;
    public uint Sentence;
    public uint Bunsetsu;
    public uint Head;
    public uint Role;
}

/// <summary>A <c>LinderaToken</c>.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaToken
{
    public LinderaStr Surface;
    public nuint ByteStart;
    public nuint ByteEnd;
    public nuint Position;
    public nuint PositionLength;
    public LinderaStr* Details;
    public nuint DetailsLen;
    public LinderaTokenDependency* Dependency;
    public uint WordId;
    public uint Flags;
}

/// <summary>A <c>LinderaTokens</c>: the tokens of a text, and the block of bytes their strings point into.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaTokens
{
    public LinderaToken* Tokens;
    public nuint Len;
    public LinderaStr Arena;
}

/// <summary>A <c>LinderaSurface</c>: a token without its details.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LinderaSurface
{
    public LinderaStr Surface;
    public nuint ByteStart;
    public nuint ByteEnd;
}

/// <summary>A <c>LinderaSurfaces</c>: the surfaces of a text.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaSurfaces
{
    public LinderaSurface* Surfaces;
    public nuint Len;
    public LinderaStr Arena;
}

/// <summary>A <c>LinderaNbestResult</c>: one of the N best tokenizations of a text.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LinderaNbestResult
{
    public LinderaTokens Tokens;
    public long Cost;
}

/// <summary>A <c>LinderaNbest</c>: the N best tokenizations of a text.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaNbest
{
    public LinderaNbestResult* Results;
    public nuint Len;
}

/// <summary>A <c>LinderaTokensBatch</c>: the tokens of several texts.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaTokensBatch
{
    public LinderaTokens* Texts;
    public nuint Len;
}

/// <summary>A <c>LinderaSurfacesBatch</c>: the surfaces of several texts.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaSurfacesBatch
{
    public LinderaSurfaces* Texts;
    public nuint Len;
}

/// <summary>A <c>LinderaNbestBatch</c>: the N best tokenizations of several texts.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaNbestBatch
{
    public LinderaNbest* Texts;
    public nuint Len;
}

/// <summary>A <c>LinderaUtf16Range</c>: where a token is in its text, in UTF-16 code units.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LinderaUtf16Range
{
    public nuint Start;
    public nuint End;
}

/// <summary>A <c>LinderaUtf16Tokens</c>: tokens, with one <see cref="LinderaUtf16Range"/> for each.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaUtf16Tokens
{
    public LinderaTokens Tokens;
    public LinderaUtf16Range* Ranges;
}

/// <summary>A <c>LinderaOffsetCorrection</c>: from where on the offsets of a filtered text are corrected by one difference.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LinderaOffsetCorrection
{
    public nuint Offset;
    public nuint Start;
    public nuint End;
}

/// <summary>A <c>LinderaOffsetCorrections</c>: the corrections of a filtered text, by their offsets.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaOffsetCorrections
{
    public LinderaOffsetCorrection* Corrections;
    public nuint Len;
}

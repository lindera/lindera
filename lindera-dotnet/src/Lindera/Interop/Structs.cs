using System.Runtime.InteropServices;

namespace Lindera.Interop;

/// <summary>A <c>LinderaStr</c>: <see cref="Len"/> bytes of UTF-8 at <see cref="Ptr"/>, without a NUL.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LinderaStr
{
    public byte* Ptr;
    public nuint Len;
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

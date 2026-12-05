using System.Runtime.InteropServices;

namespace Lindera.Interop;

// The objects of the C API that .NET owns. Each handle frees its object with
// the free function of the C API, once: when it is disposed, or by the
// garbage collector when its owner was not disposed. A handle that a call is
// using is freed when the last such call returns (SafeHandle counts them).
//
// The constructors without arguments are those the generated marshalling
// code calls for an `out` handle.

/// <summary>A <c>LinderaDictionary</c>.</summary>
internal sealed class DictionaryHandle : SafeHandle
{
    public DictionaryHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_dictionary_free(handle);
        return true;
    }
}

/// <summary>A <c>LinderaTokenizerBuilder</c>.</summary>
internal sealed class TokenizerBuilderHandle : SafeHandle
{
    public TokenizerBuilderHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_tokenizer_builder_free(handle);
        return true;
    }
}

/// <summary>A <c>LinderaTokenizer</c>.</summary>
internal sealed class TokenizerHandle : SafeHandle
{
    public TokenizerHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_tokenizer_free(handle);
        return true;
    }
}

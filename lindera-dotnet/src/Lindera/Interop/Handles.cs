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

/// <summary>A <c>LinderaCharacterFilter</c>.</summary>
internal sealed class CharacterFilterHandle : SafeHandle
{
    public CharacterFilterHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_character_filter_free(handle);
        return true;
    }
}

/// <summary>A <c>LinderaTokenFilter</c>.</summary>
internal sealed class TokenFilterHandle : SafeHandle
{
    public TokenFilterHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_token_filter_free(handle);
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

/// <summary>A <c>LinderaUserDictionary</c>.</summary>
internal sealed class UserDictionaryHandle : SafeHandle
{
    public UserDictionaryHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_user_dictionary_free(handle);
        return true;
    }
}

/// <summary>A <c>LinderaMode</c>, which a <see cref="Mode"/> makes for a call and disposes after it.</summary>
internal sealed class ModeHandle : SafeHandle
{
    public ModeHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_mode_free(handle);
        return true;
    }
}

/// <summary>A <c>LinderaPenalty</c>, which a <see cref="Penalty"/> makes for a call and disposes after it.</summary>
internal sealed class PenaltyHandle : SafeHandle
{
    public PenaltyHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_penalty_free(handle);
        return true;
    }
}

/// <summary>A <c>LinderaMetadata</c>.</summary>
internal sealed class MetadataHandle : SafeHandle
{
    public MetadataHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_metadata_free(handle);
        return true;
    }
}

/// <summary>A <c>LinderaSchema</c>.</summary>
internal sealed class SchemaHandle : SafeHandle
{
    public SchemaHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_schema_free(handle);
        return true;
    }
}

/// <summary>A <c>LinderaFieldDefinition</c>, which a <see cref="Schema"/> makes for a call and disposes after it.</summary>
internal sealed class FieldDefinitionHandle : SafeHandle
{
    public FieldDefinitionHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_field_definition_free(handle);
        return true;
    }
}

/// <summary>A <c>LinderaTrainerConfig</c>, which <see cref="Trainer.Train"/> makes for a call and disposes after it.</summary>
internal sealed class TrainerConfigHandle : SafeHandle
{
    public TrainerConfigHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_trainer_config_free(handle);
        return true;
    }
}

/// <summary>A <c>LinderaChunkerTrainerConfig</c>, which <see cref="Trainer.TrainChunker"/> makes for a call and disposes after it.</summary>
internal sealed class ChunkerTrainerConfigHandle : SafeHandle
{
    public ChunkerTrainerConfigHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_chunker_trainer_config_free(handle);
        return true;
    }
}

/// <summary>A <c>LinderaParserTrainerConfig</c>, which <see cref="Trainer.TrainParser"/> makes for a call and disposes after it.</summary>
internal sealed class ParserTrainerConfigHandle : SafeHandle
{
    public ParserTrainerConfigHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.lindera_parser_trainer_config_free(handle);
        return true;
    }
}

/// <summary>What the handles share.</summary>
internal static class Handles
{
    /// <summary>
    /// Runs a read of what the library lends from an object (its strings),
    /// with the object kept from being freed until the read is done: the
    /// handle of a call keeps it only while the call runs, and the strings
    /// are valid until it is freed.
    /// </summary>
    /// <exception cref="ObjectDisposedException">The handle was disposed.</exception>
    internal static T Hold<T>(this SafeHandle handle, Func<T> read)
    {
        bool added = false;
        try
        {
            handle.DangerousAddRef(ref added);
            return read();
        }
        finally
        {
            if (added)
            {
                handle.DangerousRelease();
            }
        }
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

using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

[assembly: DisableRuntimeMarshalling]

namespace Lindera.Interop;

/// <summary>
/// The functions of the C API (lindera.h), declared with source-generated
/// P/Invoke. Each declaration has the name of the C function, and the types of
/// the header: a <c>bool</c> of C is a <see cref="byte"/>, a <c>size_t</c> a
/// <see cref="nuint"/>, and an object a <see cref="SafeHandle"/> where the
/// declaration takes or gives one that .NET owns.
/// </summary>
internal static unsafe partial class Native
{
    /// <summary>The name of the library: liblindera.so, liblindera.dylib or lindera.dll.</summary>
    internal const string Library = "lindera";

    /// <summary>The interface of the C API this layer is written for (<c>LINDERA_ABI_VERSION</c>).</summary>
    internal const uint AbiVersion = 1;

    /// <summary>The value of <c>LINDERA_NO_HEAD</c>: the head of the last bunsetsu of a sentence.</summary>
    internal const uint NoHead = uint.MaxValue;

    /// <summary>The bit of <c>LINDERA_TOKEN_FLAG_UNKNOWN</c> in <see cref="LinderaToken.Flags"/>.</summary>
    internal const uint TokenFlagUnknown = 1;

    static Native() => LibraryResolver.Register();

    // ── The library ──────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial byte* lindera_version();

    [LibraryImport(Library)]
    internal static partial uint lindera_version_number();

    [LibraryImport(Library)]
    internal static partial uint lindera_abi_version();

    [LibraryImport(Library)]
    internal static partial byte lindera_has_feature(byte* name, nuint nameLen);

    [LibraryImport(Library)]
    internal static partial byte* lindera_status_name(uint status);

    [LibraryImport(Library)]
    internal static partial byte* lindera_bunsetsu_role_name(uint role);

    // ── Errors ───────────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_error_message(nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_error_free(nint error);

    // ── Dictionaries ─────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint lindera_dictionary_load(byte* uri, nuint uriLen, out DictionaryHandle dictionary, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_dictionary_free(nint dictionary);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_dictionary_metadata_name(DictionaryHandle dictionary);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_dictionary_metadata_encoding(DictionaryHandle dictionary);

    // ── The builder ──────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_new(out TokenizerBuilderHandle builder, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_from_file(byte* path, nuint pathLen, out TokenizerBuilderHandle builder, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_tokenizer_builder_free(nint builder);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_dictionary(TokenizerBuilderHandle builder, byte* uri, nuint uriLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_user_dictionary(TokenizerBuilderHandle builder, byte* uri, nuint uriLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_space_penalty(TokenizerBuilderHandle builder, byte* json, nuint jsonLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_keep_whitespace(TokenizerBuilderHandle builder, byte keep, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_skip_whitespace(TokenizerBuilderHandle builder, byte skip, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_reset_skip_whitespace(TokenizerBuilderHandle builder, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_break_characters(TokenizerBuilderHandle builder, byte* characters, nuint charactersLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_reset_break_characters(TokenizerBuilderHandle builder, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_append_character_filter(TokenizerBuilderHandle builder, byte* kind, nuint kindLen, byte* argsJson, nuint argsJsonLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_append_token_filter(TokenizerBuilderHandle builder, byte* kind, nuint kindLen, byte* argsJson, nuint argsJsonLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_build(TokenizerBuilderHandle builder, out TokenizerHandle tokenizer, out nint error);

    // ── Tokenizers ───────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_clone(TokenizerHandle tokenizer, out TokenizerHandle copy, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_tokenizer_free(nint tokenizer);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_tokenize(TokenizerHandle tokenizer, byte* text, nuint textLen, out nint result, LinderaTokens* tokens, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_result_free(nint result);
}

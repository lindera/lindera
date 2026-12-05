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

    // ── User dictionaries ────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint lindera_user_dictionary_load_for(byte* uri, nuint uriLen, DictionaryHandle dictionary, out UserDictionaryHandle userDictionary, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_user_dictionary_free(nint userDictionary);

    // ── Modes and penalties ──────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial PenaltyHandle lindera_penalty_new();

    [LibraryImport(Library)]
    internal static partial void lindera_penalty_free(nint penalty);

    [LibraryImport(Library)]
    internal static partial nuint lindera_penalty_kanji_penalty_length_threshold(PenaltyHandle penalty);

    [LibraryImport(Library)]
    internal static partial int lindera_penalty_kanji_penalty_length_penalty(PenaltyHandle penalty);

    [LibraryImport(Library)]
    internal static partial nuint lindera_penalty_other_penalty_length_threshold(PenaltyHandle penalty);

    [LibraryImport(Library)]
    internal static partial int lindera_penalty_other_penalty_length_penalty(PenaltyHandle penalty);

    [LibraryImport(Library)]
    internal static partial uint lindera_penalty_set_kanji_penalty_length_threshold(PenaltyHandle penalty, nuint threshold, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_penalty_set_kanji_penalty_length_penalty(PenaltyHandle penalty, int cost, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_penalty_set_other_penalty_length_threshold(PenaltyHandle penalty, nuint threshold, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_penalty_set_other_penalty_length_penalty(PenaltyHandle penalty, int cost, out nint error);

    [LibraryImport(Library)]
    internal static partial ModeHandle lindera_mode_normal();

    [LibraryImport(Library)]
    internal static partial ModeHandle lindera_mode_decompose(PenaltyHandle penalty);

    /// <summary><c>lindera_mode_decompose</c> with no penalty: the decompose mode with the default one.</summary>
    [LibraryImport(Library, EntryPoint = "lindera_mode_decompose")]
    internal static partial ModeHandle lindera_mode_decompose_default(nint noPenalty);

    [LibraryImport(Library)]
    internal static partial uint lindera_mode_from_str(byte* name, nuint nameLen, out ModeHandle mode, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_mode_free(nint mode);

    [LibraryImport(Library)]
    internal static partial byte* lindera_mode_name(ModeHandle mode);

    [LibraryImport(Library)]
    internal static partial PenaltyHandle lindera_mode_penalty(ModeHandle mode);

    [LibraryImport(Library)]
    internal static partial byte lindera_mode_is_normal(ModeHandle mode);

    [LibraryImport(Library)]
    internal static partial byte lindera_mode_is_decompose(ModeHandle mode);

    [LibraryImport(Library)]
    internal static partial byte lindera_mode_equals(ModeHandle a, ModeHandle b);

    // ── The builder ──────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_mode(TokenizerBuilderHandle builder, ModeHandle mode, out nint error);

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
    internal static partial uint lindera_tokenizer_new(DictionaryHandle dictionary, ModeHandle mode, UserDictionaryHandle userDictionary, byte* spacePenaltyJson, nuint spacePenaltyJsonLen, out TokenizerHandle tokenizer, out nint error);

    /// <summary><c>lindera_tokenizer_new</c> without a user dictionary (null).</summary>
    [LibraryImport(Library, EntryPoint = "lindera_tokenizer_new")]
    internal static partial uint lindera_tokenizer_new_without_user_dictionary(DictionaryHandle dictionary, ModeHandle mode, nint noUserDictionary, byte* spacePenaltyJson, nuint spacePenaltyJsonLen, out TokenizerHandle tokenizer, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_tokenize_surfaces(TokenizerHandle tokenizer, byte* text, nuint textLen, out nint result, LinderaSurfaces* surfaces, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_tokenize_nbest(TokenizerHandle tokenizer, byte* text, nuint textLen, nuint n, byte unique, long* costThreshold, out nint result, LinderaNbest* nbest, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_tokenize_batch(TokenizerHandle tokenizer, LinderaStr* texts, nuint textsLen, nuint maxThreads, out nint result, LinderaTokensBatch* batch, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_tokenize_surfaces_batch(TokenizerHandle tokenizer, LinderaStr* texts, nuint textsLen, nuint maxThreads, out nint result, LinderaSurfacesBatch* batch, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_tokenize_nbest_batch(TokenizerHandle tokenizer, LinderaStr* texts, nuint textsLen, nuint n, byte unique, long* costThreshold, nuint maxThreads, out nint result, LinderaNbestBatch* batch, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_clone(TokenizerHandle tokenizer, out TokenizerHandle copy, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_tokenizer_free(nint tokenizer);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_tokenize(TokenizerHandle tokenizer, byte* text, nuint textLen, out nint result, LinderaTokens* tokens, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_result_free(nint result);
}

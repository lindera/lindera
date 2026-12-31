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
    internal const uint AbiVersion = 2;

    /// <summary>The value of <c>LINDERA_NO_HEAD</c>: the head of the last bunsetsu of a sentence.</summary>
    internal const uint NoHead = uint.MaxValue;

    /// <summary>The value of <c>LINDERA_NO_OFFSET</c>: the UTF-8 offsets of a token that has none.</summary>
    internal static readonly nuint NoOffset = nuint.MaxValue;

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
    internal static partial uint lindera_dictionary_load_from_bytes(LinderaFile* files, nuint filesLen, out DictionaryHandle dictionary, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_dictionary_free(nint dictionary);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_dictionary_metadata_name(DictionaryHandle dictionary);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_dictionary_metadata_encoding(DictionaryHandle dictionary);

    [LibraryImport(Library)]
    internal static partial MetadataHandle lindera_dictionary_metadata(DictionaryHandle dictionary);

    [LibraryImport(Library)]
    internal static partial uint lindera_dictionary_build(byte* inputDir, nuint inputDirLen, byte* outputDir, nuint outputDirLen, MetadataHandle metadata, byte* contextIdFreq, nuint contextIdFreqLen, out nint error);

    // ── User dictionaries ────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint lindera_user_dictionary_load(byte* uri, nuint uriLen, MetadataHandle metadata, out UserDictionaryHandle userDictionary, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_user_dictionary_load_for(byte* uri, nuint uriLen, DictionaryHandle dictionary, out UserDictionaryHandle userDictionary, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_user_dictionary_load_from_bytes(byte* csv, nuint csvLen, MetadataHandle metadata, out UserDictionaryHandle userDictionary, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_user_dictionary_load_from_bytes_for(byte* csv, nuint csvLen, DictionaryHandle dictionary, out UserDictionaryHandle userDictionary, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_user_dictionary_load_bin_from_bytes(byte* bytes, nuint bytesLen, out UserDictionaryHandle userDictionary, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_user_dictionary_free(nint userDictionary);

    [LibraryImport(Library)]
    internal static partial uint lindera_user_dictionary_build(byte* inputFile, nuint inputFileLen, byte* outputFile, nuint outputFileLen, MetadataHandle metadata, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_user_dictionary_build_for(byte* inputFile, nuint inputFileLen, byte* outputFile, nuint outputFileLen, DictionaryHandle dictionary, out nint error);

    // ── Metadata ─────────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial MetadataHandle lindera_metadata_new();

    [LibraryImport(Library)]
    internal static partial uint lindera_metadata_from_json_file(byte* path, nuint pathLen, out MetadataHandle metadata, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_metadata_free(nint metadata);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_metadata_name(MetadataHandle metadata);

    [LibraryImport(Library)]
    internal static partial uint lindera_metadata_set_name(MetadataHandle metadata, byte* name, nuint nameLen, out nint error);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_metadata_encoding(MetadataHandle metadata);

    [LibraryImport(Library)]
    internal static partial uint lindera_metadata_set_encoding(MetadataHandle metadata, byte* encoding, nuint encodingLen, out nint error);

    [LibraryImport(Library)]
    internal static partial short lindera_metadata_default_word_cost(MetadataHandle metadata);

    [LibraryImport(Library)]
    internal static partial uint lindera_metadata_set_default_word_cost(MetadataHandle metadata, short cost, out nint error);

    [LibraryImport(Library)]
    internal static partial ushort lindera_metadata_default_left_context_id(MetadataHandle metadata);

    [LibraryImport(Library)]
    internal static partial uint lindera_metadata_set_default_left_context_id(MetadataHandle metadata, ushort id, out nint error);

    [LibraryImport(Library)]
    internal static partial ushort lindera_metadata_default_right_context_id(MetadataHandle metadata);

    [LibraryImport(Library)]
    internal static partial uint lindera_metadata_set_default_right_context_id(MetadataHandle metadata, ushort id, out nint error);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_metadata_default_field_value(MetadataHandle metadata);

    [LibraryImport(Library)]
    internal static partial uint lindera_metadata_set_default_field_value(MetadataHandle metadata, byte* value, nuint valueLen, out nint error);

    [LibraryImport(Library)]
    internal static partial byte lindera_metadata_flexible_csv(MetadataHandle metadata);

    [LibraryImport(Library)]
    internal static partial uint lindera_metadata_set_flexible_csv(MetadataHandle metadata, byte flexibleCsv, out nint error);

    [LibraryImport(Library)]
    internal static partial byte lindera_metadata_skip_invalid_cost_or_id(MetadataHandle metadata);

    [LibraryImport(Library)]
    internal static partial uint lindera_metadata_set_skip_invalid_cost_or_id(MetadataHandle metadata, byte skip, out nint error);

    [LibraryImport(Library)]
    internal static partial SchemaHandle lindera_metadata_dictionary_schema(MetadataHandle metadata);

    [LibraryImport(Library)]
    internal static partial uint lindera_metadata_set_dictionary_schema(MetadataHandle metadata, SchemaHandle schema, out nint error);

    [LibraryImport(Library)]
    internal static partial SchemaHandle lindera_metadata_user_dictionary_schema(MetadataHandle metadata);

    [LibraryImport(Library)]
    internal static partial uint lindera_metadata_set_user_dictionary_schema(MetadataHandle metadata, SchemaHandle schema, out nint error);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_metadata_space_penalty_json(MetadataHandle metadata);

    // ── Schemas and fields ───────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint lindera_schema_new(LinderaStr* fields, nuint fieldsLen, out SchemaHandle schema, out nint error);

    [LibraryImport(Library)]
    internal static partial SchemaHandle lindera_schema_default();

    [LibraryImport(Library)]
    internal static partial void lindera_schema_free(nint schema);

    [LibraryImport(Library)]
    internal static partial nuint lindera_schema_field_count(SchemaHandle schema);

    [LibraryImport(Library)]
    internal static partial LinderaStrs lindera_schema_fields(SchemaHandle schema);

    [LibraryImport(Library)]
    internal static partial LinderaStrs lindera_schema_custom_fields(SchemaHandle schema);

    [LibraryImport(Library)]
    internal static partial byte lindera_schema_field_index(SchemaHandle schema, byte* name, nuint nameLen, nuint* index);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_schema_field_name(SchemaHandle schema, nuint index);

    [LibraryImport(Library)]
    internal static partial FieldDefinitionHandle lindera_schema_field_by_name(SchemaHandle schema, byte* name, nuint nameLen);

    [LibraryImport(Library)]
    internal static partial uint lindera_schema_validate_record(SchemaHandle schema, LinderaStr* record, nuint recordLen, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_field_definition_free(nint fieldDefinition);

    [LibraryImport(Library)]
    internal static partial nuint lindera_field_definition_index(FieldDefinitionHandle fieldDefinition);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_field_definition_name(FieldDefinitionHandle fieldDefinition);

    [LibraryImport(Library)]
    internal static partial uint lindera_field_definition_field_type(FieldDefinitionHandle fieldDefinition);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_field_definition_description(FieldDefinitionHandle fieldDefinition);

    [LibraryImport(Library)]
    internal static partial byte* lindera_field_type_name(uint fieldType);

    // ── Training ─────────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial TrainerConfigHandle lindera_trainer_config_new();

    [LibraryImport(Library)]
    internal static partial void lindera_trainer_config_free(nint config);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_seed(TrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_corpus(TrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_char_def(TrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_unk_def(TrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_feature_def(TrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_rewrite_def(TrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_output(TrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_lambda(TrainerConfigHandle config, double lambda, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_max_iter(TrainerConfigHandle config, ulong maxIter, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_max_threads(TrainerConfigHandle config, nuint maxThreads, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_regularization(TrainerConfigHandle config, byte* name, nuint nameLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_elastic_net_l1_ratio(TrainerConfigHandle config, double ratio, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_config_set_eta(TrainerConfigHandle config, double eta, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_train(TrainerConfigHandle config, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_trainer_export(byte* model, nuint modelLen, byte* outputDir, nuint outputDirLen, byte* metadata, nuint metadataLen, out nint error);

    // ── Training a dependency model ──────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial ChunkerTrainerConfigHandle lindera_chunker_trainer_config_new();

    [LibraryImport(Library)]
    internal static partial void lindera_chunker_trainer_config_free(nint config);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_config_set_input(ChunkerTrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_config_set_output(ChunkerTrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_config_set_template(ChunkerTrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_config_set_dictionary(ChunkerTrainerConfigHandle config, byte* name, nuint nameLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_config_set_columns(ChunkerTrainerConfigHandle config, byte* columns, nuint columnsLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_config_set_regularization(ChunkerTrainerConfigHandle config, byte* name, nuint nameLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_config_set_lambda(ChunkerTrainerConfigHandle config, double lambda, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_config_set_max_iterations(ChunkerTrainerConfigHandle config, ulong maxIterations, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_config_set_eta(ChunkerTrainerConfigHandle config, double eta, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_config_set_threads(ChunkerTrainerConfigHandle config, nuint threads, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_config_set_sentences_only(ChunkerTrainerConfigHandle config, byte sentencesOnly, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_chunker_trainer_train(ChunkerTrainerConfigHandle config, out nint error);

    [LibraryImport(Library)]
    internal static partial ParserTrainerConfigHandle lindera_parser_trainer_config_new();

    [LibraryImport(Library)]
    internal static partial void lindera_parser_trainer_config_free(nint config);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_input(ParserTrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_output(ParserTrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_chunker(ParserTrainerConfigHandle config, byte* path, nuint pathLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_dictionary(ParserTrainerConfigHandle config, byte* name, nuint nameLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_features(ParserTrainerConfigHandle config, byte* features, nuint featuresLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_algorithm(ParserTrainerConfigHandle config, byte* name, nuint nameLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_cost(ParserTrainerConfigHandle config, double cost, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_iterations(ParserTrainerConfigHandle config, uint iterations, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_averaged(ParserTrainerConfigHandle config, byte averaged, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_pairs(ParserTrainerConfigHandle config, byte* name, nuint nameLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_min_support(ParserTrainerConfigHandle config, uint minSupport, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_bits(ParserTrainerConfigHandle config, uint bits, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_min_count(ParserTrainerConfigHandle config, uint minCount, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_pair_threshold(ParserTrainerConfigHandle config, double pairThreshold, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_quantization(ParserTrainerConfigHandle config, byte* name, nuint nameLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_config_set_seed(ParserTrainerConfigHandle config, ulong seed, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_parser_trainer_train(ParserTrainerConfigHandle config, out nint error);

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

    // ── Filters ──────────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint lindera_character_filter_new(byte* kind, nuint kindLen, byte* argsJson, nuint argsJsonLen, out CharacterFilterHandle filter, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_character_filter_free(nint filter);

    [LibraryImport(Library)]
    internal static partial uint lindera_character_filter_apply(CharacterFilterHandle filter, byte* text, nuint textLen, out nint filteredText, out nint error);

    [LibraryImport(Library)]
    internal static partial LinderaStr lindera_filtered_text_text(nint filteredText);

    [LibraryImport(Library)]
    internal static partial uint lindera_filtered_text_corrections_utf16(nint filteredText, byte* original, nuint originalLen, LinderaOffsetCorrections* corrections, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_filtered_text_free(nint filteredText);

    [LibraryImport(Library)]
    internal static partial uint lindera_token_filter_new(byte* kind, nuint kindLen, byte* argsJson, nuint argsJsonLen, out TokenFilterHandle filter, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_token_filter_free(nint filter);

    [LibraryImport(Library)]
    internal static partial uint lindera_token_filter_apply_utf16(TokenFilterHandle filter, LinderaToken* tokens, LinderaUtf16Range* ranges, nuint tokensLen, DictionaryHandle dictionary, out nint result, LinderaUtf16Tokens* filtered, out nint error);

    // ── The builder ──────────────────────────────────────────────────────

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_mode(TokenizerBuilderHandle builder, ModeHandle mode, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_new(out TokenizerBuilderHandle builder, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_from_file(byte* path, nuint pathLen, out TokenizerBuilderHandle builder, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_from_config(byte* configJson, nuint configJsonLen, out TokenizerBuilderHandle builder, out nint error);

    [LibraryImport(Library)]
    internal static partial void lindera_tokenizer_builder_free(nint builder);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_dictionary(TokenizerBuilderHandle builder, byte* uri, nuint uriLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_user_dictionary(TokenizerBuilderHandle builder, byte* uri, nuint uriLen, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_dictionary_instance(TokenizerBuilderHandle builder, DictionaryHandle dictionary, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_set_user_dictionary_instance(TokenizerBuilderHandle builder, UserDictionaryHandle userDictionary, out nint error);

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
    internal static partial uint lindera_tokenizer_builder_append_character_filter_instance(TokenizerBuilderHandle builder, CharacterFilterHandle filter, out nint error);

    [LibraryImport(Library)]
    internal static partial uint lindera_tokenizer_builder_append_token_filter_instance(TokenizerBuilderHandle builder, TokenFilterHandle filter, out nint error);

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

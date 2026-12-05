using System.Globalization;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using Lindera.Interop;

namespace Lindera.Tests;

/// <summary>
/// The package and the C API agree: every function of the C API
/// (lindera-c/abi/symbols.txt) is declared by the package, or listed here
/// with the reason it is not, and every constant of the header has its
/// value in the package. A function or a constant the C API gains fails the
/// test until the package has it or lists it.
/// </summary>
public partial class CApiTests
{
    /// <summary>The functions the package does not call, with the reason.</summary>
    private static readonly Dictionary<string, string> NotUsed = new()
    {
        ["lindera_error_status"] = "the status a function returns is the kind; the error is read for its message alone",
        ["lindera_field_definition_new"] = "a schema is made from its field names; a field definition is read from a schema, never made",
    };

    /// <summary>The functions the package does not declare yet: pull requests 2 to 4 of Issue 1541 wrap them, and empty the list.</summary>
    private static readonly HashSet<string> NotYetWrapped =
    [
        "lindera_dictionary_build", "lindera_dictionary_metadata",
        "lindera_field_definition_description", "lindera_field_definition_field_type", "lindera_field_definition_free",
        "lindera_field_definition_index", "lindera_field_definition_name", "lindera_field_type_name",
        "lindera_metadata_default_field_value", "lindera_metadata_default_left_context_id", "lindera_metadata_default_right_context_id",
        "lindera_metadata_default_word_cost", "lindera_metadata_dictionary_schema", "lindera_metadata_encoding",
        "lindera_metadata_flexible_csv", "lindera_metadata_free", "lindera_metadata_from_json_file", "lindera_metadata_name",
        "lindera_metadata_new", "lindera_metadata_set_default_field_value", "lindera_metadata_set_default_left_context_id",
        "lindera_metadata_set_default_right_context_id", "lindera_metadata_set_default_word_cost", "lindera_metadata_set_dictionary_schema",
        "lindera_metadata_set_encoding", "lindera_metadata_set_flexible_csv", "lindera_metadata_set_name",
        "lindera_metadata_set_skip_invalid_cost_or_id", "lindera_metadata_set_user_dictionary_schema", "lindera_metadata_skip_invalid_cost_or_id",
        "lindera_metadata_space_penalty_json", "lindera_metadata_user_dictionary_schema",
        "lindera_mode_decompose", "lindera_mode_equals", "lindera_mode_free", "lindera_mode_from_str", "lindera_mode_is_decompose",
        "lindera_mode_is_normal", "lindera_mode_name", "lindera_mode_normal", "lindera_mode_penalty",
        "lindera_penalty_free", "lindera_penalty_kanji_penalty_length_penalty", "lindera_penalty_kanji_penalty_length_threshold",
        "lindera_penalty_new", "lindera_penalty_other_penalty_length_penalty", "lindera_penalty_other_penalty_length_threshold",
        "lindera_penalty_set_kanji_penalty_length_penalty", "lindera_penalty_set_kanji_penalty_length_threshold",
        "lindera_penalty_set_other_penalty_length_penalty", "lindera_penalty_set_other_penalty_length_threshold",
        "lindera_schema_custom_fields", "lindera_schema_default", "lindera_schema_field_by_name", "lindera_schema_field_count",
        "lindera_schema_field_index", "lindera_schema_field_name", "lindera_schema_fields", "lindera_schema_free", "lindera_schema_new",
        "lindera_schema_validate_record",
        "lindera_tokenizer_builder_set_mode", "lindera_tokenizer_new", "lindera_tokenizer_tokenize_batch", "lindera_tokenizer_tokenize_nbest",
        "lindera_tokenizer_tokenize_nbest_batch", "lindera_tokenizer_tokenize_surfaces", "lindera_tokenizer_tokenize_surfaces_batch",
        "lindera_trainer_config_free", "lindera_trainer_config_new", "lindera_trainer_config_set_char_def", "lindera_trainer_config_set_corpus",
        "lindera_trainer_config_set_elastic_net_l1_ratio", "lindera_trainer_config_set_eta", "lindera_trainer_config_set_feature_def",
        "lindera_trainer_config_set_lambda", "lindera_trainer_config_set_max_iter", "lindera_trainer_config_set_max_threads",
        "lindera_trainer_config_set_output", "lindera_trainer_config_set_regularization", "lindera_trainer_config_set_rewrite_def",
        "lindera_trainer_config_set_seed", "lindera_trainer_config_set_unk_def", "lindera_trainer_export", "lindera_trainer_train",
        "lindera_user_dictionary_build", "lindera_user_dictionary_build_for", "lindera_user_dictionary_free", "lindera_user_dictionary_load",
        "lindera_user_dictionary_load_for",
    ];

    /// <summary>The constants of the header, and their values in the package; null for one the package does not need, with the reason in the comment.</summary>
    private static readonly Dictionary<string, ulong?> Constants = new()
    {
        ["LINDERA_NO_HEAD"] = Native.NoHead,
        ["LINDERA_TOKEN_FLAG_UNKNOWN"] = Native.TokenFlagUnknown,
        ["LINDERA_VERSION_MAJOR"] = (ulong)LinderaLibrary.PackageVersion.Major,
        ["LINDERA_VERSION_MINOR"] = (ulong)LinderaLibrary.PackageVersion.Minor,
        ["LINDERA_VERSION_PATCH"] = (ulong)LinderaLibrary.PackageVersion.Build,
        ["LINDERA_ABI_VERSION"] = Native.AbiVersion,
        // A success is no exception.
        ["LINDERA_STATUS_OK"] = null,
        ["LINDERA_STATUS_INVALID_ARGUMENT"] = (ulong)LinderaErrorKind.InvalidArgument,
        ["LINDERA_STATUS_DICTIONARY"] = (ulong)LinderaErrorKind.Dictionary,
        ["LINDERA_STATUS_BUILD"] = (ulong)LinderaErrorKind.Build,
        ["LINDERA_STATUS_IO"] = (ulong)LinderaErrorKind.IO,
        ["LINDERA_STATUS_PARSE"] = (ulong)LinderaErrorKind.Parse,
        ["LINDERA_STATUS_VALIDATION"] = (ulong)LinderaErrorKind.Validation,
        ["LINDERA_STATUS_RUNTIME"] = (ulong)LinderaErrorKind.Runtime,
        ["LINDERA_STATUS_PANIC"] = (ulong)LinderaErrorKind.Panic,
        ["LINDERA_BUNSETSU_ROLE_HEAD"] = (ulong)BunsetsuRole.Head,
        ["LINDERA_BUNSETSU_ROLE_FUNCTION"] = (ulong)BunsetsuRole.Function,
        ["LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION"] = (ulong)BunsetsuRole.HeadFunction,
        ["LINDERA_BUNSETSU_ROLE_OTHER"] = (ulong)BunsetsuRole.Other,
        // Pull request 3 of Issue 1541 has the field types.
        ["LINDERA_FIELD_TYPE_SURFACE"] = null,
        ["LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID"] = null,
        ["LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID"] = null,
        ["LINDERA_FIELD_TYPE_COST"] = null,
        ["LINDERA_FIELD_TYPE_CUSTOM"] = null,
    };

    private static HashSet<string> FunctionsOfTheCApi()
    {
        var names = File.ReadAllLines(TestSupport.RepositoryFile("lindera-c", "abi", "symbols.txt"))
            .Select(l => l.Trim())
            .Where(l => l.Length > 0 && !l.StartsWith('#'))
            .ToHashSet(StringComparer.Ordinal);
        Assert.True(names.Count >= 100, $"symbols.txt lists {names.Count} functions");
        return names;
    }

    /// <summary>The entry points the package declares: the P/Invoke methods the source generator made for <see cref="Native"/>.</summary>
    private static HashSet<string> FunctionsOfThePackage() =>
        typeof(Native)
            .GetMethods(BindingFlags.NonPublic | BindingFlags.Public | BindingFlags.Static | BindingFlags.DeclaredOnly)
            .Where(m => m.Attributes.HasFlag(MethodAttributes.PinvokeImpl))
            .Select(m => m.GetCustomAttribute<DllImportAttribute>()!.EntryPoint ?? m.Name)
            .ToHashSet(StringComparer.Ordinal);

    [Fact]
    public void Every_function_of_the_C_API_is_declared_or_listed()
    {
        HashSet<string> c = FunctionsOfTheCApi();
        HashSet<string> declared = FunctionsOfThePackage();

        Assert.True(declared.Count >= 30, $"the package declares {declared.Count} functions");
        Assert.Empty(declared.Except(c));
        Assert.Empty(c.Except(declared).Except(NotUsed.Keys).Except(NotYetWrapped));
        // A stale entry of a list fails too.
        Assert.Empty(NotUsed.Keys.Except(c));
        Assert.Empty(NotUsed.Keys.Intersect(declared));
        Assert.Empty(NotYetWrapped.Except(c));
        Assert.Empty(NotYetWrapped.Intersect(declared));
    }

    [GeneratedRegex(@"^#define (LINDERA_\w+) (\S+)", RegexOptions.Multiline)]
    private static partial Regex Define();

    [Fact]
    public void Every_constant_of_the_header_has_its_value_in_the_package()
    {
        string header = File.ReadAllText(TestSupport.RepositoryFile("lindera-c", "include", "lindera.h"));
        var defines = Define().Matches(header)
            .Where(m => m.Groups[1].Value != "LINDERA_H")
            .ToDictionary(m => m.Groups[1].Value, m => m.Groups[2].Value, StringComparer.Ordinal);
        Assert.True(defines.Count >= 20, $"the header defines {defines.Count} constants");

        Assert.Equal(defines.Keys.Order(StringComparer.Ordinal), Constants.Keys.Order(StringComparer.Ordinal));
        foreach ((string name, ulong? value) in Constants)
        {
            if (value is null)
            {
                continue;
            }
            string text = defines[name];
            ulong expected = text == "UINT32_MAX" ? uint.MaxValue : ulong.Parse(text, CultureInfo.InvariantCulture);
            Assert.True(expected == value, $"{name} is {text} in the header and {value} in the package");
        }
    }
}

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
        ["lindera_chunker_trainer_config_free"] = "the package does not train a dependency model yet: the pull request of #1544 for C# adds it",
        ["lindera_chunker_trainer_config_new"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_reset_lambda"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_set_columns"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_set_dictionary"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_set_eta"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_set_input"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_set_lambda"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_set_max_iterations"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_set_output"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_set_regularization"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_set_sentences_only"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_set_template"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_config_set_threads"] = "as lindera_chunker_trainer_config_free",
        ["lindera_chunker_trainer_train"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_free"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_new"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_reset_cost"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_algorithm"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_averaged"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_bits"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_chunker"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_cost"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_dictionary"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_features"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_input"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_iterations"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_min_count"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_min_support"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_output"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_pair_threshold"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_pairs"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_quantization"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_config_set_seed"] = "as lindera_chunker_trainer_config_free",
        ["lindera_parser_trainer_train"] = "as lindera_chunker_trainer_config_free",
    };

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
        ["LINDERA_FIELD_TYPE_SURFACE"] = (ulong)FieldType.Surface,
        ["LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID"] = (ulong)FieldType.LeftContextId,
        ["LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID"] = (ulong)FieldType.RightContextId,
        ["LINDERA_FIELD_TYPE_COST"] = (ulong)FieldType.Cost,
        ["LINDERA_FIELD_TYPE_CUSTOM"] = (ulong)FieldType.Custom,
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

        Assert.True(declared.Count >= 100, $"the package declares {declared.Count} functions");
        Assert.Empty(declared.Except(c));
        Assert.Empty(c.Except(declared).Except(NotUsed.Keys));
        // A stale entry of a list fails too.
        Assert.Empty(NotUsed.Keys.Except(c));
        Assert.Empty(NotUsed.Keys.Intersect(declared));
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

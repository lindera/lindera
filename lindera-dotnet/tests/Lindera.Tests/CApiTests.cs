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
        ["lindera_chunker_trainer_config_reset_lambda"] = "the settings of a training are made for each call, so a property that is not set is the default, which needs no reset",
        ["lindera_parser_trainer_config_reset_cost"] = "as lindera_chunker_trainer_config_reset_lambda",
        ["lindera_filtered_text_correct_start_offset"] = "a FilteredText corrects offsets by the table of lindera_filtered_text_corrections_utf16, which it has a copy of",
        ["lindera_filtered_text_correct_end_offset"] = "as lindera_filtered_text_correct_start_offset",
        ["lindera_filtered_text_corrections"] = "the table counts bytes; that of lindera_filtered_text_corrections_utf16 counts what a .NET string does",
        ["lindera_token_filter_apply"] = "the offsets of a token are those of a .NET string, which lindera_token_filter_apply_utf16 takes",
        ["lindera_dictionary_load_from_bytes"] = "the package does not load a dictionary from memory yet (#1744)",
        ["lindera_user_dictionary_load_from_bytes"] = "as lindera_dictionary_load_from_bytes",
        ["lindera_user_dictionary_load_from_bytes_for"] = "as lindera_dictionary_load_from_bytes",
        ["lindera_user_dictionary_load_bin_from_bytes"] = "as lindera_dictionary_load_from_bytes",
    };

    /// <summary>The constants of the header, and their values in the package; null for one the package does not need, with the reason in the comment.</summary>
    private static readonly Dictionary<string, ulong?> Constants = new()
    {
        ["LINDERA_NO_HEAD"] = Native.NoHead,
        ["LINDERA_NO_OFFSET"] = Native.NoOffset,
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
            ulong expected = text switch
            {
                "UINT32_MAX" => uint.MaxValue,
                "~(size_t)0" => nuint.MaxValue,
                _ => ulong.Parse(text, CultureInfo.InvariantCulture),
            };
            Assert.True(expected == value, $"{name} is {text} in the header and {value} in the package");
        }
    }
}

using System.Runtime.InteropServices;

namespace Lindera.Tests;

/// <summary>A collection of tests that run alone: they change the environment of the process.</summary>
[CollectionDefinition(nameof(ChangesTheEnvironment), DisableParallelization = true)]
public sealed class ChangesTheEnvironment;

/// <summary>
/// A builder from a configuration does not read the file that the environment
/// names (#1721), which <c>new TokenizerBuilder()</c> reads.
/// </summary>
[Collection(nameof(ChangesTheEnvironment))]
public sealed partial class FromConfigEnvironmentTests : IDisposable
{
    private static readonly string[] Variables = ["LINDERA_CONFIG_FILE", "LINDERA_CONFIG_PATH"];

    private readonly string?[] before = [.. Variables.Select(Environment.GetEnvironmentVariable)];

    public FromConfigEnvironmentTests()
    {
        // The variables of the shell that runs the tests do not reach them.
        foreach (string name in Variables)
        {
            Set(name, null);
        }
    }

    public void Dispose()
    {
        foreach ((string name, string? value) in Variables.Zip(before))
        {
            Set(name, value);
        }
    }

    [LibraryImport("libc", EntryPoint = "setenv", StringMarshalling = StringMarshalling.Utf8)]
    [DefaultDllImportSearchPaths(DllImportSearchPath.SafeDirectories)]
    private static partial int SetVariable(string name, string value, int overwrite);

    [LibraryImport("libc", EntryPoint = "unsetenv", StringMarshalling = StringMarshalling.Utf8)]
    [DefaultDllImportSearchPaths(DllImportSearchPath.SafeDirectories)]
    private static partial int UnsetVariable(string name);

    /// <summary>
    /// Sets a variable where the native library reads it. Except on Windows,
    /// <see cref="Environment.SetEnvironmentVariable(string, string)"/>
    /// changes only a copy that .NET has.
    /// </summary>
    private static void Set(string name, string? value)
    {
        if (OperatingSystem.IsWindows())
        {
            Environment.SetEnvironmentVariable(name, value);
        }
        else
        {
            Assert.Equal(0, value is null ? UnsetVariable(name) : SetVariable(name, value, 1));
        }
    }

    [Theory]
    [InlineData("LINDERA_CONFIG_FILE")]
    [InlineData("LINDERA_CONFIG_PATH")]
    public void It_does_not_read_the_file_the_environment_names(string variable)
    {
        Assert.Equal(["a"], FromConfigTests.Surfaces(new TokenizerBuilder()));
        Set(variable, TestSupport.RepositoryFile("lindera-analysis", "tests", "fixtures", "uppercase-config.yaml"));
        Assert.Equal(["A"], FromConfigTests.Surfaces(new TokenizerBuilder()));
        Assert.Equal(["a"], FromConfigTests.Surfaces(TokenizerBuilder.FromConfig("{}")));
        Assert.Equal(["a"], FromConfigTests.Surfaces(TokenizerBuilder.FromConfig(new Dictionary<string, object?>())));
    }

    [Fact]
    public void A_missing_file_in_the_environment_does_not_matter()
    {
        Set("LINDERA_CONFIG_FILE", "/no/such/lindera.yml");
        var e = Assert.Throws<LinderaException>(() => new TokenizerBuilder());
        Assert.Equal(LinderaErrorKind.IO, e.Kind);
        Assert.Equal(["a"], FromConfigTests.Surfaces(TokenizerBuilder.FromConfig("{}")));
    }
}

/// <summary>
/// A builder from a configuration. That one with filters gives the tokens of
/// the shared cases is in <see cref="FiltersTests"/>.
/// </summary>
public class FromConfigTests
{
    /// <summary>The surfaces of a text that a filter changes, with a builder that is disposed.</summary>
    internal static IEnumerable<string> Surfaces(TokenizerBuilder builder)
    {
        using (builder)
        {
            using Tokenizer tokenizer = builder.SetDictionary("embedded://ipadic").Build();
            return [.. tokenizer.Tokenize("a").Select(t => t.Surface)];
        }
    }

    [Fact]
    public void A_filter_is_appended_after_those_of_the_configuration()
    {
        var mapping = new Dictionary<string, object?> { ["mapping"] = new Dictionary<string, object?> { ["A"] = "X" } };
        var config = new Dictionary<string, object?>
        {
            ["token_filters"] = new[] { new Dictionary<string, object?> { ["kind"] = "uppercase" } },
        };
        Assert.Equal(["X"], Surfaces(TokenizerBuilder.FromConfig(config).AppendTokenFilter("mapping", mapping)));
        const string json = """{"token_filters": [{"kind": "uppercase"}]}""";
        Assert.Equal(["X"], Surfaces(TokenizerBuilder.FromConfig(json).AppendTokenFilter("mapping", mapping)));
        Assert.Equal(["a"], Surfaces(TokenizerBuilder.FromConfig("")));
    }

    [Theory]
    [InlineData("[]", "config_json must be a JSON object")]
    [InlineData("null", "config_json must be a JSON object")]
    [InlineData("\"lindera.yml\"", "config_json must be a JSON object")]
    [InlineData("{\"segmenter\": []}", "`segmenter` of the tokenizer configuration must be a mapping, got a list")]
    [InlineData("{\"segmenter\": \"normal\"}", "`segmenter` of the tokenizer configuration must be a mapping, got a string")]
    public void What_is_no_object_is_refused(string config, string message)
    {
        var e = Assert.Throws<LinderaException>(() => TokenizerBuilder.FromConfig(config));
        Assert.Equal((LinderaErrorKind.InvalidArgument, message), (e.Kind, e.Message));
    }

    [Fact]
    public void The_arguments_are_checked()
    {
        Assert.Equal("configJson", Assert.Throws<ArgumentNullException>(() => TokenizerBuilder.FromConfig((string)null!)).ParamName);
        Assert.Equal("config", Assert.Throws<ArgumentNullException>(() => TokenizerBuilder.FromConfig((Dictionary<string, object?>)null!)).ParamName);
        var noJson = new Dictionary<string, object?> { ["segmenter"] = new object() };
        Assert.Equal("config", Assert.Throws<ArgumentException>(() => TokenizerBuilder.FromConfig(noJson)).ParamName);
        Assert.Equal("configJson", Assert.Throws<ArgumentException>(() => TokenizerBuilder.FromConfig("{\"a\": \"\ud800\"}")).ParamName);
        var wrongSegmenter = new Dictionary<string, object?> { ["segmenter"] = 1 };
        Assert.EndsWith("must be a mapping, got a number", Assert.Throws<LinderaException>(() => TokenizerBuilder.FromConfig(wrongSegmenter)).Message, StringComparison.Ordinal);
    }

    [Fact]
    public void An_invalid_setting_is_reported_by_Build() =>
        Assert.Throws<LinderaException>(() => Surfaces(TokenizerBuilder.FromConfig("""{"token_filters": [{"kind": "no_such"}]}""")));
}

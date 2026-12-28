using System.Diagnostics;

namespace Lindera.Tests;

/// <summary>
/// A mistake in a configuration is on the standard error (#1728), once per
/// process, so the test runs itself in a process of its own.
/// </summary>
public class WarningTests
{
    /// <summary>Set for the process that makes the mistakes.</summary>
    private const string Child = "LINDERA_DOTNET_TEST_MISTAKES";

    [Fact]
    public async Task A_mistake_in_a_configuration_is_on_the_standard_error()
    {
        if (Environment.GetEnvironmentVariable(Child) is not null)
        {
            for (int i = 0; i < 2; i++)
            {
                TokenizerBuilder.FromConfig("""{"token_filter": []}""").Dispose();
                new TokenFilter("length", new Dictionary<string, object?> { ["minimum"] = 2 }).Dispose();
            }
            return;
        }

        string program = Path.Combine(AppContext.BaseDirectory, OperatingSystem.IsWindows() ? "Lindera.Tests.exe" : "Lindera.Tests");
        string test = $"{typeof(WarningTests).FullName}.{nameof(A_mistake_in_a_configuration_is_on_the_standard_error)}";
        var start = new ProcessStartInfo(program, ["-method", test])
        {
            RedirectStandardError = true,
            RedirectStandardOutput = true,
        };
        start.Environment[Child] = "1";
        using Process process = Process.Start(start)!;
        Task<string> stdout = process.StandardOutput.ReadToEndAsync(TestContext.Current.CancellationToken);
        string stderr = await process.StandardError.ReadToEndAsync(TestContext.Current.CancellationToken);
        await process.WaitForExitAsync(TestContext.Current.CancellationToken);

        Assert.True(process.ExitCode == 0, await stdout + stderr);
        Assert.Equal(
            [
                "Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, `character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0",
                "Warning: unknown argument `minimum` of the token filter `length`, which takes `min` and `max`; it is ignored, and will be an error in v8.0.0",
            ],
            stderr.Split('\n').Where(line => line.StartsWith("Warning: ", StringComparison.Ordinal)));
    }
}

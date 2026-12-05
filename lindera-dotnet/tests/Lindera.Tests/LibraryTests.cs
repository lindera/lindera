using System.Runtime.InteropServices;

namespace Lindera.Tests;

/// <summary>The version and the features of the library, and the check that it fits the package.</summary>
public class LibraryTests
{
    [Fact]
    public void The_library_has_the_version_of_the_package()
    {
        // The package goes with the library of the same version, which
        // scripts/bump-up-version.sh writes into both.
        Version package = LinderaLibrary.PackageVersion;
        Assert.Equal($"{package.Major}.{package.Minor}.{package.Build}", LinderaLibrary.Version);
    }

    [Fact]
    public void The_features_of_the_library_of_the_tests()
    {
        Assert.True(LinderaLibrary.HasFeature("embed-ipadic"));
        Assert.True(LinderaLibrary.HasFeature("train"));
        Assert.True(LinderaLibrary.HasFeature("dependency"));
        Assert.False(LinderaLibrary.HasFeature("no-such-feature"));
        Assert.False(LinderaLibrary.HasFeature(""));
        Assert.Throws<ArgumentNullException>(() => LinderaLibrary.HasFeature(null!));
    }

    [Fact]
    public void The_library_fits_the_package()
    {
        // No exception: the interface and the version fit.
        using var builder = new TokenizerBuilder();
    }

    [Fact]
    public void The_names_of_the_roles_and_of_the_kinds()
    {
        Assert.Equal("head", LinderaNames.Of(BunsetsuRole.Head));
        Assert.Equal("function", LinderaNames.Of(BunsetsuRole.Function));
        Assert.Equal("head_function", LinderaNames.Of(BunsetsuRole.HeadFunction));
        Assert.Equal("other", LinderaNames.Of(BunsetsuRole.Other));
        Assert.Equal("unknown", LinderaNames.Of((BunsetsuRole)4));
        Assert.Equal("io", LinderaNames.Of(LinderaErrorKind.IO));
        Assert.Equal("panic", LinderaNames.Of(LinderaErrorKind.Panic));
        Assert.Null(LinderaNames.Of(LinderaErrorKind.IncompatibleLibrary));
    }

    [Fact]
    public void The_assembly_is_not_named_as_the_library()
    {
        // On Windows file names ignore case: an assembly Lindera.dll would be
        // the file lindera.dll of the C library, which a program published
        // for a runtime has next to it, and .NET would load the assembly as
        // the library.
        string assembly = Path.GetFileNameWithoutExtension(typeof(LinderaLibrary).Assembly.Location);
        Assert.Equal("Lindera.DotNet", assembly);
        Assert.False(string.Equals(assembly, "lindera", StringComparison.OrdinalIgnoreCase));
    }

    [Fact]
    public void The_tests_run_on_the_runtime_the_run_asks_for()
    {
        // The CI runs the tests once on .NET 11 (DOTNET_ROLL_FORWARD=LatestMajor),
        // and says which major version it expects: a run that silently stayed
        // on .NET 10 would test nothing new.
        string? expected = Environment.GetEnvironmentVariable("LINDERA_DOTNET_TEST_RUNTIME_MAJOR");
        if (string.IsNullOrEmpty(expected))
        {
            return;
        }
        Assert.Equal(expected, Environment.Version.Major.ToString(System.Globalization.CultureInfo.InvariantCulture));
    }

    [Fact]
    public void The_library_is_found_where_a_program_finds_it()
    {
        // The tests load the library the way a program of the package does,
        // without LINDERA_LIBRARY_FILE (scripts/check_lindera_dotnet_package.sh
        // tests the variable, in programs of their own).
        Assert.True(string.IsNullOrEmpty(Environment.GetEnvironmentVariable("LINDERA_LIBRARY_FILE")));
        Assert.True(NativeLibrary.TryLoad("lindera", typeof(LinderaLibrary).Assembly, null, out nint library));
        Assert.NotEqual(0, library);
    }
}

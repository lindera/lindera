using System.Runtime.InteropServices;

namespace Lindera.Tests;

/// <summary>How the failures of the library and of the arguments reach a program.</summary>
public partial class ErrorTests
{
    [Fact]
    public void A_dictionary_that_is_not_there_is_an_IO_failure_with_the_message_of_the_library()
    {
        var e = Assert.Throws<LinderaException>(() => Dictionary.Load("/no/such/dictionary"));
        Assert.Equal(LinderaErrorKind.IO, e.Kind);
        Assert.StartsWith("Failed to load dictionary from '/no/such/dictionary': ", e.Message, StringComparison.Ordinal);
    }

    [Fact]
    public void An_embedded_dictionary_the_library_has_not_is_a_dictionary_failure()
    {
        var e = Assert.Throws<LinderaException>(() => Dictionary.Load("embedded://no-such-dictionary"));
        Assert.Equal(LinderaErrorKind.Dictionary, e.Kind);
        Assert.NotEmpty(e.Message);
    }

    [Fact]
    public void A_builder_without_a_dictionary_does_not_build()
    {
        using var builder = new TokenizerBuilder();
        var e = Assert.Throws<LinderaException>(() => builder.Build());
        Assert.NotEmpty(e.Message);
    }

    [Fact]
    public void A_filter_the_library_does_not_know_is_refused()
    {
        using TokenizerBuilder builder = TestSupport.IpadicBuilder();
        var e = Assert.Throws<LinderaException>(() => builder.AppendTokenFilter("no_such_filter").Build());
        Assert.NotEmpty(e.Message);
    }

    [Fact]
    public void Arguments_that_are_not_JSON_are_refused()
    {
        using TokenizerBuilder builder = TestSupport.IpadicBuilder();
        var e = Assert.Throws<LinderaException>(() => builder.AppendTokenFilter("japanese_stop_tags", "{not json"));
        Assert.Equal(LinderaErrorKind.InvalidArgument, e.Kind);
    }

    [Fact]
    public void Null_arguments_are_refused_before_the_library()
    {
        using var builder = new TokenizerBuilder();
        Assert.Throws<ArgumentNullException>(() => Dictionary.Load(null!));
        Assert.Throws<ArgumentNullException>(() => TokenizerBuilder.FromFile(null!));
        Assert.Throws<ArgumentNullException>(() => builder.SetDictionary(null!));
        Assert.Throws<ArgumentNullException>(() => builder.AppendTokenFilter(null!));
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        Assert.Throws<ArgumentNullException>(() => tokenizer.Tokenize(null!));
    }

    [Fact]
    public void A_string_without_UTF_8_is_refused()
    {
        // A lone surrogate has no UTF-8: replacing it would tokenize another
        // text than the one the program gave.
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        var e = Assert.Throws<ArgumentException>(() => tokenizer.Tokenize("東京\uD800都"));
        Assert.Equal("text", e.ParamName);
    }

    [Fact]
    public void A_panic_of_the_library_is_a_panic_failure()
    {
        // The library of the tests has the function of the feature
        // test-hooks, which panics inside the library.
        uint status = lindera_test_panic(out nint error);
        var e = Assert.Throws<LinderaException>(() => LinderaException.ThrowIfFailed(status, error));
        Assert.Equal(LinderaErrorKind.Panic, e.Kind);
        Assert.NotEmpty(e.Message);
    }

    [Fact]
    public void The_exception_has_the_constructors_of_an_exception()
    {
        Assert.Equal(LinderaErrorKind.Runtime, new LinderaException().Kind);
        Assert.Equal("m", new LinderaException("m").Message);
        var inner = new InvalidOperationException();
        Assert.Same(inner, new LinderaException("m", inner).InnerException);
        Assert.Equal(LinderaErrorKind.IO, new LinderaException(LinderaErrorKind.IO, "m").Kind);
    }

    // The test hook is declared here and not in the package, which does not
    // have it.
    [LibraryImport("lindera")]
    private static partial uint lindera_test_panic(out nint error);
}

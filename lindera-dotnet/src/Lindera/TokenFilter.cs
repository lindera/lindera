using System.Runtime.CompilerServices;
using Lindera.Interop;

namespace Lindera;

/// <summary>
/// A token filter on its own: it changes, joins or removes tokens, as it does
/// after a tokenizer with the filter tokenized a text. <see cref="Dispose"/>
/// frees it.
/// </summary>
/// <remarks>
/// A filter does not change after it is made. It can be applied to the tokens
/// of any number of texts, by several threads at the same time, and appended
/// to several builders
/// (<see cref="TokenizerBuilder.AppendTokenFilter(TokenFilter)"/>).
/// </remarks>
/// <example>
/// <code>
/// using var stopTags = new TokenFilter("japanese_stop_tags", new Dictionary&lt;string, object?&gt; { ["tags"] = new[] { "助詞,係助詞" } });
/// IReadOnlyList&lt;Token&gt; tokens = stopTags.Apply(tokenizer.Tokenize(text), dictionary);
/// </code>
/// </example>
public sealed class TokenFilter : IDisposable
{
    private readonly TokenFilterHandle handle;
    private volatile bool disposed;

    /// <summary>
    /// Makes a token filter, by its name (such as
    /// <c>japanese_stop_tags</c>), with its arguments as a JSON object, or
    /// null for none.
    /// </summary>
    /// <remarks>
    /// Some mistakes, such as an argument that the filter does not know, are
    /// ignored with a warning in v7, and will be errors in v8.0.0.
    /// </remarks>
    /// <exception cref="ArgumentNullException"><paramref name="kind"/> is null.</exception>
    /// <exception cref="ArgumentException">A string has a lone surrogate.</exception>
    /// <exception cref="LinderaException">The name is not that of a token filter, the filter cannot work with the arguments, or a file they name cannot be read.</exception>
    [OverloadResolutionPriority(1)]
    public TokenFilter(string kind, string? argsJson = null)
        : this(kind, argsJson, nameof(argsJson))
    {
    }

    /// <summary>
    /// Makes a token filter, by its name, with its arguments: strings,
    /// numbers, booleans, null, and lists and dictionaries of these.
    /// </summary>
    /// <remarks>
    /// Some mistakes, such as an argument that the filter does not know, are
    /// ignored with a warning in v7, and will be errors in v8.0.0.
    /// </remarks>
    /// <exception cref="ArgumentNullException"><paramref name="kind"/> or <paramref name="args"/> is null.</exception>
    /// <exception cref="ArgumentException">An argument has no JSON, or a string has a lone surrogate.</exception>
    /// <exception cref="LinderaException">The name is not that of a token filter, the filter cannot work with the arguments, or a file they name cannot be read.</exception>
    public TokenFilter(string kind, IReadOnlyDictionary<string, object?> args)
        : this(kind, JsonArgs.Write(args, nameof(args)), nameof(args))
    {
    }

    private TokenFilter(string kind, string? argsJson, string argsName)
    {
        ArgumentNullException.ThrowIfNull(kind);
        LinderaLibrary.EnsureCompatible();
        using var kindArg = new Utf8Arg(kind, nameof(kind));
        using var argsArg = new Utf8Arg(argsJson, argsName);
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* k = kindArg)
            fixed (byte* a = argsArg)
            {
                status = Native.lindera_token_filter_new(k, kindArg.Length, a, argsArg.Length, out handle, out error);
            }
        }
        if (status != 0)
        {
            handle.Dispose();
            LinderaException.ThrowIfFailed(status, error);
        }
    }

    /// <summary>
    /// Applies the filter to tokens, in the order of the text: those of a
    /// <see cref="Tokenizer"/>, or tokens the program made itself.
    /// </summary>
    /// <param name="tokens">The tokens, which are not changed.</param>
    /// <param name="dictionary">
    /// The dictionary the tokens are from: the filters read its name and its
    /// schema, which names the details. The details of the tokens are taken
    /// as they are, and a word is never looked up again.
    /// </param>
    /// <returns>The filtered tokens, which share nothing with <paramref name="tokens"/>.</returns>
    /// <exception cref="ArgumentNullException"><paramref name="tokens"/>, one of them or <paramref name="dictionary"/> is null.</exception>
    /// <exception cref="ArgumentException">A string of a token has a lone surrogate, which has no UTF-8.</exception>
    /// <exception cref="ObjectDisposedException">The filter or the dictionary was disposed.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.InvalidArgument"/> for a token
    /// that cannot be one: its end is before its start, a number is negative,
    /// or its position length is 0.
    /// </exception>
    public IReadOnlyList<Token> Apply(IReadOnlyList<Token> tokens, Dictionary dictionary)
    {
        ArgumentNullException.ThrowIfNull(tokens);
        ArgumentNullException.ThrowIfNull(dictionary);
        TokenFilterHandle filter = Handle;
        DictionaryHandle dictionaryHandle = dictionary.Handle;
        uint status;
        nint result;
        nint error;
        LinderaUtf16Tokens list;
        using (var arg = new TokensArg(tokens, nameof(tokens)))
        {
            unsafe
            {
                status = Native.lindera_token_filter_apply_utf16(filter, arg.Tokens, arg.Ranges, arg.Count, dictionaryHandle, out result, &list, out error);
            }
        }
        LinderaException.ThrowIfFailed(status, error);
        try
        {
            return TokenCopier.Tokens(list);
        }
        finally
        {
            Native.lindera_result_free(result);
        }
    }

    /// <summary>The handle, for a call of the C API; throws after <see cref="Dispose"/>.</summary>
    internal TokenFilterHandle Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            return handle;
        }
    }

    /// <summary>
    /// Frees the filter. A second call does nothing. The tokens it gave and
    /// the builders it was appended to do not need it afterwards.
    /// </summary>
    public void Dispose()
    {
        disposed = true;
        handle.Dispose();
    }
}

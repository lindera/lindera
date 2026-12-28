using System.Runtime.CompilerServices;
using Lindera.Interop;

namespace Lindera;

/// <summary>
/// Builds a <see cref="Tokenizer"/>: the dictionary, the filters and the
/// settings, then <see cref="Build"/>. The setters return the builder, so
/// that they can follow each other, and throw at once when the library
/// refuses a value. <see cref="Dispose"/> frees the builder; the tokenizers it
/// built do not need it.
/// </summary>
/// <remarks>
/// Threads may share a builder: its calls take turns.
/// </remarks>
/// <example>
/// <code>
/// using var builder = new TokenizerBuilder()
///     .SetDictionary("embedded://ipadic")
///     .AppendTokenFilter("japanese_stop_tags", """{"tags": ["助詞"]}""");
/// using Tokenizer tokenizer = builder.Build();
/// </code>
/// </example>
public sealed class TokenizerBuilder : IDisposable
{
    private readonly TokenizerBuilderHandle handle;

    // The C API needs the calls that change a builder to be kept apart.
    private readonly Lock gate = new();
    private bool disposed;

    /// <summary>
    /// A builder with the settings of the library (the normal mode, no
    /// filters, and no dictionary yet), or with those of the configuration
    /// file that the environment variable <c>LINDERA_CONFIG_FILE</c> names. A
    /// library should use <see cref="FromConfig(string)"/>, which does not
    /// read the environment.
    /// </summary>
    /// <exception cref="LinderaException">The configuration file cannot be read, or is not a configuration.</exception>
    public TokenizerBuilder()
    {
        LinderaLibrary.EnsureCompatible();
        uint status = Native.lindera_tokenizer_builder_new(out handle, out nint error);
        if (status != 0)
        {
            handle.Dispose();
            LinderaException.ThrowIfFailed(status, error);
        }
    }

    private TokenizerBuilder(TokenizerBuilderHandle handle) => this.handle = handle;

    /// <summary>
    /// A builder with the settings of a configuration file (YAML or JSON), as
    /// the CLI of Lindera reads it.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="path"/> is null.</exception>
    /// <exception cref="LinderaException">The file cannot be read, or is not a configuration.</exception>
    public static TokenizerBuilder FromFile(string path)
    {
        ArgumentNullException.ThrowIfNull(path);
        return Make(path, nameof(path), file: true);
    }

    /// <summary>
    /// A builder with the settings of a configuration, without reading the
    /// environment. The configuration is a JSON object with what a
    /// configuration file holds: <c>segmenter</c>, <c>character_filters</c>
    /// and <c>token_filters</c>, each of which can be left out. <c>{}</c> is a
    /// builder without settings.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="configJson"/> is null.</exception>
    /// <exception cref="ArgumentException">The text has a lone surrogate.</exception>
    /// <exception cref="LinderaException">The configuration, or its <c>segmenter</c>, is not a JSON object.</exception>
    public static TokenizerBuilder FromConfig(string configJson)
    {
        ArgumentNullException.ThrowIfNull(configJson);
        return Make(configJson, nameof(configJson), file: false);
    }

    /// <summary>
    /// A builder with the settings of a configuration, as
    /// <see cref="FromConfig(string)"/>, from values: strings, numbers,
    /// booleans, null, and lists and dictionaries of these.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="config"/> is null.</exception>
    /// <exception cref="ArgumentException">A value has no JSON, or a string has a lone surrogate.</exception>
    /// <exception cref="LinderaException">The <c>segmenter</c> of the configuration is not a dictionary.</exception>
    public static TokenizerBuilder FromConfig(IReadOnlyDictionary<string, object?> config) =>
        Make(JsonArgs.Write(config, nameof(config)), nameof(config), file: false);

    private static TokenizerBuilder Make(string text, string parameterName, bool file)
    {
        LinderaLibrary.EnsureCompatible();
        using var arg = new Utf8Arg(text, parameterName);
        uint status;
        TokenizerBuilderHandle handle;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = file
                    ? Native.lindera_tokenizer_builder_from_file(p, arg.Length, out handle, out error)
                    : Native.lindera_tokenizer_builder_from_config(p, arg.Length, out handle, out error);
            }
        }
        if (status != 0)
        {
            handle.Dispose();
            LinderaException.ThrowIfFailed(status, error);
        }
        return new TokenizerBuilder(handle);
    }

    /// <summary>Sets the mode: the normal mode, or the decompose mode with its penalty.</summary>
    /// <exception cref="ArgumentOutOfRangeException">The penalty of the mode has a negative threshold.</exception>
    /// <exception cref="ObjectDisposedException">The builder was disposed.</exception>
    public TokenizerBuilder SetMode(Mode mode)
    {
        using ModeHandle handle = mode.ToHandle(nameof(mode));
        return Change(h => (Native.lindera_tokenizer_builder_set_mode(h, handle, out nint e), e));
    }

    /// <summary>
    /// Sets the dictionary: the path of a directory that holds a built
    /// dictionary, or <c>embedded://&lt;name&gt;</c>. It is loaded by
    /// <see cref="Build"/>.
    /// </summary>
    [OverloadResolutionPriority(1)]
    public TokenizerBuilder SetDictionary(string uri) => SetText(uri, nameof(uri), Setter.Dictionary);

    /// <summary>
    /// Sets a dictionary that is loaded, instead of the path of one. The
    /// builder takes what it needs of it: the dictionary can be disposed
    /// before <see cref="Build"/>, and be set on several builders. The
    /// dictionary that is set last counts.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="dictionary"/> is null.</exception>
    /// <exception cref="ObjectDisposedException">The builder or the dictionary was disposed.</exception>
    public TokenizerBuilder SetDictionary(Dictionary dictionary)
    {
        ArgumentNullException.ThrowIfNull(dictionary);
        return Change(h => (Native.lindera_tokenizer_builder_set_dictionary_instance(h, dictionary.Handle, out nint e), e));
    }

    /// <summary>
    /// Sets the user dictionary: the path of a CSV file of words, or of a
    /// built user dictionary. It is loaded by <see cref="Build"/>.
    /// </summary>
    [OverloadResolutionPriority(1)]
    public TokenizerBuilder SetUserDictionary(string uri) => SetText(uri, nameof(uri), Setter.UserDictionary);

    /// <summary>
    /// Sets a user dictionary that is loaded, instead of the path of one. The
    /// builder takes what it needs of it, as
    /// <see cref="SetDictionary(Dictionary)"/> does.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="userDictionary"/> is null.</exception>
    /// <exception cref="ObjectDisposedException">The builder or the user dictionary was disposed.</exception>
    public TokenizerBuilder SetUserDictionary(UserDictionary userDictionary)
    {
        ArgumentNullException.ThrowIfNull(userDictionary);
        return Change(h => (Native.lindera_tokenizer_builder_set_user_dictionary_instance(h, userDictionary.Handle, out nint e), e));
    }

    /// <summary>
    /// Sets whether the left-space penalty (Korean) applies: false for none,
    /// true for the rules of the dictionary, which must ship some.
    /// </summary>
    /// <exception cref="ObjectDisposedException">The builder was disposed.</exception>
    public TokenizerBuilder SetSpacePenalty(bool enabled) => SetText(JsonArgs.Of(enabled), nameof(enabled), Setter.SpacePenalty);

    /// <summary>
    /// Sets the rules of the left-space penalty (Korean), such as a
    /// <c>rules</c> list of dictionaries with <c>pos</c> and <c>cost</c>, or
    /// null for the default: the rules the dictionary ships, if any.
    /// </summary>
    /// <exception cref="ArgumentException">A value has no JSON, or a string has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The builder was disposed.</exception>
    /// <exception cref="LinderaException">The rules are not valid.</exception>
    public TokenizerBuilder SetSpacePenalty(IReadOnlyDictionary<string, object?>? penalty) =>
        SetText(penalty is null ? string.Empty : JsonArgs.Write(penalty, nameof(penalty)), nameof(penalty), Setter.SpacePenalty);

    /// <summary>
    /// Sets the left-space penalty (Korean), as JSON: <c>null</c> or an empty
    /// text for the default (the rules the dictionary ships, if any),
    /// <c>false</c> for none, <c>true</c> for the rules of the dictionary,
    /// which must ship some, or an object with rules, such as
    /// <c>{"rules":[{"pos":["JKS"],"cost":6000}]}</c>.
    /// </summary>
    public TokenizerBuilder SetSpacePenaltyJson(string json) => SetText(json, nameof(json), Setter.SpacePenalty);

    /// <summary>Sets the characters that break a run of unknown words.</summary>
    public TokenizerBuilder SetBreakCharacters(string characters) => SetText(characters, nameof(characters), Setter.BreakCharacters);

    /// <summary>Sets whether the tokens keep the whitespace of the text.</summary>
    public TokenizerBuilder SetKeepWhitespace(bool keep) =>
        Change(h => (Native.lindera_tokenizer_builder_set_keep_whitespace(h, keep ? (byte)1 : (byte)0, out nint e), e));

    /// <summary>Sets whether whitespace is skipped before the tokenization, instead of the default of the dictionary.</summary>
    public TokenizerBuilder SetSkipWhitespace(bool skip) =>
        Change(h => (Native.lindera_tokenizer_builder_set_skip_whitespace(h, skip ? (byte)1 : (byte)0, out nint e), e));

    /// <summary>Goes back to the default of the dictionary for skipping whitespace.</summary>
    public TokenizerBuilder ResetSkipWhitespace() =>
        Change(h => (Native.lindera_tokenizer_builder_reset_skip_whitespace(h, out nint e), e));

    /// <summary>Goes back to the default break characters.</summary>
    public TokenizerBuilder ResetBreakCharacters() =>
        Change(h => (Native.lindera_tokenizer_builder_reset_break_characters(h, out nint e), e));

    /// <summary>
    /// Appends a character filter, by its name (such as
    /// <c>unicode_normalize</c>), with its arguments as a JSON object, or
    /// null for none.
    /// </summary>
    [OverloadResolutionPriority(1)]
    public TokenizerBuilder AppendCharacterFilter(string kind, string? argsJson = null) => AppendFilter(kind, argsJson, nameof(argsJson), token: false);

    /// <summary>
    /// Appends a character filter, by its name, with its arguments: strings,
    /// numbers, booleans, null, and lists and dictionaries of these.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="kind"/> or <paramref name="args"/> is null.</exception>
    /// <exception cref="ArgumentException">An argument has no JSON, or a string has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The builder was disposed.</exception>
    public TokenizerBuilder AppendCharacterFilter(string kind, IReadOnlyDictionary<string, object?> args) =>
        AppendFilter(kind, JsonArgs.Write(args, nameof(args)), nameof(args), token: false);

    /// <summary>
    /// Appends a character filter that is an object. The filter runs where it
    /// was appended, among those that were appended by name. The builder
    /// takes what it needs of it: the filter can be disposed before
    /// <see cref="Build"/>, and be appended to several builders.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="filter"/> is null.</exception>
    /// <exception cref="ObjectDisposedException">The builder or the filter was disposed.</exception>
    public TokenizerBuilder AppendCharacterFilter(CharacterFilter filter)
    {
        ArgumentNullException.ThrowIfNull(filter);
        return Change(h => (Native.lindera_tokenizer_builder_append_character_filter_instance(h, filter.Handle, out nint e), e));
    }

    /// <summary>
    /// Appends a token filter, by its name (such as
    /// <c>japanese_stop_tags</c>), with its arguments as a JSON object, or
    /// null for none.
    /// </summary>
    [OverloadResolutionPriority(1)]
    public TokenizerBuilder AppendTokenFilter(string kind, string? argsJson = null) => AppendFilter(kind, argsJson, nameof(argsJson), token: true);

    /// <summary>
    /// Appends a token filter, by its name, with its arguments: strings,
    /// numbers, booleans, null, and lists and dictionaries of these.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="kind"/> or <paramref name="args"/> is null.</exception>
    /// <exception cref="ArgumentException">An argument has no JSON, or a string has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The builder was disposed.</exception>
    public TokenizerBuilder AppendTokenFilter(string kind, IReadOnlyDictionary<string, object?> args) =>
        AppendFilter(kind, JsonArgs.Write(args, nameof(args)), nameof(args), token: true);

    /// <summary>
    /// Appends a token filter that is an object, as
    /// <see cref="AppendCharacterFilter(CharacterFilter)"/> does a character
    /// filter.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="filter"/> is null.</exception>
    /// <exception cref="ObjectDisposedException">The builder or the filter was disposed.</exception>
    public TokenizerBuilder AppendTokenFilter(TokenFilter filter)
    {
        ArgumentNullException.ThrowIfNull(filter);
        return Change(h => (Native.lindera_tokenizer_builder_append_token_filter_instance(h, filter.Handle, out nint e), e));
    }

    /// <summary>
    /// Builds a tokenizer with the settings so far: loads the dictionary and
    /// the user dictionary, and makes the filters. The builder can build
    /// again, and be changed.
    /// </summary>
    /// <exception cref="ObjectDisposedException">The builder was disposed.</exception>
    /// <exception cref="LinderaException">
    /// No dictionary was set, a dictionary cannot be loaded, or a filter
    /// cannot be made with its arguments.
    /// </exception>
    public Tokenizer Build()
    {
        lock (gate)
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            uint status = Native.lindera_tokenizer_builder_build(handle, out TokenizerHandle tokenizer, out nint error);
            if (status != 0)
            {
                tokenizer.Dispose();
                LinderaException.ThrowIfFailed(status, error);
            }
            return new Tokenizer(tokenizer);
        }
    }

    /// <summary>Frees the builder. A second call does nothing.</summary>
    public void Dispose()
    {
        lock (gate)
        {
            disposed = true;
            handle.Dispose();
        }
    }

    private enum Setter
    {
        Dictionary,
        UserDictionary,
        SpacePenalty,
        BreakCharacters,
    }

    private TokenizerBuilder SetText(string value, string parameterName, Setter setter)
    {
        ArgumentNullException.ThrowIfNull(value, parameterName);
        using var arg = new Utf8Arg(value, parameterName);
        lock (gate)
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            uint status;
            nint error;
            unsafe
            {
                fixed (byte* p = arg)
                {
                    status = setter switch
                    {
                        Setter.Dictionary => Native.lindera_tokenizer_builder_set_dictionary(handle, p, arg.Length, out error),
                        Setter.UserDictionary => Native.lindera_tokenizer_builder_set_user_dictionary(handle, p, arg.Length, out error),
                        Setter.SpacePenalty => Native.lindera_tokenizer_builder_set_space_penalty(handle, p, arg.Length, out error),
                        _ => Native.lindera_tokenizer_builder_set_break_characters(handle, p, arg.Length, out error),
                    };
                }
            }
            LinderaException.ThrowIfFailed(status, error);
        }
        return this;
    }

    private TokenizerBuilder AppendFilter(string kind, string? argsJson, string argsName, bool token)
    {
        ArgumentNullException.ThrowIfNull(kind);
        using var kindArg = new Utf8Arg(kind, nameof(kind));
        using var argsArg = new Utf8Arg(argsJson, argsName);
        lock (gate)
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            uint status;
            nint error;
            unsafe
            {
                fixed (byte* k = kindArg)
                fixed (byte* a = argsArg)
                {
                    status = token
                        ? Native.lindera_tokenizer_builder_append_token_filter(handle, k, kindArg.Length, a, argsArg.Length, out error)
                        : Native.lindera_tokenizer_builder_append_character_filter(handle, k, kindArg.Length, a, argsArg.Length, out error);
                }
            }
            LinderaException.ThrowIfFailed(status, error);
        }
        return this;
    }

    private TokenizerBuilder Change(Func<TokenizerBuilderHandle, (uint Status, nint Error)> call)
    {
        lock (gate)
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            (uint status, nint error) = call(handle);
            LinderaException.ThrowIfFailed(status, error);
        }
        return this;
    }
}

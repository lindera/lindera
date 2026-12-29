using System.Runtime.CompilerServices;
using Lindera.Interop;

namespace Lindera;

/// <summary>
/// A character filter on its own: it changes a text, as it does before a
/// tokenizer with the filter tokenizes the text. <see cref="Dispose"/> frees
/// it.
/// </summary>
/// <remarks>
/// A filter does not change after it is made. It can be applied to any number
/// of texts, by several threads at the same time, and appended to several
/// builders (<see cref="TokenizerBuilder.AppendCharacterFilter(CharacterFilter)"/>).
/// </remarks>
/// <example>
/// <code>
/// using var normalize = new CharacterFilter("unicode_normalize", new Dictionary&lt;string, object?&gt; { ["kind"] = "nfkc" });
/// FilteredText filtered = normalize.Apply("Ｌｉｎｄｅｒａ");
/// </code>
/// </example>
public sealed class CharacterFilter : IDisposable
{
    private readonly CharacterFilterHandle handle;
    private volatile bool disposed;

    /// <summary>
    /// Makes a character filter, by its name (such as
    /// <c>unicode_normalize</c>), with its arguments as a JSON object, or
    /// null for none.
    /// </summary>
    /// <remarks>
    /// Some mistakes, such as an argument that the filter does not know, are
    /// ignored with a warning in v7, and will be errors in v8.0.0.
    /// </remarks>
    /// <exception cref="ArgumentNullException"><paramref name="kind"/> is null.</exception>
    /// <exception cref="ArgumentException">A string has a lone surrogate.</exception>
    /// <exception cref="LinderaException">The name is not that of a character filter, or the filter cannot work with the arguments.</exception>
    [OverloadResolutionPriority(1)]
    public CharacterFilter(string kind, string? argsJson = null)
        : this(kind, argsJson, nameof(argsJson))
    {
    }

    /// <summary>
    /// Makes a character filter, by its name, with its arguments: strings,
    /// numbers, booleans, null, and lists and dictionaries of these.
    /// </summary>
    /// <remarks>
    /// Some mistakes, such as an argument that the filter does not know, are
    /// ignored with a warning in v7, and will be errors in v8.0.0.
    /// </remarks>
    /// <exception cref="ArgumentNullException"><paramref name="kind"/> or <paramref name="args"/> is null.</exception>
    /// <exception cref="ArgumentException">An argument has no JSON, or a string has a lone surrogate.</exception>
    /// <exception cref="LinderaException">The name is not that of a character filter, or the filter cannot work with the arguments.</exception>
    public CharacterFilter(string kind, IReadOnlyDictionary<string, object?> args)
        : this(kind, JsonArgs.Write(args, nameof(args)), nameof(args))
    {
    }

    private CharacterFilter(string kind, string? argsJson, string argsName)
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
                status = Native.lindera_character_filter_new(k, kindArg.Length, a, argsArg.Length, out handle, out error);
            }
        }
        if (status != 0)
        {
            handle.Dispose();
            LinderaException.ThrowIfFailed(status, error);
        }
    }

    /// <summary>Applies the filter to a text.</summary>
    /// <returns>The filtered text, which needs neither the filter nor <paramref name="text"/>.</returns>
    /// <exception cref="ArgumentNullException"><paramref name="text"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="text"/> has a lone surrogate, which has no UTF-8.</exception>
    /// <exception cref="ObjectDisposedException">The filter was disposed.</exception>
    /// <exception cref="LinderaException">The library failed.</exception>
    public FilteredText Apply(string text)
    {
        ArgumentNullException.ThrowIfNull(text);
        using var arg = new Utf8Arg(text, nameof(text));
        unsafe
        {
            fixed (byte* p = arg)
            {
                uint status = Native.lindera_character_filter_apply(Handle, p, arg.Length, out nint filtered, out nint error);
                LinderaException.ThrowIfFailed(status, error);
                try
                {
                    LinderaOffsetCorrections corrections;
                    status = Native.lindera_filtered_text_corrections_utf16(filtered, p, arg.Length, &corrections, out error);
                    LinderaException.ThrowIfFailed(status, error);
                    return new FilteredText(Utf8Arg.ToManaged(Native.lindera_filtered_text_text(filtered)), corrections);
                }
                finally
                {
                    Native.lindera_filtered_text_free(filtered);
                }
            }
        }
    }

    /// <summary>The handle, for a call of the C API; throws after <see cref="Dispose"/>.</summary>
    internal CharacterFilterHandle Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            return handle;
        }
    }

    /// <summary>
    /// Frees the filter. A second call does nothing. The texts it gave and
    /// the builders it was appended to do not need it afterwards.
    /// </summary>
    public void Dispose()
    {
        disposed = true;
        handle.Dispose();
    }
}

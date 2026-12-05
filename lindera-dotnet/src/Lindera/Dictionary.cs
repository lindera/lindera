using Lindera.Interop;

namespace Lindera;

/// <summary>
/// A dictionary that is loaded. <see cref="Load"/> gives one, and
/// <see cref="Dispose"/> frees it. A tokenizer made from it keeps what it
/// needs, so the dictionary can be disposed before the tokenizer.
/// </summary>
/// <remarks>Threads may use one dictionary at the same time.</remarks>
[System.Diagnostics.CodeAnalysis.SuppressMessage(
    "Naming",
    "CA1711:Identifiers should not have incorrect suffix",
    Justification = "The dictionary of a morphological analyzer, as Lindera and its other bindings name it; not a collection.")]
public sealed class Dictionary : IDisposable
{
    private readonly DictionaryHandle handle;
    private volatile bool disposed;

    private Dictionary(DictionaryHandle handle)
    {
        this.handle = handle;
        Name = Utf8Arg.ToManaged(Native.lindera_dictionary_metadata_name(handle));
        Encoding = Utf8Arg.ToManaged(Native.lindera_dictionary_metadata_encoding(handle));
    }

    /// <summary>The name of the dictionary, from its metadata, such as <c>ipadic</c>.</summary>
    public string Name { get; }

    /// <summary>The encoding of the source files of the dictionary, from its metadata, such as <c>UTF-8</c>.</summary>
    public string Encoding { get; }

    /// <summary>
    /// Loads a dictionary: the path of a directory that holds a built
    /// dictionary, or <c>embedded://&lt;name&gt;</c> (for example
    /// <c>embedded://ipadic</c>) for a dictionary the library was built
    /// with.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="uri"/> is null.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.IO"/> for a path that does not
    /// exist, and <see cref="LinderaErrorKind.Dictionary"/> for an embedded
    /// dictionary the library was not built with.
    /// </exception>
    public static Dictionary Load(string uri)
    {
        ArgumentNullException.ThrowIfNull(uri);
        LinderaLibrary.EnsureCompatible();
        using var arg = new Utf8Arg(uri, nameof(uri));
        uint status;
        DictionaryHandle handle;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = Native.lindera_dictionary_load(p, arg.Length, out handle, out error);
            }
        }
        if (status != 0)
        {
            handle.Dispose();
            LinderaException.ThrowIfFailed(status, error);
        }
        return new Dictionary(handle);
    }

    /// <summary>
    /// A copy of the metadata of the dictionary: what its <c>metadata.json</c>
    /// holds. The dictionary does not need it, and can be disposed before it.
    /// The caller disposes it.
    /// </summary>
    /// <exception cref="ObjectDisposedException">The dictionary was disposed.</exception>
    public Metadata GetMetadata() => Metadata.Of(Native.lindera_dictionary_metadata(Handle));

    /// <summary>The handle, for a call of the C API; throws after <see cref="Dispose"/>.</summary>
    internal DictionaryHandle Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            return handle;
        }
    }

    /// <summary>Frees the dictionary. A second call does nothing.</summary>
    public void Dispose()
    {
        disposed = true;
        handle.Dispose();
    }
}

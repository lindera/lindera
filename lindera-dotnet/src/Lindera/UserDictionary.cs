using Lindera.Interop;

namespace Lindera;

/// <summary>
/// A user dictionary that is loaded: words a program adds to those of a
/// dictionary. <see cref="LoadFor"/> gives one for a dictionary and
/// <see cref="Load"/> one with a metadata, and <see cref="Dispose"/> frees it. A tokenizer made with it keeps a copy, so it can be disposed
/// before the tokenizer.
/// </summary>
/// <remarks>Threads may use one user dictionary at the same time.</remarks>
[System.Diagnostics.CodeAnalysis.SuppressMessage(
    "Naming",
    "CA1711:Identifiers should not have incorrect suffix",
    Justification = "The user dictionary of a morphological analyzer, as Lindera and its other bindings name it; not a collection.")]
public sealed class UserDictionary : IDisposable
{
    private readonly UserDictionaryHandle handle;
    private volatile bool disposed;

    private UserDictionary(UserDictionaryHandle handle) => this.handle = handle;

    /// <summary>
    /// Loads a user dictionary for a dictionary: the path of a CSV file of
    /// words, which is built with the metadata of the dictionary, or of a
    /// built user dictionary. The context IDs of its words are checked
    /// against the connection matrix of the dictionary.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="uri"/> or <paramref name="dictionary"/> is null.</exception>
    /// <exception cref="ObjectDisposedException">The dictionary was disposed.</exception>
    /// <exception cref="LinderaException">The file cannot be read or built, or a word does not fit the dictionary.</exception>
    public static UserDictionary LoadFor(string uri, Dictionary dictionary)
    {
        ArgumentNullException.ThrowIfNull(uri);
        ArgumentNullException.ThrowIfNull(dictionary);
        LinderaLibrary.EnsureCompatible();
        using var arg = new Utf8Arg(uri, nameof(uri));
        uint status;
        UserDictionaryHandle handle;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = Native.lindera_user_dictionary_load_for(p, arg.Length, dictionary.Handle, out handle, out error);
            }
        }
        if (status != 0)
        {
            handle.Dispose();
            LinderaException.ThrowIfFailed(status, error);
        }
        return new UserDictionary(handle);
    }

    /// <summary>
    /// Loads a user dictionary with a metadata: the path of a CSV file of
    /// words, which is built with the metadata (normally that of the
    /// dictionary the user dictionary is used with), or of a built user
    /// dictionary. The context IDs of a CSV are not checked here: a tokenizer
    /// checks them when it is made with the user dictionary, and names an
    /// entry outside the connection matrix by its word ID.
    /// <see cref="LoadFor"/> checks them as it builds the CSV, and names the
    /// line.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="uri"/> or <paramref name="metadata"/> is null.</exception>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    /// <exception cref="LinderaException">The kind <see cref="LinderaErrorKind.IO"/> when the file cannot be read, or the kind of what does not build.</exception>
    public static UserDictionary Load(string uri, Metadata metadata)
    {
        ArgumentNullException.ThrowIfNull(uri);
        ArgumentNullException.ThrowIfNull(metadata);
        LinderaLibrary.EnsureCompatible();
        (uint status, UserDictionaryHandle handle, nint error) = metadata.Use(m =>
        {
            using var arg = new Utf8Arg(uri, nameof(uri));
            unsafe
            {
                fixed (byte* p = arg)
                {
                    uint s = Native.lindera_user_dictionary_load(p, arg.Length, m, out UserDictionaryHandle h, out nint e);
                    return (s, h, e);
                }
            }
        });
        if (status != 0)
        {
            handle.Dispose();
            LinderaException.ThrowIfFailed(status, error);
        }
        return new UserDictionary(handle);
    }

    /// <summary>The handle, for a call of the C API; throws after <see cref="Dispose"/>.</summary>
    internal UserDictionaryHandle Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            return handle;
        }
    }

    /// <summary>Frees the user dictionary. A second call does nothing.</summary>
    public void Dispose()
    {
        disposed = true;
        handle.Dispose();
    }
}

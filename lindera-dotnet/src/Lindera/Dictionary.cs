using Lindera.Interop;

namespace Lindera;

/// <summary>
/// A dictionary that is loaded. <see cref="Load"/> gives one from a
/// directory and <see cref="LoadFromBytes"/> one from the contents of its
/// files, and <see cref="Dispose"/> frees it. A tokenizer made from it keeps
/// what it needs, so the dictionary can be disposed before the tokenizer.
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
        return Loaded(status, handle, error);
    }

    /// <summary>
    /// Loads a dictionary from the contents of its files, for a program that
    /// has them in no directory: embedded in the program as resources, in an
    /// archive, or in an object storage.
    /// </summary>
    /// <remarks>
    /// <para>
    /// The library has a copy of what it needs when the method returns: the
    /// program can change the contents, or let go of them. The whole
    /// dictionary is then in memory. <see cref="Load"/> maps the large files
    /// of a directory instead, so that only the parts that are used are read.
    /// </para>
    /// <para>
    /// The program <c>examples/Embed</c> of the repository loads a dictionary
    /// from the resources of its assembly.
    /// </para>
    /// </remarks>
    /// <param name="files">
    /// The content of each file by its name in the directory of a built
    /// dictionary: <c>metadata.json</c>, <c>char_def.bin</c>,
    /// <c>matrix.mtx</c>, <c>dict.trie</c>, <c>dict.valsidx</c>,
    /// <c>dict.vals</c>, <c>dict.wordsidx</c>, <c>dict.words</c> and
    /// <c>unk.bin</c>. Others, such as <c>NOTICE.txt</c>, are ignored.
    /// </param>
    /// <exception cref="ArgumentNullException"><paramref name="files"/> or a content is null.</exception>
    /// <exception cref="ArgumentException">A name has a lone surrogate, which has no UTF-8.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.Dictionary"/> when a file is
    /// missing, with its name in the message, and
    /// <see cref="LinderaErrorKind.Parse"/> when the dictionary has another
    /// format version than the library reads or a content cannot be read.
    /// </exception>
    public static Dictionary LoadFromBytes(IReadOnlyDictionary<string, byte[]> files)
    {
        ArgumentNullException.ThrowIfNull(files);
        LinderaLibrary.EnsureCompatible();
        using var arg = new FilesArg(files, nameof(files));
        uint status;
        DictionaryHandle handle;
        nint error;
        unsafe
        {
            fixed (LinderaFile* p = arg.Files)
            {
                status = Native.lindera_dictionary_load_from_bytes(p, (nuint)arg.Files.Length, out handle, out error);
            }
        }
        return Loaded(status, handle, error);
    }

    /// <summary>The dictionary a call of the C API loaded, or the exception of its failure.</summary>
    private static Dictionary Loaded(uint status, DictionaryHandle handle, nint error)
    {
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

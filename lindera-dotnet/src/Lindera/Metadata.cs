using Lindera.Interop;

namespace Lindera;

/// <summary>
/// The metadata of a dictionary: what its <c>metadata.json</c> holds. The
/// constructor makes one with the default values, <see cref="Load"/> reads
/// one from a file, and <see cref="Dictionary.GetMetadata"/> gives a copy of
/// that of a dictionary that is loaded. <see cref="Dispose"/> frees it.
/// </summary>
/// <remarks>
/// <para>
/// A dictionary is built with a metadata
/// (<see cref="DictionaryBuilder.Build"/>), which says how its source files
/// are read, and so is a user dictionary
/// (<see cref="DictionaryBuilder.BuildUserDictionary"/>,
/// <see cref="UserDictionary.Load"/>). A metadata that was read from a file
/// keeps the settings of the file that have no property here (the left-space
/// penalty rules, the relabelling of the context IDs, the formats of the
/// source files), so a dictionary built with it is built as
/// <c>lindera dictionary build</c> builds it.
/// </para>
/// <para>Threads may share a metadata: its calls take turns.</para>
/// </remarks>
public sealed class Metadata : IDisposable
{
    private readonly MetadataHandle handle;

    // The C API needs the calls that change a metadata to be kept apart from
    // the others, and the strings it lends are valid until the value is set
    // again: every call takes the lock, and copies a string before leaving it.
    private readonly Lock gate = new();
    private bool disposed;

    /// <summary>
    /// Makes a metadata with the default values: the name <c>default</c>, the
    /// encoding <c>UTF-8</c>, a default word cost of -10000, default context
    /// IDs of 1288, a default field value of <c>*</c>, the two flags off, the
    /// default schema (<see cref="Schema.CreateDefault"/>) for the dictionary,
    /// and the schema <c>surface</c>, <c>reading</c>, <c>pronunciation</c>
    /// for the user dictionaries.
    /// </summary>
    public Metadata()
    {
        LinderaLibrary.EnsureCompatible();
        handle = Native.lindera_metadata_new();
        if (handle.IsInvalid)
        {
            handle.Dispose();
            throw Penalty.NoObject("metadata");
        }
    }

    private Metadata(MetadataHandle handle) => this.handle = handle;

    /// <summary>The metadata of a metadata of the library, which it owns from then on; the library gives none when it panics.</summary>
    internal static Metadata Of(MetadataHandle handle)
    {
        if (handle.IsInvalid)
        {
            handle.Dispose();
            throw Penalty.NoObject("metadata");
        }
        return new Metadata(handle);
    }

    /// <summary>Reads a metadata from a JSON file, such as the <c>metadata.json</c> of a dictionary.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="path"/> is null.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.IO"/> when the file cannot be
    /// read, and <see cref="LinderaErrorKind.Parse"/> when it is not the JSON
    /// of a metadata.
    /// </exception>
    public static Metadata Load(string path)
    {
        ArgumentNullException.ThrowIfNull(path);
        LinderaLibrary.EnsureCompatible();
        using var arg = new Utf8Arg(path, nameof(path));
        uint status;
        MetadataHandle handle;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = Native.lindera_metadata_from_json_file(p, arg.Length, out handle, out error);
            }
        }
        if (status != 0)
        {
            handle.Dispose();
            LinderaException.ThrowIfFailed(status, error);
        }
        return new Metadata(handle);
    }

    /// <summary>The name of the dictionary.</summary>
    /// <exception cref="ArgumentNullException">The value set is null.</exception>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    public string Name
    {
        get => ReadText(Native.lindera_metadata_name);
        set => SetText(value, Text.Name);
    }

    /// <summary>
    /// The character encoding of the source files of the dictionary, such as
    /// <c>UTF-8</c> or <c>EUC-JP</c>. A name that is no encoding fails when a
    /// dictionary is built with the metadata.
    /// </summary>
    /// <exception cref="ArgumentNullException">The value set is null.</exception>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    public string Encoding
    {
        get => ReadText(Native.lindera_metadata_encoding);
        set => SetText(value, Text.Encoding);
    }

    /// <summary>The cost of an entry of a user dictionary that gives none (a simple entry).</summary>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    public short DefaultWordCost
    {
        get => Use(Native.lindera_metadata_default_word_cost);
        set => Change(h => (Native.lindera_metadata_set_default_word_cost(h, value, out nint e), e));
    }

    /// <summary>The left context ID of an entry of a user dictionary that gives none.</summary>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    public ushort DefaultLeftContextId
    {
        get => Use(Native.lindera_metadata_default_left_context_id);
        set => Change(h => (Native.lindera_metadata_set_default_left_context_id(h, value, out nint e), e));
    }

    /// <summary>The right context ID of an entry of a user dictionary that gives none.</summary>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    public ushort DefaultRightContextId
    {
        get => Use(Native.lindera_metadata_default_right_context_id);
        set => Change(h => (Native.lindera_metadata_set_default_right_context_id(h, value, out nint e), e));
    }

    /// <summary>The value of the fields a simple entry of a user dictionary lacks (<c>*</c> by default).</summary>
    /// <exception cref="ArgumentNullException">The value set is null.</exception>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    public string DefaultFieldValue
    {
        get => ReadText(Native.lindera_metadata_default_field_value);
        set => SetText(value, Text.DefaultFieldValue);
    }

    /// <summary>Whether the rows of the CSV files may have a varying number of columns.</summary>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    public bool FlexibleCsv
    {
        get => Use(Native.lindera_metadata_flexible_csv) != 0;
        set => Change(h => (Native.lindera_metadata_set_flexible_csv(h, value ? (byte)1 : (byte)0, out nint e), e));
    }

    /// <summary>
    /// Whether a build skips the rows with an invalid cost or context ID (one
    /// that is no number, or a context ID outside the connection matrix),
    /// instead of failing.
    /// </summary>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    public bool SkipInvalidCostOrId
    {
        get => Use(Native.lindera_metadata_skip_invalid_cost_or_id) != 0;
        set => Change(h => (Native.lindera_metadata_set_skip_invalid_cost_or_id(h, value ? (byte)1 : (byte)0, out nint e), e));
    }

    /// <summary>
    /// The left-space penalty rules the dictionary ships (those of ko-dic, for
    /// one), as JSON text such as <c>{"rules":[{"pos":["JKS"],"cost":6000}]}</c>:
    /// what <see cref="TokenizerBuilder.SetSpacePenaltyJson"/> and
    /// <see cref="TokenizerOptions.SpacePenaltyJson"/> take. Null for a
    /// metadata without rules.
    /// </summary>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    public string? SpacePenaltyJson
    {
        get
        {
            lock (gate)
            {
                ObjectDisposedException.ThrowIf(disposed, this);
                LinderaStr json = Native.lindera_metadata_space_penalty_json(handle);
                unsafe
                {
                    return json.Ptr is null ? null : Utf8Arg.ToManaged(json);
                }
            }
        }
    }

    /// <summary>A copy of the schema of the dictionary: the fields of the rows of its lexicons. The caller disposes it.</summary>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    public Schema GetDictionarySchema() => Schema.Of(Use(Native.lindera_metadata_dictionary_schema));

    /// <summary>Sets the schema of the dictionary, of which the metadata takes a copy.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="schema"/> is null.</exception>
    /// <exception cref="ObjectDisposedException">The metadata or the schema was disposed.</exception>
    public void SetDictionarySchema(Schema schema)
    {
        ArgumentNullException.ThrowIfNull(schema);
        Change(h => (Native.lindera_metadata_set_dictionary_schema(h, schema.Handle, out nint e), e));
    }

    /// <summary>
    /// A copy of the schema of the user dictionaries: the fields of a simple
    /// entry of a CSV (<c>surface</c>, <c>reading</c> and
    /// <c>pronunciation</c> by default). The caller disposes it.
    /// </summary>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    public Schema GetUserDictionarySchema() => Schema.Of(Use(Native.lindera_metadata_user_dictionary_schema));

    /// <summary>Sets the schema of the user dictionaries, of which the metadata takes a copy.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="schema"/> is null.</exception>
    /// <exception cref="ObjectDisposedException">The metadata or the schema was disposed.</exception>
    public void SetUserDictionarySchema(Schema schema)
    {
        ArgumentNullException.ThrowIfNull(schema);
        Change(h => (Native.lindera_metadata_set_user_dictionary_schema(h, schema.Handle, out nint e), e));
    }

    /// <summary>
    /// Runs a call of the C API that reads the metadata (loading or building
    /// with it), in the turn of the metadata: a call that changes it does not
    /// run meanwhile.
    /// </summary>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    internal T Use<T>(Func<MetadataHandle, T> call)
    {
        lock (gate)
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            return call(handle);
        }
    }

    /// <summary>Frees the metadata. A second call does nothing.</summary>
    public void Dispose()
    {
        lock (gate)
        {
            disposed = true;
            handle.Dispose();
        }
    }

    private enum Text
    {
        Name,
        Encoding,
        DefaultFieldValue,
    }

    private string ReadText(Func<MetadataHandle, LinderaStr> read) => Use(h => Utf8Arg.ToManaged(read(h)));

    private void SetText(string value, Text text)
    {
        ArgumentNullException.ThrowIfNull(value, nameof(value));
        using var arg = new Utf8Arg(value, nameof(value));
        lock (gate)
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            uint status;
            nint error;
            unsafe
            {
                fixed (byte* p = arg)
                {
                    status = text switch
                    {
                        Text.Name => Native.lindera_metadata_set_name(handle, p, arg.Length, out error),
                        Text.Encoding => Native.lindera_metadata_set_encoding(handle, p, arg.Length, out error),
                        _ => Native.lindera_metadata_set_default_field_value(handle, p, arg.Length, out error),
                    };
                }
            }
            LinderaException.ThrowIfFailed(status, error);
        }
    }

    private void Change(Func<MetadataHandle, (uint Status, nint Error)> call)
    {
        lock (gate)
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            (uint status, nint error) = call(handle);
            LinderaException.ThrowIfFailed(status, error);
        }
    }
}

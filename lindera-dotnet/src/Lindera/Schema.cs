using Lindera.Interop;

namespace Lindera;

/// <summary>
/// The schema of a dictionary: the names of the fields of its entries, in the
/// order of the columns of its CSV. The constructor and
/// <see cref="CreateDefault"/> make one, and a <see cref="Metadata"/> gives
/// copies of its two. <see cref="Dispose"/> frees it.
/// </summary>
/// <remarks>
/// <para>
/// The first four fields of a schema are the surface, the left context ID,
/// the right context ID and the cost, whatever their names. The fields after
/// them are the dictionary's own, the custom fields: they are what a token
/// gives as its <see cref="Token.Details"/>.
/// </para>
/// <para>A schema does not change once it is made, and threads may use one at the same time.</para>
/// </remarks>
public sealed class Schema : IDisposable
{
    private readonly SchemaHandle handle;
    private volatile bool disposed;

    /// <summary>Makes a schema from the names of its fields, in the order of the columns. The schema copies the names.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="fields"/> or one of its names is null.</exception>
    /// <exception cref="ArgumentException">A name has a lone surrogate, which has no UTF-8.</exception>
    public Schema(IEnumerable<string> fields)
    {
        ArgumentNullException.ThrowIfNull(fields);
        LinderaLibrary.EnsureCompatible();
        using var names = new Utf8Texts(fields.ToArray(), nameof(fields));
        SchemaHandle made = null!;
        nint error = 0;
        uint status;
        unsafe
        {
            status = names.Call((array, count) => Native.lindera_schema_new(array, count, out made, out error));
        }
        if (status != 0)
        {
            made.Dispose();
            LinderaException.ThrowIfFailed(status, error);
        }
        handle = made;
    }

    private Schema(SchemaHandle handle) => this.handle = handle;

    /// <summary>
    /// Makes the default schema, of 13 fields: <c>surface</c>,
    /// <c>left_context_id</c>, <c>right_context_id</c>, <c>cost</c>,
    /// <c>major_pos</c>, <c>pos_detail_1</c>, <c>pos_detail_2</c>,
    /// <c>pos_detail_3</c>, <c>conjugation_type</c>,
    /// <c>conjugation_form</c>, <c>base_form</c>, <c>reading</c> and
    /// <c>pronunciation</c>.
    /// </summary>
    public static Schema CreateDefault()
    {
        LinderaLibrary.EnsureCompatible();
        return Of(Native.lindera_schema_default());
    }

    /// <summary>The schema of a schema of the library, which it owns from then on; the library gives none when it panics.</summary>
    internal static Schema Of(SchemaHandle handle)
    {
        if (handle.IsInvalid)
        {
            handle.Dispose();
            throw Penalty.NoObject("schema");
        }
        return new Schema(handle);
    }

    /// <summary>The number of fields.</summary>
    /// <exception cref="ObjectDisposedException">The schema was disposed.</exception>
    public int FieldCount => checked((int)Native.lindera_schema_field_count(Handle));

    /// <summary>The names of the fields, in their order.</summary>
    /// <exception cref="ObjectDisposedException">The schema was disposed.</exception>
    public IReadOnlyList<string> Fields
    {
        get
        {
            SchemaHandle h = Handle;
            return h.Hold(() => ToList(Native.lindera_schema_fields(h)));
        }
    }

    /// <summary>
    /// The names of the fields after the first four (the surface, the two
    /// context IDs and the cost), in their order: the fields a token gives as
    /// its details.
    /// </summary>
    /// <exception cref="ObjectDisposedException">The schema was disposed.</exception>
    public IReadOnlyList<string> CustomFields
    {
        get
        {
            SchemaHandle h = Handle;
            return h.Hold(() => ToList(Native.lindera_schema_custom_fields(h)));
        }
    }

    /// <summary>The index of the field of a name, from 0, or null when the schema has no such field.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="name"/> is null.</exception>
    /// <exception cref="ObjectDisposedException">The schema was disposed.</exception>
    public int? IndexOf(string name)
    {
        ArgumentNullException.ThrowIfNull(name);
        using var arg = new Utf8Arg(name, nameof(name));
        nuint index = 0;
        byte found;
        unsafe
        {
            fixed (byte* p = arg)
            {
                found = Native.lindera_schema_field_index(Handle, p, arg.Length, &index);
            }
        }
        return found != 0 ? checked((int)index) : null;
    }

    /// <summary>The name of the field at an index, or null for an index the schema does not have.</summary>
    /// <exception cref="ObjectDisposedException">The schema was disposed.</exception>
    public string? NameAt(int index)
    {
        SchemaHandle h = Handle;
        return h.Hold(() =>
        {
            // A negative index becomes one no schema has.
            LinderaStr name = Native.lindera_schema_field_name(h, (nuint)index);
            unsafe
            {
                return name.Ptr is null ? null : Utf8Arg.ToManaged(name);
            }
        });
    }

    /// <summary>The definition of the field of a name: its index and what it holds; null when the schema has no such field.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="name"/> is null.</exception>
    /// <exception cref="ObjectDisposedException">The schema was disposed.</exception>
    public FieldDefinition? Field(string name)
    {
        ArgumentNullException.ThrowIfNull(name);
        using var arg = new Utf8Arg(name, nameof(name));
        FieldDefinitionHandle definition;
        unsafe
        {
            fixed (byte* p = arg)
            {
                definition = Native.lindera_schema_field_by_name(Handle, p, arg.Length);
            }
        }
        using (definition)
        {
            if (definition.IsInvalid)
            {
                return null;
            }
            LinderaStr description = Native.lindera_field_definition_description(definition);
            string? text;
            unsafe
            {
                text = description.Ptr is null ? null : Utf8Arg.ToManaged(description);
            }
            return new FieldDefinition(
                checked((int)Native.lindera_field_definition_index(definition)),
                Utf8Arg.ToManaged(Native.lindera_field_definition_name(definition)),
                (FieldType)Native.lindera_field_definition_field_type(definition),
                text);
        }
    }

    /// <summary>
    /// Checks the values of one entry (a row of a CSV), in the order of the
    /// fields, against the schema. Values after the fields of the schema are
    /// not checked.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="record"/> or one of its values is null.</exception>
    /// <exception cref="ObjectDisposedException">The schema was disposed.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.Validation"/> when the record has
    /// fewer values than the schema has fields, or when a value of a field of
    /// the schema is empty (blank, for the context IDs and the cost); the
    /// message names the field.
    /// </exception>
    public void ValidateRecord(IReadOnlyList<string> record)
    {
        using var values = new Utf8Texts(record, nameof(record));
        SchemaHandle h = Handle;
        nint error = 0;
        uint status;
        unsafe
        {
            status = values.Call((array, count) => Native.lindera_schema_validate_record(h, array, count, out error));
        }
        LinderaException.ThrowIfFailed(status, error);
    }

    /// <summary>The handle, for a call of the C API; throws after <see cref="Dispose"/>.</summary>
    internal SchemaHandle Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(disposed, this);
            return handle;
        }
    }

    /// <summary>Frees the schema. A second call does nothing. A metadata that was given the schema has a copy of it.</summary>
    public void Dispose()
    {
        disposed = true;
        handle.Dispose();
    }

    private static unsafe string[] ToList(LinderaStrs strings)
    {
        if (strings.Ptr is null || strings.Len == 0)
        {
            return [];
        }
        var names = new string[checked((int)strings.Len)];
        for (int i = 0; i < names.Length; i++)
        {
            names[i] = Utf8Arg.ToManaged(strings.Ptr[i]);
        }
        return names;
    }
}

/// <summary>What a field of a schema holds.</summary>
public enum FieldType
{
    /// <summary>The first field: the surface of the word.</summary>
    Surface = 0,

    /// <summary>The second field: the left context ID.</summary>
    LeftContextId = 1,

    /// <summary>The third field: the right context ID.</summary>
    RightContextId = 2,

    /// <summary>The fourth field: the cost of the word.</summary>
    Cost = 3,

    /// <summary>A field of the dictionary's own (a part of speech, a reading): every field after the fourth.</summary>
    Custom = 4,
}

/// <summary>The definition of one field of a schema: <see cref="Schema.Field"/> gives one.</summary>
/// <param name="Index">The index of the field in its schema, from 0.</param>
/// <param name="Name">The name of the field.</param>
/// <param name="Type">What the field holds.</param>
/// <param name="Description">A description of the field, or null; the definitions a schema gives have none.</param>
public readonly record struct FieldDefinition(int Index, string Name, FieldType Type, string? Description);

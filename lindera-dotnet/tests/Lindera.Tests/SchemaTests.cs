namespace Lindera.Tests;

/// <summary>
/// The schema and the definition of a field. They need no dictionary. The
/// values are those of the C tests (lindera-c/tests/c/test_metadata.c), as
/// in lindera-go/schema_test.go.
/// </summary>
public class SchemaTests
{
    /// <summary>The fields of the default schema.</summary>
    internal static readonly string[] DefaultFields =
    [
        "surface", "left_context_id", "right_context_id", "cost", "major_pos",
        "pos_detail_1", "pos_detail_2", "pos_detail_3", "conjugation_type",
        "conjugation_form", "base_form", "reading", "pronunciation",
    ];

    [Fact]
    public void The_default_schema()
    {
        using Schema schema = Schema.CreateDefault();
        Assert.Equal(13, schema.FieldCount);
        Assert.Equal(DefaultFields, schema.Fields);
        // The custom fields are the fields after the first four.
        Assert.Equal(DefaultFields[4..], schema.CustomFields);
    }

    [Fact]
    public void A_schema_of_names()
    {
        string[] names = ["surface", "left_context_id", "right_context_id", "cost", "pos", "読み"];
        string[] given = [.. names];
        using var schema = new Schema(given);
        // The schema has a copy of the names.
        Array.Fill(given, "changed");

        Assert.Equal(6, schema.FieldCount);
        Assert.Equal(names, schema.Fields);
        Assert.Equal(names[4..], schema.CustomFields);

        Assert.Equal("読み", schema.NameAt(5));
        Assert.Equal("surface", schema.NameAt(0));
        Assert.Null(schema.NameAt(6));
        Assert.Null(schema.NameAt(-1));
        Assert.Equal(5, schema.IndexOf("読み"));
        Assert.Equal(0, schema.IndexOf("surface"));
        Assert.Null(schema.IndexOf("reading"));
    }

    [Fact]
    public void The_first_four_fields_are_the_surface_the_context_ids_and_the_cost()
    {
        using var schema = new Schema(["surface", "left_context_id", "right_context_id", "cost", "pos", "読み"]);
        FieldDefinition[] expected =
        [
            new(0, "surface", FieldType.Surface, null),
            new(1, "left_context_id", FieldType.LeftContextId, null),
            new(2, "right_context_id", FieldType.RightContextId, null),
            new(3, "cost", FieldType.Cost, null),
            new(4, "pos", FieldType.Custom, null),
            new(5, "読み", FieldType.Custom, null),
        ];
        foreach (FieldDefinition field in expected)
        {
            Assert.Equal(field, schema.Field(field.Name));
        }
        Assert.Null(schema.Field("reading"));

        // By their place, whatever their names.
        using var other = new Schema(["表層", "左", "右", "コスト", "品詞"]);
        Assert.Equal(new FieldDefinition(2, "右", FieldType.RightContextId, null), other.Field("右"));
        Assert.Equal(FieldType.Custom, other.Field("品詞")?.Type);
    }

    [Fact]
    public void The_names_of_the_field_types()
    {
        Assert.Equal("surface", LinderaNames.Of(FieldType.Surface));
        Assert.Equal("left_context_id", LinderaNames.Of(FieldType.LeftContextId));
        Assert.Equal("right_context_id", LinderaNames.Of(FieldType.RightContextId));
        Assert.Equal("cost", LinderaNames.Of(FieldType.Cost));
        Assert.Equal("custom", LinderaNames.Of(FieldType.Custom));
        Assert.Equal("unknown", LinderaNames.Of((FieldType)5));
    }

    [Fact]
    public void A_record_is_checked_against_the_schema()
    {
        using var schema = new Schema(["surface", "left_context_id", "right_context_id", "cost", "reading"]);
        string[] record = ["東京", "1", "2", "3", "トウキョウ"];
        schema.ValidateRecord(record);
        // Values after the fields of the schema are not checked.
        schema.ValidateRecord([.. record, ""]);

        // Fewer values than the schema has fields.
        var e = Assert.Throws<LinderaException>(() => schema.ValidateRecord(record[..2]));
        Assert.Equal(LinderaErrorKind.Validation, e.Kind);
        Assert.Equal("CSV row has 2 fields but schema requires 5 fields", e.Message);
        // A value that is empty.
        e = Assert.Throws<LinderaException>(() => schema.ValidateRecord(["東京", "1", "2", "3", ""]));
        Assert.Equal(LinderaErrorKind.Validation, e.Kind);
        Assert.Equal("Field reading is missing or empty", e.Message);
        // The context IDs and the cost may not be blank either.
        e = Assert.Throws<LinderaException>(() => schema.ValidateRecord(["東京", "1", "2", " ", "トウキョウ"]));
        Assert.Equal(LinderaErrorKind.Validation, e.Kind);
        // A value that is no context ID or cost may be blank.
        schema.ValidateRecord(["東京", "1", "2", "3", " "]);
        // No value.
        e = Assert.Throws<LinderaException>(() => schema.ValidateRecord([]));
        Assert.Equal(LinderaErrorKind.Validation, e.Kind);
    }

    [Fact]
    public void The_arguments_that_are_refused()
    {
        Assert.Throws<ArgumentNullException>(() => new Schema(null!));
        Assert.Throws<ArgumentNullException>(() => new Schema(["surface", null!]));
        // A lone surrogate has no UTF-8.
        Assert.Throws<ArgumentException>(() => new Schema(["surface", "\ud800"]));

        using Schema schema = Schema.CreateDefault();
        Assert.Throws<ArgumentNullException>(() => schema.IndexOf(null!));
        Assert.Throws<ArgumentNullException>(() => schema.Field(null!));
        Assert.Throws<ArgumentNullException>(() => schema.ValidateRecord(null!));
        Assert.Throws<ArgumentNullException>(() => schema.ValidateRecord(["東京", null!]));
        Assert.Throws<ArgumentException>(() => schema.IndexOf("\ud800"));

        // A schema of no field is a schema.
        using var empty = new Schema([]);
        Assert.Equal(0, empty.FieldCount);
        Assert.Empty(empty.Fields);
        Assert.Empty(empty.CustomFields);
    }

    [Fact]
    public void A_schema_that_is_disposed()
    {
        var schema = new Schema(["surface", "left_context_id", "right_context_id", "cost", "pos"]);
        schema.Dispose();
        schema.Dispose();
        // The exception names the schema, not the handle inside it.
        Assert.Equal(typeof(Schema).FullName, Assert.Throws<ObjectDisposedException>(() => schema.FieldCount).ObjectName);
        Assert.Throws<ObjectDisposedException>(() => schema.Fields);
        Assert.Throws<ObjectDisposedException>(() => schema.CustomFields);
        Assert.Throws<ObjectDisposedException>(() => schema.NameAt(0));
        Assert.Throws<ObjectDisposedException>(() => schema.IndexOf("pos"));
        Assert.Throws<ObjectDisposedException>(() => schema.Field("pos"));
        Assert.Throws<ObjectDisposedException>(() => schema.ValidateRecord(["東京", "1", "2", "3", "名詞"]));
        using var metadata = new Metadata();
        Assert.Throws<ObjectDisposedException>(() => metadata.SetDictionarySchema(schema));
    }
}

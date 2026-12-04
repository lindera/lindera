package lindera

import (
	"errors"
	"reflect"
	"testing"
)

// The schema and the definition of a field. They need no dictionary. The
// values are those of the C tests (lindera-c/tests/c/test_metadata.c).

// defaultFields are the fields of the default schema.
var defaultFields = []string{
	"surface", "left_context_id", "right_context_id", "cost", "major_pos",
	"pos_detail_1", "pos_detail_2", "pos_detail_3", "conjugation_type",
	"conjugation_form", "base_form", "reading", "pronunciation",
}

// testSchema makes a schema of the names given.
func testSchema(t *testing.T, fields ...string) *Schema {
	t.Helper()
	schema, err := NewSchema(fields)
	if err != nil {
		t.Fatal(err)
	}
	return schema
}

func TestDefaultSchema(t *testing.T) {
	schema, err := DefaultSchema()
	if err != nil {
		t.Fatal(err)
	}
	if got := schema.FieldCount(); got != 13 {
		t.Errorf("FieldCount() = %d, want 13", got)
	}
	if got := schema.Fields(); !reflect.DeepEqual(got, defaultFields) {
		t.Errorf("Fields() = %q, want %q", got, defaultFields)
	}
	// The custom fields are the fields after the first four.
	if got := schema.CustomFields(); !reflect.DeepEqual(got, defaultFields[4:]) {
		t.Errorf("CustomFields() = %q, want %q", got, defaultFields[4:])
	}
}

func TestSchema(t *testing.T) {
	names := []string{"surface", "left_context_id", "right_context_id", "cost", "pos", "読み"}
	given := append([]string{}, names...)
	schema := testSchema(t, given...)
	// The schema has a copy of the names.
	for i := range given {
		given[i] = "changed"
	}
	if got := schema.FieldCount(); got != 6 {
		t.Errorf("FieldCount() = %d, want 6", got)
	}
	if got := schema.Fields(); !reflect.DeepEqual(got, names) {
		t.Errorf("Fields() = %q, want %q", got, names)
	}
	if got := schema.CustomFields(); !reflect.DeepEqual(got, names[4:]) {
		t.Errorf("CustomFields() = %q, want %q", got, names[4:])
	}

	if name, ok := schema.FieldName(5); !ok || name != "読み" {
		t.Errorf("FieldName(5) = %q, %v", name, ok)
	}
	for _, index := range []int{6, -1} {
		if name, ok := schema.FieldName(index); ok || name != "" {
			t.Errorf("FieldName(%d) = %q, %v, want no field", index, name, ok)
		}
	}
	if index, ok := schema.FieldIndex("読み"); !ok || index != 5 {
		t.Errorf("FieldIndex(読み) = %d, %v, want 5", index, ok)
	}
	if index, ok := schema.FieldIndex("surface"); !ok || index != 0 {
		t.Errorf("FieldIndex(surface) = %d, %v, want 0", index, ok)
	}
	if index, ok := schema.FieldIndex("reading"); ok || index != 0 {
		t.Errorf("FieldIndex(reading) = %d, %v, want no field", index, ok)
	}
}

// The first four fields are the surface, the context IDs and the cost; the
// others are custom.
func TestSchemaField(t *testing.T) {
	schema := testSchema(t, "surface", "left_context_id", "right_context_id", "cost", "pos", "読み")
	for i, want := range []FieldDefinition{
		{Index: 0, Name: "surface", Type: FieldTypeSurface},
		{Index: 1, Name: "left_context_id", Type: FieldTypeLeftContextID},
		{Index: 2, Name: "right_context_id", Type: FieldTypeRightContextID},
		{Index: 3, Name: "cost", Type: FieldTypeCost},
		{Index: 4, Name: "pos", Type: FieldTypeCustom},
		{Index: 5, Name: "読み", Type: FieldTypeCustom},
	} {
		got, ok := schema.Field(want.Name)
		if !ok || got != want {
			t.Errorf("Field(%s) = %+v, %v, want %+v", want.Name, got, ok, want)
		}
		if i != got.Index {
			t.Errorf("Field(%s).Index = %d, want %d", want.Name, got.Index, i)
		}
	}
	if got, ok := schema.Field("reading"); ok || got != (FieldDefinition{}) {
		t.Errorf("Field(reading) = %+v, %v, want no field", got, ok)
	}
}

func TestFieldTypeNames(t *testing.T) {
	for fieldType, name := range map[FieldType]string{
		FieldTypeSurface:        "surface",
		FieldTypeLeftContextID:  "left_context_id",
		FieldTypeRightContextID: "right_context_id",
		FieldTypeCost:           "cost",
		FieldTypeCustom:         "custom",
		FieldType(5):            "unknown",
	} {
		if got := fieldType.String(); got != name {
			t.Errorf("FieldType(%d).String() = %q, want %q", uint32(fieldType), got, name)
		}
	}
}

func TestSchemaValidateRecord(t *testing.T) {
	schema := testSchema(t, "surface", "left_context_id", "right_context_id", "cost", "reading")
	record := []string{"東京", "1", "2", "3", "トウキョウ"}
	if err := schema.ValidateRecord(record); err != nil {
		t.Errorf("ValidateRecord(%q) = %v", record, err)
	}
	// Values after the fields of the schema are not checked.
	if err := schema.ValidateRecord(append(append([]string{}, record...), "")); err != nil {
		t.Errorf("ValidateRecord with a value more = %v", err)
	}

	// Fewer values than the schema has fields.
	err := schema.ValidateRecord(record[:2])
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindValidation || e.Message != "CSV row has 2 fields but schema requires 5 fields" {
		t.Errorf("ValidateRecord of 2 values = %v", err)
	}
	if !errors.Is(err, ErrValidation) {
		t.Errorf("ValidateRecord of 2 values: errors.Is(err, ErrValidation) is false")
	}
	// A value that is empty.
	err = schema.ValidateRecord([]string{"東京", "1", "2", "3", ""})
	if !errors.As(err, &e) || e.Kind != KindValidation || e.Message != "Field reading is missing or empty" {
		t.Errorf("ValidateRecord with an empty value = %v", err)
	}
	// The context IDs and the cost may not be blank either.
	err = schema.ValidateRecord([]string{"東京", "1", "2", " ", "トウキョウ"})
	if !errors.As(err, &e) || e.Kind != KindValidation {
		t.Errorf("ValidateRecord with a blank cost = %v, want a validation error", err)
	}
	// A value that is no field of the schema may be blank.
	if err := schema.ValidateRecord([]string{"東京", "1", "2", "3", " "}); err != nil {
		t.Errorf("ValidateRecord with a blank reading = %v", err)
	}
	// No value.
	if err := schema.ValidateRecord(nil); !errors.Is(err, ErrValidation) {
		t.Errorf("ValidateRecord(nil) = %v, want a validation error", err)
	}
}

func TestNewSchemaOfNamesThatAreNotUTF8(t *testing.T) {
	schema, err := NewSchema([]string{"surface", "\xe8\xaa"})
	if !errors.Is(err, ErrInvalidArgument) || schema != nil {
		t.Errorf("NewSchema = %v, %v, want an invalid argument", schema, err)
	}
	// A schema of no field is a schema.
	empty, err := NewSchema(nil)
	if err != nil || empty.FieldCount() != 0 || len(empty.Fields()) != 0 || len(empty.CustomFields()) != 0 {
		t.Errorf("NewSchema(nil): %v", err)
	}
}

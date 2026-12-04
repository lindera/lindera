package lindera

// #include "lindera.h"
import "C"

import (
	"runtime"
	"unsafe"
)

// Schema is the schema of a dictionary: the names of the fields of its
// entries, in the order of the columns of its CSV. [NewSchema] and
// [DefaultSchema] make one, and a [Metadata] gives copies of its two.
//
// The first four fields of a schema are the surface, the left context ID,
// the right context ID and the cost, whatever their names. The fields after
// them are the dictionary's own, the custom fields: they are what a token
// gives as its details.
//
// A Schema does not change once it is made, and goroutines may use one at
// the same time. It is freed when it is no longer reachable.
type Schema struct {
	_ noCopy

	ptr *C.LinderaSchema
}

// newSchema makes the Schema of a schema of the library, which it owns from
// then on, or fails when the library gave none.
func newSchema(ptr *C.LinderaSchema) (*Schema, error) {
	if ptr == nil {
		return nil, errNoObject("schema")
	}
	s := &Schema{ptr: ptr}
	runtime.AddCleanup(s, func(ptr *C.LinderaSchema) { C.lindera_schema_free(ptr) }, ptr)
	return s, nil
}

// NewSchema makes a schema from the names of its fields, in the order of the
// columns.
//
// It fails with an error of the kind [KindInvalidArgument] when a name is
// not UTF-8.
func NewSchema(fields []string) (*Schema, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	array, free := textsArg(fields)
	defer free()
	var out *C.LinderaSchema
	var cerr *C.LinderaError
	status := C.lindera_schema_new(unsafe.SliceData(array), C.size_t(len(array)), &out, &cerr)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	return newSchema(out)
}

// DefaultSchema makes the default schema, of 13 fields: surface,
// left_context_id, right_context_id, cost, major_pos, pos_detail_1,
// pos_detail_2, pos_detail_3, conjugation_type, conjugation_form, base_form,
// reading and pronunciation.
func DefaultSchema() (*Schema, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	return newSchema(C.lindera_schema_default())
}

// use runs a call of the library with the schema, which is not freed while
// the call runs. No schema (nil) is none for the library too.
func (s *Schema) use(call func(ptr *C.LinderaSchema) error) error {
	if s == nil {
		return call(nil)
	}
	defer runtime.KeepAlive(s)
	return call(s.ptr)
}

// FieldCount returns the number of fields.
func (s *Schema) FieldCount() int {
	defer runtime.KeepAlive(s)
	return int(C.lindera_schema_field_count(s.ptr))
}

// Fields returns the names of the fields, in their order.
func (s *Schema) Fields() []string {
	defer runtime.KeepAlive(s)
	return goStrings(C.lindera_schema_fields(s.ptr))
}

// CustomFields returns the names of the fields after the first four (the
// surface, the two context IDs and the cost), in their order: the fields a
// token gives as its details.
func (s *Schema) CustomFields() []string {
	defer runtime.KeepAlive(s)
	return goStrings(C.lindera_schema_custom_fields(s.ptr))
}

// FieldIndex returns the index of the field of a name, from 0. The second
// value is false when the schema has no such field.
func (s *Schema) FieldIndex(name string) (int, bool) {
	defer runtime.KeepAlive(s)
	var index C.size_t
	p, n := textArg(name)
	found := bool(C.lindera_schema_field_index(s.ptr, p, n, &index))
	runtime.KeepAlive(name)
	if !found {
		return 0, false
	}
	return int(index), true
}

// FieldName returns the name of the field at an index. The second value is
// false for an index the schema does not have.
func (s *Schema) FieldName(index int) (string, bool) {
	defer runtime.KeepAlive(s)
	// A negative index becomes one no schema has.
	name := C.lindera_schema_field_name(s.ptr, C.size_t(index))
	if name.ptr == nil {
		return "", false
	}
	return goString(name), true
}

// Field returns the definition of the field of a name: its index and what
// it holds. The second value is false when the schema has no such field.
func (s *Schema) Field(name string) (FieldDefinition, bool) {
	defer runtime.KeepAlive(s)
	p, n := textArg(name)
	definition := C.lindera_schema_field_by_name(s.ptr, p, n)
	runtime.KeepAlive(name)
	if definition == nil {
		return FieldDefinition{}, false
	}
	defer C.lindera_field_definition_free(definition)
	return FieldDefinition{
		Index:       int(C.lindera_field_definition_index(definition)),
		Name:        goString(C.lindera_field_definition_name(definition)),
		Type:        FieldType(C.lindera_field_definition_field_type(definition)),
		Description: goString(C.lindera_field_definition_description(definition)),
	}, true
}

// ValidateRecord checks the values of one entry (a row of a CSV), in the
// order of the fields, against the schema.
//
// It fails with an error of the kind [KindValidation] when the record has
// fewer values than the schema has fields, or when a value of a field of the
// schema is empty (blank, for the context IDs and the cost); the message
// names the field. Values after the fields of the schema are not checked.
func (s *Schema) ValidateRecord(record []string) error {
	defer runtime.KeepAlive(s)
	array, free := textsArg(record)
	defer free()
	var cerr *C.LinderaError
	status := C.lindera_schema_validate_record(s.ptr, unsafe.SliceData(array), C.size_t(len(array)), &cerr)
	return takeError(status, cerr)
}

// FieldType is what a field of a schema holds.
type FieldType uint32

// What the fields of a schema hold.
const (
	// FieldTypeSurface is the first field: the surface of the word.
	FieldTypeSurface FieldType = C.LINDERA_FIELD_TYPE_SURFACE
	// FieldTypeLeftContextID is the second field: the left context ID.
	FieldTypeLeftContextID FieldType = C.LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID
	// FieldTypeRightContextID is the third field: the right context ID.
	FieldTypeRightContextID FieldType = C.LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID
	// FieldTypeCost is the fourth field: the cost of the word.
	FieldTypeCost FieldType = C.LINDERA_FIELD_TYPE_COST
	// FieldTypeCustom is every field after the fourth.
	FieldTypeCustom FieldType = C.LINDERA_FIELD_TYPE_CUSTOM
)

// String returns the name the library gives the field type, such as
// "left_context_id", or "unknown" for a value that is no field type.
func (t FieldType) String() string {
	return C.GoString(C.lindera_field_type_name(C.LinderaFieldType(t)))
}

// FieldDefinition is the definition of one field of a schema.
// [Schema.Field] gives one.
type FieldDefinition struct {
	// Index is the index of the field in its schema, from 0.
	Index int
	// Name is the name of the field.
	Name string
	// Type is what the field holds.
	Type FieldType
	// Description describes the field. The definitions a schema gives
	// have none.
	Description string
}

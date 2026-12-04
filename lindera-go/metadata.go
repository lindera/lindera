package lindera

// #include "lindera.h"
import "C"

import "runtime"

// Metadata is the metadata of a dictionary: what its metadata.json holds.
// [NewMetadata] makes one with the default values, [LoadMetadata] reads one
// from a file, and [Dictionary.Metadata] gives a copy of that of a
// dictionary that is loaded.
//
// A dictionary is built with a metadata ([BuildDictionary]), which says how
// its source files are read, and so is a user dictionary
// ([BuildUserDictionary], [LoadUserDictionary]). A metadata that was read
// from a file keeps the settings of the file that have no method here (the
// left-space penalty rules, the relabelling of the context IDs, the formats
// of the source files), so a dictionary built with it is built as
// `lindera dictionary build` builds it.
//
// A Metadata is for one goroutine at a time. It is freed when it is no
// longer reachable.
type Metadata struct {
	_ noCopy

	ptr *C.LinderaMetadata
}

// newMetadata makes the Metadata of a metadata of the library, which it
// owns from then on, or fails when the library gave none.
func newMetadata(ptr *C.LinderaMetadata) (*Metadata, error) {
	if ptr == nil {
		return nil, errNoObject("metadata")
	}
	m := &Metadata{ptr: ptr}
	runtime.AddCleanup(m, func(ptr *C.LinderaMetadata) { C.lindera_metadata_free(ptr) }, ptr)
	return m, nil
}

// NewMetadata makes a metadata with the default values: the name "default",
// the encoding "UTF-8", a default word cost of -10000, default context IDs
// of 1288, a default field value of "*", the two flags off, the default
// schema ([DefaultSchema]) for the dictionary, and the schema surface,
// reading, pronunciation for the user dictionaries.
func NewMetadata() (*Metadata, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	return newMetadata(C.lindera_metadata_new())
}

// LoadMetadata reads a metadata from a JSON file, such as the metadata.json
// of a dictionary.
//
// It fails with an error of the kind [KindIO] when the file cannot be read,
// and of the kind [KindParse] when it is not the JSON of a metadata.
func LoadMetadata(path string) (*Metadata, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var out *C.LinderaMetadata
	var cerr *C.LinderaError
	p, n := textArg(path)
	status := C.lindera_metadata_from_json_file(p, n, &out, &cerr)
	runtime.KeepAlive(path)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	return newMetadata(out)
}

// Metadata returns a copy of the metadata of the dictionary, which the
// dictionary does not need afterwards. It fails with [ErrClosed] after
// Close.
func (d *Dictionary) Metadata() (*Metadata, error) {
	var out *C.LinderaMetadata
	err := d.use(func(ptr *C.LinderaDictionary) error {
		out = C.lindera_dictionary_metadata(ptr)
		return nil
	})
	if err != nil {
		return nil, err
	}
	return newMetadata(out)
}

// use runs a call of the library with the metadata, which is not freed
// while the call runs. No metadata (nil) is none for the library too.
func (m *Metadata) use(call func(ptr *C.LinderaMetadata) error) error {
	if m == nil {
		return call(nil)
	}
	defer runtime.KeepAlive(m)
	return call(m.ptr)
}

// set runs a function of the library that sets a value of the metadata.
func (m *Metadata) set(f func(ptr *C.LinderaMetadata, cerr **C.LinderaError) C.LinderaStatus) error {
	defer runtime.KeepAlive(m)
	var cerr *C.LinderaError
	status := f(m.ptr, &cerr)
	return takeError(status, cerr)
}

// Name returns the name of the dictionary.
func (m *Metadata) Name() string {
	defer runtime.KeepAlive(m)
	return goString(C.lindera_metadata_name(m.ptr))
}

// SetName sets the name of the dictionary.
func (m *Metadata) SetName(name string) error {
	return m.set(func(ptr *C.LinderaMetadata, cerr **C.LinderaError) C.LinderaStatus {
		p, n := textArg(name)
		defer runtime.KeepAlive(name)
		return C.lindera_metadata_set_name(ptr, p, n, cerr)
	})
}

// Encoding returns the character encoding of the source files of the
// dictionary, for example "UTF-8" or "EUC-JP".
func (m *Metadata) Encoding() string {
	defer runtime.KeepAlive(m)
	return goString(C.lindera_metadata_encoding(m.ptr))
}

// SetEncoding sets the character encoding of the source files of the
// dictionary. A name that is no encoding fails when a dictionary is built
// with the metadata.
func (m *Metadata) SetEncoding(encoding string) error {
	return m.set(func(ptr *C.LinderaMetadata, cerr **C.LinderaError) C.LinderaStatus {
		p, n := textArg(encoding)
		defer runtime.KeepAlive(encoding)
		return C.lindera_metadata_set_encoding(ptr, p, n, cerr)
	})
}

// DefaultWordCost returns the cost of an entry of a user dictionary that
// gives none (a simple entry).
func (m *Metadata) DefaultWordCost() int16 {
	defer runtime.KeepAlive(m)
	return int16(C.lindera_metadata_default_word_cost(m.ptr))
}

// SetDefaultWordCost sets the cost of an entry of a user dictionary that
// gives none.
func (m *Metadata) SetDefaultWordCost(cost int16) error {
	return m.set(func(ptr *C.LinderaMetadata, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_metadata_set_default_word_cost(ptr, C.int16_t(cost), cerr)
	})
}

// DefaultLeftContextID returns the left context ID of an entry of a user
// dictionary that gives none.
func (m *Metadata) DefaultLeftContextID() uint16 {
	defer runtime.KeepAlive(m)
	return uint16(C.lindera_metadata_default_left_context_id(m.ptr))
}

// SetDefaultLeftContextID sets the left context ID of an entry of a user
// dictionary that gives none.
func (m *Metadata) SetDefaultLeftContextID(id uint16) error {
	return m.set(func(ptr *C.LinderaMetadata, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_metadata_set_default_left_context_id(ptr, C.uint16_t(id), cerr)
	})
}

// DefaultRightContextID returns the right context ID of an entry of a user
// dictionary that gives none.
func (m *Metadata) DefaultRightContextID() uint16 {
	defer runtime.KeepAlive(m)
	return uint16(C.lindera_metadata_default_right_context_id(m.ptr))
}

// SetDefaultRightContextID sets the right context ID of an entry of a user
// dictionary that gives none.
func (m *Metadata) SetDefaultRightContextID(id uint16) error {
	return m.set(func(ptr *C.LinderaMetadata, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_metadata_set_default_right_context_id(ptr, C.uint16_t(id), cerr)
	})
}

// DefaultFieldValue returns the value of the fields a simple entry of a
// user dictionary lacks ("*" by default).
func (m *Metadata) DefaultFieldValue() string {
	defer runtime.KeepAlive(m)
	return goString(C.lindera_metadata_default_field_value(m.ptr))
}

// SetDefaultFieldValue sets the value of the fields a simple entry of a
// user dictionary lacks.
func (m *Metadata) SetDefaultFieldValue(value string) error {
	return m.set(func(ptr *C.LinderaMetadata, cerr **C.LinderaError) C.LinderaStatus {
		p, n := textArg(value)
		defer runtime.KeepAlive(value)
		return C.lindera_metadata_set_default_field_value(ptr, p, n, cerr)
	})
}

// FlexibleCSV reports whether the rows of the CSV files may have a varying
// number of columns.
func (m *Metadata) FlexibleCSV() bool {
	defer runtime.KeepAlive(m)
	return bool(C.lindera_metadata_flexible_csv(m.ptr))
}

// SetFlexibleCSV sets whether the rows of the CSV files may have a varying
// number of columns.
func (m *Metadata) SetFlexibleCSV(flexible bool) error {
	return m.set(func(ptr *C.LinderaMetadata, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_metadata_set_flexible_csv(ptr, C.bool(flexible), cerr)
	})
}

// SkipInvalidCostOrID reports whether a build skips the rows with an
// invalid cost or context ID (one that is no number, or a context ID
// outside the connection matrix), instead of failing.
func (m *Metadata) SkipInvalidCostOrID() bool {
	defer runtime.KeepAlive(m)
	return bool(C.lindera_metadata_skip_invalid_cost_or_id(m.ptr))
}

// SetSkipInvalidCostOrID sets whether a build skips the rows with an invalid
// cost or context ID, instead of failing.
func (m *Metadata) SetSkipInvalidCostOrID(skip bool) error {
	return m.set(func(ptr *C.LinderaMetadata, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_metadata_set_skip_invalid_cost_or_id(ptr, C.bool(skip), cerr)
	})
}

// DictionarySchema returns a copy of the schema of the dictionary: the
// fields of the rows of its lexicons.
func (m *Metadata) DictionarySchema() (*Schema, error) {
	defer runtime.KeepAlive(m)
	return newSchema(C.lindera_metadata_dictionary_schema(m.ptr))
}

// SetDictionarySchema sets the schema of the dictionary, of which the
// metadata takes a copy. It fails with an error of the kind
// [KindInvalidArgument] for no schema (nil).
func (m *Metadata) SetDictionarySchema(schema *Schema) error {
	return schema.use(func(s *C.LinderaSchema) error {
		return m.set(func(ptr *C.LinderaMetadata, cerr **C.LinderaError) C.LinderaStatus {
			return C.lindera_metadata_set_dictionary_schema(ptr, s, cerr)
		})
	})
}

// UserDictionarySchema returns a copy of the schema of the user
// dictionaries: the fields of a simple entry of a CSV.
func (m *Metadata) UserDictionarySchema() (*Schema, error) {
	defer runtime.KeepAlive(m)
	return newSchema(C.lindera_metadata_user_dictionary_schema(m.ptr))
}

// SetUserDictionarySchema sets the schema of the user dictionaries, of
// which the metadata takes a copy. It fails with an error of the kind
// [KindInvalidArgument] for no schema (nil).
func (m *Metadata) SetUserDictionarySchema(schema *Schema) error {
	return schema.use(func(s *C.LinderaSchema) error {
		return m.set(func(ptr *C.LinderaMetadata, cerr **C.LinderaError) C.LinderaStatus {
			return C.lindera_metadata_set_user_dictionary_schema(ptr, s, cerr)
		})
	})
}

// SpacePenaltyJSON returns the left-space penalty rules the dictionary
// ships (those of ko-dic, for one), as JSON text such as
// {"rules":[{"pos":["JKS"],"cost":6000}]}: what
// [TokenizerBuilder.SetSpacePenaltyJSON] and [WithSpacePenaltyJSON] take.
// It is empty for a metadata without rules.
func (m *Metadata) SpacePenaltyJSON() string {
	defer runtime.KeepAlive(m)
	return goString(C.lindera_metadata_space_penalty_json(m.ptr))
}

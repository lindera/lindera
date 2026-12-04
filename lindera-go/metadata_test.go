package lindera

import (
	"errors"
	"reflect"
	"strings"
	"testing"
)

// The metadata of a dictionary. The values are those of the C tests
// (lindera-c/tests/c/test_metadata.c).

// fixtureFile is a file of the source of a small dictionary of the
// repository (resources/connection_id_mapping), which has one entry (東京).
func fixtureFile(t testing.TB, name string) string {
	t.Helper()
	return repoFile(t, "resources/connection_id_mapping/"+name)
}

// fixtureMetadata reads the metadata of that dictionary.
func fixtureMetadata(t testing.TB) *Metadata {
	t.Helper()
	metadata, err := LoadMetadata(fixtureFile(t, "metadata.json"))
	if err != nil {
		t.Fatal(err)
	}
	return metadata
}

// metadataValues are the values of a metadata that are no schema.
type metadataValues struct {
	Name                  string
	Encoding              string
	DefaultWordCost       int16
	DefaultLeftContextID  uint16
	DefaultRightContextID uint16
	DefaultFieldValue     string
	FlexibleCSV           bool
	SkipInvalidCostOrID   bool
	SpacePenaltyJSON      string
}

func valuesOf(m *Metadata) metadataValues {
	return metadataValues{
		Name:                  m.Name(),
		Encoding:              m.Encoding(),
		DefaultWordCost:       m.DefaultWordCost(),
		DefaultLeftContextID:  m.DefaultLeftContextID(),
		DefaultRightContextID: m.DefaultRightContextID(),
		DefaultFieldValue:     m.DefaultFieldValue(),
		FlexibleCSV:           m.FlexibleCSV(),
		SkipInvalidCostOrID:   m.SkipInvalidCostOrID(),
		SpacePenaltyJSON:      m.SpacePenaltyJSON(),
	}
}

func TestNewMetadata(t *testing.T) {
	metadata, err := NewMetadata()
	if err != nil {
		t.Fatal(err)
	}
	want := metadataValues{
		Name:                  "default",
		Encoding:              "UTF-8",
		DefaultWordCost:       -10000,
		DefaultLeftContextID:  1288,
		DefaultRightContextID: 1288,
		DefaultFieldValue:     "*",
	}
	if got := valuesOf(metadata); got != want {
		t.Errorf("the values of a new metadata = %+v, want %+v", got, want)
	}
}

// Each value is set alone: the others stay as they were.
func TestMetadataSetsItsValues(t *testing.T) {
	metadata, err := NewMetadata()
	if err != nil {
		t.Fatal(err)
	}
	want := valuesOf(metadata)
	for _, c := range []struct {
		what   string
		set    func() error
		expect func(*metadataValues)
	}{
		{"SetName", func() error { return metadata.SetName("辞書") }, func(v *metadataValues) { v.Name = "辞書" }},
		{"SetEncoding", func() error { return metadata.SetEncoding("EUC-JP") }, func(v *metadataValues) { v.Encoding = "EUC-JP" }},
		{"SetDefaultWordCost", func() error { return metadata.SetDefaultWordCost(-5000) }, func(v *metadataValues) { v.DefaultWordCost = -5000 }},
		{"SetDefaultLeftContextID", func() error { return metadata.SetDefaultLeftContextID(100) }, func(v *metadataValues) { v.DefaultLeftContextID = 100 }},
		{"SetDefaultRightContextID", func() error { return metadata.SetDefaultRightContextID(200) }, func(v *metadataValues) { v.DefaultRightContextID = 200 }},
		{"SetDefaultFieldValue", func() error { return metadata.SetDefaultFieldValue("N/A") }, func(v *metadataValues) { v.DefaultFieldValue = "N/A" }},
		{"SetFlexibleCSV", func() error { return metadata.SetFlexibleCSV(true) }, func(v *metadataValues) { v.FlexibleCSV = true }},
		{"SetSkipInvalidCostOrID", func() error { return metadata.SetSkipInvalidCostOrID(true) }, func(v *metadataValues) { v.SkipInvalidCostOrID = true }},
		{"SetFlexibleCSV(false)", func() error { return metadata.SetFlexibleCSV(false) }, func(v *metadataValues) { v.FlexibleCSV = false }},
		{"SetDefaultWordCost of the least cost", func() error { return metadata.SetDefaultWordCost(-32768) }, func(v *metadataValues) { v.DefaultWordCost = -32768 }},
		{"SetDefaultLeftContextID of the greatest ID", func() error { return metadata.SetDefaultLeftContextID(65535) }, func(v *metadataValues) { v.DefaultLeftContextID = 65535 }},
	} {
		if err := c.set(); err != nil {
			t.Fatalf("%s: %v", c.what, err)
		}
		c.expect(&want)
		if got := valuesOf(metadata); got != want {
			t.Errorf("after %s: the values = %+v, want %+v", c.what, got, want)
		}
	}

	// Text that is not UTF-8.
	if err := metadata.SetName("\xe8\xaa"); !errors.Is(err, ErrInvalidArgument) {
		t.Errorf("SetName of a name that is not UTF-8 = %v, want an invalid argument", err)
	}
	if got := metadata.Name(); got != "辞書" {
		t.Errorf("the name after a failure = %q", got)
	}
}

func TestMetadataSchemas(t *testing.T) {
	metadata, err := NewMetadata()
	if err != nil {
		t.Fatal(err)
	}
	fields := func(read func() (*Schema, error)) []string {
		t.Helper()
		schema, err := read()
		if err != nil {
			t.Fatal(err)
		}
		return schema.Fields()
	}
	userDefault := []string{"surface", "reading", "pronunciation"}
	names := []string{"surface", "left_context_id", "right_context_id", "cost", "pos"}

	// The schemas are read as copies.
	before, err := metadata.DictionarySchema()
	if err != nil {
		t.Fatal(err)
	}
	if got := before.Fields(); !reflect.DeepEqual(got, defaultFields) {
		t.Errorf("the schema of the dictionary = %q, want the default schema", got)
	}
	if got := fields(metadata.UserDictionarySchema); !reflect.DeepEqual(got, userDefault) {
		t.Errorf("the schema of the user dictionaries = %q, want %q", got, userDefault)
	}

	if err := metadata.SetDictionarySchema(testSchema(t, names...)); err != nil {
		t.Fatal(err)
	}
	if got := fields(metadata.DictionarySchema); !reflect.DeepEqual(got, names) {
		t.Errorf("the schema of the dictionary after it is set = %q, want %q", got, names)
	}
	// The copy that was read before is as it was, and so is the other
	// schema.
	if got := before.FieldCount(); got != 13 {
		t.Errorf("the copy that was read before has %d fields", got)
	}
	if got := fields(metadata.UserDictionarySchema); !reflect.DeepEqual(got, userDefault) {
		t.Errorf("the schema of the user dictionaries after the other is set = %q", got)
	}

	if err := metadata.SetUserDictionarySchema(testSchema(t, names[:2]...)); err != nil {
		t.Fatal(err)
	}
	if got := fields(metadata.UserDictionarySchema); !reflect.DeepEqual(got, names[:2]) {
		t.Errorf("the schema of the user dictionaries after it is set = %q, want %q", got, names[:2])
	}
	if got := fields(metadata.DictionarySchema); !reflect.DeepEqual(got, names) {
		t.Errorf("the schema of the dictionary after the other is set = %q", got)
	}

	// No schema.
	for what, set := range map[string]func(*Schema) error{
		"SetDictionarySchema":     metadata.SetDictionarySchema,
		"SetUserDictionarySchema": metadata.SetUserDictionarySchema,
	} {
		err := set(nil)
		var e *Error
		if !errors.As(err, &e) || e.Kind != KindInvalidArgument || e.Message != "schema is null" {
			t.Errorf("%s(nil) = %v, want an invalid argument", what, err)
		}
	}
}

func TestLoadMetadata(t *testing.T) {
	metadata := fixtureMetadata(t)
	if got := metadata.Name(); got != "connection_id_mapping" {
		t.Errorf("Name() = %q", got)
	}
	if got := metadata.DefaultLeftContextID(); got != 0 {
		t.Errorf("DefaultLeftContextID() = %d, want 0", got)
	}
	schema, err := metadata.DictionarySchema()
	if err != nil {
		t.Fatal(err)
	}
	if name, ok := schema.FieldName(4); !ok || name != "part_of_speech" {
		t.Errorf("the fifth field of the schema of the dictionary = %q, %v", name, ok)
	}
	userSchema, err := metadata.UserDictionarySchema()
	if err != nil {
		t.Fatal(err)
	}
	if got, want := userSchema.Fields(), []string{"surface", "part_of_speech", "reading"}; !reflect.DeepEqual(got, want) {
		t.Errorf("the schema of the user dictionaries = %q, want %q", got, want)
	}
	if got := metadata.SpacePenaltyJSON(); got != "" {
		t.Errorf("SpacePenaltyJSON() = %q, want none", got)
	}

	// The metadata of ko-dic ships left-space penalty rules.
	koDic, err := LoadMetadata(repoFile(t, "lindera-ko-dic/metadata.json"))
	if err != nil {
		t.Fatal(err)
	}
	if got := koDic.SpacePenaltyJSON(); !strings.HasPrefix(got, `{"rules":[`) {
		t.Errorf("the left-space penalty of ko-dic = %q", got)
	}
}

func TestLoadMetadataFailures(t *testing.T) {
	// A file that is not there.
	metadata, err := LoadMetadata("/no/such/metadata.json")
	if !errors.Is(err, ErrIO) || metadata != nil {
		t.Errorf("a file that is not there: %v, %v, want an error of the kind io", metadata, err)
	}
	// A file that is no metadata.
	metadata, err = LoadMetadata(fixtureFile(t, "context_id_freq.txt"))
	if !errors.Is(err, ErrParse) || metadata != nil {
		t.Errorf("a file that is no metadata: %v, %v, want an error of the kind parse", metadata, err)
	}
}

// The left-space penalty rules a metadata ships are what a tokenizer takes.
func TestSpacePenaltyOfAMetadataIsWhatATokenizerTakes(t *testing.T) {
	koDic, err := LoadMetadata(repoFile(t, "lindera-ko-dic/metadata.json"))
	if err != nil {
		t.Fatal(err)
	}
	rules := koDic.SpacePenaltyJSON()
	build(t, ipadicBuilder(t).SetSpacePenaltyJSON(rules))
	newTestTokenizer(t, testLoadedDictionary(t), WithSpacePenaltyJSON(rules))
}

func TestMetadataOfADictionary(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	metadata, err := dictionary.Metadata()
	if err != nil {
		t.Fatal(err)
	}
	// The metadata is a copy, which outlives the dictionary.
	if err := dictionary.Close(); err != nil {
		t.Fatal(err)
	}
	if got := metadata.Name(); got != dictionary.Name() || got == "" {
		t.Errorf("the name of the metadata = %q, and of the dictionary %q", got, dictionary.Name())
	}
	if got := metadata.Encoding(); got != dictionary.Encoding() || got == "" {
		t.Errorf("the encoding of the metadata = %q, and of the dictionary %q", got, dictionary.Encoding())
	}
	schema, err := metadata.DictionarySchema()
	if err != nil {
		t.Fatal(err)
	}
	if got := schema.FieldCount(); got != 13 {
		t.Errorf("the schema of the dictionary has %d fields, want 13", got)
	}

	// A dictionary that is closed.
	if metadata, err := dictionary.Metadata(); !errors.Is(err, ErrClosed) || metadata != nil {
		t.Errorf("the metadata of a dictionary that is closed = %v, %v, want ErrClosed", metadata, err)
	}
}

package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import java.util.OptionalInt;
import org.junit.jupiter.api.Test;

/** Schemas and metadata. The expected values are those of the C and .NET tests. */
class SchemaMetadataTest {
  static final List<String> DEFAULT_FIELDS =
      List.of(
          "surface",
          "left_context_id",
          "right_context_id",
          "cost",
          "major_pos",
          "pos_detail_1",
          "pos_detail_2",
          "pos_detail_3",
          "conjugation_type",
          "conjugation_form",
          "base_form",
          "reading",
          "pronunciation");

  static Path fixture(String name) {
    return TestSupport.repositoryFile("resources", "connection_id_mapping", name);
  }

  @Test
  void theDefaultSchema() {
    try (Schema schema = Schema.defaults()) {
      assertEquals(13, schema.fieldCount());
      assertEquals(DEFAULT_FIELDS, schema.fields());
      // The custom fields are the fields after the first four.
      assertEquals(DEFAULT_FIELDS.subList(4, 13), schema.customFields());
    }
  }

  @Test
  void aSchemaOfNames() {
    List<String> names =
        List.of("surface", "left_context_id", "right_context_id", "cost", "pos", "読み");
    List<String> given = new ArrayList<>(names);
    try (Schema schema = new Schema(given)) {
      // The schema has a copy of the names.
      given.replaceAll(name -> "changed");
      assertEquals(6, schema.fieldCount());
      assertEquals(names, schema.fields());
      assertEquals(names.subList(4, 6), schema.customFields());
      assertEquals(Optional.of("読み"), schema.nameAt(5));
      assertEquals(Optional.of("surface"), schema.nameAt(0));
      assertEquals(Optional.empty(), schema.nameAt(6));
      assertEquals(Optional.empty(), schema.nameAt(-1));
      assertEquals(OptionalInt.of(5), schema.indexOf("読み"));
      assertEquals(OptionalInt.empty(), schema.indexOf("reading"));

      assertEquals(
          List.of(
              new FieldDefinition(0, "surface", FieldType.SURFACE, null),
              new FieldDefinition(1, "left_context_id", FieldType.LEFT_CONTEXT_ID, null),
              new FieldDefinition(2, "right_context_id", FieldType.RIGHT_CONTEXT_ID, null),
              new FieldDefinition(3, "cost", FieldType.COST, null),
              new FieldDefinition(4, "pos", FieldType.CUSTOM, null),
              new FieldDefinition(5, "読み", FieldType.CUSTOM, null)),
          names.stream().map(name -> schema.field(name).orElseThrow()).toList());
      assertEquals(Optional.empty(), schema.field("reading"));
    }
    // By their place, whatever their names.
    try (Schema other = new Schema(List.of("表層", "左", "右", "コスト", "品詞"))) {
      assertEquals(
          Optional.of(new FieldDefinition(2, "右", FieldType.RIGHT_CONTEXT_ID, null)),
          other.field("右"));
      assertEquals(FieldType.CUSTOM, other.field("品詞").orElseThrow().type());
    }
    try (Schema empty = new Schema(List.of())) {
      assertEquals(0, empty.fieldCount());
    }
  }

  @Test
  void aRecordIsCheckedAgainstTheSchema() {
    try (Schema schema =
        new Schema(List.of("surface", "left_context_id", "right_context_id", "cost", "reading"))) {
      List<String> record = List.of("東京", "1", "2", "3", "トウキョウ");
      schema.validateRecord(record);
      // Values after the fields of the schema are not checked.
      schema.validateRecord(List.of("東京", "1", "2", "3", "トウキョウ", ""));
      LinderaException e =
          assertThrows(LinderaException.class, () -> schema.validateRecord(record.subList(0, 2)));
      assertEquals(LinderaException.Kind.VALIDATION, e.kind());
      assertEquals("CSV row has 2 fields but schema requires 5 fields", e.getMessage());
      e =
          assertThrows(
              LinderaException.class,
              () -> schema.validateRecord(List.of("東京", "1", "2", "3", "")));
      assertEquals("Field reading is missing or empty", e.getMessage());
      // A value that is no context ID or cost may be blank.
      schema.validateRecord(List.of("東京", "1", "2", "3", " "));
      assertThrows(LinderaException.class, () -> schema.validateRecord(List.of()));
      assertThrows(
          IllegalArgumentException.class, () -> schema.validateRecord(List.of("東京\ud800")));
    }
  }

  @Test
  void theDefaultMetadataAndItsSetters() {
    try (Metadata metadata = new Metadata()) {
      assertEquals("default", metadata.name());
      assertEquals("UTF-8", metadata.encoding());
      assertEquals((short) -10000, metadata.defaultWordCost());
      assertEquals(1288, metadata.defaultLeftContextId());
      assertEquals(1288, metadata.defaultRightContextId());
      assertEquals("*", metadata.defaultFieldValue());
      assertFalse(metadata.flexibleCsv());
      assertFalse(metadata.skipInvalidCostOrId());
      assertEquals(Optional.empty(), metadata.spacePenaltyJson());

      metadata.setName("mine");
      metadata.setEncoding("EUC-JP");
      metadata.setDefaultWordCost((short) 1234);
      metadata.setDefaultLeftContextId(65535);
      metadata.setDefaultRightContextId(0);
      metadata.setDefaultFieldValue("-");
      metadata.setFlexibleCsv(true);
      metadata.setSkipInvalidCostOrId(true);
      assertEquals(
          List.of("mine", "EUC-JP", "1234", "65535", "0", "-", "true", "true"),
          List.of(
              metadata.name(),
              metadata.encoding(),
              String.valueOf(metadata.defaultWordCost()),
              String.valueOf(metadata.defaultLeftContextId()),
              String.valueOf(metadata.defaultRightContextId()),
              metadata.defaultFieldValue(),
              String.valueOf(metadata.flexibleCsv()),
              String.valueOf(metadata.skipInvalidCostOrId())));

      // A context id is a 16-bit unsigned number.
      LinderaException e =
          assertThrows(LinderaException.class, () -> metadata.setDefaultLeftContextId(65536));
      assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind());
      assertThrows(LinderaException.class, () -> metadata.setDefaultRightContextId(-1));
      assertEquals(65535, metadata.defaultLeftContextId());

      // The schemas are copies, both ways.
      try (Schema before = metadata.dictionarySchema();
          Schema user = metadata.userDictionarySchema()) {
        assertEquals(DEFAULT_FIELDS, before.fields());
        assertEquals(List.of("surface", "reading", "pronunciation"), user.fields());
      }
      List<String> names = List.of("surface", "left_context_id", "right_context_id", "cost", "pos");
      try (Schema schema = new Schema(names)) {
        metadata.setDictionarySchema(schema);
        metadata.setUserDictionarySchema(schema);
      }
      try (Schema after = metadata.dictionarySchema();
          Schema user = metadata.userDictionarySchema()) {
        assertEquals(names, after.fields());
        assertEquals(names, user.fields());
      }
    }
  }

  @Test
  void aMetadataIsReadFromAFile() {
    try (Metadata metadata = Metadata.load(fixture("metadata.json"))) {
      assertEquals("connection_id_mapping", metadata.name());
      assertEquals(0, metadata.defaultLeftContextId());
      try (Schema schema = metadata.dictionarySchema()) {
        assertEquals(Optional.of("part_of_speech"), schema.nameAt(4));
      }
      try (Schema user = metadata.userDictionarySchema()) {
        assertEquals(List.of("surface", "part_of_speech", "reading"), user.fields());
      }
      assertEquals(Optional.empty(), metadata.spacePenaltyJson());
    }
    // The metadata of ko-dic ships left-space penalty rules, which are what a tokenizer takes.
    try (Metadata koDic =
        Metadata.load(TestSupport.repositoryFile("lindera-ko-dic", "metadata.json"))) {
      String rules = koDic.spacePenaltyJson().orElseThrow();
      assertTrue(rules.startsWith("{\"rules\":["), rules);
      try (TokenizerBuilder builder = TestSupport.ipadicBuilder().setSpacePenaltyJson(rules);
          Tokenizer tokenizer = builder.build()) {
        assertFalse(tokenizer.tokenize("東京").isEmpty());
      }
    }
  }

  @Test
  void aFileThatIsNoMetadata() {
    LinderaException e =
        assertThrows(
            LinderaException.class, () -> Metadata.load(Path.of("/no/such/metadata.json")));
    assertEquals(LinderaException.Kind.IO, e.kind());
    e = assertThrows(LinderaException.class, () -> Metadata.load(fixture("context_id_freq.txt")));
    assertEquals(LinderaException.Kind.PARSE, e.kind());
  }

  @Test
  void theMetadataOfADictionary() {
    try (Dictionary dictionary = Dictionary.load("embedded://ipadic");
        Metadata metadata = dictionary.metadata();
        Schema schema = metadata.dictionarySchema()) {
      assertEquals("ipadic", metadata.name());
      assertEquals(dictionary.encoding(), metadata.encoding());
      assertEquals(13, schema.fieldCount());
    }
    Dictionary closed = Dictionary.load("embedded://ipadic");
    closed.close();
    assertThrows(IllegalStateException.class, closed::metadata);
  }

  @Test
  void closedObjects() {
    Metadata metadata = new Metadata();
    Schema schema = Schema.defaults();
    metadata.close();
    assertThrows(IllegalStateException.class, metadata::name);
    assertThrows(IllegalStateException.class, () -> metadata.setName("x"));
    assertThrows(IllegalStateException.class, metadata::dictionarySchema);
    assertThrows(IllegalStateException.class, () -> metadata.setDictionarySchema(schema));
    try (Metadata open = new Metadata()) {
      schema.close();
      assertThrows(IllegalStateException.class, schema::fields);
      assertThrows(IllegalStateException.class, () -> open.setUserDictionarySchema(schema));
    }
  }
}

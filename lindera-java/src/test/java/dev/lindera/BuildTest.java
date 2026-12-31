package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Optional;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;
import org.junit.jupiter.api.io.TempDir;

/**
 * Building dictionaries and user dictionaries. The source is the small dictionary of
 * resources/connection_id_mapping, as in the C and .NET tests.
 */
class BuildTest {
  @TempDir Path directory;

  private static Path userDictionaryFile() {
    return TestSupport.repositoryFile("resources", "user_dict", "ipadic_simple_userdic.csv");
  }

  private Path built(String name, BuildOptions options) {
    Path output = directory.resolve(name).resolve("dictionary");
    try (Metadata metadata = Metadata.load(SchemaMetadataTest.fixture("metadata.json"))) {
      DictionaryBuilder.build(SchemaMetadataTest.fixture("source"), output, metadata, options);
    }
    return output;
  }

  @Test
  void aDictionaryIsBuiltFromItsSource() {
    for (BuildOptions options :
        List.of(
            BuildOptions.defaults(),
            BuildOptions.builder()
                .contextIdFreqFile(SchemaMetadataTest.fixture("context_id_freq.txt"))
                .build())) {
      Path built = built(options.contextIdFreqFile().isPresent() ? "fixture" : "none", options);
      try (Dictionary dictionary = Dictionary.load(built.toString());
          Tokenizer tokenizer = Tokenizer.create(dictionary)) {
        assertEquals("connection_id_mapping", dictionary.name());
        // The entry of the dictionary, and a word that is not in it.
        List<Token> tokens = tokenizer.tokenize("東京都");
        assertEquals(List.of("東京", "都"), tokens.stream().map(Token::surface).toList());
        assertEquals("名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ", String.join(",", tokens.get(0).details()));
        // The metadata of the dictionary that was built is the one it was built with.
        try (Metadata metadata = dictionary.metadata();
            Schema schema = metadata.dictionarySchema()) {
          assertEquals("connection_id_mapping", metadata.name());
          assertEquals(13, schema.fieldCount());
          assertEquals(Optional.of("part_of_speech"), schema.nameAt(4));
        }
      }
    }
  }

  @Test
  void aDictionaryThatDoesNotBuild() {
    Path source = SchemaMetadataTest.fixture("source");
    try (Metadata metadata = Metadata.load(SchemaMetadataTest.fixture("metadata.json"))) {
      LinderaException e =
          assertThrows(
              LinderaException.class,
              () ->
                  DictionaryBuilder.build(
                      source.resolve("no-such-source"), directory.resolve("no-source"), metadata));
      assertEquals(LinderaException.Kind.IO, e.kind());
      assertTrue(e.getMessage().startsWith("Failed to build dictionary: "), e.getMessage());
      e =
          assertThrows(
              LinderaException.class,
              () ->
                  DictionaryBuilder.build(
                      source,
                      directory.resolve("no-histogram"),
                      metadata,
                      BuildOptions.builder()
                          .contextIdFreqFile(directory.resolve("no-such-histogram.txt"))
                          .build()));
      assertEquals(LinderaException.Kind.IO, e.kind());
    }
    Metadata closed = new Metadata();
    closed.close();
    assertThrows(
        IllegalStateException.class,
        () -> DictionaryBuilder.build(source, directory.resolve("x"), closed));
  }

  private static Token firstToken(Dictionary dictionary, UserDictionary user) {
    try (Tokenizer tokenizer =
        Tokenizer.create(dictionary, TokenizerOptions.builder().userDictionary(user).build())) {
      return tokenizer.tokenize("東京スカイツリー").get(0);
    }
  }

  @Test
  void aUserDictionaryIsBuiltForADictionary() {
    try (Dictionary dictionary = Dictionary.load("embedded://ipadic")) {
      try (Tokenizer without = Tokenizer.create(dictionary)) {
        assertNotEquals("東京スカイツリー", without.tokenize("東京スカイツリー").get(0).surface());
      }
      // Into a directory that the build makes.
      Path bin = directory.resolve("for-ipadic").resolve("userdic.bin");
      DictionaryBuilder.buildUserDictionaryFor(userDictionaryFile(), bin, dictionary);
      try (UserDictionary user = UserDictionary.loadFor(bin.toString(), dictionary)) {
        Token first = firstToken(dictionary, user);
        assertEquals("東京スカイツリー", first.surface());
        assertEquals("カスタム名詞", first.details().get(0));
      }
      // With the metadata of the dictionary.
      Path other = directory.resolve("with-metadata.bin");
      try (Metadata metadata = dictionary.metadata()) {
        DictionaryBuilder.buildUserDictionary(userDictionaryFile(), other, metadata);
        try (UserDictionary user = UserDictionary.load(other.toString(), metadata)) {
          assertEquals("東京スカイツリー", firstToken(dictionary, user).surface());
        }
        // The metadata is the one that reads the CSV: a schema of four fields does not read a CSV
        // of three columns.
        try (Metadata strict = dictionary.metadata();
            Schema four = new Schema(List.of("surface", "reading", "pronunciation", "extra"))) {
          strict.setUserDictionarySchema(four);
          assertThrows(
              LinderaException.class,
              () -> UserDictionary.load(userDictionaryFile().toString(), strict));
        }
        // The CSV loads with the metadata too.
        try (UserDictionary user = UserDictionary.load(userDictionaryFile().toString(), metadata)) {
          assertEquals("東京スカイツリー", firstToken(dictionary, user).surface());
        }
      }
      LinderaException e =
          assertThrows(
              LinderaException.class,
              () ->
                  DictionaryBuilder.buildUserDictionaryFor(
                      directory.resolve("no-such.csv"), directory.resolve("x.bin"), dictionary));
      assertTrue(e.getMessage().startsWith("Failed to build user dictionary: "), e.getMessage());
    }
  }

  // A row whose context IDs are outside the connection matrix fails, with its line and its surface:
  // when the user dictionary is built or loaded for a dictionary, and when a builder has its path.
  @Test
  void aRowOutsideTheConnectionMatrixFails() throws IOException {
    Path outside = directory.resolve("outside.csv");
    Files.writeString(
        outside,
        "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n"
            + "東武スカイツリーライン,5000,5000,1000,カスタム名詞,*,*,*,*,*,"
            + "東武スカイツリーライン,トウブスカイツリーライン,トウブスカイツリーライン\n");
    Path notWritten = directory.resolve("outside.bin");
    try (Dictionary dictionary = Dictionary.load("embedded://ipadic");
        TokenizerBuilder builder =
            new TokenizerBuilder()
                .setDictionary("embedded://ipadic")
                .setUserDictionary(outside.toString())) {
      for (Executable call :
          List.<Executable>of(
              () -> DictionaryBuilder.buildUserDictionaryFor(outside, notWritten, dictionary),
              () -> UserDictionary.loadFor(outside.toString(), dictionary),
              builder::build)) {
        LinderaException e = assertThrows(LinderaException.class, call);
        assertEquals(LinderaException.Kind.PARSE, e.kind());
        assertTrue(e.getMessage().contains("line 2 (surface: '東武スカイツリーライン')"), e.getMessage());
      }
      assertFalse(Files.exists(notWritten));
    }
  }
}

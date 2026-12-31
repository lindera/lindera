package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeSet;
import java.util.function.Function;
import java.util.stream.Collectors;
import java.util.stream.IntStream;
import org.jspecify.annotations.Nullable;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;
import org.junit.jupiter.api.io.TempDir;

/**
 * Loading a dictionary and a user dictionary from the contents of their files. What is loaded is
 * compared with what the methods that take a path load (as in lindera-go/from_bytes_test.go and the
 * tests of .NET).
 */
class FromBytesTest {
  private static final String TEXT = "東京都";
  private static final String USER_TEXT = "東京スカイツリーの最寄り駅";

  /** The files a dictionary is loaded from. */
  private static final List<String> DICTIONARY_FILES =
      List.of(
          "metadata.json",
          "char_def.bin",
          "matrix.mtx",
          "dict.trie",
          "dict.valsidx",
          "dict.vals",
          "dict.wordsidx",
          "dict.words",
          "unk.bin");

  /** A CSV whose second line is outside the connection matrix of IPADIC. */
  private static final byte[] OUTSIDE =
      utf8(
          "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n"
              + "東武スカイツリーライン,5000,5000,1000,カスタム名詞,*,*,*,*,*,"
              + "東武スカイツリーライン,トウブスカイツリーライン,トウブスカイツリーライン\n");

  @TempDir static Path directory;

  /** The directory of a dictionary with one entry (東京). */
  private static Path small;

  @BeforeAll
  static void build() {
    small = TestSupport.buildSmallDictionary(directory.resolve("dictionary"));
  }

  private static byte[] utf8(String text) {
    return text.getBytes(StandardCharsets.UTF_8);
  }

  /** All that a token has, to compare tokens by, and the surface first. */
  private static String read(Token token) {
    return String.join(
        " ",
        token.surface(),
        token.start() + "-" + token.end(),
        token.byteStart() + "-" + token.byteEnd(),
        String.valueOf(token.position()),
        String.valueOf(token.wordId()),
        String.valueOf(token.isUnknown()),
        String.join(",", token.details()));
  }

  private static List<String> tokens(
      Dictionary dictionary, String text, @Nullable UserDictionary user) {
    TokenizerOptions.Builder options = TokenizerOptions.builder();
    if (user != null) {
      options.userDictionary(user);
    }
    try (Tokenizer tokenizer = Tokenizer.create(dictionary, options.build())) {
      return tokenizer.tokenize(text).stream().map(FromBytesTest::read).toList();
    }
  }

  /** The files of the small dictionary, with one of them changed. */
  private static Map<String, byte[]> changed(String name, byte[] content) throws IOException {
    Map<String, byte[]> files = TestSupport.files(small);
    files.put(name, content);
    return files;
  }

  private static LinderaException loadFails(Map<String, byte[]> files, LinderaException.Kind kind) {
    LinderaException e =
        assertThrows(LinderaException.class, () -> Dictionary.loadFromBytes(files));
    assertEquals(kind, e.kind(), e.getMessage());
    assertTrue(e.getMessage().startsWith("Failed to load dictionary from bytes: "), e.getMessage());
    return e;
  }

  // ── Dictionaries ──────────────────────────────────────────────────────────

  @Test
  void aDictionaryIsLoadedFromTheContentsOfItsFiles() throws IOException {
    Map<String, byte[]> built = TestSupport.files(small);
    assertEquals(new TreeSet<>(DICTIONARY_FILES), new TreeSet<>(built.keySet()));

    // In two orders, and with files that a dictionary does not have, which are ignored, whatever
    // they are named and hold.
    Map<String, byte[]> reversed = new LinkedHashMap<>();
    List<String> names = new ArrayList<>(DICTIONARY_FILES);
    Collections.reverse(names);
    for (String name : names) {
      reversed.put(name, TestSupport.files(small).get(name));
    }
    Map<String, byte[]> withOthers = new LinkedHashMap<>();
    withOthers.put("NOTICE.txt", utf8("a notice"));
    withOthers.put("empty", new byte[0]);
    withOthers.put("", utf8("a file without a name"));
    withOthers.put("辞書.txt", new byte[] {(byte) 0xff});
    withOthers.putAll(TestSupport.files(small));

    try (Dictionary fromDirectory = Dictionary.load(small.toString());
        Metadata metadataFromDirectory = fromDirectory.metadata();
        Schema schemaFromDirectory = metadataFromDirectory.dictionarySchema()) {
      List<String> expected = tokens(fromDirectory, TEXT, null);
      assertEquals(
          List.of("東京", "都"), expected.stream().map(token -> token.split(" ")[0]).toList());
      for (Map<String, byte[]> files : List.of(built, reversed, withOthers)) {
        Dictionary dictionary = Dictionary.loadFromBytes(files);
        // The contents are the program's again.
        files.values().forEach(content -> Arrays.fill(content, (byte) 0));

        assertEquals(expected, tokens(dictionary, TEXT, null));
        assertEquals("connection_id_mapping", dictionary.name());
        assertEquals("UTF-8", dictionary.encoding());
        try (Metadata metadata = dictionary.metadata();
            Schema schema = metadata.dictionarySchema()) {
          assertEquals(schemaFromDirectory.fields(), schema.fields());
        }
        dictionary.close();
        assertThrows(IllegalStateException.class, () -> Tokenizer.create(dictionary));
      }
    }
  }

  @Test
  void aFileThatIsMissingIsNamed() throws IOException {
    for (String name : DICTIONARY_FILES) {
      Map<String, byte[]> files = TestSupport.files(small);
      assertNotNull(files.remove(name));
      LinderaException e = loadFails(files, LinderaException.Kind.DICTIONARY);
      assertTrue(e.getMessage().contains("have no " + name), e.getMessage());
    }
    loadFails(Map.of(), LinderaException.Kind.DICTIONARY);
  }

  @Test
  void aDictionaryThatCannotBeReadIsRefused() throws IOException {
    // Another format version: the message says which.
    String metadata = Files.readString(small.resolve("metadata.json"));
    String other = metadata.replaceFirst("\"format_version\":\\s*\\d+", "\"format_version\": 9999");
    assertNotEquals(metadata, other);
    LinderaException e =
        loadFails(changed("metadata.json", utf8(other)), LinderaException.Kind.PARSE);
    assertTrue(e.getMessage().contains("format version 9999"), e.getMessage());

    // Contents that are not those of the file.
    loadFails(changed("metadata.json", utf8("no JSON")), LinderaException.Kind.PARSE);
    loadFails(changed("metadata.json", new byte[0]), LinderaException.Kind.PARSE);
  }

  // A null the compiler takes, in a map that takes null.
  @SuppressWarnings("NullAway")
  @Test
  void filesThatAreNoFilesAreRefusedBeforeTheLibrary() throws IOException {
    NullPointerException none =
        assertThrows(NullPointerException.class, () -> Dictionary.loadFromBytes(null));
    assertEquals("files", none.getMessage());

    // The messages have the name of the file: a map need not have an order.
    Map<String, byte[]> withoutAContent = TestSupport.files(small);
    withoutAContent.put("dict.trie", null);
    none =
        assertThrows(NullPointerException.class, () -> Dictionary.loadFromBytes(withoutAContent));
    assertEquals("the content of the file 'dict.trie'", none.getMessage());

    Map<String, byte[]> withoutAName = TestSupport.files(small);
    withoutAName.put(null, new byte[0]);
    none = assertThrows(NullPointerException.class, () -> Dictionary.loadFromBytes(withoutAName));
    assertEquals("the name of a file", none.getMessage());

    String lone = "dict" + (char) 0xD800;
    Map<String, byte[]> withoutUtf8 = changed(lone, new byte[0]);
    IllegalArgumentException e =
        assertThrows(IllegalArgumentException.class, () -> Dictionary.loadFromBytes(withoutUtf8));
    assertEquals(
        "the name of the file '" + lone + "' has a lone surrogate, which has no UTF-8",
        e.getMessage());
  }

  // ── User dictionaries ─────────────────────────────────────────────────────

  @Test
  void aUserDictionaryIsLoadedFromTheContentOfItsFile() throws IOException {
    Path csv = TestSupport.repositoryFile("resources", "user_dict", "ipadic_simple_userdic.csv");
    Path bin = directory.resolve("userdic.bin");
    try (Dictionary dictionary = Dictionary.load("embedded://ipadic");
        Metadata metadata = dictionary.metadata()) {
      DictionaryBuilder.buildUserDictionaryFor(csv, bin, dictionary);
      List<String> expected;
      try (UserDictionary fromPath = UserDictionary.loadFor(csv.toString(), dictionary)) {
        expected = tokens(dictionary, USER_TEXT, fromPath);
      }
      assertTrue(expected.get(0).startsWith("東京スカイツリー "), expected.get(0));
      assertTrue(expected.get(0).contains(" カスタム名詞,"), expected.get(0));

      Map<Path, List<Function<byte[], UserDictionary>>> ways =
          Map.of(
              csv,
              List.of(
                  content -> UserDictionary.loadFromBytesFor(content, dictionary),
                  content -> UserDictionary.loadFromBytes(content, metadata)),
              bin,
              List.of(UserDictionary::loadBinFromBytes));
      for (Map.Entry<Path, List<Function<byte[], UserDictionary>>> way : ways.entrySet()) {
        for (Function<byte[], UserDictionary> load : way.getValue()) {
          byte[] content = Files.readAllBytes(way.getKey());
          try (UserDictionary user = load.apply(content)) {
            // The content is the program's again.
            Arrays.fill(content, (byte) 0);
            assertEquals(expected, tokens(dictionary, USER_TEXT, user));
          }
        }
      }

      // A CSV without a line is a user dictionary without a word, as a file that is empty is.
      List<String> without = tokens(dictionary, USER_TEXT, null);
      assertNotEquals(expected, without);
      try (UserDictionary forDictionary = UserDictionary.loadFromBytesFor(new byte[0], dictionary);
          UserDictionary withMetadata = UserDictionary.loadFromBytes(new byte[0], metadata)) {
        assertEquals(without, tokens(dictionary, USER_TEXT, forDictionary));
        assertEquals(without, tokens(dictionary, USER_TEXT, withMetadata));
      }
    }
  }

  private static LinderaException userLoadFails(Executable load, LinderaException.Kind kind) {
    LinderaException e = assertThrows(LinderaException.class, load);
    assertEquals(kind, e.kind(), e.getMessage());
    assertTrue(
        e.getMessage().startsWith("Failed to load user dictionary from bytes: "), e.getMessage());
    return e;
  }

  @Test
  void aUserDictionaryThatDoesNotBuildIsRefused() {
    try (Dictionary dictionary = Dictionary.load("embedded://ipadic");
        Metadata metadata = dictionary.metadata()) {
      // The dictionary refuses a line outside its connection matrix, and names it; with a
      // metadata, the tokenizer does.
      LinderaException e =
          userLoadFails(
              () -> UserDictionary.loadFromBytesFor(OUTSIDE, dictionary),
              LinderaException.Kind.PARSE);
      assertTrue(e.getMessage().contains("line 2 (surface: '東武スカイツリーライン')"), e.getMessage());
      try (UserDictionary user = UserDictionary.loadFromBytes(OUTSIDE, metadata)) {
        assertThrows(LinderaException.class, () -> tokens(dictionary, TEXT, user));
      }

      // The metadata is the one that reads the CSV: a schema of four fields does not read a CSV of
      // three columns.
      try (Metadata strict = dictionary.metadata();
          Schema four = new Schema(List.of("surface", "reading", "pronunciation", "extra"))) {
        strict.setUserDictionarySchema(four);
        userLoadFails(
            () -> UserDictionary.loadFromBytes(utf8("東京,名詞,トウキョウ\n"), strict),
            LinderaException.Kind.PARSE);
      }

      // More lines with one surface than a user dictionary can hold.
      byte[] many =
          utf8(
              IntStream.range(0, 256)
                  .mapToObj(i -> "東京スカイツリー,カスタム名詞,ヨミ" + i + "\n")
                  .collect(Collectors.joining()));
      userLoadFails(
          () -> UserDictionary.loadFromBytesFor(many, dictionary), LinderaException.Kind.BUILD);
      userLoadFails(
          () -> UserDictionary.loadFromBytes(many, metadata), LinderaException.Kind.BUILD);

      // Contents that are not those of a .bin.
      userLoadFails(() -> UserDictionary.loadBinFromBytes(OUTSIDE), LinderaException.Kind.PARSE);
      userLoadFails(
          () -> UserDictionary.loadBinFromBytes(new byte[0]), LinderaException.Kind.PARSE);
    }
  }

  // A null the compiler takes where the API declares a non-null argument.
  @SuppressWarnings("NullAway")
  @Test
  void nullAndClosedArgumentsOfAUserDictionaryAreRefused() {
    Dictionary dictionary = Dictionary.load("embedded://ipadic");
    Metadata metadata = dictionary.metadata();
    Map<String, List<Executable>> calls =
        Map.of(
            "csv",
            List.of(
                () -> UserDictionary.loadFromBytesFor(null, dictionary),
                () -> UserDictionary.loadFromBytes(null, metadata)),
            "bin",
            List.of(() -> UserDictionary.loadBinFromBytes(null)),
            "dictionary",
            List.of(() -> UserDictionary.loadFromBytesFor(OUTSIDE, null)),
            "metadata",
            List.of(() -> UserDictionary.loadFromBytes(OUTSIDE, null)));
    calls.forEach((name, each) -> {
      for (Executable call : each) {
        assertEquals(name, assertThrows(NullPointerException.class, call).getMessage());
      }
    });
    dictionary.close();
    metadata.close();
    assertThrows(
        IllegalStateException.class, () -> UserDictionary.loadFromBytesFor(OUTSIDE, dictionary));
    assertThrows(
        IllegalStateException.class, () -> UserDictionary.loadFromBytes(OUTSIDE, metadata));
  }
}

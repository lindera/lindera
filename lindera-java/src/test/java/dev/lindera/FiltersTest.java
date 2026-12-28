package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertAll;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.lang.reflect.Field;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.nio.file.Files;
import java.time.Duration;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Deque;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.OptionalInt;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.locks.ReentrantLock;
import java.util.function.UnaryOperator;
import java.util.stream.Collectors;
import java.util.stream.Stream;
import org.jspecify.annotations.Nullable;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Timeout;
import org.junit.jupiter.api.function.Executable;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.Arguments;
import org.junit.jupiter.params.provider.MethodSource;

/**
 * The filters as objects of their own (#1698). The shared cases are those every binding runs,
 * written from the results of the tokenizer of Rust (lindera-binding/tests/filter_cases.json).
 */
class FiltersTest {
  private static final String IPADIC = "embedded://ipadic";

  // ── The shared cases ──────────────────────────────────────────────────────

  /** The file of the cases, with the paths of this checkout. */
  private static Map<String, @Nullable Object> shared() throws IOException {
    String root = TestSupport.repositoryFile("").toString().replace('\\', '/');
    return TestJson.object(
        TestJson.parse(
            Files.readString(
                    TestSupport.repositoryFile("lindera-binding", "tests", "filter_cases.json"))
                .replace("$ROOT", root)));
  }

  /** The cases for IPADIC: those of ko-dic need a dictionary the library of the tests lacks. */
  static Stream<Arguments> sharedCases() throws IOException {
    return TestJson.objects(shared().get("cases")).stream()
        .filter(shared -> IPADIC.equals(shared.get("dictionary")))
        .map(shared -> Arguments.of(shared.get("name"), shared));
  }

  /** Everything a program can read of a token, but the UTF-8 offsets. */
  private record Read(
      String surface,
      int start,
      int end,
      int position,
      int positionLength,
      long wordId,
      boolean unknown,
      List<String> details,
      @Nullable Dependency dependency) {
    static Read of(Token token) {
      return new Read(
          token.surface(),
          token.start(),
          token.end(),
          token.position(),
          token.positionLength(),
          token.wordId(),
          token.isUnknown(),
          token.details(),
          token.dependency().orElse(null));
    }

    @SuppressWarnings("unchecked")
    static Read of(Map<String, @Nullable Object> token) {
      Map<String, @Nullable Object> dependency = TestJson.object(token.get("dependency"));
      return new Read(
          (String) token.get("surface"),
          integer(token, "start"),
          integer(token, "end"),
          integer(token, "position"),
          integer(token, "position_length"),
          ((BigDecimal) token.get("word_id")).longValueExact(),
          (Boolean) token.get("is_unknown"),
          (List<String>) token.get("details"),
          dependency == null
              ? null
              : new Dependency(
                  integer(dependency, "sentence"),
                  integer(dependency, "bunsetsu"),
                  dependency.get("head") == null
                      ? OptionalInt.empty()
                      : OptionalInt.of(integer(dependency, "head")),
                  BunsetsuRole.valueOf(((String) dependency.get("role")).toUpperCase(Locale.ROOT)),
                  ((BigDecimal) dependency.get("score")).doubleValue()));
    }
  }

  /** A token with its UTF-8 offsets. */
  private record InBoth(Read read, int byteStart, int byteEnd) {
    static InBoth of(Token token) {
      return new InBoth(Read.of(token), token.byteStart(), token.byteEnd());
    }

    static InBoth of(Map<String, @Nullable Object> token) {
      return new InBoth(Read.of(token), integer(token, "byte_start"), integer(token, "byte_end"));
    }
  }

  private static int integer(Map<String, @Nullable Object> object, String name) {
    return ((BigDecimal) object.get(name)).intValueExact();
  }

  private static List<Read> read(List<Token> tokens) {
    return tokens.stream().map(Read::of).toList();
  }

  private static List<InBoth> inBoth(List<Token> tokens) {
    return tokens.stream().map(InBoth::of).toList();
  }

  /** The surfaces, starts and ends of tokens. */
  private static List<List<Object>> ranges(List<Token> tokens) {
    return tokens.stream().map(t -> List.<Object>of(t.surface(), t.start(), t.end())).toList();
  }

  private static String surfaces(List<Token> tokens) {
    return tokens.stream().map(Token::surface).collect(Collectors.joining("/"));
  }

  /** A token as a program makes it, from what it can read of another, with another range. */
  private static Token remade(Token token, int start, int end) {
    return Token.builder(token.surface(), start, end, token.position())
        .positionLength(token.positionLength())
        .wordId(token.wordId())
        .unknown(token.isUnknown())
        .details(token.details())
        .dependency(token.dependency().orElse(null))
        .build();
  }

  private static Token remade(Token token) {
    return remade(token, token.start(), token.end());
  }

  @Test
  void theSharedCasesAreThere() throws IOException {
    assertTrue(sharedCases().count() >= 30, sharedCases().count() + " shared cases");
  }

  /**
   * Each shared case gives its tokens in four ways: with the filters applied one by one, with the
   * filters appended to a builder as objects, with the filters appended by their names, and with
   * the settings and the filters as one configuration.
   */
  @ParameterizedTest(name = "{0}")
  @MethodSource("sharedCases")
  void aSharedCase(String name, Map<String, @Nullable Object> shared) {
    String original = (String) shared.get("text");
    String userUri = (String) shared.get("user_dictionary");
    Mode mode = Mode.parse((String) shared.get("mode"));
    List<Map<String, @Nullable Object>> characterFilters =
        TestJson.objects(shared.get("character_filters"));
    List<Map<String, @Nullable Object>> tokenFilters =
        TestJson.objects(shared.get("token_filters"));
    List<Read> expected = TestJson.objects(shared.get("tokens")).stream().map(Read::of).toList();
    List<InBoth> expectedInBoth =
        TestJson.objects(shared.get("tokens")).stream().map(InBoth::of).toList();
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        UserDictionary user =
            userUri == null ? null : UserDictionary.loadFor(userUri, dictionary)) {
      // By hand, on the tokens of a tokenizer and on those a program makes.
      String text = original;
      Deque<FilteredText> texts = new ArrayDeque<>();
      for (Map<String, @Nullable Object> given : characterFilters) {
        try (CharacterFilter filter =
            CharacterFilter.create(
                (String) given.get("kind"), TestJson.object(given.get("args")))) {
          texts.push(filter.apply(text));
          text = texts.peek().text();
        }
      }
      assertEquals(shared.get("filtered_text"), text);
      List<Token> tokens;
      TokenizerOptions options = TokenizerOptions.builder().mode(mode).userDictionary(user).build();
      try (Tokenizer tokenizer = Tokenizer.create(dictionary, options)) {
        tokens = tokenizer.tokenize(text);
      }
      List<Token> made = tokens.stream().map(FiltersTest::remade).toList();
      for (Map<String, @Nullable Object> given : tokenFilters) {
        try (TokenFilter filter =
            TokenFilter.create((String) given.get("kind"), TestJson.object(given.get("args")))) {
          List<Token> filtered = filter.apply(tokens, dictionary);
          made = filter.apply(made, dictionary);
          tokens = filtered;
        }
      }
      UnaryOperator<Token> corrected =
          token -> {
            int start = token.start();
            int end = token.end();
            for (FilteredText filtered : texts) {
              start = filtered.correctStartOffset(start);
              end = filtered.correctEndOffset(end);
            }
            return remade(token, start, end);
          };
      assertEquals(expected, read(tokens.stream().map(corrected).toList()));
      assertEquals(expected, read(made.stream().map(corrected).toList()));
      assertTrue(made.stream().allMatch(t -> t.byteStart() == -1 && t.byteEnd() == -1));
      if (characterFilters.isEmpty()) {
        assertEquals(expectedInBoth, inBoth(tokens));
      }

      // In a tokenizer, as objects, by their names, and in a configuration.
      Map<String, @Nullable Object> segmenter = new HashMap<>();
      segmenter.put("dictionary", IPADIC);
      segmenter.put("user_dictionary", userUri);
      segmenter.put("mode", shared.get("mode"));
      Map<String, Object> config =
          Map.of(
              "segmenter",
              segmenter,
              "character_filters",
              characterFilters,
              "token_filters",
              tokenFilters);
      try (TokenizerBuilder objects = new TokenizerBuilder();
          TokenizerBuilder names = new TokenizerBuilder();
          TokenizerBuilder values = TokenizerBuilder.fromConfig(config);
          TokenizerBuilder json = TokenizerBuilder.fromConfig(JsonWriter.text(config, "config"))) {
        objects.setDictionary(dictionary).setMode(mode);
        names.setDictionary(IPADIC).setMode(mode);
        if (user != null) {
          objects.setUserDictionary(user);
          names.setUserDictionary(userUri);
        }
        for (Map<String, @Nullable Object> given : characterFilters) {
          String kind = (String) given.get("kind");
          Map<String, @Nullable Object> args = TestJson.object(given.get("args"));
          try (CharacterFilter filter = CharacterFilter.create(kind, args)) {
            objects.appendCharacterFilter(filter);
          }
          names.appendCharacterFilter(kind, args);
        }
        for (Map<String, @Nullable Object> given : tokenFilters) {
          String kind = (String) given.get("kind");
          Map<String, @Nullable Object> args = TestJson.object(given.get("args"));
          try (TokenFilter filter = TokenFilter.create(kind, args)) {
            objects.appendTokenFilter(filter);
          }
          names.appendTokenFilter(kind, args);
        }
        for (TokenizerBuilder builder : List.of(objects, names, values, json)) {
          try (Tokenizer tokenizer = builder.build()) {
            assertEquals(expectedInBoth, inBoth(tokenizer.tokenize(original)));
          }
        }
      }
    }
  }

  @Test
  void aWrongFilterFailsWhenItIsMade() throws IOException {
    List<Map<String, @Nullable Object>> refused = TestJson.objects(shared().get("refused"));
    assertTrue(refused.size() >= 10, refused.size() + " filters are refused");
    for (Map<String, @Nullable Object> given : refused) {
      String kind = (String) given.get("kind");
      Map<String, @Nullable Object> args = TestJson.object(given.get("args"));
      String json = JsonWriter.text(args, "args");
      boolean character = "character_filter".equals(given.get("filter"));
      assertTrue(character || "token_filter".equals(given.get("filter")));
      for (Executable make :
          character
              ? List.<Executable>of(
                  () -> CharacterFilter.create(kind, json),
                  () -> CharacterFilter.create(kind, args))
              : List.<Executable>of(
                  () -> TokenFilter.create(kind, json), () -> TokenFilter.create(kind, args))) {
        LinderaException e = assertThrows(LinderaException.class, make, kind + " " + json);
        assertEquals(given.get("message"), e.getMessage());
      }
    }

    // A file the arguments name is read when the filter is made.
    LinderaException io =
        assertThrows(
            LinderaException.class,
            () -> TokenFilter.create("japanese_dependency", Map.of("model", "/no/such.model")));
    assertEquals(LinderaException.Kind.IO, io.kind());
    for (String json : List.of("{not json", "[1]")) {
      for (Executable make :
          List.<Executable>of(
              () -> CharacterFilter.create("mapping", json),
              () -> TokenFilter.create("lowercase", json))) {
        LinderaException e = assertThrows(LinderaException.class, make);
        assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind(), json);
      }
    }
  }

  // ── The arguments ─────────────────────────────────────────────────────────

  @Test
  void aFilterTakesItsArgumentsAsValues() {
    Map<String, Object> tags = new LinkedHashMap<>();
    tags.put("an array", new String[] {"助詞,係助詞"});
    tags.put("an array of objects", new Object[] {"助詞,係助詞"});
    tags.put("a list", List.of("助詞,係助詞"));
    tags.put("a set", new LinkedHashSet<>(List.of("助詞,係助詞")));
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        Tokenizer tokenizer = Tokenizer.create(dictionary)) {
      tags.forEach((name, value) -> {
        try (TokenFilter filter = TokenFilter.create("japanese_stop_tags", Map.of("tags", value))) {
          assertEquals("東京", surfaces(filter.apply(tokenizer.tokenize("東京は"), dictionary)), name);
        }
      });
    }
  }

  @Test
  void valuesAreWrittenAsJson() {
    Map<String, @Nullable Object> values = new LinkedHashMap<>();
    values.put("null", null);
    values.put("text", "「\"\\/\n\t\u0001\u001f\u007f😀");
    values.put("a \"key\"", true);
    values.put(
        "integers",
        List.of((byte) -1, (short) -2, -3, Long.MIN_VALUE, BigInteger.ONE.shiftLeft(64)));
    values.put("numbers", List.of(0.1f, 1e300, -1e-7, new BigDecimal("1E+3"), 2.0));
    values.put("arrays", new Object[] {new int[] {1, 2}, new String[0], new boolean[] {false}});
    values.put("maps", List.of(Map.of(), Map.of("a", Map.of("b", List.of()))));
    String json = JsonWriter.text(values, "values");
    assertEquals(
        "{\"null\":null,\"text\":\"「\\\"\\\\/\\u000a\\u0009\\u0001\\u001f\u007f😀\","
            + "\"a \\\"key\\\"\":true,"
            + "\"integers\":[-1,-2,-3,-9223372036854775808,18446744073709551616],"
            + "\"numbers\":[0.1,1.0E300,-1.0E-7,1E+3,2.0],"
            + "\"arrays\":[[1,2],[],[false]],"
            + "\"maps\":[{},{\"a\":{\"b\":[]}}]}",
        json);
    // It is JSON: what is read of it are the values again.
    Map<String, @Nullable Object> read = TestJson.object(TestJson.parse(json));
    assertEquals(new ArrayList<>(values.keySet()), new ArrayList<>(read.keySet()));
    assertEquals(values.get("text"), read.get("text"));
    assertEquals("{}", JsonWriter.text(Map.of(), "values"));

    // The library reads the strings as they are.
    String awkward = "\"\\\n\t\u0001😀";
    try (CharacterFilter filter =
        CharacterFilter.create("mapping", Map.of("mapping", Map.of("a", awkward, awkward, "b")))) {
      assertEquals(awkward + "b", filter.apply("a" + awkward).text());
    }
  }

  /** Lists nested so many deep. */
  private static Object nested(int depth) {
    Object value = List.of();
    for (int i = 1; i < depth; i++) {
      value = List.of(value);
    }
    return value;
  }

  @Test
  void valuesWithoutJsonAreRefused() {
    Map<String, Object> loop = new HashMap<>();
    loop.put("loop", loop);
    List<Object> list = new ArrayList<>();
    list.add(list);
    Object[] array = new Object[1];
    array[0] = array;
    for (Object value :
        List.of(
            new Object(),
            Double.NaN,
            Float.POSITIVE_INFINITY,
            'a',
            java.nio.file.Path.of("a"),
            "\ud800",
            new String[] {"\udc00"},
            Map.of(1, "a"),
            Collections.singletonMap(null, "a"),
            Map.of("\ud800", "a"),
            loop,
            list,
            array,
            nested(127))) {
      Map<String, Object> args = Map.of("value", value);
      try (TokenizerBuilder builder = new TokenizerBuilder()) {
        Map<String, Executable> calls = new LinkedHashMap<>();
        calls.put("args 1", () -> CharacterFilter.create("mapping", args));
        calls.put("args 2", () -> TokenFilter.create("lowercase", args));
        calls.put("args 3", () -> builder.appendCharacterFilter("mapping", args));
        calls.put("args 4", () -> builder.appendTokenFilter("lowercase", args));
        calls.put("penalty", () -> builder.setSpacePenalty(args));
        calls.forEach((name, call) -> {
          String message = assertThrows(IllegalArgumentException.class, call).getMessage();
          assertTrue(message.startsWith(name.split(" ")[0] + " has "), message);
        });
      }
    }
    // As deep as the library reads: the filter takes no such argument.
    assertThrows(
        LinderaException.class,
        () -> CharacterFilter.create("mapping", Map.of("mapping", nested(126))));

    for (Executable call :
        List.<Executable>of(
            () -> CharacterFilter.create("\ud800"),
            () -> CharacterFilter.create("mapping", "\ud800"),
            () -> TokenFilter.create("\ud800"),
            () -> TokenFilter.create("lowercase", "\ud800"))) {
      assertThrows(IllegalArgumentException.class, call);
    }
  }

  @Test
  void theArgumentsCanBeLeftOut() {
    try (Dictionary dictionary = Dictionary.load(IPADIC)) {
      List<Token> tokens = List.of(Token.builder("A", 0, 1, 0).build());
      for (TokenFilter filter :
          List.of(
              TokenFilter.create("lowercase"),
              TokenFilter.create("lowercase", ""),
              TokenFilter.create("lowercase", Map.of()))) {
        try (filter) {
          assertEquals("a", surfaces(filter.apply(tokens, dictionary)));
        }
      }
      LinderaException e =
          assertThrows(LinderaException.class, () -> CharacterFilter.create("mapping"));
      assertEquals(
          assertThrows(LinderaException.class, () -> CharacterFilter.create("mapping", Map.of()))
              .getMessage(),
          e.getMessage());
    }
  }

  /** A null that the compiler takes where the API declares a non-null value. */
  @SuppressWarnings("NullAway")
  private static <T> T nothing() {
    return null;
  }

  @Test
  void aNullIsRefused() {
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        CharacterFilter characterFilter =
            CharacterFilter.create("unicode_normalize", Map.of("kind", "nfkc"));
        TokenFilter tokenFilter = TokenFilter.create("lowercase");
        TokenizerBuilder builder = new TokenizerBuilder()) {
      Token.Builder token = Token.builder("a", 0, 1, 0);
      Map<String, Executable> calls = new LinkedHashMap<>();
      calls.put("kind", () -> CharacterFilter.create(FiltersTest.<String>nothing()));
      calls.put("kind ", () -> TokenFilter.create(FiltersTest.<String>nothing()));
      calls.put("argsJson", () -> CharacterFilter.create("a", FiltersTest.<String>nothing()));
      calls.put("argsJson ", () -> TokenFilter.create("a", FiltersTest.<String>nothing()));
      calls.put("args", () -> CharacterFilter.create("a", FiltersTest.<Map<String, ?>>nothing()));
      calls.put("args ", () -> TokenFilter.create("a", FiltersTest.<Map<String, ?>>nothing()));
      calls.put("text", () -> characterFilter.apply(nothing()));
      calls.put("tokens", () -> tokenFilter.apply(nothing(), dictionary));
      calls.put("dictionary", () -> tokenFilter.apply(List.of(), nothing()));
      calls.put(
          "a token of tokens",
          () -> tokenFilter.apply(Collections.singletonList(null), dictionary));
      calls.put("surface", () -> Token.builder(nothing(), 0, 1, 0));
      calls.put("details", () -> token.details(nothing()));
      calls.put("dictionary ", () -> builder.setDictionary(FiltersTest.<Dictionary>nothing()));
      calls.put(
          "userDictionary", () -> builder.setUserDictionary(FiltersTest.<UserDictionary>nothing()));
      calls.put(
          "filter", () -> builder.appendCharacterFilter(FiltersTest.<CharacterFilter>nothing()));
      calls.put("filter ", () -> builder.appendTokenFilter(FiltersTest.<TokenFilter>nothing()));
      calls.forEach((name, call) ->
          assertEquals(name.trim(), assertThrows(NullPointerException.class, call).getMessage()));
      assertThrows(
          NullPointerException.class, () -> token.details(Collections.singletonList(null)));
    }
  }

  // ── Character filters ─────────────────────────────────────────────────────

  @Test
  void aFilteredTextCorrectsOffsets() {
    FilteredText filtered;
    try (CharacterFilter filter =
        CharacterFilter.create(
            "mapping", Map.of("mapping", Map.of("㍿", "株式会社", "リンデラ", "L", "、", "", "😀", "笑")))) {
      filtered = filter.apply("㍿のリンデラ、😀本");
    }
    // It needs neither the filter nor the library.
    assertEquals("株式会社のL笑本", filtered.text());
    assertEquals(filtered.text(), filtered.toString());
    int[][] offsets = {
      // The ends of 株式会社, which replaced ㍿, and the offsets inside it: a start is the start of
      // ㍿, and an end its end.
      {0, 0, 0},
      {1, 0, 1},
      {3, 0, 1},
      {4, 1, 1},
      // の; then the end of L, which is that of リンデラ, before the comma, which was removed, and
      // the start of 笑, after it.
      {5, 2, 2},
      {6, 7, 6},
      // The end of 笑, for the two units of 😀; and that of 本.
      {7, 9, 9},
      {8, 10, 10},
      // Outside of the text.
      {-1, 0, 0},
      {9, 10, 10},
      {Integer.MAX_VALUE, 10, 10},
      {Integer.MIN_VALUE, 0, 0},
    };
    assertAll(
        Arrays.stream(offsets)
            .map(row ->
                () -> {
                  int[] corrected = {
                    row[0], filtered.correctStartOffset(row[0]), filtered.correctEndOffset(row[0])
                  };
                  assertEquals(Arrays.toString(row), Arrays.toString(corrected));
                }));

    try (CharacterFilter same =
        CharacterFilter.create("mapping", "{\"mapping\": {\"a\": \"b\"}}")) {
      FilteredText unchanged = same.apply("banana");
      assertEquals("bbnbnb", unchanged.text());
      assertEquals(4, unchanged.correctStartOffset(4));
      assertEquals(6, unchanged.correctEndOffset(7));
      assertEquals(0, unchanged.correctStartOffset(-1));
      FilteredText empty = same.apply("");
      assertEquals("", empty.text());
      assertEquals(0, empty.correctStartOffset(3));
      assertEquals(0, empty.correctEndOffset(3));
      assertThrows(IllegalArgumentException.class, () -> same.apply("\ud800"));
    }
  }

  static Stream<Arguments> characterFilters() {
    return Stream.of(
        Arguments.of("unicode_normalize", Map.of("kind", "nfkc")),
        Arguments.of("unicode_normalize", Map.of("kind", "nfkd")),
        Arguments.of(
            "mapping", Map.of("mapping", Map.of("リンデラ", "L", "、", "", "読", "yomu", "😀", "笑い"))),
        Arguments.of("regex", Map.of("pattern", "\\s+", "replacement", "")),
        Arguments.of(
            "japanese_iteration_mark", Map.of("normalize_kanji", true, "normalize_kana", true)));
  }

  /**
   * The offsets are corrected to those a tokenizer with the filter gives, for every kind of filter
   * and at every token.
   */
  @ParameterizedTest
  @MethodSource("characterFilters")
  void theOffsetsAreCorrectedAsATokenizerDoes(String kind, Map<String, Object> args) {
    String text = "㍿リンデラは、㌔㍍の   ﾊﾝｶｸと時々①②③…を　😀と読んだ㌢。";
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        CharacterFilter filter = CharacterFilter.create(kind, args);
        Tokenizer plain = Tokenizer.create(dictionary);
        TokenizerBuilder builder =
            new TokenizerBuilder().setDictionary(dictionary).appendCharacterFilter(filter);
        Tokenizer tokenizer = builder.build()) {
      FilteredText filtered = filter.apply(text);
      assertNotEquals(text, filtered.text());
      assertEquals(
          ranges(tokenizer.tokenize(text)),
          plain.tokenize(filtered.text()).stream()
              .map(t ->
                  List.<Object>of(
                      t.surface(),
                      filtered.correctStartOffset(t.start()),
                      filtered.correctEndOffset(t.end())))
              .toList());
    }
  }

  // ── Token filters ─────────────────────────────────────────────────────────

  @Test
  void theTokensOfAProgramComeBackWithAllTheyHave() {
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        TokenFilter lowercase = TokenFilter.create("lowercase")) {
      List<String> details = new ArrayList<>(List.of("名詞", "", "固有名詞"));
      Dependency first = new Dependency(1, 2, OptionalInt.of(3), BunsetsuRole.HEAD_FUNCTION, -0.5);
      Dependency second = new Dependency(0, 0, OptionalInt.empty(), BunsetsuRole.OTHER, 1);
      List<Token> tokens =
          List.of(
              Token.builder("ABC", 3, 6, 4)
                  .positionLength(2)
                  .details(details)
                  .wordId(7)
                  .unknown(true)
                  .dependency(first)
                  .build(),
              Token.builder("", 6, 6, 6).dependency(second).build(),
              Token.builder("😀東京", 6, 10, 7)
                  .details(List.of("記号"))
                  .wordId(4_294_967_295L)
                  .build());
      // Setting the details copied them.
      details.set(0, "動詞");
      List<Token> filtered = lowercase.apply(tokens, dictionary);
      assertEquals(
          List.of(
              new InBoth(
                  new Read("abc", 3, 6, 4, 2, 7, true, List.of("名詞", "", "固有名詞"), first), -1, -1),
              new InBoth(new Read("", 6, 6, 6, 1, 0, false, List.of(), second), -1, -1),
              new InBoth(
                  new Read("😀東京", 6, 10, 7, 1, 4_294_967_295L, false, List.of("記号"), null),
                  -1,
                  -1)),
          inBoth(filtered));
      assertEquals("ABC", tokens.get(0).surface());
      assertThrows(UnsupportedOperationException.class, () -> filtered.remove(0));
      assertEquals(List.of(), lowercase.apply(List.of(), dictionary));

      Token token = Token.builder("A", 0, 1, 0).build();
      assertEquals(
          new InBoth(new Read("A", 0, 1, 0, 1, 0, false, List.of(), null), -1, -1),
          InBoth.of(token));
      for (long wordId : new long[] {-1, 4_294_967_296L}) {
        assertThrows(
            IllegalArgumentException.class, () -> Token.builder("A", 0, 1, 0).wordId(wordId));
      }
    }
  }

  @Test
  void theDetailsOfATokenAreTheSameReadOrNot() {
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        Tokenizer tokenizer = Tokenizer.create(dictionary);
        TokenFilter lowercase = TokenFilter.create("lowercase")) {
      // More tokens than the writer has room for at first.
      String text = "東京都に住むLinderaと😀".repeat(50);
      List<Token> unread = tokenizer.tokenize(text);
      List<Token> read = tokenizer.tokenize(text);
      // Every other token of the second list has its details read.
      for (int i = 0; i < read.size(); i += 2) {
        assertFalse(read.get(i).details().isEmpty());
      }
      List<InBoth> filtered = inBoth(lowercase.apply(unread, dictionary));
      assertEquals(filtered, inBoth(lowercase.apply(read, dictionary)));
      // They are still those of the tokens that were given.
      List<InBoth> given = inBoth(unread);
      assertEquals(given, inBoth(read));
      assertEquals(given.size(), filtered.size());
      for (int i = 0; i < given.size(); i++) {
        assertEquals(given.get(i).read().details(), filtered.get(i).read().details());
        assertEquals(
            given.get(i).read().surface().toLowerCase(Locale.ROOT),
            filtered.get(i).read().surface());
      }
    }
  }

  /**
   * A character that a character filter replaced by several, such as ㎡, can be two tokens, which
   * overlap in the Java string and not in UTF-8. A filter joins them as it does in a tokenizer, and
   * not when a program made one of them: that one has no offsets in UTF-8.
   */
  @Test
  void theOffsetsInUtf8SayWhichTokensOverlap() {
    String text = "５㎡の庭";
    Map<String, Object> args = Map.of("tags", List.of("名詞,数", "名詞,接尾,助数詞", "名詞,一般"));
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        CharacterFilter normalize =
            CharacterFilter.create("unicode_normalize", Map.of("kind", "nfkc"));
        TokenFilter compound = TokenFilter.create("japanese_compound_word", args);
        TokenizerBuilder builder =
            new TokenizerBuilder().setDictionary(dictionary).appendCharacterFilter(normalize);
        Tokenizer tokenizer = builder.build();
        Tokenizer withBoth = builder.appendTokenFilter(compound).build()) {
      List<Token> tokens = tokenizer.tokenize(text);
      assertEquals(
          List.of(
              List.of("5", 0, 1),
              List.of("m", 1, 2),
              List.of("2", 1, 2),
              List.of("の", 2, 3),
              List.of("庭", 3, 4)),
          ranges(tokens));
      List<Token> joined = compound.apply(tokens, dictionary);
      assertEquals(
          List.of(List.of("5m2", 0, 2), List.of("の", 2, 3), List.of("庭", 3, 4)), ranges(joined));
      assertEquals(inBoth(withBoth.tokenize(text)), inBoth(joined));

      List<Token> made = new ArrayList<>(tokens);
      made.set(1, remade(tokens.get(1)));
      assertEquals(
          List.of(
              List.of("5m", 0, 2, -1, -1),
              List.of("2", 1, 2, 5, 6),
              List.of("の", 2, 3, 6, 9),
              List.of("庭", 3, 4, 9, 12)),
          compound.apply(made, dictionary).stream()
              .map(
                  t -> List.<Object>of(t.surface(), t.start(), t.end(), t.byteStart(), t.byteEnd()))
              .toList());
    }
  }

  private static Token.Builder depending(int sentence, int bunsetsu, int head) {
    return Token.builder("B", 0, 1, 0)
        .dependency(new Dependency(sentence, bunsetsu, OptionalInt.of(head), BunsetsuRole.HEAD, 0));
  }

  @Test
  void aTokenThatCannotBeOneIsRefused() {
    Map<String, Token.Builder> wrong = new LinkedHashMap<>();
    wrong.put("token 1 (\"B\") ends at 1, before its start at 2", Token.builder("B", 2, 1, 0));
    wrong.put(
        "token 1 (\"B\") has the position length 0", Token.builder("B", 0, 1, 0).positionLength(0));
    wrong.put("tokens[1].start is negative: -1", Token.builder("B", -1, 1, 0));
    wrong.put("tokens[1].end is negative: -2", Token.builder("B", 0, -2, 0));
    wrong.put("tokens[1].position is negative: -3", Token.builder("B", 0, 1, -3));
    wrong.put(
        "tokens[1].positionLength is negative: -4", Token.builder("B", 0, 1, 0).positionLength(-4));
    wrong.put("tokens[1].dependency.sentence is negative: -5", depending(-5, 0, 0));
    wrong.put("tokens[1].dependency.bunsetsu is negative: -6", depending(0, -6, 0));
    wrong.put("tokens[1].dependency.head is negative: -7", depending(0, 0, -7));
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        TokenFilter lowercase = TokenFilter.create("lowercase")) {
      Token token = Token.builder("A", 0, 1, 0).build();
      wrong.forEach((message, builder) -> {
        LinderaException e =
            assertThrows(
                LinderaException.class,
                () -> lowercase.apply(List.of(token, builder.build()), dictionary),
                message);
        assertEquals(message, e.getMessage());
        assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind(), message);
      });
      Map<String, Token.Builder> surrogates =
          Map.of(
              "tokens[1].surface has a lone surrogate, which has no UTF-8",
              Token.builder("\ud800", 0, 1, 0),
              "tokens[1].details has a lone surrogate, which has no UTF-8",
              Token.builder("a", 0, 1, 0).details(List.of("名詞", "\udc00")));
      surrogates.forEach((message, builder) ->
          assertEquals(
              message,
              assertThrows(
                      IllegalArgumentException.class,
                      () -> lowercase.apply(List.of(token, builder.build()), dictionary))
                  .getMessage()));
      // The filter stays usable.
      assertEquals("a", surfaces(lowercase.apply(List.of(token), dictionary)));
    }
  }

  // ── The builder, and what is closed ───────────────────────────────────────

  private static String userDictionaryFile() {
    return TestSupport.repositoryFile("resources", "user_dict", "ipadic_simple_userdic.csv")
        .toString();
  }

  @Test
  void whatIsClosedThrows() {
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        TokenFilter lowercase = TokenFilter.create("lowercase");
        TokenizerBuilder builder = new TokenizerBuilder().setDictionary(dictionary)) {
      Dictionary closedDictionary = Dictionary.load(IPADIC);
      UserDictionary closedUser = UserDictionary.loadFor(userDictionaryFile(), dictionary);
      CharacterFilter closedCharacterFilter =
          CharacterFilter.create("unicode_normalize", Map.of("kind", "nfkc"));
      TokenFilter closedTokenFilter = TokenFilter.create("lowercase");
      TokenizerBuilder closedBuilder = new TokenizerBuilder();
      // A second close does nothing.
      for (int i = 0; i < 2; i++) {
        closedDictionary.close();
        closedUser.close();
        closedCharacterFilter.close();
        closedTokenFilter.close();
        closedBuilder.close();
      }
      Map<Executable, String> calls = new LinkedHashMap<>();
      calls.put(() -> closedCharacterFilter.apply("a"), "character filter");
      calls.put(() -> closedTokenFilter.apply(List.of(), dictionary), "token filter");
      calls.put(() -> lowercase.apply(List.of(), closedDictionary), "dictionary");
      calls.put(() -> builder.setDictionary(closedDictionary), "dictionary");
      calls.put(() -> builder.setUserDictionary(closedUser), "user dictionary");
      calls.put(() -> builder.appendCharacterFilter(closedCharacterFilter), "character filter");
      calls.put(() -> builder.appendTokenFilter(closedTokenFilter), "token filter");
      calls.put(() -> closedBuilder.setDictionary(dictionary), "builder");
      calls.put(() -> closedBuilder.appendTokenFilter(lowercase), "builder");
      calls.forEach((call, what) ->
          assertEquals(
              "The " + what + " is closed",
              assertThrows(IllegalStateException.class, call).getMessage()));
      // A call that throws changes nothing.
      try (Tokenizer tokenizer = builder.build()) {
        assertEquals("Ａ", surfaces(tokenizer.tokenize("Ａ")));
      }
    }
  }

  /** The handles of filters that are left, and not closed, in a frame of their own. */
  private static List<NativeHandle> leaveTheFilters() {
    return List.of(
        CharacterFilter.create("unicode_normalize", Map.of("kind", "nfkc")).handle(),
        TokenFilter.create("lowercase").handle());
  }

  @Test
  void aFilterThatIsNotClosedIsClosedByTheCleaner() throws Exception {
    List<NativeHandle> handles = leaveTheFilters();
    long deadline = System.nanoTime() + Duration.ofSeconds(50).toNanos();
    while (!handles.stream().allMatch(NativeHandle::isClosed) && System.nanoTime() < deadline) {
      System.gc();
      Thread.sleep(20);
    }
    assertEquals(List.of(true, true), handles.stream().map(NativeHandle::isClosed).toList());
  }

  /**
   * A call of a builder that waits for its turn keeps the object it was given, also when the
   * program does not hold the object any more.
   */
  @Test
  @Timeout(60)
  void anObjectIsNotClosedWhileItsCallWaitsForTheBuilder() throws Exception {
    Field field = TokenizerBuilder.class.getDeclaredField("lock");
    field.setAccessible(true);
    ExecutorService executor = Executors.newCachedThreadPool();
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        UserDictionary user = UserDictionary.loadFor(userDictionaryFile(), dictionary);
        CharacterFilter characters = CharacterFilter.create("japanese_iteration_mark");
        TokenFilter lowercase = TokenFilter.create("lowercase");
        TokenizerBuilder warm = new TokenizerBuilder();
        TokenizerBuilder builder = new TokenizerBuilder()) {
      // The interpreter keeps the parameters of a method reachable, and compiled code does not.
      for (int i = 0; i < 20_000; i++) {
        warm.setDictionary(dictionary).setUserDictionary(user);
        warm.appendCharacterFilter(characters).appendTokenFilter(lowercase);
      }
      ReentrantLock lock = (ReentrantLock) field.get(builder);
      List<Future<TokenizerBuilder>> calls;
      lock.lock();
      try {
        calls =
            List.of(
                executor.submit(() -> builder.setDictionary(Dictionary.load(IPADIC))),
                executor.submit(() ->
                    builder.setUserDictionary(
                        UserDictionary.loadFor(userDictionaryFile(), dictionary))),
                executor.submit(() ->
                    builder.appendCharacterFilter(
                        CharacterFilter.create("japanese_iteration_mark"))),
                executor.submit(() -> builder.appendTokenFilter(TokenFilter.create("lowercase"))));
        while (lock.getQueueLength() < calls.size()) {
          Thread.sleep(5);
        }
        for (int i = 0; i < 10; i++) {
          System.gc();
          Thread.sleep(20);
        }
      } finally {
        lock.unlock();
      }
      for (Future<TokenizerBuilder> call : calls) {
        assertSame(builder, call.get());
      }
      try (Tokenizer tokenizer = builder.build()) {
        assertEquals("lindera", surfaces(tokenizer.tokenize("LINDERA")));
      }
    } finally {
      executor.shutdownNow();
    }
  }

  private static Map<String, Object> mapping(String from, String to) {
    return Map.of("mapping", Map.of(from, to));
  }

  @Test
  void objectsAndNamesRunInTheOrderTheyWereAppended() {
    try (CharacterFilter second = CharacterFilter.create("mapping", mapping("b", "c"));
        TokenFilter fourth = TokenFilter.create("mapping", mapping("d", "e"));
        TokenFilter sixth = TokenFilter.create("mapping", mapping("f", "g"));
        TokenizerBuilder builder =
            TestSupport.ipadicBuilder()
                .appendCharacterFilter("mapping", mapping("a", "b"))
                .appendCharacterFilter(second)
                .appendCharacterFilter("mapping", "{\"mapping\": {\"c\": \"d\"}}")
                .appendTokenFilter(fourth)
                .appendTokenFilter("mapping", mapping("e", "f"))
                .appendTokenFilter(sixth);
        Tokenizer tokenizer = builder.build()) {
      assertEquals("g", surfaces(tokenizer.tokenize("a")));
    }
  }

  /**
   * The builders and the tokenizers do not need the objects, which are closed before the tokenizers
   * are built and used; and one filter serves several builders.
   */
  @Test
  void aBuilderDoesNotNeedTheObjectsAfterwards() {
    List<TokenizerBuilder> builders = new ArrayList<>();
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        UserDictionary user = UserDictionary.loadFor(userDictionaryFile(), dictionary);
        CharacterFilter normalize =
            CharacterFilter.create("unicode_normalize", Map.of("kind", "nfkc"));
        TokenFilter baseForm = TokenFilter.create("japanese_base_form")) {
      for (int i = 0; i < 2; i++) {
        builders.add(
            new TokenizerBuilder()
                .setDictionary(dictionary)
                .setUserDictionary(user)
                .appendCharacterFilter(normalize)
                .appendTokenFilter(baseForm));
      }
    }
    for (TokenizerBuilder builder : builders) {
      try (Tokenizer tokenizer = builder.build()) {
        builder.close();
        assertEquals("株式会社/と/東京スカイツリー/で/読む/だ", surfaces(tokenizer.tokenize("㍿と東京スカイツリーで読んだ")));
      }
    }
  }

  @Test
  void theDictionarySetLastCounts() {
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        UserDictionary user = UserDictionary.loadFor(userDictionaryFile(), dictionary);
        TokenizerBuilder builder =
            new TokenizerBuilder()
                .setDictionary("/no/such/dictionary")
                .setDictionary(dictionary)
                .setUserDictionary("/no/such/user_dictionary.csv")
                .setUserDictionary(user)) {
      try (Tokenizer tokenizer = builder.build()) {
        assertEquals("東京スカイツリー", surfaces(tokenizer.tokenize("東京スカイツリー")));
      }
      builder.setUserDictionary("/no/such/user_dictionary.csv");
      assertThrows(LinderaException.class, builder::build);
      builder.setUserDictionary(user).setDictionary("/no/such/dictionary");
      assertThrows(LinderaException.class, builder::build);
    }
  }

  /**
   * Threads may apply one filter at the same time, also while it is closed: a call gives what it
   * gives alone, or throws.
   */
  @Test
  @Timeout(60)
  void threadsShareAFilter() throws Exception {
    int threads = 8;
    ExecutorService executor = Executors.newFixedThreadPool(threads);
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        Tokenizer tokenizer = Tokenizer.create(dictionary)) {
      CharacterFilter normalize =
          CharacterFilter.create("unicode_normalize", Map.of("kind", "nfkc"));
      TokenFilter baseForm = TokenFilter.create("japanese_base_form");
      List<Token> tokens = tokenizer.tokenize("本を読んだ");
      CountDownLatch started = new CountDownLatch(threads);
      List<Future<String>> calls = new ArrayList<>();
      for (int i = 0; i < threads; i++) {
        calls.add(
            executor.submit(() -> {
              try {
                while (true) {
                  FilteredText filtered = normalize.apply("㍿");
                  String surfaces = surfaces(baseForm.apply(tokens, dictionary));
                  started.countDown();
                  if (!filtered.text().equals("株式会社")
                      || filtered.correctStartOffset(4) != 1
                      || !surfaces.equals("本/を/読む/だ")) {
                    return filtered + " " + surfaces;
                  }
                }
              } catch (IllegalStateException e) {
                return e.getMessage();
              } finally {
                started.countDown();
              }
            }));
      }
      started.await();
      baseForm.close();
      normalize.close();
      for (Future<String> call : calls) {
        // Every thread went on until the filters were closed.
        assertTrue(call.get().endsWith(" filter is closed"), call.get());
      }
    } finally {
      executor.shutdownNow();
    }
  }

  // ── The space penalty ─────────────────────────────────────────────────────

  private static boolean isParticle(Tokenizer made) {
    try (Tokenizer tokenizer = made) {
      return tokenizer.tokenize("私 は 学生 です").get(1).details().get(0).equals("助詞");
    }
  }

  /**
   * The space penalty as a value is the one of its JSON. The rule is one IPADIC can show: a
   * particle right after a space costs so much that は is no longer read as one.
   */
  @Test
  void theSpacePenaltyAsAValue() {
    Map<String, Object> rules =
        Map.of("rules", List.of(Map.of("pos", List.of("助詞"), "cost", 30000)));
    String json = "{\"rules\":[{\"pos\":[\"助詞\"],\"cost\":30000}]}";
    Map<String, Object> wrong = Map.of("rules", 1);
    Map<String, ?> none = null;
    try (Dictionary dictionary = Dictionary.load(IPADIC);
        TokenizerBuilder builder = new TokenizerBuilder().setDictionary(dictionary)) {
      // Each replaces the penalty that was set before.
      assertTrue(isParticle(builder.build()));
      assertFalse(isParticle(builder.setSpacePenalty(rules).build()));
      assertTrue(isParticle(builder.setSpacePenalty(false).build()));
      assertFalse(isParticle(builder.setSpacePenaltyJson(json).build()));
      assertTrue(isParticle(builder.setSpacePenalty(none).build()));

      TokenizerOptions.Builder options = TokenizerOptions.builder();
      assertTrue(isParticle(Tokenizer.create(dictionary, options.build())));
      assertFalse(isParticle(Tokenizer.create(dictionary, options.spacePenalty(rules).build())));
      assertTrue(isParticle(Tokenizer.create(dictionary, options.spacePenalty(false).build())));
      assertFalse(isParticle(Tokenizer.create(dictionary, options.spacePenaltyJson(json).build())));
      assertTrue(isParticle(Tokenizer.create(dictionary, options.spacePenalty(none).build())));
      assertTrue(options.build().spacePenaltyJson().isEmpty());

      // IPADIC has no rules, which true requires.
      LinderaException fromJson =
          assertThrows(LinderaException.class, () -> builder.setSpacePenaltyJson("true").build());
      LinderaException fromValue =
          assertThrows(LinderaException.class, () -> builder.setSpacePenalty(true).build());
      assertEquals(fromJson.getMessage(), fromValue.getMessage());
      assertEquals(fromJson.kind(), fromValue.kind());
      TokenizerOptions required = options.spacePenalty(true).build();
      assertEquals(
          LinderaException.Kind.DICTIONARY,
          assertThrows(LinderaException.class, () -> Tokenizer.create(dictionary, required))
              .kind());
      TokenizerOptions refused = options.spacePenalty(wrong).build();
      for (Executable call :
          List.<Executable>of(
              () -> builder.setSpacePenalty(wrong), () -> Tokenizer.create(dictionary, refused))) {
        assertEquals(
            LinderaException.Kind.INVALID_ARGUMENT,
            assertThrows(LinderaException.class, call).kind());
      }
      assertThrows(
          IllegalArgumentException.class, () -> options.spacePenalty(Map.of("rules", Double.NaN)));
    }
  }
}

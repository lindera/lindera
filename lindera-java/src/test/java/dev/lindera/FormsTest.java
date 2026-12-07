package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import org.junit.jupiter.api.Test;

/**
 * The other forms of tokenizing, the modes, user dictionaries and tokenizers made from a
 * dictionary. The expected values are those of the C and .NET tests (lindera-c/tests/c/test_forms.c
 * and test_modes.c).
 */
class FormsTest {
  private static final String TEXT = "関西国際空港限定トートバッグ";
  private static final List<String> NORMAL_WORDS = List.of("関西国際空港", "限定", "トートバッグ");
  private static final List<String> DECOMPOSE_WORDS = List.of("関西", "国際", "空港", "限定", "トートバッグ");
  private static final String USER_TEXT = "東京スカイツリーの最寄り駅";

  private static String userDictionaryFile() {
    return TestSupport.repositoryFile("resources", "user_dict", "ipadic_simple_userdic.csv")
        .toString();
  }

  private static List<String> surfaces(List<Token> tokens) {
    return tokens.stream().map(Token::surface).toList();
  }

  private static List<List<Integer>> places(List<Token> tokens) {
    return tokens.stream()
        .map(t -> List.of(t.start(), t.end(), t.byteStart(), t.byteEnd()))
        .toList();
  }

  @Test
  void theSurfacesAreThoseOfTheTokens() {
    String text = "😀関西国際空港と𠮷野家";
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      List<Token> tokens = tokenizer.tokenize(text);
      List<SurfaceToken> surfaces = tokenizer.tokenizeSurfaces(text);
      assertEquals(surfaces(tokens), surfaces.stream().map(SurfaceToken::surface).toList());
      assertEquals(
          places(tokens),
          surfaces.stream()
              .map(t -> List.of(t.start(), t.end(), t.byteStart(), t.byteEnd()))
              .toList());
      assertEquals("😀", surfaces.get(0).toString());
      assertEquals(List.of(), tokenizer.tokenizeSurfaces(""));
    }
  }

  @Test
  void theNBestTokenizations() {
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      List<NBestResult> results = tokenizer.tokenizeNBest(TEXT, 3);
      assertEquals(3, results.size());
      // The best is what tokenize gives, and the costs do not go down.
      assertEquals(NORMAL_WORDS, surfaces(results.get(0).tokens()));
      assertEquals(places(tokenizer.tokenize(TEXT)), places(results.get(0).tokens()));
      for (int i = 1; i < results.size(); i++) {
        assertTrue(results.get(i - 1).cost() <= results.get(i).cost(), results.toString());
      }
      // A threshold leaves out what costs more than the best by it.
      long best = results.get(0).cost();
      List<NBestResult> close =
          tokenizer.tokenizeNBest(TEXT, 10, NBestOptions.builder().costThreshold(0).build());
      assertTrue(close.stream().allMatch(r -> r.cost() == best), close.toString());
      // Unique results never share their segmentation.
      List<NBestResult> unique =
          tokenizer.tokenizeNBest(TEXT, 10, NBestOptions.builder().unique(true).build());
      List<List<String>> segmentations = unique.stream().map(r -> surfaces(r.tokens())).toList();
      assertEquals(segmentations.size(), segmentations.stream().distinct().count());
      // The details of each result are its own.
      assertEquals("組織", results.get(0).tokens().get(0).details().get(2));
      assertThrows(IllegalArgumentException.class, () -> tokenizer.tokenizeNBest(TEXT, 0));
      assertThrows(UnsupportedOperationException.class, () -> results.get(0).tokens().remove(0));
    }
  }

  @Test
  void aBatchGivesWhatEachTextGives() {
    List<String> texts = List.of(TEXT, "", "すもももももももものうち", "😀関西国際空港と𠮷野家", "東京都に住む");
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      for (BatchOptions options :
          List.of(BatchOptions.defaults(), BatchOptions.builder().maxThreads(1).build())) {
        List<List<Token>> batch = tokenizer.tokenizeBatch(texts, options);
        List<List<SurfaceToken>> surfaces = tokenizer.tokenizeSurfacesBatch(texts, options);
        List<List<NBestResult>> nbest =
            tokenizer.tokenizeNBestBatch(texts, 2, NBestOptions.defaults(), options);
        assertEquals(texts.size(), batch.size());
        assertEquals(texts.size(), surfaces.size());
        assertEquals(texts.size(), nbest.size());
        for (int i = 0; i < texts.size(); i++) {
          List<Token> single = tokenizer.tokenize(texts.get(i));
          assertEquals(surfaces(single), surfaces(batch.get(i)), texts.get(i));
          assertEquals(places(single), places(batch.get(i)), texts.get(i));
          assertEquals(
              surfaces(single),
              surfaces.get(i).stream().map(SurfaceToken::surface).toList(),
              texts.get(i));
          List<NBestResult> expected = tokenizer.tokenizeNBest(texts.get(i), 2);
          assertEquals(
              expected.stream().map(r -> surfaces(r.tokens())).toList(),
              nbest.get(i).stream().map(r -> surfaces(r.tokens())).toList(),
              texts.get(i));
          assertEquals(
              expected.stream().map(NBestResult::cost).toList(),
              nbest.get(i).stream().map(NBestResult::cost).toList());
        }
      }
      assertEquals(List.of(), tokenizer.tokenizeBatch(List.of()));
      List<String> withNull = new ArrayList<>(List.of("東京"));
      withNull.add(LibraryTest.nullString());
      assertThrows(NullPointerException.class, () -> tokenizer.tokenizeBatch(withNull));
      assertThrows(IllegalArgumentException.class, () -> BatchOptions.builder().maxThreads(-1));
      assertThrows(IllegalArgumentException.class, () -> tokenizer.tokenizeNBestBatch(texts, 0));
    }
  }

  @Test
  void manyTextsInOneBatch() {
    // More texts than the local references a native method has without asking for more.
    String[] texts = new String[1000];
    Arrays.fill(texts, "東京都に住む");
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      List<List<Token>> batch = tokenizer.tokenizeBatch(Arrays.asList(texts));
      assertEquals(1000, batch.size());
      assertTrue(batch.stream().allMatch(tokens -> tokens.size() == 4));
    }
  }

  /** The bytes of text a batch needs before it starts a second thread. */
  private static final int TWO_THREADS = 2 * 16 * 1024;

  /** Every field of a token, its details and its dependency among them. */
  private static List<Object> tokenFields(Token token) {
    return List.of(
        token.surface(),
        token.start(),
        token.end(),
        token.byteStart(),
        token.byteEnd(),
        token.position(),
        token.positionLength(),
        token.wordId(),
        token.isUnknown(),
        token.details(),
        token.dependency());
  }

  private static List<List<Object>> tokensFields(List<Token> tokens) {
    return tokens.stream().map(FormsTest::tokenFields).toList();
  }

  private static List<Object> resultFields(NBestResult result) {
    return List.of(tokensFields(result.tokens()), result.cost());
  }

  /** The first texts that make more than {@link #TWO_THREADS} bytes. */
  private static List<String> enough(List<String> texts) {
    List<String> part = new ArrayList<>();
    int size = 0;
    for (String text : texts) {
      if (size > TWO_THREADS) {
        break;
      }
      part.add(text);
      size += text.getBytes(StandardCharsets.UTF_8).length;
    }
    assertTrue(size > TWO_THREADS, "too few texts");
    return part;
  }

  /**
   * The values of each text alike, or a failure that names the first text that differs: a message
   * with all the values of a long document would not fit the heap.
   */
  private static <T> void assertEachText(
      List<T> expected, List<T> actual, List<String> texts, String what) {
    assertEquals(expected.size(), actual.size(), what);
    for (int i = 0; i < expected.size(); i++) {
      int index = i;
      assertTrue(
          expected.get(i).equals(actual.get(i)),
          () -> what + " differ for text " + index + ": " + texts.get(index));
    }
  }

  /** Each text of batches on threads, against a call for the text. */
  private static void assertBatchesOnThreads(Tokenizer tokenizer, List<String> texts) {
    List<List<List<Object>>> tokens =
        texts.stream().map(text -> tokensFields(tokenizer.tokenize(text))).toList();
    List<List<SurfaceToken>> surfaces = texts.stream().map(tokenizer::tokenizeSurfaces).toList();
    List<String> some = enough(texts);
    List<List<List<Object>>> nbest =
        some.stream()
            .map(text ->
                tokenizer.tokenizeNBest(text, 3).stream().map(FormsTest::resultFields).toList())
            .toList();
    for (int threads : new int[] {0, 2, 8}) {
      BatchOptions options = BatchOptions.builder().maxThreads(threads).build();
      String on = " on " + threads + " threads";
      assertEachText(
          tokens,
          tokenizer.tokenizeBatch(texts, options).stream().map(FormsTest::tokensFields).toList(),
          texts,
          "the tokens" + on);
      assertEachText(
          surfaces, tokenizer.tokenizeSurfacesBatch(texts, options), texts, "the surfaces" + on);
      assertEachText(
          nbest,
          tokenizer.tokenizeNBestBatch(some, 3, NBestOptions.defaults(), options).stream()
              .map(results -> results.stream().map(FormsTest::resultFields).toList())
              .toList(),
          some,
          "the N best" + on);
    }
  }

  @Test
  void aBatchOnThreadsGivesWhatEachTextGives() throws IOException {
    // 坊っちゃん (314 KB): enough for a batch to start threads.
    List<String> lines = Files.readAllLines(TestSupport.repositoryFile("resources", "bocchan.txt"));
    assertTrue(lines.contains(""));
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      assertBatchesOnThreads(tokenizer, lines);
    }
    // Texts outside the BMP and with dependencies, many times over.
    List<String> edges = new ArrayList<>();
    for (int i = 0; i < 600; i++) {
      edges.addAll(List.of("😀関西国際空港と𠮷野家", "", "彼は本を読んだ。本を読んだ。"));
    }
    String model = TestSupport.json(TestSupport.dependencyModel().toString());
    try (TokenizerBuilder builder =
            TestSupport.ipadicBuilder()
                .appendTokenFilter("japanese_dependency", "{\"model\": " + model + "}");
        Tokenizer tokenizer = builder.build()) {
      assertTrue(tokenizer.tokenize(edges.get(2)).get(0).dependency().isPresent());
      assertBatchesOnThreads(tokenizer, edges);
    }
  }

  @Test
  void theModesAndThePenalty() {
    assertEquals(new Penalty(2, 3000, 7, 1700), Penalty.defaults());
    assertEquals(Penalty.defaults(), Mode.DECOMPOSE.penalty().orElseThrow());
    assertTrue(Mode.NORMAL.penalty().isEmpty());
    assertEquals("normal", Mode.NORMAL.toString());
    assertEquals("decompose", Mode.DECOMPOSE.toString());
    assertEquals(Mode.NORMAL, Mode.parse("normal"));
    assertEquals(Mode.DECOMPOSE, Mode.parse("decompose"));
    assertEquals(Mode.DECOMPOSE, Mode.decomposeWith(Penalty.defaults()));
    assertNotEquals(Mode.DECOMPOSE, Mode.decomposeWith(new Penalty(2, 3000, 4, 1700)));
    assertNotEquals(Mode.DECOMPOSE, Mode.NORMAL);
    LinderaException e = assertThrows(LinderaException.class, () -> Mode.parse("Normal"));
    assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind());
    assertThrows(IllegalArgumentException.class, () -> new Penalty(-1, 0, 0, 0));
  }

  @Test
  void theModeChangesTheTokens() {
    try (Tokenizer normal = TestSupport.ipadicTokenizer();
        TokenizerBuilder builder = TestSupport.ipadicBuilder().setMode(Mode.DECOMPOSE);
        Tokenizer decompose = builder.build();
        Dictionary dictionary = Dictionary.load("embedded://ipadic");
        Tokenizer created =
            Tokenizer.create(dictionary, TokenizerOptions.builder().mode(Mode.DECOMPOSE).build())) {
      assertEquals(NORMAL_WORDS, surfaces(normal.tokenize(TEXT)));
      assertEquals(DECOMPOSE_WORDS, surfaces(decompose.tokenize(TEXT)));
      assertEquals(DECOMPOSE_WORDS, surfaces(created.tokenize(TEXT)));
      // The penalty reaches the segmenter: a lower threshold for the other words splits the
      // katakana word too.
      builder.setMode(Mode.decomposeWith(new Penalty(2, 3000, 4, 3000)));
      try (Tokenizer custom = builder.build()) {
        assertEquals(
            List.of("関西", "国際", "空港", "限定", "トー", "トバッグ"), surfaces(custom.tokenize(TEXT)));
      }
    }
  }

  @Test
  void aUserDictionaryAddsItsWords() {
    try (Dictionary dictionary = Dictionary.load("embedded://ipadic")) {
      try (Tokenizer without = Tokenizer.create(dictionary)) {
        assertNotEquals("東京スカイツリー", without.tokenize(USER_TEXT).get(0).surface());
        assertEquals(NORMAL_WORDS, surfaces(without.tokenize(TEXT)));
      }
      Tokenizer tokenizer;
      try (UserDictionary user = UserDictionary.loadFor(userDictionaryFile(), dictionary)) {
        tokenizer =
            Tokenizer.create(dictionary, TokenizerOptions.builder().userDictionary(user).build());
      }
      // The tokenizer keeps a copy of the user dictionary, which is closed.
      try (tokenizer) {
        Token first = tokenizer.tokenize(USER_TEXT).get(0);
        assertEquals("東京スカイツリー", first.surface());
        assertEquals("カスタム名詞", first.details().get(0));
      }
    }
    // A builder loads it with the metadata of its dictionary.
    try (TokenizerBuilder builder =
            TestSupport.ipadicBuilder().setUserDictionary(userDictionaryFile());
        Tokenizer tokenizer = builder.build()) {
      assertEquals("東京スカイツリー", tokenizer.tokenize(USER_TEXT).get(0).surface());
    }
  }

  @Test
  void theFailuresOfUserDictionariesAndOfCreate() {
    Dictionary dictionary = Dictionary.load("embedded://ipadic");
    LinderaException missing =
        assertThrows(
            LinderaException.class,
            () -> UserDictionary.loadFor("/no/such/userdic.csv", dictionary));
    assertTrue(missing.getMessage().contains("/no/such/userdic.csv"), missing.getMessage());
    for (String json : List.of("false", "{\"rules\":[{\"pos\":[\"JKS\"],\"cost\":6000}]}")) {
      try (Tokenizer tokenizer =
          Tokenizer.create(dictionary, TokenizerOptions.builder().spacePenaltyJson(json).build())) {
        assertTrue(!tokenizer.tokenize("東京 タワー").isEmpty());
      }
    }
    for (String json : List.of("{not json", "\"auto\"")) {
      LinderaException e =
          assertThrows(
              LinderaException.class,
              () ->
                  Tokenizer.create(
                      dictionary, TokenizerOptions.builder().spacePenaltyJson(json).build()));
      assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind(), json);
    }
    UserDictionary user = UserDictionary.loadFor(userDictionaryFile(), dictionary);
    user.close();
    assertThrows(
        IllegalStateException.class,
        () ->
            Tokenizer.create(dictionary, TokenizerOptions.builder().userDictionary(user).build()));
    // A tokenizer made from a dictionary keeps what it needs of it.
    Tokenizer tokenizer = Tokenizer.create(dictionary);
    dictionary.close();
    try (tokenizer) {
      assertEquals(NORMAL_WORDS, surfaces(tokenizer.tokenize(TEXT)));
    }
    assertThrows(IllegalStateException.class, () -> Tokenizer.create(dictionary));
    assertThrows(
        IllegalStateException.class,
        () -> UserDictionary.loadFor(userDictionaryFile(), dictionary));
  }
}

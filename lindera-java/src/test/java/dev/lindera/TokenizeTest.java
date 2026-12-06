package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.OptionalInt;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import org.junit.jupiter.api.Test;

/**
 * Tokenizing a text. The expected values are those of the C and .NET tests
 * (lindera-c/tests/c/test_tokenize.c and test_dependency.c), which are what the command line tool
 * prints.
 */
class TokenizeTest {
  private static List<String> surfaces(List<Token> tokens) {
    return tokens.stream().map(Token::surface).toList();
  }

  @Test
  void theTokensOfAText() {
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      List<Token> tokens = tokenizer.tokenize("関西国際空港限定トートバッグ");

      assertEquals(List.of("関西国際空港", "限定", "トートバッグ"), surfaces(tokens));
      assertEquals(List.of(0, 1, 2), tokens.stream().map(Token::position).toList());
      assertEquals(List.of(1, 1, 1), tokens.stream().map(Token::positionLength).toList());
      assertEquals(
          List.of(List.of(0, 18), List.of(18, 24), List.of(24, 42)),
          tokens.stream().map(t -> List.of(t.byteStart(), t.byteEnd())).toList());
      assertEquals(
          List.of(List.of(0, 6), List.of(6, 8), List.of(8, 14)),
          tokens.stream().map(t -> List.of(t.start(), t.end())).toList());
      assertEquals(
          List.of("名詞", "固有名詞", "組織", "*", "*", "*", "関西国際空港", "カンサイコクサイクウコウ", "カンサイコクサイクーコー"),
          tokens.get(0).details());
      assertEquals(
          List.of("名詞", "サ変接続", "*", "*", "*", "*", "限定", "ゲンテイ", "ゲンテイ"), tokens.get(1).details());
      assertEquals(List.of("名詞", "一般", "*", "*", "*", "*", "*", "*", "*"), tokens.get(2).details());
      assertEquals(List.of(false, false, true), tokens.stream().map(Token::isUnknown).toList());
      assertTrue(tokens.stream().allMatch(t -> t.dependency().isEmpty()));
      assertNotEquals(0L, tokens.get(0).wordId());
      assertEquals("関西国際空港", tokens.get(0).toString());
      assertThrows(UnsupportedOperationException.class, () -> tokens.remove(0));
    }
  }

  @Test
  void aTextWithoutATokenGivesNone() {
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      assertEquals(List.of(), tokenizer.tokenize(""));
    }
  }

  @Test
  void theOffsetsIndexTheJavaString() {
    // An emoji is 4 bytes of UTF-8 and 2 code units of UTF-16.
    String text = "😀関西国際空港と𠮷野家";
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      List<Token> tokens = tokenizer.tokenize(text);

      assertEquals(0, tokens.get(0).start());
      assertEquals(2, tokens.get(0).end());
      assertEquals(4, tokens.get(0).byteEnd());
      for (Token token : tokens) {
        assertEquals(token.surface(), text.substring(token.start(), token.end()));
      }
      assertEquals(text.length(), tokens.get(tokens.size() - 1).end());
    }
  }

  @Test
  void offsetsInsideACharacterAreMovedToItsBounds() {
    // NFKC turns the one character ㌔ (3 bytes) into キロ (6 bytes): the library maps the offsets
    // of the filtered text back into the range of ㌔ in proportion, which can fall inside the
    // character.
    String text = "㌔メートル";
    try (TokenizerBuilder builder =
            TestSupport.ipadicBuilder()
                .appendCharacterFilter("unicode_normalize", "{\"kind\": \"nfkc\"}");
        Tokenizer tokenizer = builder.build()) {
      List<Token> tokens = tokenizer.tokenize(text);
      int previousEnd = 0;
      for (Token token : tokens) {
        assertTrue(0 <= token.start() && token.start() <= token.end(), token.surface());
        assertTrue(token.end() <= text.length(), token.surface());
        assertTrue(token.start() >= previousEnd || token.start() == 0, token.surface());
        previousEnd = token.end();
      }
      assertEquals(text.length(), tokens.get(tokens.size() - 1).end());
    }
  }

  @Test
  void theDetailsAreReadOnceAndAreTheSameList() {
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      Token token = tokenizer.tokenize("限定").get(0);
      List<String> first = token.details();
      assertSame(first, token.details());
      assertThrows(UnsupportedOperationException.class, () -> first.set(0, "x"));
    }
  }

  @Test
  void threadsReadTheDetailsOfOneTokenAtTheSameTime() throws Exception {
    ExecutorService executor = Executors.newFixedThreadPool(8);
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      for (int round = 0; round < 200; round++) {
        Token token = tokenizer.tokenize("関西国際空港").get(0);
        List<Future<List<String>>> seen = new ArrayList<>();
        for (int i = 0; i < 8; i++) {
          seen.add(executor.submit(token::details));
        }
        List<String> details = seen.get(0).get();
        for (Future<List<String>> other : seen) {
          assertSame(details, other.get());
        }
        assertEquals("関西国際空港", details.get(6));
      }
    } finally {
      executor.shutdownNow();
    }
  }

  @Test
  void theDependencyOfTheTokens() {
    String model = TestSupport.json(TestSupport.dependencyModel().toString());
    try (TokenizerBuilder builder =
            TestSupport.ipadicBuilder()
                .appendTokenFilter("japanese_dependency", "{\"model\": " + model + "}");
        Tokenizer tokenizer = builder.build()) {
      List<Token> tokens = tokenizer.tokenize("彼は本を読んだ。");
      List<Dependency> expected =
          List.of(
              new Dependency(0, 0, OptionalInt.of(1), BunsetsuRole.HEAD, 1.0),
              new Dependency(0, 0, OptionalInt.of(1), BunsetsuRole.FUNCTION, 1.0),
              new Dependency(0, 1, OptionalInt.of(2), BunsetsuRole.HEAD, 0.0),
              new Dependency(0, 1, OptionalInt.of(2), BunsetsuRole.FUNCTION, 0.0),
              new Dependency(0, 2, OptionalInt.empty(), BunsetsuRole.HEAD, 0.0),
              new Dependency(0, 2, OptionalInt.empty(), BunsetsuRole.FUNCTION, 0.0),
              new Dependency(0, 2, OptionalInt.empty(), BunsetsuRole.OTHER, 0.0));
      assertEquals(List.of("彼", "は", "本", "を", "読ん", "だ", "。"), surfaces(tokens));
      assertEquals(expected, tokens.stream().map(t -> t.dependency().orElseThrow()).toList());

      // The sentences of a text are numbered, and the bunsetsu of each start at 0.
      tokens = tokenizer.tokenize("彼は本を読んだ。本を読んだ。");
      assertEquals(12, tokens.size());
      assertEquals("本", tokens.get(7).surface());
      Dependency dependency = tokens.get(7).dependency().orElseThrow();
      assertEquals(List.of(1, 0), List.of(dependency.sentence(), dependency.bunsetsu()));
    }
  }

  @Test
  void aMergedTokenSpansThePositionsItWasMadeOf() {
    try (TokenizerBuilder builder =
            TestSupport.ipadicBuilder()
                .appendTokenFilter(
                    "japanese_compound_word", "{\"tags\": [\"名詞,数\"], \"new_tag\": \"名詞,数\"}");
        Tokenizer tokenizer = builder.build()) {
      List<Token> tokens = tokenizer.tokenize("百三十四円");
      assertEquals(List.of("百三十四", "円"), surfaces(tokens));
      assertEquals(List.of(0, 4), tokens.stream().map(Token::position).toList());
      assertEquals(List.of(4, 1), tokens.stream().map(Token::positionLength).toList());
    }
  }

  @Test
  void filtersChangeTheTokens() {
    try (TokenizerBuilder builder =
            TestSupport.ipadicBuilder()
                .appendCharacterFilter("unicode_normalize", "{\"kind\": \"nfkc\"}")
                .appendTokenFilter("japanese_stop_tags", "{\"tags\": [\"助詞,係助詞\", \"助詞,連体化\"]}");
        Tokenizer tokenizer = builder.build()) {
      // NFKC turns the full-width digits into ASCII, and the particles are gone.
      List<String> surfaces = surfaces(tokenizer.tokenize("１２３は東京の"));
      assertFalse(surfaces.contains("は") || surfaces.contains("の"), surfaces.toString());
      assertTrue(surfaces.contains("東京"), surfaces.toString());
      assertTrue(surfaces.contains("123"), surfaces.toString());
    }
  }

  @Test
  void theSettingsOfTheBuilder() {
    // IPADIC keeps whitespace as tokens when it is asked to.
    try (TokenizerBuilder builder = TestSupport.ipadicBuilder().setKeepWhitespace(true);
        Tokenizer kept = builder.build();
        Tokenizer skipped = TestSupport.ipadicTokenizer()) {
      assertEquals(List.of("東京", " ", "都"), surfaces(kept.tokenize("東京 都")));
      assertEquals(List.of("東京", "都"), surfaces(skipped.tokenize("東京 都")));
      // The other setters reach the library, and reset to the defaults of the dictionary.
      builder
          .setSkipWhitespace(true)
          .resetSkipWhitespace()
          .setBreakCharacters("・")
          .resetBreakCharacters()
          .setSpacePenaltyJson("null")
          .appendCharacterFilter("unicode_normalize", "{\"kind\": \"nfkc\"}")
          .appendTokenFilter("lowercase");
      try (Tokenizer again = builder.build()) {
        assertEquals(List.of("東京", " ", "都"), surfaces(again.tokenize("東京 都")));
      }
    }
  }

  @Test
  void aBuilderFromAConfigurationFile() {
    try (TokenizerBuilder builder =
            TokenizerBuilder.fromFile(
                TestSupport.repositoryFile("resources", "config", "lindera.yml"));
        Tokenizer tokenizer = builder.build()) {
      // The mapping filter of the file turns リンデラ into Lindera, and its stop tags take the
      // particles away.
      List<String> surfaces = surfaces(tokenizer.tokenize("リンデラは形態素解析器です。"));
      assertTrue(surfaces.contains("Lindera"), surfaces.toString());
      assertFalse(surfaces.contains("は"), surfaces.toString());
    }
  }

  @Test
  void theFailuresOfTheLibrary() {
    LinderaException missing =
        assertThrows(LinderaException.class, () -> Dictionary.load("/no/such/dictionary"));
    assertTrue(missing.getMessage().contains("/no/such/dictionary"), missing.getMessage());

    try (TokenizerBuilder builder = new TokenizerBuilder().setDictionary("/no/such/dictionary")) {
      assertThrows(LinderaException.class, builder::build);
    }
    try (TokenizerBuilder builder = TestSupport.ipadicBuilder()) {
      LinderaException notAnObject =
          assertThrows(LinderaException.class, () -> builder.appendTokenFilter("lowercase", "[1]"));
      assertEquals(LinderaException.Kind.INVALID_ARGUMENT, notAnObject.kind());
      builder.appendTokenFilter("no_such_filter");
      assertThrows(LinderaException.class, builder::build);
    }
    assertThrows(
        LinderaException.class,
        () -> TokenizerBuilder.fromFile(TestSupport.repositoryFile("no", "such", "file.yml")));
  }

  @Test
  void theArgumentsJavaChecks() {
    try (TokenizerBuilder builder = TestSupport.ipadicBuilder();
        Tokenizer tokenizer = builder.build()) {
      assertThrows(NullPointerException.class, () -> tokenizer.tokenize(LibraryTest.nullString()));
      assertThrows(IllegalArgumentException.class, () -> tokenizer.tokenize("東京\ud800"));
      assertThrows(
          NullPointerException.class, () -> builder.setDictionary(LibraryTest.nullString()));
      assertThrows(NullPointerException.class, () -> Dictionary.load(LibraryTest.nullString()));
    }
  }

  @Test
  void aClosedObjectIsAnIllegalState() {
    Tokenizer tokenizer = TestSupport.ipadicTokenizer();
    tokenizer.close();
    tokenizer.close();
    IllegalStateException e =
        assertThrows(IllegalStateException.class, () -> tokenizer.tokenize("東京"));
    assertEquals("The tokenizer is closed", e.getMessage());

    TokenizerBuilder builder = TestSupport.ipadicBuilder();
    builder.close();
    assertThrows(IllegalStateException.class, builder::build);
    assertThrows(IllegalStateException.class, () -> builder.setKeepWhitespace(true));

    Dictionary dictionary = Dictionary.load("embedded://ipadic");
    assertEquals("ipadic", dictionary.name());
    assertEquals("UTF-8", dictionary.encoding());
    dictionary.close();
    assertThrows(IllegalStateException.class, dictionary::name);
  }

  @Test
  void theTokensOfTheSameTextAreTheSame() {
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      String text = "すもももももももものうち";
      List<String> first = surfaces(tokenizer.tokenize(text));
      for (int i = 0; i < 100; i++) {
        assertEquals(first, surfaces(tokenizer.tokenize(text)));
      }
      assertEquals(Arrays.asList("すもも", "も", "もも", "も", "もも", "の", "うち"), first);
    }
  }
}

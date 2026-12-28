package dev.lindera;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertThrows;
import static org.junit.Assert.assertTrue;

import android.system.ErrnoException;
import android.system.Os;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import java.io.IOException;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.OptionalInt;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import org.junit.Test;
import org.junit.runner.RunWith;

/**
 * Tokenizing on a device, with IPADIC in the files of the app. The expected values are those of the
 * tests of lindera-java.
 */
@RunWith(AndroidJUnit4.class)
public class TokenizerTest {
  private static final String TEXT = "関西国際空港限定トートバッグ";

  private static List<String> surfaces(List<Token> tokens) {
    List<String> surfaces = new ArrayList<>();
    for (Token token : tokens) {
      surfaces.add(token.surface());
    }
    return surfaces;
  }

  private static void assertTokensOfText(List<Token> tokens) {
    assertEquals(List.of("関西国際空港", "限定", "トートバッグ"), surfaces(tokens));
    Token first = tokens.get(0);
    assertEquals(
        List.of("名詞", "固有名詞", "組織", "*", "*", "*", "関西国際空港", "カンサイコクサイクウコウ", "カンサイコクサイクーコー"),
        first.details());
    Token last = tokens.get(2);
    assertEquals(
        List.of(24, 42, 8, 14),
        List.of(last.byteStart(), last.byteEnd(), last.start(), last.end()));
    assertTrue(last.isUnknown());
  }

  @Test
  public void aDictionaryByItsPath() throws IOException {
    Dictionary dictionary = Dictionary.load(TestFiles.dictionary().toString());
    assertEquals("ipadic", dictionary.name());
    Tokenizer tokenizer = Tokenizer.create(dictionary);
    dictionary.close();
    // The tokenizer keeps what it needs of the dictionary.
    assertTokensOfText(tokenizer.tokenize(TEXT));
    tokenizer.close();
    assertThrows(IllegalStateException.class, () -> tokenizer.tokenize(TEXT));
  }

  @Test
  public void aDictionaryInTheLibrary() {
    try (Dictionary dictionary = Dictionary.load("embedded://ipadic");
        Tokenizer tokenizer = Tokenizer.create(dictionary)) {
      assertTokensOfText(tokenizer.tokenize(TEXT));
    }
  }

  /** The surface of a text that a filter changes, with a builder that is closed. */
  private static String surfaceOfA(TokenizerBuilder builder) {
    try (builder;
        Tokenizer tokenizer = builder.setDictionary("embedded://ipadic").build()) {
      return tokenizer.tokenize("a").get(0).surface();
    }
  }

  /**
   * Whether the device translates the library, as an emulator of x86_64 does with one of arm64. The
   * library has an environment of its own then, which {@link Os#setenv} does not change.
   */
  private static boolean isTranslated() {
    String directory =
        InstrumentationRegistry.getInstrumentation()
            .getTargetContext()
            .getApplicationInfo()
            .nativeLibraryDir;
    String machine = System.getProperty("os.arch", "");
    return directory.contains("/arm") && !machine.startsWith("arm") && !machine.equals("aarch64");
  }

  @Test
  public void aConfigurationDoesNotReadTheEnvironment() throws ErrnoException {
    String variable = "LINDERA_CONFIG_FILE";
    assertEquals("a", surfaceOfA(new TokenizerBuilder()));
    Os.setenv(variable, "/no/such/lindera.yml", true);
    try {
      if (!isTranslated()) {
        assertThrows(LinderaException.class, TokenizerBuilder::new);
      }
      assertEquals("a", surfaceOfA(TokenizerBuilder.fromConfig(Map.of())));
      assertEquals(
          "A",
          surfaceOfA(
              TokenizerBuilder.fromConfig(
                  Map.of("token_filters", List.of(Map.of("kind", "uppercase"))))));
    } finally {
      Os.unsetenv(variable);
    }
  }

  @Test
  public void aDictionaryThatIsNotThere() {
    LinderaException error =
        assertThrows(LinderaException.class, () -> Dictionary.load("/no/such/dictionary"));
    assertTrue(error.getMessage(), error.getMessage().contains("/no/such/dictionary"));
  }

  @Test
  public void theOffsetsIndexTheJavaString() throws IOException {
    // An emoji is 4 bytes of UTF-8 and 2 code units of UTF-16.
    String text = "😀関西国際空港と𠮷野家";
    try (TokenizerBuilder builder = TestFiles.builder();
        Tokenizer tokenizer = builder.build()) {
      List<Token> tokens = tokenizer.tokenize(text);
      assertEquals(4, tokens.get(0).byteEnd());
      for (Token token : tokens) {
        assertEquals(token.surface(), text.substring(token.start(), token.end()));
      }
      assertEquals(text.length(), tokens.get(tokens.size() - 1).end());
    }
  }

  @Test
  public void aUserDictionary() throws IOException {
    Path words = TestFiles.file(TestFiles.directory(), "ipadic_simple_userdic.csv");
    try (TokenizerBuilder builder = TestFiles.builder().setUserDictionary(words.toString());
        Tokenizer tokenizer = builder.build()) {
      Token token = tokenizer.tokenize("東京スカイツリーの最寄り駅").get(0);
      assertEquals("東京スカイツリー", token.surface());
      assertEquals("カスタム名詞", token.details().get(0));
    }
  }

  @Test
  public void theFilters() throws IOException {
    try (TokenizerBuilder builder =
            TestFiles.builder()
                .appendCharacterFilter("unicode_normalize", "{\"kind\": \"nfkc\"}")
                .appendTokenFilter("japanese_base_form")
                .appendTokenFilter(
                    "japanese_stop_tags", "{\"tags\": [\"助詞,格助詞,一般\", \"助動詞\", \"記号,句点\"]}")
                .appendTokenFilter("lowercase");
        Tokenizer tokenizer = builder.build()) {
      assertEquals(List.of("lindera", "読む"), surfaces(tokenizer.tokenize("Ｌｉｎｄｅｒａを読んだ。")));
    }
  }

  @Test
  public void theFiltersOnTheirOwn() throws IOException {
    Map<String, Object> nfkc = Map.of("kind", "nfkc");
    Map<String, Object> tags = Map.of("tags", new String[] {"助詞,格助詞,一般", "助動詞", "記号,句点"});
    String text = "㍿Ｌｉｎｄｅｒａを読んだ。";
    try (Dictionary dictionary = Dictionary.load(TestFiles.dictionary().toString());
        Tokenizer plain = Tokenizer.create(dictionary);
        CharacterFilter normalize = CharacterFilter.create("unicode_normalize", nfkc);
        TokenFilter stopTags = TokenFilter.create("japanese_stop_tags", tags);
        TokenizerBuilder builder =
            new TokenizerBuilder()
                .setDictionary(dictionary)
                .appendCharacterFilter(normalize)
                .appendTokenFilter(stopTags);
        Tokenizer tokenizer = builder.build()) {
      FilteredText filtered = normalize.apply(text);
      assertEquals("株式会社Linderaを読んだ。", filtered.text());
      List<Token> tokens = stopTags.apply(plain.tokenize(filtered.text()), dictionary);
      assertEquals(List.of("株式会社", "Lindera", "読ん"), surfaces(tokens));
      // With the offsets corrected, they are the tokens of a tokenizer with the two filters.
      List<Token> expected = tokenizer.tokenize(text);
      assertEquals(surfaces(expected), surfaces(tokens));
      for (int i = 0; i < tokens.size(); i++) {
        Token token = tokens.get(i);
        assertEquals(expected.get(i).start(), filtered.correctStartOffset(token.start()));
        assertEquals(expected.get(i).end(), filtered.correctEndOffset(token.end()));
        assertEquals(expected.get(i).details(), token.details());
      }

      Token made = Token.builder("を", 0, 1, 0).details(List.of("助詞", "格助詞", "一般", "*")).build();
      assertEquals(List.of(), stopTags.apply(List.of(made), dictionary));
    }
  }

  @Test
  public void theDependencyOfTheTokens() throws IOException {
    Path model = TestFiles.file(TestFiles.directory(), "test_model_ipadic.bin");
    try (TokenizerBuilder builder =
            TestFiles.builder()
                .appendTokenFilter("japanese_dependency", "{\"model\": \"" + model + "\"}");
        Tokenizer tokenizer = builder.build()) {
      List<Token> tokens = tokenizer.tokenize("彼は本を読んだ。");
      assertEquals(List.of("彼", "は", "本", "を", "読ん", "だ", "。"), surfaces(tokens));
      assertEquals(
          new Dependency(0, 0, OptionalInt.of(1), BunsetsuRole.HEAD, 1.0),
          tokens.get(0).dependency().get());
      assertEquals(
          new Dependency(0, 2, OptionalInt.empty(), BunsetsuRole.OTHER, 0.0),
          tokens.get(6).dependency().get());
    }
  }

  @Test
  public void severalTextsAtOnceAndSeveralThreads() throws Exception {
    List<String> texts = new ArrayList<>();
    for (int i = 0; i < 200; i++) {
      texts.add(i % 2 == 0 ? TEXT : "東京都に住んでいます。");
    }
    ExecutorService threads = Executors.newFixedThreadPool(4);
    try (TokenizerBuilder builder = TestFiles.builder();
        Tokenizer tokenizer = builder.build()) {
      List<Future<List<List<Token>>>> batches = new ArrayList<>();
      for (int i = 0; i < 4; i++) {
        batches.add(threads.submit(() -> tokenizer.tokenizeBatch(texts)));
      }
      for (Future<List<List<Token>>> batch : batches) {
        assertEquals(texts.size(), batch.get().size());
        assertTokensOfText(batch.get().get(198));
        assertEquals(
            List.of("東京", "都", "に", "住ん", "で", "い", "ます", "。"), surfaces(batch.get().get(199)));
      }
    } finally {
      threads.shutdownNow();
    }
  }
}

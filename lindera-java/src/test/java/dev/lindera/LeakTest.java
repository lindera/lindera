package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.stream.Collectors;
import java.util.stream.IntStream;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.condition.EnabledOnOs;
import org.junit.jupiter.api.condition.OS;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.api.parallel.Isolated;

/**
 * The memory of the native library is not seen by the garbage collector: an object the Java library
 * forgets to free stays for good. These tests call what makes such objects many times, and fail
 * when the resident memory of the process has grown by what the objects would take if none were
 * freed. They read it from /proc, so they run on Linux (as the tests of .NET and Go).
 *
 * <p>The heap of Java is bounded and collected before each reading, and the growth of the memory
 * the heap commits is taken away: it is not memory of the library. Isolated, so that the other
 * tests do not grow the memory meanwhile.
 */
@Isolated
@EnabledOnOs(OS.LINUX)
class LeakTest {
  private static final long MEBIBYTE = 1 << 20;

  private static long residentMemory() throws IOException {
    String[] fields = Files.readString(Path.of("/proc/self/statm")).trim().split("\\s+");
    return Long.parseLong(fields[1]) * 4096;
  }

  private static long heapMemory() {
    return Runtime.getRuntime().totalMemory();
  }

  private static void collect() throws InterruptedException {
    for (int i = 0; i < 3; i++) {
      System.gc();
      Thread.sleep(50);
    }
  }

  /**
   * How much the resident memory grows over the calls, less the growth of the heap. A tenth as many
   * calls run first, which make what is made once.
   */
  private static long growth(int calls, Runnable call) throws Exception {
    for (int i = 0; i < calls / 10; i++) {
      call.run();
    }
    collect();
    long before = residentMemory();
    long heapBefore = heapMemory();
    for (int i = 0; i < calls; i++) {
      call.run();
    }
    collect();
    long heapGrowth = Math.max(0, heapMemory() - heapBefore);
    return residentMemory() - before - heapGrowth;
  }

  @Test
  void theResultOfEachTokenizationIsFreed() throws Exception {
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      String text = "東京都に住んでいます。すもももももももものうち。".repeat(6);
      long grown = growth(20_000, () -> tokenizer.tokenize(text).get(0).details());
      assertTrue(
          grown < 32 * MEBIBYTE,
          "the memory grew by " + grown / MEBIBYTE + " MiB over 20000 tokenizations");
    }
  }

  @Test
  void theResultsOfTheOtherFormsAreFreed() throws Exception {
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      String text = "すもももももももものうち。".repeat(6);
      List<String> texts = List.of(text, text, text, text);
      BatchOptions one = BatchOptions.builder().maxThreads(1).build();
      long grown =
          growth(
              3000,
              () -> {
                tokenizer.tokenizeSurfaces(text);
                tokenizer.tokenizeNBest(text, 3);
                tokenizer.tokenizeBatch(texts, one);
                tokenizer.tokenizeSurfacesBatch(texts, one);
                tokenizer.tokenizeNBestBatch(texts, 2, NBestOptions.defaults(), one);
              });
      assertTrue(
          grown < 32 * MEBIBYTE,
          "the memory grew by " + grown / MEBIBYTE + " MiB over 3000 rounds of the other forms");
    }
  }

  /**
   * The filters take a table of 1,000 words each, some 100 KiB, and the texts and the tokens they
   * are applied to are long: what is not freed shows within 1000 rounds.
   */
  @Test
  void theFiltersAndWhatTheyGiveAreFreed() throws Exception {
    Map<String, String> words =
        IntStream.range(0, 1000).boxed().collect(Collectors.toMap(i -> "単語" + i, i -> "ことば" + i));
    Map<String, Object> args = Map.of("mapping", words);
    String text = "東京都に住んでいます。すもももももももものうち。".repeat(60);
    try (Dictionary dictionary = Dictionary.load("embedded://ipadic");
        Tokenizer tokenizer = Tokenizer.create(dictionary)) {
      List<Token> tokens = tokenizer.tokenize(text);
      long grown =
          growth(
              1000,
              () -> {
                try (CharacterFilter characterFilter = CharacterFilter.create("mapping", args);
                    TokenFilter tokenFilter = TokenFilter.create("mapping", args);
                    TokenizerBuilder builder =
                        new TokenizerBuilder()
                            .setDictionary(dictionary)
                            .appendCharacterFilter(characterFilter)
                            .appendTokenFilter(tokenFilter);
                    Tokenizer filtered = builder.build()) {
                  filtered.tokenize("単語1");
                  characterFilter.apply(text);
                  tokenFilter.apply(tokens, dictionary);
                  assertThrows(
                      LinderaException.class,
                      () -> tokenFilter.apply(List.of(wrongToken()), dictionary));
                }
              });
      assertTrue(
          grown < 64 * MEBIBYTE,
          "the memory grew by " + grown / MEBIBYTE + " MiB over 1000 pairs of filters");
    }
  }

  /** A dictionary from bytes has all its files in memory: the small one takes about half a MiB. */
  @Test
  void theDictionariesFromBytesAreFreed(@TempDir Path directory) throws Exception {
    Map<String, byte[]> files =
        TestSupport.files(TestSupport.buildSmallDictionary(directory.resolve("dictionary")));
    long grown = growth(600, () -> Dictionary.loadFromBytes(files).close());
    assertTrue(
        grown < 128 * MEBIBYTE,
        "the memory grew by " + grown / MEBIBYTE + " MiB over 600 dictionaries");
  }

  /**
   * Each user dictionary takes about 70 KiB: those of one method alone grow the memory by some 20
   * MiB when they are not freed.
   */
  @Test
  void theUserDictionariesFromBytesAreFreed(@TempDir Path directory) throws Exception {
    Path file = TestSupport.repositoryFile("resources", "user_dict", "ipadic_simple_userdic.csv");
    try (Dictionary dictionary = Dictionary.load("embedded://ipadic");
        Metadata metadata = dictionary.metadata()) {
      Path built = directory.resolve("userdic.bin");
      DictionaryBuilder.buildUserDictionaryFor(file, built, dictionary);
      byte[] csv = Files.readAllBytes(file);
      byte[] bin = Files.readAllBytes(built);
      long grown =
          growth(
              300,
              () -> {
                UserDictionary.loadFromBytesFor(csv, dictionary).close();
                UserDictionary.loadFromBytes(csv, metadata).close();
                UserDictionary.loadBinFromBytes(bin).close();
              });
      assertTrue(
          grown < 10 * MEBIBYTE,
          "the memory grew by " + grown / MEBIBYTE + " MiB over 300 rounds of user dictionaries");
    }
  }

  /** A token that the library refuses. */
  private static Token wrongToken() {
    return Token.builder("a", 1, 0, 0).build();
  }

  @Test
  void theFailuresAreFreed() throws Exception {
    long grown =
        growth(
            100_000,
            () -> {
              try {
                Dictionary.load("/no/such/dictionary").close();
              } catch (LinderaException expected) {
                // The failure is what is measured.
              }
            });
    assertTrue(
        grown < 32 * MEBIBYTE,
        "the memory grew by " + grown / MEBIBYTE + " MiB over 100000 failures");
  }

  /**
   * A tokenizer that is not freed takes tens of KiB, which 2000 of them make visible. A builder
   * holds its settings alone, a few KiB, which is below what the test sees: its free goes through
   * the same {@link NativeHandle} as that of the tokenizer.
   */
  @Test
  void closedBuildersAndTokenizersAreFreed() throws Exception {
    long grown =
        growth(
            2000,
            () -> {
              try (TokenizerBuilder builder =
                      TestSupport.ipadicBuilder()
                          .appendTokenFilter("japanese_stop_tags", "{\"tags\": [\"助詞\"]}");
                  Tokenizer tokenizer = builder.build()) {
                tokenizer.tokenize("東京");
              }
            });
    assertTrue(
        grown < 64 * MEBIBYTE,
        "the memory grew by " + grown / MEBIBYTE + " MiB over 2000 builders and tokenizers");
  }

  @Test
  void buildersAndTokenizersThatAreNotClosedAreFreedByTheCleaner() throws Exception {
    // The garbage collector does not see the memory of the library: collecting every 50 calls
    // keeps the peak to 50 objects, and the memory stays flat if the cleaner frees them.
    int[] calls = {0};
    long grown =
        growth(
            2000,
            () -> {
              TokenizerBuilder builder =
                  TestSupport.ipadicBuilder()
                      .appendTokenFilter("japanese_stop_tags", "{\"tags\": [\"助詞\"]}");
              builder.build().tokenize("東京");
              if (++calls[0] % 50 == 0) {
                try {
                  collect();
                } catch (InterruptedException e) {
                  Thread.currentThread().interrupt();
                }
              }
            });
    assertTrue(
        grown < 64 * MEBIBYTE,
        "the memory grew by "
            + grown / MEBIBYTE
            + " MiB over 2000 builders and tokenizers left to the cleaner");
  }
}

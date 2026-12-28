package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvSource;

/**
 * A builder from a configuration (#1721). That one with filters gives the tokens of the shared
 * cases is in {@link FiltersTest}.
 */
class FromConfigTest {
  private static final String SEGMENTER =
      "`segmenter` of the tokenizer configuration must be a mapping, got ";

  /** The lines that {@link ConfigProbe} prints with these variables of the environment. */
  private static List<String> probe(Map<String, String> variables)
      throws IOException, InterruptedException {
    ProcessBuilder builder =
        new ProcessBuilder(
            Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED",
            "-D"
                + NativeLibrary.FILE_PROPERTY
                + "="
                + System.getProperty(NativeLibrary.FILE_PROPERTY, ""),
            "-cp",
            System.getProperty("java.class.path"),
            ConfigProbe.class.getName());
    // The library warns on the standard error when the former name of the variable is set.
    builder.redirectError(ProcessBuilder.Redirect.DISCARD);
    builder.environment().keySet().removeIf(name -> name.startsWith("LINDERA_CONFIG_"));
    builder.environment().putAll(variables);
    Process process = builder.start();
    String printed = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
    assertTrue(process.waitFor(60, TimeUnit.SECONDS), "the JVM did not end");
    return printed.lines().toList();
  }

  @Test
  void itDoesNotReadTheFileTheEnvironmentNames() throws Exception {
    String withAFilter =
        TestSupport.repositoryFile("lindera-analysis", "tests", "fixtures", "uppercase-config.yaml")
            .toString();
    assertEquals(List.of("new [a]", "map [a]", "json [a]"), probe(Map.of()));
    for (String name : List.of("LINDERA_CONFIG_FILE", "LINDERA_CONFIG_PATH")) {
      assertEquals(
          List.of("new [A]", "map [a]", "json [a]"), probe(Map.of(name, withAFilter)), name);
    }
    assertEquals(
        List.of("new IO", "map [a]", "json [a]"),
        probe(Map.of("LINDERA_CONFIG_FILE", "/no/such/lindera.yml")));
  }

  @Test
  void aFilterIsAppendedAfterThoseOfTheConfiguration() {
    List<TokenizerBuilder> builders =
        List.of(
            TokenizerBuilder.fromConfig(
                Map.of("token_filters", List.of(Map.of("kind", "uppercase")))),
            TokenizerBuilder.fromConfig("{\"token_filters\": [{\"kind\": \"uppercase\"}]}"));
    for (TokenizerBuilder builder : builders) {
      builder
          .setDictionary("embedded://ipadic")
          .appendTokenFilter("mapping", Map.of("mapping", Map.of("A", "X")));
      try (builder;
          Tokenizer tokenizer = builder.build()) {
        assertEquals("X", tokenizer.tokenize("a").get(0).surface());
      }
    }
  }

  @ParameterizedTest
  @CsvSource(
      delimiter = '|',
      quoteCharacter = '~',
      value = {
        "[] | config must be a JSON object",
        "null | config must be a JSON object",
        "\"lindera.yml\" | config must be a JSON object",
        "{\"segmenter\": []} | " + SEGMENTER + "a list",
        "{\"segmenter\": \"normal\"} | " + SEGMENTER + "a string",
      })
  void whatIsNoObjectIsRefused(String config, String message) {
    LinderaException e =
        assertThrows(LinderaException.class, () -> TokenizerBuilder.fromConfig(config));
    assertEquals(message, e.getMessage());
    assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind());
  }

  @Test
  void theArgumentsJavaChecks() {
    assertThrows(
        NullPointerException.class, () -> TokenizerBuilder.fromConfig(LibraryTest.nullString()));
    assertThrows(
        IllegalArgumentException.class, () -> TokenizerBuilder.fromConfig("{\"a\": \"\ud800\"}"));
    assertThrows(
        IllegalArgumentException.class,
        () -> TokenizerBuilder.fromConfig(Map.of("segmenter", new Object())));
    LinderaException e =
        assertThrows(
            LinderaException.class, () -> TokenizerBuilder.fromConfig(Map.of("segmenter", 1)));
    assertEquals(SEGMENTER + "a number", e.getMessage());
    // A setting that is null is not set.
    Map<String, Object> config = new HashMap<>();
    config.put("segmenter", null);
    TokenizerBuilder.fromConfig(config).close();
  }

  @Test
  void anInvalidSettingIsReportedByBuild() {
    try (TokenizerBuilder builder =
        TokenizerBuilder.fromConfig(Map.of("token_filters", List.of(Map.of("kind", "no_such"))))) {
      builder.setDictionary("embedded://ipadic");
      assertThrows(LinderaException.class, builder::build);
    }
  }
}

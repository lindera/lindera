package dev.lindera;

import java.util.List;
import java.util.Map;
import java.util.function.Supplier;

/**
 * A program the tests run in a JVM of its own, whose environment names a configuration file: it
 * prints the surfaces of a text with a builder that reads the environment and with two that do not,
 * or the error of each.
 */
public final class ConfigProbe {
  private ConfigProbe() {}

  /**
   * Tokenizes with each builder and prints what it gives.
   *
   * @param args none
   */
  public static void main(String[] args) {
    print("new", TokenizerBuilder::new);
    print("map", () -> TokenizerBuilder.fromConfig(Map.of()));
    print("json", () -> TokenizerBuilder.fromConfig("{}"));
  }

  private static void print(String name, Supplier<TokenizerBuilder> make) {
    try (TokenizerBuilder builder = make.get();
        Tokenizer tokenizer = builder.setDictionary("embedded://ipadic").build()) {
      List<String> surfaces = tokenizer.tokenize("a").stream().map(Token::surface).toList();
      System.out.println(name + " " + surfaces);
    } catch (LinderaException e) {
      System.out.println(name + " " + e.kind());
    }
  }
}

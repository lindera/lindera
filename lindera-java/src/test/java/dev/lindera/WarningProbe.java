package dev.lindera;

import java.util.Map;

/** A program the tests run in a JVM of its own: it makes the same mistakes twice. */
public final class WarningProbe {
  private WarningProbe() {}

  /**
   * Gives a key and an argument that the library does not know.
   *
   * @param args none
   */
  public static void main(String[] args) {
    for (int i = 0; i < 2; i++) {
      TokenizerBuilder.fromConfig("{\"token_filter\": []}").close();
      TokenFilter.create("length", Map.of("minimum", 2)).close();
    }
  }
}

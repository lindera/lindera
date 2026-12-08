package dev.lindera;

/** The table of the weights of the pairs of features of a parser. */
public enum ParserPairs {
  /** A table of a fixed size the pairs share ({@code bits}): the default. */
  HASHED("hashed"),
  /** A weight for every pair ({@code minSupport}, {@code pairThreshold}). */
  EXACT("exact");

  private final String libraryName;

  ParserPairs(String libraryName) {
    this.libraryName = libraryName;
  }

  /** The name the library gives it, as {@code lindera dependency train-parser --pairs}. */
  String libraryName() {
    return libraryName;
  }
}

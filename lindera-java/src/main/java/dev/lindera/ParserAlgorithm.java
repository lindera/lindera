package dev.lindera;

/** The algorithm of the training of a parser. */
public enum ParserAlgorithm {
  /** Dual coordinate descent on a support vector machine, as CaboCha trains: the default. */
  DUAL_COORDINATE_DESCENT("dcd"),
  /** Passive-aggressive training, as J.DepP trains. */
  PASSIVE_AGGRESSIVE("pa");

  private final String libraryName;

  ParserAlgorithm(String libraryName) {
    this.libraryName = libraryName;
  }

  /** The name the library gives it, as {@code lindera dependency train-parser --algorithm}. */
  String libraryName() {
    return libraryName;
  }
}

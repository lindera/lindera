package dev.lindera;

/** The regularization of a training, which keeps the weights of the model small. */
public enum Regularization {
  /** L1, which makes many weights zero (a smaller model). */
  L1("l1"),
  /** L2, the default of the training. */
  L2("l2"),
  /** The elastic net: L1 and L2 together, in the ratio of {@code elasticNetL1Ratio}. */
  ELASTIC_NET("elasticnet");

  private final String libraryName;

  Regularization(String libraryName) {
    this.libraryName = libraryName;
  }

  /** The name the library gives it, as {@code lindera dictionary train --regularization}. */
  String libraryName() {
    return libraryName;
  }
}

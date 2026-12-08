package dev.lindera;

/** How the weights of a parser are written in its model file. */
public enum ParserQuantization {
  /** Each weight in 1 byte, as a whole number times a scale: the default. */
  I8("i8"),
  /** Each weight in 2 bytes, as a whole number times a scale. */
  I16("i16"),
  /** Each weight as it is, in 4 bytes. */
  F32("f32");

  private final String libraryName;

  ParserQuantization(String libraryName) {
    this.libraryName = libraryName;
  }

  /** The name the library gives it, as {@code lindera dependency train-parser --quantization}. */
  String libraryName() {
    return libraryName;
  }
}

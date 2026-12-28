package dev.lindera;

import java.nio.file.Path;

/** What the tests share: the files of the repository, and a builder with IPADIC. */
final class TestSupport {
  private TestSupport() {}

  /** A file of the repository, from lindera-java, where Maven runs the tests. */
  static Path repositoryFile(String first, String... more) {
    return Path.of("..").resolve(Path.of(first, more)).toAbsolutePath().normalize();
  }

  /** A program of the tests in a JVM of its own, which finds the library as this one does. */
  static ProcessBuilder program(Class<?> main) {
    return new ProcessBuilder(
        Path.of(System.getProperty("java.home"), "bin", "java").toString(),
        "--enable-native-access=ALL-UNNAMED",
        "-D"
            + NativeLibrary.FILE_PROPERTY
            + "="
            + System.getProperty(NativeLibrary.FILE_PROPERTY, ""),
        "-cp",
        System.getProperty("java.class.path"),
        main.getName());
  }

  /** The model of the tests of the token filter japanese_dependency. */
  static Path dependencyModel() {
    return repositoryFile("resources", "dependency", "test_model_ipadic.bin");
  }

  /** A string as a JSON string, with its quotes. */
  static String json(String text) {
    return "\"" + text.replace("\\", "\\\\").replace("\"", "\\\"") + "\"";
  }

  /** A builder with the embedded IPADIC; the library of the tests has it. */
  static TokenizerBuilder ipadicBuilder() {
    return new TokenizerBuilder().setDictionary("embedded://ipadic");
  }

  /** A tokenizer with the embedded IPADIC. */
  static Tokenizer ipadicTokenizer() {
    try (TokenizerBuilder builder = ipadicBuilder()) {
      return builder.build();
    }
  }
}

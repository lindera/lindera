package dev.lindera;

import java.nio.file.Path;

/** What the tests share: the files of the repository, and a builder with IPADIC. */
final class TestSupport {
  private TestSupport() {}

  /** A file of the repository, from lindera-java, where Maven runs the tests. */
  static Path repositoryFile(String first, String... more) {
    return Path.of("..").resolve(Path.of(first, more)).toAbsolutePath().normalize();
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

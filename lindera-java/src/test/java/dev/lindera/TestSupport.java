package dev.lindera;

import java.io.File;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.stream.Stream;

/** What the tests share: the files of the repository, and a builder with IPADIC. */
final class TestSupport {
  private TestSupport() {}

  /** A file of the repository, from lindera-java, where Maven runs the tests. */
  static Path repositoryFile(String first, String... more) {
    return Path.of("..").resolve(Path.of(first, more)).toAbsolutePath().normalize();
  }

  /** A program of the tests in a JVM of its own, which finds the library as this one does. */
  static ProcessBuilder program(Class<?> main) {
    return program(main.getName());
  }

  /** The same, of a class by its name, with more of the class path before that of the tests. */
  static ProcessBuilder program(String main, String... classPath) {
    List<String> all = new ArrayList<>(List.of(classPath));
    all.add(System.getProperty("java.class.path"));
    return new ProcessBuilder(
        Path.of(System.getProperty("java.home"), "bin", "java").toString(),
        "--enable-native-access=ALL-UNNAMED",
        "-D"
            + NativeLibrary.FILE_PROPERTY
            + "="
            + System.getProperty(NativeLibrary.FILE_PROPERTY, ""),
        "-cp",
        String.join(File.pathSeparator, all),
        main);
  }

  /** Builds the dictionary of resources/connection_id_mapping, which has one entry (東京). */
  static Path buildSmallDictionary(Path output) {
    try (Metadata metadata = Metadata.load(SchemaMetadataTest.fixture("metadata.json"))) {
      DictionaryBuilder.build(SchemaMetadataTest.fixture("source"), output, metadata);
    }
    return output;
  }

  /** The content of each file of a directory by its name, in arrays of the caller's own. */
  static Map<String, byte[]> files(Path directory) throws IOException {
    Map<String, byte[]> files = new HashMap<>();
    try (Stream<Path> paths = Files.list(directory)) {
      for (Path path : paths.toList()) {
        files.put(path.getFileName().toString(), Files.readAllBytes(path));
      }
    }
    return files;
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

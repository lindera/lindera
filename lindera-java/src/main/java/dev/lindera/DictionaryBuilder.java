package dev.lindera;

import java.nio.file.Path;
import java.util.Objects;

/** Builds dictionaries and user dictionaries from their source files. */
public final class DictionaryBuilder {
  private DictionaryBuilder() {}

  /**
   * Builds a dictionary from its source files (the CSV of the words, {@code matrix.def}, {@code
   * char.def}, {@code unk.def}), as {@code lindera dictionary build} does.
   *
   * @param inputDir the directory of the source files
   * @param outputDir the directory the dictionary is written to
   * @param metadata the metadata of the dictionary
   * @param options a file of the frequencies of the context ids
   * @throws LinderaException the dictionary cannot be built
   * @throws IllegalStateException the metadata is closed
   */
  public static void build(Path inputDir, Path outputDir, Metadata metadata, BuildOptions options) {
    byte[] input = Utf8.encode(Objects.requireNonNull(inputDir, "inputDir").toString(), "inputDir");
    byte[] output =
        Utf8.encode(Objects.requireNonNull(outputDir, "outputDir").toString(), "outputDir");
    Objects.requireNonNull(metadata, "metadata");
    byte[] freq =
        Utf8.encode(
            Objects.requireNonNull(options, "options").contextIdFreqFileArgument(), "options");
    metadata.read(address -> {
      Native.dictionaryBuild(input, output, address, freq);
      return null;
    });
  }

  /**
   * Builds a dictionary from its source files, with the default settings.
   *
   * @param inputDir the directory of the source files
   * @param outputDir the directory the dictionary is written to
   * @param metadata the metadata of the dictionary
   */
  public static void build(Path inputDir, Path outputDir, Metadata metadata) {
    build(inputDir, outputDir, metadata, BuildOptions.defaults());
  }

  /**
   * Builds a user dictionary from a CSV file, with a metadata.
   *
   * @param inputFile the CSV file of the words
   * @param outputFile the file the user dictionary is written to
   * @param metadata the metadata, which tells how to read the CSV
   * @throws LinderaException the user dictionary cannot be built
   * @throws IllegalStateException the metadata is closed
   */
  public static void buildUserDictionary(Path inputFile, Path outputFile, Metadata metadata) {
    byte[] input =
        Utf8.encode(Objects.requireNonNull(inputFile, "inputFile").toString(), "inputFile");
    byte[] output =
        Utf8.encode(Objects.requireNonNull(outputFile, "outputFile").toString(), "outputFile");
    Objects.requireNonNull(metadata, "metadata");
    metadata.read(address -> {
      Native.userDictionaryBuild(input, output, address);
      return null;
    });
  }

  /**
   * Builds a user dictionary from a CSV file for a dictionary, whose metadata tells how to read the
   * CSV and whose connection matrix the context ids of the words must fit.
   *
   * @param inputFile the CSV file of the words
   * @param outputFile the file the user dictionary is written to
   * @param dictionary the dictionary
   * @throws LinderaException the user dictionary cannot be built
   * @throws IllegalStateException the dictionary is closed
   */
  public static void buildUserDictionaryFor(
      Path inputFile, Path outputFile, Dictionary dictionary) {
    byte[] input =
        Utf8.encode(Objects.requireNonNull(inputFile, "inputFile").toString(), "inputFile");
    byte[] output =
        Utf8.encode(Objects.requireNonNull(outputFile, "outputFile").toString(), "outputFile");
    Objects.requireNonNull(dictionary, "dictionary");
    dictionary.handle().accept(address -> Native.userDictionaryBuildFor(input, output, address));
  }
}

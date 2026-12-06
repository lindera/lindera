package dev.lindera;

import java.nio.file.Path;
import java.util.Objects;

/**
 * Trains a dictionary from an annotated corpus, and exports the model as the source files of a
 * dictionary, as {@code lindera dictionary train} and {@code lindera dictionary export} do. The
 * native library needs the feature {@code train}, which the library of the jar has.
 */
public final class Trainer {
  private static final int LAMBDA = 0;
  private static final int ELASTIC_NET_L1_RATIO = 1;
  private static final int ETA = 2;

  private Trainer() {}

  /**
   * Trains a model, and writes it to the output of the files.
   *
   * @param files the files of the training
   * @param options the settings
   * @throws LinderaException a file cannot be read, a setting is not valid ({@code
   *     INVALID_ARGUMENT}), or the library was built without the feature {@code train}
   */
  public static void train(TrainFiles files, TrainOptions options) {
    Objects.requireNonNull(files, "files");
    Objects.requireNonNull(options, "options");
    Path[] paths = files.inOrder();
    byte[][] encoded = new byte[paths.length][];
    for (int i = 0; i < paths.length; i++) {
      encoded[i] = Utf8.encode(paths[i].toString(), "file");
    }
    byte[] regularization =
        options
            .regularization()
            .map(r -> Utf8.encode(r.libraryName(), "regularization"))
            .orElse(null);
    long config = Native.trainerConfigNew();
    try {
      for (int i = 0; i < encoded.length; i++) {
        Native.trainerConfigSetFile(config, i, encoded[i]);
      }
      if (options.lambda().isPresent()) {
        Native.trainerConfigSetNumber(config, LAMBDA, options.lambda().getAsDouble());
      }
      if (options.maxIterations().isPresent()) {
        Native.trainerConfigSetMaxIterations(config, options.maxIterations().getAsLong());
      }
      Native.trainerConfigSetMaxThreads(config, options.maxThreads());
      if (regularization != null) {
        Native.trainerConfigSetRegularization(config, regularization);
      }
      if (options.elasticNetL1Ratio().isPresent()) {
        Native.trainerConfigSetNumber(
            config, ELASTIC_NET_L1_RATIO, options.elasticNetL1Ratio().getAsDouble());
      }
      if (options.eta().isPresent()) {
        Native.trainerConfigSetNumber(config, ETA, options.eta().getAsDouble());
      }
      Native.trainerTrain(config);
    } finally {
      Native.trainerConfigFree(config);
    }
  }

  /**
   * Trains a model with the default settings.
   *
   * @param files the files of the training
   */
  public static void train(TrainFiles files) {
    train(files, TrainOptions.defaults());
  }

  /**
   * Exports a model as the source files of a dictionary, which {@link DictionaryBuilder#build}
   * builds.
   *
   * @param model the model a training wrote
   * @param outputDir the directory the source files are written to
   * @param options a metadata file to write with them
   * @throws LinderaException the model cannot be read, or the library was built without the feature
   *     {@code train}
   */
  public static void exportModel(Path model, Path outputDir, ExportOptions options) {
    byte[] modelBytes = Utf8.encode(Objects.requireNonNull(model, "model").toString(), "model");
    byte[] output =
        Utf8.encode(Objects.requireNonNull(outputDir, "outputDir").toString(), "outputDir");
    byte[] metadata =
        Utf8.encode(
            Objects.requireNonNull(options, "options")
                .metadataFile()
                .map(Path::toString)
                .orElse(""),
            "metadataFile");
    Native.trainerExport(modelBytes, output, metadata);
  }

  /**
   * Exports a model as the source files of a dictionary, without a metadata file.
   *
   * @param model the model a training wrote
   * @param outputDir the directory the source files are written to
   */
  public static void exportModel(Path model, Path outputDir) {
    exportModel(model, outputDir, ExportOptions.defaults());
  }
}

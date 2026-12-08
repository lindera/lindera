package dev.lindera;

import java.nio.file.Path;
import java.util.Objects;

/**
 * Trains a dictionary from an annotated corpus, and exports the model as the source files of a
 * dictionary, as {@code lindera dictionary train} and {@code lindera dictionary export} do; trains
 * the chunker and the parser of a dependency model, as {@code lindera dependency train-chunker} and
 * {@code train-parser} do. The native library needs the feature {@code train}, which the library of
 * the jar has.
 */
public final class Trainer {
  private static final int LAMBDA = 0;
  private static final int ELASTIC_NET_L1_RATIO = 1;
  private static final int ETA = 2;

  // The fields of the natives of the training of a dependency model.
  private static final int TEXT_INPUT = 0;
  private static final int TEXT_OUTPUT = 1;
  private static final int CHUNKER_TEXT_TEMPLATE = 2;
  private static final int CHUNKER_TEXT_DICTIONARY = 3;
  private static final int CHUNKER_TEXT_COLUMNS = 4;
  private static final int CHUNKER_TEXT_REGULARIZATION = 5;
  private static final int CHUNKER_LAMBDA = 0;
  private static final int CHUNKER_ETA = 1;
  private static final int PARSER_TEXT_CHUNKER = 2;
  private static final int PARSER_TEXT_DICTIONARY = 3;
  private static final int PARSER_TEXT_FEATURES = 4;
  private static final int PARSER_TEXT_ALGORITHM = 5;
  private static final int PARSER_TEXT_PAIRS = 6;
  private static final int PARSER_TEXT_QUANTIZATION = 7;
  private static final int PARSER_COST = 0;
  private static final int PARSER_PAIR_THRESHOLD = 1;
  private static final int PARSER_ITERATIONS = 0;
  private static final int PARSER_MIN_SUPPORT = 1;
  private static final int PARSER_BITS = 2;
  private static final int PARSER_MIN_COUNT = 3;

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

  /**
   * Trains the chunker of a dependency model on training data in the lattice format, and writes a
   * model file with the chunker alone, as {@code lindera dependency train-chunker} does: the same
   * training data and settings give the same model file. {@link #trainParser} then adds a parser to
   * it. The library writes a line for each iteration of the optimizer and the summary of the
   * command to the standard error.
   *
   * @param input the training data, with the bunsetsu of every sentence
   * @param output the model file to write
   * @param options the settings
   * @throws LinderaException a setting is not valid or the template cannot be parsed ({@code
   *     INVALID_ARGUMENT}), a file cannot be opened, read or written ({@code IO}), or the training
   *     data cannot be trained on or the library was built without the feature {@code train}
   *     ({@code RUNTIME})
   */
  public static void trainChunker(Path input, Path output, ChunkerTrainOptions options) {
    byte[] inputBytes = Utf8.encode(Objects.requireNonNull(input, "input").toString(), "input");
    byte[] outputBytes = Utf8.encode(Objects.requireNonNull(output, "output").toString(), "output");
    Objects.requireNonNull(options, "options");
    long config = Native.chunkerConfigNew();
    try {
      Native.chunkerConfigSetText(config, TEXT_INPUT, inputBytes);
      Native.chunkerConfigSetText(config, TEXT_OUTPUT, outputBytes);
      if (options.template().isPresent()) {
        Native.chunkerConfigSetText(
            config,
            CHUNKER_TEXT_TEMPLATE,
            Utf8.encode(options.template().get().toString(), "template"));
      }
      if (options.dictionary().isPresent()) {
        Native.chunkerConfigSetText(
            config, CHUNKER_TEXT_DICTIONARY, Utf8.encode(options.dictionary().get(), "dictionary"));
      }
      if (options.columns().isPresent()) {
        Native.chunkerConfigSetText(
            config, CHUNKER_TEXT_COLUMNS, Utf8.encode(options.columns().get(), "columns"));
      }
      if (options.regularization().isPresent()) {
        Native.chunkerConfigSetText(
            config,
            CHUNKER_TEXT_REGULARIZATION,
            Utf8.encode(options.regularization().get().libraryName(), "regularization"));
      }
      if (options.lambda().isPresent()) {
        Native.chunkerConfigSetNumber(config, CHUNKER_LAMBDA, options.lambda().getAsDouble());
      }
      if (options.maxIterations().isPresent()) {
        Native.chunkerConfigSetMaxIterations(config, options.maxIterations().getAsLong());
      }
      if (options.eta().isPresent()) {
        Native.chunkerConfigSetNumber(config, CHUNKER_ETA, options.eta().getAsDouble());
      }
      Native.chunkerConfigSetThreads(config, options.maxThreads());
      Native.chunkerConfigSetSentencesOnly(config, options.sentencesOnly());
      Native.chunkerTrain(config);
    } finally {
      Native.chunkerConfigFree(config);
    }
  }

  /**
   * Trains the chunker of a dependency model with the default settings.
   *
   * @param input the training data
   * @param output the model file to write
   */
  public static void trainChunker(Path input, Path output) {
    trainChunker(input, output, ChunkerTrainOptions.defaults());
  }

  /**
   * Trains the parser of a dependency model on training data in the lattice format, and writes it
   * to a model file, as {@code lindera dependency train-parser} does: the same training data and
   * settings give the same model file. With {@link ParserTrainOptions#chunker}, the model file
   * starts from the one of a chunker, as the token filter {@code japanese_dependency} needs;
   * without it, it has the parser alone. The library writes the summary of the command to the
   * standard error.
   *
   * @param input the training data, with the head of every bunsetsu
   * @param output the model file to write
   * @param options the settings
   * @throws LinderaException a setting is not valid or the model file of the chunker is for another
   *     dictionary or has no chunker ({@code INVALID_ARGUMENT}), a file cannot be opened, read or
   *     written ({@code IO}), or the training data cannot be trained on or the library was built
   *     without the feature {@code train} ({@code RUNTIME})
   */
  public static void trainParser(Path input, Path output, ParserTrainOptions options) {
    byte[] inputBytes = Utf8.encode(Objects.requireNonNull(input, "input").toString(), "input");
    byte[] outputBytes = Utf8.encode(Objects.requireNonNull(output, "output").toString(), "output");
    Objects.requireNonNull(options, "options");
    long config = Native.parserConfigNew();
    try {
      Native.parserConfigSetText(config, TEXT_INPUT, inputBytes);
      Native.parserConfigSetText(config, TEXT_OUTPUT, outputBytes);
      if (options.chunker().isPresent()) {
        Native.parserConfigSetText(
            config,
            PARSER_TEXT_CHUNKER,
            Utf8.encode(options.chunker().get().toString(), "chunker"));
      }
      if (options.dictionary().isPresent()) {
        Native.parserConfigSetText(
            config, PARSER_TEXT_DICTIONARY, Utf8.encode(options.dictionary().get(), "dictionary"));
      }
      if (options.features().isPresent()) {
        Native.parserConfigSetText(
            config, PARSER_TEXT_FEATURES, Utf8.encode(options.features().get(), "features"));
      }
      if (options.algorithm().isPresent()) {
        Native.parserConfigSetText(
            config,
            PARSER_TEXT_ALGORITHM,
            Utf8.encode(options.algorithm().get().libraryName(), "algorithm"));
      }
      if (options.pairs().isPresent()) {
        Native.parserConfigSetText(
            config, PARSER_TEXT_PAIRS, Utf8.encode(options.pairs().get().libraryName(), "pairs"));
      }
      if (options.quantization().isPresent()) {
        Native.parserConfigSetText(
            config,
            PARSER_TEXT_QUANTIZATION,
            Utf8.encode(options.quantization().get().libraryName(), "quantization"));
      }
      if (options.cost().isPresent()) {
        Native.parserConfigSetNumber(config, PARSER_COST, options.cost().getAsDouble());
      }
      if (options.pairThreshold().isPresent()) {
        Native.parserConfigSetNumber(
            config, PARSER_PAIR_THRESHOLD, options.pairThreshold().getAsDouble());
      }
      if (options.iterations().isPresent()) {
        Native.parserConfigSetCount(config, PARSER_ITERATIONS, options.iterations().getAsInt());
      }
      if (options.minSupport().isPresent()) {
        Native.parserConfigSetCount(config, PARSER_MIN_SUPPORT, options.minSupport().getAsInt());
      }
      if (options.bits().isPresent()) {
        Native.parserConfigSetCount(config, PARSER_BITS, options.bits().getAsInt());
      }
      if (options.minCount().isPresent()) {
        Native.parserConfigSetCount(config, PARSER_MIN_COUNT, options.minCount().getAsInt());
      }
      if (options.seed().isPresent()) {
        Native.parserConfigSetSeed(config, options.seed().getAsLong());
      }
      Native.parserConfigSetAveraged(config, options.averaged());
      Native.parserTrain(config);
    } finally {
      Native.parserConfigFree(config);
    }
  }

  /**
   * Trains the parser of a dependency model with the default settings: a model file with the parser
   * alone.
   *
   * @param input the training data
   * @param output the model file to write
   */
  public static void trainParser(Path input, Path output) {
    trainParser(input, output, ParserTrainOptions.defaults());
  }
}

package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;
import java.util.Map;
import java.util.OptionalInt;
import java.util.stream.Collectors;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

/**
 * Training a dependency model: the chunker and the parser, on the training data of the tests of the
 * bindings (resources/dependency/training), as in lindera-go/dependency_trainer_test.go.
 */
class DependencyTrainerTest {
  @TempDir Path directory;

  private int files;

  /** The training data of the tests of the bindings. */
  private static Path training() {
    return TestSupport.repositoryFile("resources", "dependency", "training", "train.lattice");
  }

  /** A new path in the directory of the test. */
  private Path temp(String name) {
    return directory.resolve((files++) + "-" + name);
  }

  /** The bytes of a chunker trained on one thread with the settings. */
  private byte[] chunker(ChunkerTrainOptions.Builder options) throws IOException {
    Path output = temp("chunker.bin");
    Trainer.trainChunker(training(), output, options.maxThreads(1).build());
    return Files.readAllBytes(output);
  }

  /** The bytes of a parser trained with the settings. */
  private byte[] parser(ParserTrainOptions.Builder options) throws IOException {
    Path output = temp("model.bin");
    Trainer.trainParser(training(), output, options.build());
    return Files.readAllBytes(output);
  }

  @Test
  void aChunkerAndAParserMakeAModelTheTokenFilterReads() {
    Path chunker = temp("chunker.bin");
    Path model = temp("model.bin");
    Trainer.trainChunker(training(), chunker, ChunkerTrainOptions.builder().maxThreads(1).build());
    Trainer.trainParser(training(), model, ParserTrainOptions.builder().chunker(chunker).build());

    String json = TestSupport.json(model.toString());
    try (TokenizerBuilder builder =
            TestSupport.ipadicBuilder()
                .appendTokenFilter("japanese_dependency", "{\"model\": " + json + "}");
        Tokenizer tokenizer = builder.build()) {
      List<Token> tokens = tokenizer.tokenize("彼は本を読んだ。");
      assertFalse(tokens.isEmpty());
      for (Token token : tokens) {
        assertTrue(token.dependency().isPresent(), token.surface());
      }
    }
  }

  @Test
  void theSameSettingsGiveTheSameBytesAndAnotherSeedOthers() throws IOException {
    byte[] first = parser(ParserTrainOptions.builder().seed(1));
    assertArrayEquals(first, parser(ParserTrainOptions.builder().seed(1)));
    assertFalse(Arrays.equals(first, parser(ParserTrainOptions.builder().seed(7))));
  }

  /**
   * Each setting reaches the training: alone (or with the settings it needs), it gives a model file
   * other than the one without it.
   */
  @Test
  void eachSettingReachesTheTraining() throws IOException {
    Path template = temp("template.txt");
    Files.writeString(template, "U00:%x[-1,0]\nU01:%x[0,0]\nU02:%x[1,0]\nU10:%x[0,1]\nB\n");
    byte[] defaults = chunker(ChunkerTrainOptions.builder());
    Map<String, ChunkerTrainOptions.Builder> chunkers =
        Map.of(
            "dictionary", ChunkerTrainOptions.builder().dictionary("unidic"),
            "template", ChunkerTrainOptions.builder().template(template),
            "columns", ChunkerTrainOptions.builder().columns("pos,surface,cform"),
            "regularization", ChunkerTrainOptions.builder().regularization(Regularization.L2),
            "lambda", ChunkerTrainOptions.builder().lambda(0.05),
            "maxIterations", ChunkerTrainOptions.builder().maxIterations(3),
            "eta", ChunkerTrainOptions.builder().eta(0.05),
            "sentencesOnly", ChunkerTrainOptions.builder().sentencesOnly(true));
    for (Map.Entry<String, ChunkerTrainOptions.Builder> entry : chunkers.entrySet()) {
      assertFalse(
          Arrays.equals(defaults, chunker(entry.getValue())),
          "the chunker trained with " + entry.getKey() + " is the one of the defaults");
    }

    Path chunker = temp("chunker.bin");
    Files.write(chunker, defaults);
    record Case(String name, ParserTrainOptions.Builder without, ParserTrainOptions.Builder with) {}
    List<Case> parsers =
        List.of(
            new Case(
                "features",
                ParserTrainOptions.builder(),
                ParserTrainOptions.builder().features("source,target,distance")),
            new Case(
                "algorithm",
                ParserTrainOptions.builder(),
                ParserTrainOptions.builder().algorithm(ParserAlgorithm.PASSIVE_AGGRESSIVE)),
            new Case("bits", ParserTrainOptions.builder(), ParserTrainOptions.builder().bits(10)),
            new Case("seed", ParserTrainOptions.builder(), ParserTrainOptions.builder().seed(7)),
            new Case(
                "quantization",
                ParserTrainOptions.builder(),
                ParserTrainOptions.builder().quantization(ParserQuantization.I16)),
            new Case(
                "minCount", ParserTrainOptions.builder(), ParserTrainOptions.builder().minCount(2)),
            new Case(
                "chunker",
                ParserTrainOptions.builder(),
                ParserTrainOptions.builder().chunker(chunker)),
            new Case("cost", passiveAggressive(), passiveAggressive().cost(0.0002)),
            new Case("iterations", passiveAggressive(), passiveAggressive().iterations(1)),
            new Case("averaged", passiveAggressive(), passiveAggressive().averaged(true)),
            new Case("pairs", passiveAggressive(), passiveAggressive().pairs(ParserPairs.EXACT)),
            new Case("minSupport", exact(), exact().minSupport(2)),
            new Case("pairThreshold", exact(), exact().pairThreshold(0.01)));
    for (Case c : parsers) {
      assertFalse(
          Arrays.equals(parser(c.without()), parser(c.with())),
          "the parser trained with " + c.name() + " is the one without it");
    }
  }

  private static ParserTrainOptions.Builder passiveAggressive() {
    return ParserTrainOptions.builder().algorithm(ParserAlgorithm.PASSIVE_AGGRESSIVE);
  }

  private static ParserTrainOptions.Builder exact() {
    return passiveAggressive().pairs(ParserPairs.EXACT).quantization(ParserQuantization.F32);
  }

  /** A setting out of its range throws, with the message that names it, and writes no model. */
  @Test
  void aSettingOutOfItsRangeThrows() {
    Path output = temp("model.bin");
    Map<ChunkerTrainOptions.Builder, String> chunkers =
        Map.of(
            ChunkerTrainOptions.builder().dictionary("jumandic"),
            "there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic,"
                + " unidic-cwj, unidic-csj",
            ChunkerTrainOptions.builder().columns("surface,color"),
            "unknown column `color`: expected surface, pos, ctype, cform or base",
            ChunkerTrainOptions.builder().regularization(Regularization.ELASTIC_NET),
            "regularization must be 'l1' or 'l2', got 'elasticnet'",
            ChunkerTrainOptions.builder().lambda(-0.5),
            "lambda must be a finite number >= 0, got -0.5",
            ChunkerTrainOptions.builder().maxIterations(0),
            "max_iterations must be an integer between 1 and 18446744073709551615, got 0",
            ChunkerTrainOptions.builder().eta(-1),
            "eta must be a finite number >= 0, got -1");
    for (Map.Entry<ChunkerTrainOptions.Builder, String> entry : chunkers.entrySet()) {
      LinderaException e =
          assertThrows(
              LinderaException.class,
              () -> Trainer.trainChunker(training(), output, entry.getKey().build()));
      assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind());
      assertEquals(entry.getValue(), e.getMessage());
    }
    Map<ParserTrainOptions.Builder, String> parsers =
        Map.of(
            ParserTrainOptions.builder().dictionary("jumandic"),
            "there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic,"
                + " unidic-cwj, unidic-csj",
            ParserTrainOptions.builder().cost(0),
            "cost must be a finite number > 0, got 0",
            ParserTrainOptions.builder().iterations(0),
            "iterations must be an integer between 1 and 4294967295, got 0",
            ParserTrainOptions.builder().bits(31),
            "bits must be an integer from 1 to 30, got 31",
            ParserTrainOptions.builder().pairThreshold(-0.5),
            "pair_threshold must be a finite number >= 0, got -0.5");
    for (Map.Entry<ParserTrainOptions.Builder, String> entry : parsers.entrySet()) {
      LinderaException e =
          assertThrows(
              LinderaException.class,
              () -> Trainer.trainParser(training(), output, entry.getKey().build()));
      assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind());
      assertEquals(entry.getValue(), e.getMessage());
    }
    // What Java tells before the library is called.
    assertThrows(
        IllegalArgumentException.class, () -> ChunkerTrainOptions.builder().maxIterations(-1));
    assertThrows(
        IllegalArgumentException.class, () -> ChunkerTrainOptions.builder().maxThreads(-1));
    assertThrows(IllegalArgumentException.class, () -> ParserTrainOptions.builder().minSupport(-1));
    assertThrows(IllegalArgumentException.class, () -> ParserTrainOptions.builder().seed(-1));
    assertThrows(NullPointerException.class, () -> Trainer.trainChunker(null, output));
    assertThrows(NullPointerException.class, () -> Trainer.trainParser(training(), null));
    assertFalse(Files.exists(output));
  }

  /** A training that cannot start or end throws, with the kind of what failed. */
  @Test
  void aTrainingThatFailsSaysWhy() {
    Path missing = temp("missing.lattice");
    LinderaException e =
        assertThrows(
            LinderaException.class, () -> Trainer.trainChunker(missing, temp("chunker.bin")));
    assertEquals(LinderaException.Kind.IO, e.kind());
    assertTrue(e.getMessage().startsWith("cannot open " + missing + ": "), e.getMessage());

    Path parserOnly = temp("parser.bin");
    Trainer.trainParser(training(), parserOnly);
    e =
        assertThrows(
            LinderaException.class,
            () ->
                Trainer.trainParser(
                    training(),
                    temp("model.bin"),
                    ParserTrainOptions.builder().chunker(parserOnly).build()));
    assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind());
    assertEquals(parserOnly + ": the model has no chunker", e.getMessage());
  }

  /**
   * The example of the page on training: a chunker and a parser trained into one model file, and
   * the dependencies of a text with it.
   */
  @Test
  void fromTrainingDataToTheDependenciesOfAText() {
    Path training = training();
    Path output = directory;
    // The training of the chunker writes a model file with the chunker alone, and the training
    // of the parser adds the parser to it. The trainings write their summaries to the standard
    // error.
    Path chunker = output.resolve("chunker.bin");
    Trainer.trainChunker(training, chunker, ChunkerTrainOptions.builder().maxThreads(1).build());
    Path model = output.resolve("model.bin");
    Trainer.trainParser(training, model, ParserTrainOptions.builder().chunker(chunker).build());

    StringBuilder printed = new StringBuilder();
    try (TokenizerBuilder builder =
            new TokenizerBuilder()
                .setDictionary("embedded://ipadic")
                .appendTokenFilter(
                    "japanese_dependency",
                    "{\"model\": " + TestSupport.json(model.toString()) + "}");
        Tokenizer tokenizer = builder.build()) {
      for (Token token : tokenizer.tokenize("彼は本を読んだ。")) {
        Dependency dependency = token.dependency().orElseThrow();
        OptionalInt head = dependency.head();
        printed.append(
            String.join(
                    "\t",
                    token.surface(),
                    Integer.toString(dependency.bunsetsu()),
                    head.isPresent() ? Integer.toString(head.getAsInt()) : "-",
                    dependency.role().toString())
                + "\n");
      }
    }
    assertEquals(
        List.of(
                "彼\t0\t2\tHEAD",
                "は\t0\t2\tFUNCTION",
                "本\t1\t2\tHEAD",
                "を\t1\t2\tFUNCTION",
                "読ん\t2\t-\tHEAD",
                "だ\t2\t-\tFUNCTION",
                "。\t2\t-\tOTHER")
            .stream()
            .collect(Collectors.joining("\n", "", "\n")),
        printed.toString());
  }
}

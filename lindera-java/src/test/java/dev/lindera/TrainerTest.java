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
import java.util.EnumMap;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

/**
 * Training a dictionary from the small corpus of resources/training, as the C and .NET tests do.
 * The library of the tests has the feature train.
 */
class TrainerTest {
  @TempDir Path directory;

  static Path trainingFile(String name) {
    return TestSupport.repositoryFile("resources", "training", name);
  }

  static TrainFiles files(Path model) {
    return new TrainFiles(
        trainingFile("seed.csv"),
        trainingFile("corpus.txt"),
        trainingFile("char.def"),
        trainingFile("unk.def"),
        trainingFile("feature.def"),
        trainingFile("rewrite.def"),
        model);
  }

  private static TrainFiles with(TrainFiles files, int index, Path path) {
    Path[] paths = files.inOrder();
    paths[index] = path;
    return new TrainFiles(paths[0], paths[1], paths[2], paths[3], paths[4], paths[5], paths[6]);
  }

  private Path trained() {
    Path model = directory.resolve("models").resolve("model.dat");
    Trainer.train(files(model), TrainOptions.builder().maxThreads(1).build());
    return model;
  }

  @Test
  void aModelIsTrainedExportedAndBuilt() {
    Path model = trained();

    // The source files of a dictionary, with a metadata.json.
    Path source = directory.resolve("source");
    Trainer.exportModel(
        model, source, ExportOptions.builder().metadataFile(trainingFile("metadata.json")).build());
    for (String name :
        List.of(
            "lex.csv",
            "matrix.def",
            "unk.def",
            "char.def",
            "feature.def",
            "rewrite.def",
            "left-id.def",
            "right-id.def",
            "metadata.json")) {
      assertTrue(Files.exists(source.resolve(name)), "the export did not write " + name);
    }
    // And without one.
    Path without = directory.resolve("source-without-metadata");
    Trainer.exportModel(model, without);
    assertFalse(Files.exists(without.resolve("metadata.json")));
    assertTrue(Files.exists(without.resolve("lex.csv")));

    // The files build into a dictionary, which tokenizes the corpus.
    Path output = directory.resolve("dictionary");
    try (Metadata metadata = Metadata.load(source.resolve("metadata.json"))) {
      DictionaryBuilder.build(source, output, metadata);
    }
    try (Dictionary dictionary = Dictionary.load(output.toString());
        Tokenizer tokenizer = Tokenizer.create(dictionary)) {
      List<Token> tokens = tokenizer.tokenize("これは外国人参政権です。");
      assertEquals(
          List.of("これ", "は", "外国", "人", "参政", "権", "です", "。"),
          tokens.stream().map(Token::surface).toList());
      assertEquals("名詞", tokens.get(2).details().get(0));
    }
  }

  @Test
  void eachOptionReachesTheLibrary() throws IOException {
    Path model = directory.resolve("model.dat");
    TrainFiles files = files(model);
    // A value out of its range fails the training, with the range in the message.
    Map<TrainOptions, String> cases =
        Map.of(
            TrainOptions.builder().lambda(-0.5).build(),
            "lambda must be a finite number >= 0, got -0.5",
            TrainOptions.builder().maxIterations(0).build(),
            "max_iter must be an integer between 1 and 18446744073709551615, got 0",
            TrainOptions.builder().elasticNetL1Ratio(1.5).build(),
            "elastic_net_l1_ratio must be a number between 0 and 1, got 1.5",
            TrainOptions.builder().eta(-1).build(),
            "eta must be a finite number >= 0, got -1");
    for (Map.Entry<TrainOptions, String> entry : cases.entrySet()) {
      LinderaException e =
          assertThrows(LinderaException.class, () -> Trainer.train(files, entry.getKey()));
      assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind());
      assertEquals(entry.getValue(), e.getMessage());
    }
    assertFalse(Files.exists(model), "a training that failed wrote the model");

    // What Java refuses before the library sees it.
    assertThrows(IllegalArgumentException.class, () -> TrainOptions.builder().maxIterations(-1));
    assertThrows(IllegalArgumentException.class, () -> TrainOptions.builder().maxThreads(-1));

    // Every value in its range trains.
    Trainer.train(
        files,
        TrainOptions.builder()
            .lambda(0.25)
            .maxIterations(7)
            .maxThreads(1)
            .regularization(Regularization.ELASTIC_NET)
            .elasticNetL1Ratio(1)
            .eta(0)
            .build());
    assertTrue(Files.size(model) > 0);
  }

  @Test
  void eachTypeOfRegularizationIsTheOneGiven() throws IOException {
    // The model records the type it was trained with, so the three types give three models.
    Map<Regularization, byte[]> models = new EnumMap<>(Regularization.class);
    for (Regularization regularization : Regularization.values()) {
      Path model = directory.resolve(regularization + ".dat");
      Trainer.train(
          files(model),
          TrainOptions.builder()
              .regularization(regularization)
              .maxIterations(3)
              .maxThreads(1)
              .build());
      models.put(regularization, Files.readAllBytes(model));
    }
    assertFalse(Arrays.equals(models.get(Regularization.L1), models.get(Regularization.L2)));
    assertFalse(
        Arrays.equals(models.get(Regularization.L1), models.get(Regularization.ELASTIC_NET)));
    assertFalse(
        Arrays.equals(models.get(Regularization.L2), models.get(Regularization.ELASTIC_NET)));
    // A training gives the same model twice, so the difference is the type.
    Path again = directory.resolve("L2-again.dat");
    Trainer.train(
        files(again),
        TrainOptions.builder()
            .regularization(Regularization.L2)
            .maxIterations(3)
            .maxThreads(1)
            .build());
    assertArrayEquals(models.get(Regularization.L2), Files.readAllBytes(again));
  }

  @Test
  void aTrainingWithoutItsFiles() {
    TrainFiles files = files(directory.resolve("model.dat"));
    List<String> names =
        List.of("seed", "corpus", "char_def", "unk_def", "feature_def", "rewrite_def", "output");
    // An empty path is a file that is not given.
    for (int i = 0; i < names.size(); i++) {
      TrainFiles without = with(files, i, Path.of(""));
      LinderaException e = assertThrows(LinderaException.class, () -> Trainer.train(without));
      assertEquals(LinderaException.Kind.INVALID_ARGUMENT, e.kind());
      assertEquals(names.get(i) + " is not set", e.getMessage());
    }
    // A corpus that is not there.
    Path missingCorpus = Path.of("/no/such/corpus.txt");
    LinderaException e =
        assertThrows(LinderaException.class, () -> Trainer.train(with(files, 1, missingCorpus)));
    assertEquals(LinderaException.Kind.IO, e.kind());
    // The path as Java writes it: with backslashes on Windows.
    assertEquals("corpus file does not exist: " + missingCorpus, e.getMessage());
  }

  @Test
  void anExportThatFails() {
    Path missingModel = Path.of("/no/such/model.dat");
    LinderaException e =
        assertThrows(
            LinderaException.class,
            () -> Trainer.exportModel(missingModel, directory.resolve("not-exported")));
    assertEquals(LinderaException.Kind.IO, e.kind());
    assertEquals("Model file does not exist: " + missingModel, e.getMessage());
    e =
        assertThrows(
            LinderaException.class,
            () -> Trainer.exportModel(trainingFile("seed.csv"), directory.resolve("not-exported")));
    assertEquals(LinderaException.Kind.RUNTIME, e.kind());
  }
}

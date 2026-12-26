package dev.lindera;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

import androidx.test.ext.junit.runners.AndroidJUnit4;
import java.io.IOException;
import java.nio.file.Path;
import java.util.List;
import org.junit.Test;
import org.junit.runner.RunWith;

/** Training a dictionary and a dependency model on a device, as the tests of lindera-java do. */
@RunWith(AndroidJUnit4.class)
public class TrainingTest {
  @Test
  public void aDictionaryIsTrainedBuiltAndLoaded() throws IOException {
    Path directory = TestFiles.directory();
    Path model = directory.resolve("model.dat");
    TrainFiles files =
        new TrainFiles(
            TestFiles.file(directory, "seed.csv"),
            TestFiles.file(directory, "corpus.txt"),
            TestFiles.file(directory, "char.def"),
            TestFiles.file(directory, "unk.def"),
            TestFiles.file(directory, "feature.def"),
            TestFiles.file(directory, "rewrite.def"),
            model);
    Trainer.train(files, TrainOptions.builder().maxThreads(1).build());

    Path source = directory.resolve("source");
    Path metadataFile = TestFiles.file(directory, "metadata.json");
    Trainer.exportModel(model, source, ExportOptions.builder().metadataFile(metadataFile).build());
    Path output = directory.resolve("dictionary");
    try (Metadata metadata = Metadata.load(source.resolve("metadata.json"))) {
      DictionaryBuilder.build(source, output, metadata);
    }
    try (Dictionary dictionary = Dictionary.load(output.toString());
        Tokenizer tokenizer = Tokenizer.create(dictionary)) {
      StringBuilder surfaces = new StringBuilder();
      for (Token token : tokenizer.tokenize("これは外国人参政権です。")) {
        surfaces.append(token.surface()).append(' ');
      }
      assertEquals("これ は 外国 人 参政 権 です 。 ", surfaces.toString());
    }
  }

  @Test
  public void aDependencyModelIsTrainedAndRead() throws IOException {
    Path directory = TestFiles.directory();
    Path data = TestFiles.file(directory, "training/train.lattice");
    Path chunker = directory.resolve("chunker.bin");
    Path model = directory.resolve("model.bin");
    Trainer.trainChunker(data, chunker, ChunkerTrainOptions.builder().maxThreads(1).build());
    Trainer.trainParser(data, model, ParserTrainOptions.builder().chunker(chunker).build());

    try (TokenizerBuilder builder =
            TestFiles.builder()
                .appendTokenFilter("japanese_dependency", "{\"model\": \"" + model + "\"}");
        Tokenizer tokenizer = builder.build()) {
      List<Token> tokens = tokenizer.tokenize("彼は本を読んだ。");
      assertEquals(7, tokens.size());
      for (Token token : tokens) {
        assertTrue(token.surface(), token.dependency().isPresent());
      }
    }
  }
}

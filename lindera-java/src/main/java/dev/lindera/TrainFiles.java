package dev.lindera;

import java.nio.file.Path;
import java.util.Objects;

/**
 * The files of a training, as {@code lindera dictionary train} takes them.
 *
 * @param seed the lexicon the training starts from (a CSV of words)
 * @param corpus the annotated corpus
 * @param charDef the definition of the character categories ({@code char.def})
 * @param unkDef the definition of the unknown words ({@code unk.def})
 * @param featureDef the templates of the features ({@code feature.def})
 * @param rewriteDef the rewriting of the features ({@code rewrite.def})
 * @param output the file the model is written to
 */
public record TrainFiles(
    Path seed,
    Path corpus,
    Path charDef,
    Path unkDef,
    Path featureDef,
    Path rewriteDef,
    Path output) {
  /** Checks the files. */
  public TrainFiles {
    Objects.requireNonNull(seed, "seed");
    Objects.requireNonNull(corpus, "corpus");
    Objects.requireNonNull(charDef, "charDef");
    Objects.requireNonNull(unkDef, "unkDef");
    Objects.requireNonNull(featureDef, "featureDef");
    Objects.requireNonNull(rewriteDef, "rewriteDef");
    Objects.requireNonNull(output, "output");
  }

  /** The files in the order of the native library. */
  Path[] inOrder() {
    return new Path[] {seed, corpus, charDef, unkDef, featureDef, rewriteDef, output};
  }
}

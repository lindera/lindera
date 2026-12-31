package dev.lindera;

/**
 * The native methods of the library, which the native library registers when it is loaded ({@code
 * JNI_OnLoad} in {@code lindera-java/src/lib.rs}): a method declared here that the library does not
 * have fails the load. Package-private: the handles they take are addresses of the native library,
 * which a caller outside this package must not be able to pass.
 *
 * <p>Texts are passed as UTF-8 ({@link Utf8}). The methods whose name starts with {@code test} are
 * for the tests, and throw {@link LinderaException} in a library built without them.
 */
final class Native {
  static {
    NativeLibrary.load();
  }

  private Native() {}

  /** The version of the native library. */
  static native String version();

  /** Whether the native library was built with a feature. */
  static native boolean hasFeature(byte[] name);

  /** The number of native methods the library registers. */
  static native int registeredCount();

  /** Panics with a message. */
  static native void testPanic(byte[] message);

  /** Fails with a code of a kind and a message. */
  static native void testFail(int code, byte[] message);

  /** Makes an object whose frees are counted. */
  static native long testObjectNew();

  /** Frees an object of {@link #testObjectNew}. */
  static native void testObjectFree(long handle);

  /** Waits, then reads an object: fails if it was freed during the wait. */
  static native long testObjectHold(long handle, int millis);

  /** The number of objects of {@link #testObjectNew} freed. */
  static native long testFreedCount();

  /** Loads a dictionary from a directory or {@code embedded://<name>}. */
  static native long dictionaryLoad(byte[] uri);

  /** Loads a dictionary from its files: the name of each, and its content. */
  static native long dictionaryLoadFromBytes(byte[][] names, byte[][] contents);

  static native void dictionaryFree(long handle);

  static native String dictionaryName(long handle);

  static native String dictionaryEncoding(long handle);

  /** A character filter, with its arguments as a JSON object (empty for none). */
  static native long characterFilterNew(byte[] kind, byte[] args);

  static native void characterFilterFree(long handle);

  /** What a character filter makes of a text, packed ({@link TokenReader#filteredText}). */
  static native byte[] characterFilterApply(long handle, byte[] text);

  /** A token filter, with its arguments as a JSON object (empty for none). */
  static native long tokenFilterNew(byte[] kind, byte[] args);

  static native void tokenFilterFree(long handle);

  /**
   * The tokens a token filter makes of tokens ({@link TokenWriter}) and their dictionary, packed
   * ({@link TokenReader}).
   */
  static native byte[] tokenFilterApply(long handle, byte[] tokens, long dictionary);

  /** A builder with the default settings, or those of the file that the environment names. */
  static native long builderNew();

  /** A builder from a YAML configuration file. */
  static native long builderFromFile(byte[] path);

  /** A builder from a configuration, as a JSON object. */
  static native long builderFromConfig(byte[] config);

  static native void builderFree(long handle);

  static native void builderSetDictionary(long handle, byte[] uri);

  /** A dictionary that is loaded, which the builder shares. */
  static native void builderSetDictionaryInstance(long handle, long dictionary);

  static native void builderSetKeepWhitespace(long handle, boolean keep);

  static native void builderSetSkipWhitespace(long handle, boolean skip);

  static native void builderResetSkipWhitespace(long handle);

  static native void builderSetBreakCharacters(long handle, byte[] characters);

  static native void builderResetBreakCharacters(long handle);

  /** The space penalty, as JSON. */
  static native void builderSetSpacePenalty(long handle, byte[] json);

  /** A character filter, with its arguments as a JSON object (empty for none). */
  static native void builderAppendCharacterFilter(long handle, byte[] kind, byte[] args);

  /** A character filter that is an object, of which the builder takes a copy. */
  static native void builderAppendCharacterFilterInstance(long handle, long filter);

  /** A token filter, with its arguments as a JSON object (empty for none). */
  static native void builderAppendTokenFilter(long handle, byte[] kind, byte[] args);

  /** A token filter that is an object, of which the builder takes a copy. */
  static native void builderAppendTokenFilterInstance(long handle, long filter);

  /** A tokenizer with the settings of a builder. */
  static native long builderBuild(long handle);

  /** A copy of a tokenizer, which tokenizes at the same time as it. */
  static native long tokenizerClone(long handle);

  static native void tokenizerFree(long handle);

  /** The tokens of a text, packed ({@link TokenReader}). */
  static native byte[] tokenizerTokenize(long handle, byte[] text);

  /** Loads a user dictionary with the metadata of a dictionary. */
  static native long userDictionaryLoadFor(byte[] uri, long dictionary);

  static native void userDictionaryFree(long handle);

  /** Loads a user dictionary with a metadata. */
  static native long userDictionaryLoad(byte[] uri, long metadata);

  /** Loads a user dictionary from the content of a CSV file, for a dictionary. */
  static native long userDictionaryLoadFromBytesFor(byte[] csv, long dictionary);

  /** Loads a user dictionary from the content of a CSV file, with a metadata. */
  static native long userDictionaryLoadFromBytes(byte[] csv, long metadata);

  /** Loads a user dictionary from the content of a {@code .bin} file. */
  static native long userDictionaryLoadBinFromBytes(byte[] bin);

  /** A copy of the metadata of a dictionary. */
  static native long dictionaryMetadata(long handle);

  /** Builds a dictionary; the frequencies of the context ids are empty for none. */
  static native void dictionaryBuild(
      byte[] inputDir, byte[] outputDir, long metadata, byte[] contextIdFreq);

  static native void userDictionaryBuild(byte[] inputFile, byte[] outputFile, long metadata);

  static native void userDictionaryBuildFor(byte[] inputFile, byte[] outputFile, long dictionary);

  static native long metadataNew();

  static native long metadataLoad(byte[] path);

  static native void metadataFree(long handle);

  /** A string of a metadata: 0 the name, 1 the encoding, 2 the default field value. */
  static native String metadataString(long handle, int field);

  static native void metadataSetString(long handle, int field, byte[] value);

  /**
   * A number of a metadata: 0 the default word cost, 1 and 2 the default left and right context
   * ids, 3 flexible CSV and 4 skip invalid cost or id (0 or 1).
   */
  static native int metadataInt(long handle, int field);

  static native void metadataSetInt(long handle, int field, int value);

  static native String metadataSpacePenaltyJson(long handle);

  /** A copy of the schema of the dictionary, or of the user dictionary. */
  static native long metadataSchema(long handle, boolean user);

  static native void metadataSetSchema(long handle, boolean user, long schema);

  /** A schema of fields, given as one array of UTF-8 and the ends of the fields. */
  static native long schemaNew(byte[] fields, int[] ends);

  static native long schemaDefault();

  static native void schemaFree(long handle);

  /** The fields, or the custom fields, as a list of strings ({@link TokenReader#strings}). */
  static native byte[] schemaFields(long handle, boolean custom);

  static native int schemaFieldIndex(long handle, byte[] name);

  static native String schemaFieldName(long handle, int index);

  /** The definition of a field, or null ({@link TokenReader#field}). */
  static native byte[] schemaField(long handle, byte[] name);

  static native void schemaValidateRecord(long handle, byte[] record, int[] ends);

  /** A configuration of a training, with the defaults. */
  static native long trainerConfigNew();

  static native void trainerConfigFree(long handle);

  /**
   * A file of a training: 0 the seed, 1 the corpus, 2 char.def, 3 unk.def, 4 feature.def, 5
   * rewrite.def, 6 the output.
   */
  static native void trainerConfigSetFile(long handle, int file, byte[] path);

  /** A number of a training: 0 the lambda, 1 the L1 ratio of the elastic net, 2 the eta. */
  static native void trainerConfigSetNumber(long handle, int field, double value);

  static native void trainerConfigSetMaxIterations(long handle, long maxIterations);

  /** The number of threads; 0 for the default. */
  static native void trainerConfigSetMaxThreads(long handle, int maxThreads);

  static native void trainerConfigSetRegularization(long handle, byte[] name);

  /** Trains with a configuration, and writes the model to its output. */
  static native void trainerTrain(long handle);

  /** Exports a model as the source files of a dictionary; the metadata file is empty for none. */
  static native void trainerExport(byte[] model, byte[] outputDir, byte[] metadata);

  /** A configuration of the training of a chunker, with the defaults. */
  static native long chunkerConfigNew();

  static native void chunkerConfigFree(long handle);

  /**
   * A text of the training of a chunker: 0 the input, 1 the output, 2 the template, 3 the
   * dictionary, 4 the columns, 5 the regularization.
   */
  static native void chunkerConfigSetText(long handle, int field, byte[] text);

  /** A number of the training of a chunker: 0 the lambda, 1 the eta. */
  static native void chunkerConfigSetNumber(long handle, int field, double value);

  static native void chunkerConfigSetMaxIterations(long handle, long maxIterations);

  /** The number of threads; 0 for the default. */
  static native void chunkerConfigSetThreads(long handle, int threads);

  static native void chunkerConfigSetSentencesOnly(long handle, boolean sentencesOnly);

  static native void chunkerTrain(long handle);

  /** A configuration of the training of a parser, with the defaults. */
  static native long parserConfigNew();

  static native void parserConfigFree(long handle);

  /**
   * A text of the training of a parser: 0 the input, 1 the output, 2 the chunker, 3 the dictionary,
   * 4 the features, 5 the algorithm, 6 the pairs, 7 the quantization.
   */
  static native void parserConfigSetText(long handle, int field, byte[] text);

  /** A number of the training of a parser: 0 the cost, 1 the threshold of the pairs. */
  static native void parserConfigSetNumber(long handle, int field, double value);

  /**
   * A count of the training of a parser: 0 the passes, 1 the support of a pair, 2 the bits of the
   * table, 3 the count of a feature.
   */
  static native void parserConfigSetCount(long handle, int field, long value);

  static native void parserConfigSetSeed(long handle, long seed);

  static native void parserConfigSetAveraged(long handle, boolean averaged);

  static native void parserTrain(long handle);

  /** The mode of a name, as five numbers ({@link Mode#ints}). */
  static native int[] modeParse(byte[] name);

  /** The default penalty, as four numbers. */
  static native int[] penaltyDefault();

  static native void builderSetMode(long handle, int[] mode);

  static native void builderSetUserDictionary(long handle, byte[] uri);

  /** A user dictionary that is loaded, which the builder copies. */
  static native void builderSetUserDictionaryInstance(long handle, long userDictionary);

  /** A tokenizer of a dictionary, a mode, a user dictionary (0 for none) and a space penalty. */
  static native long tokenizerNew(
      long dictionary, int[] mode, long userDictionary, byte[] spacePenalty);

  /** The surfaces of the tokens of a text, packed ({@link TokenReader#surfaces}). */
  static native byte[] tokenizerTokenizeSurfaces(long handle, byte[] text);

  /** The N best tokenizations of a text, packed ({@link TokenReader#nbest}). */
  static native byte[] tokenizerTokenizeNbest(
      long handle, byte[] text, int n, boolean unique, boolean hasThreshold, long threshold);

  /** The tokens of each text of a batch: the texts are one array of UTF-8, and where each ends. */
  static native byte[][] tokenizerTokenizeBatch(
      long handle, byte[] texts, int[] ends, int maxThreads);

  static native byte[][] tokenizerTokenizeSurfacesBatch(
      long handle, byte[] texts, int[] ends, int maxThreads);

  static native byte[][] tokenizerTokenizeNbestBatch(
      long handle,
      byte[] texts,
      int[] ends,
      int n,
      boolean unique,
      boolean hasThreshold,
      long threshold,
      int maxThreads);
}

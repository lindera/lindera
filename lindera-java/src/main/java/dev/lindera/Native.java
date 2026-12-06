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

  static native void dictionaryFree(long handle);

  static native String dictionaryName(long handle);

  static native String dictionaryEncoding(long handle);

  /** A builder with the default settings. */
  static native long builderNew();

  /** A builder from a YAML configuration file. */
  static native long builderFromFile(byte[] path);

  static native void builderFree(long handle);

  static native void builderSetDictionary(long handle, byte[] uri);

  static native void builderSetKeepWhitespace(long handle, boolean keep);

  static native void builderSetSkipWhitespace(long handle, boolean skip);

  static native void builderResetSkipWhitespace(long handle);

  static native void builderSetBreakCharacters(long handle, byte[] characters);

  static native void builderResetBreakCharacters(long handle);

  /** The space penalty, as JSON. */
  static native void builderSetSpacePenalty(long handle, byte[] json);

  /** A character filter, with its arguments as a JSON object (empty for none). */
  static native void builderAppendCharacterFilter(long handle, byte[] kind, byte[] args);

  /** A token filter, with its arguments as a JSON object (empty for none). */
  static native void builderAppendTokenFilter(long handle, byte[] kind, byte[] args);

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

  /** The mode of a name, as five numbers ({@link Mode#ints}). */
  static native int[] modeParse(byte[] name);

  /** The default penalty, as four numbers. */
  static native int[] penaltyDefault();

  static native void builderSetMode(long handle, int[] mode);

  static native void builderSetUserDictionary(long handle, byte[] uri);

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

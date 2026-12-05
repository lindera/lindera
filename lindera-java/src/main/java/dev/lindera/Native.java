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
}

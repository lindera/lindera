package dev.lindera;

/**
 * Loads the native library, which the system finds among the libraries of the app: the AAR carries
 * one for each ABI. (The desktop library has a class of the same name of its own, which copies the
 * library out of the jar.)
 */
final class NativeLibrary {
  private NativeLibrary() {}

  /** Loads the library; the system loads it once, however often it is asked to. */
  static void load() {
    System.loadLibrary("lindera_java");
  }
}

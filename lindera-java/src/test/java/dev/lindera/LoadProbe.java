package dev.lindera;

/**
 * A program the tests run in a JVM of its own, to load the native library with a setting of that
 * JVM (a library that is not there, another version of the Java library): it prints the version of
 * the library, or the error, and exits with 0 or 1.
 */
public final class LoadProbe {
  private LoadProbe() {}

  /**
   * Loads the library and prints its version.
   *
   * @param args none
   */
  public static void main(String[] args) {
    try {
      System.out.println("version " + Lindera.version());
    } catch (UnsatisfiedLinkError e) {
      System.out.println("error " + e.getMessage());
      System.exit(1);
    }
  }
}

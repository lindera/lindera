package dev.lindera;

import java.util.Objects;

/** The library itself: its versions and its features. */
public final class Lindera {
  private Lindera() {}

  /**
   * The version of the native library the program runs with, such as {@code 1.2.3}. It is the
   * version of the Java library: the native library of another version does not load.
   *
   * @return the version
   */
  public static String version() {
    return Native.version();
  }

  /**
   * The version of the Java library, which is the version of Lindera it goes with. It needs no
   * native library.
   *
   * @return the version
   */
  public static String packageVersion() {
    return Version.VERSION;
  }

  /**
   * Whether the native library was built with a feature: {@code "train"}, {@code "dependency"},
   * {@code "embed-ipadic"} and so on.
   *
   * @param name the name of the feature
   * @return whether the library has it
   * @throws IllegalArgumentException the name has a lone surrogate
   */
  public static boolean hasFeature(String name) {
    Objects.requireNonNull(name, "name");
    return Native.hasFeature(Utf8.encode(name, "name"));
  }
}

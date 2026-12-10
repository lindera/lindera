package dev.lindera;

/**
 * The version of the Java library, which is that of Lindera. Maven writes it from the version of
 * the project; the native library reads it when it is loaded, and fails to load when its own
 * version is another.
 */
final class Version {
  /** The version, such as {@code 1.2.3}. */
  static final String VERSION = "${project.version}";

  private Version() {}
}

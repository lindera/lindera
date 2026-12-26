package dev.lindera;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.AtomicMoveNotSupportedException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.HexFormat;
import java.util.Locale;
import org.jspecify.annotations.Nullable;

/**
 * Loads the native library: the file that the system property {@value #FILE_PROPERTY} or the
 * environment variable {@value #FILE_VARIABLE} names, or else the library of the platform that the
 * jar carries in {@code dev/lindera/native/<os>-<arch>/}.
 *
 * <p>The library of the jar is copied to a directory named after the version and the SHA-256 of the
 * library, under the system property {@value #DIRECTORY_PROPERTY} or {@code java.io.tmpdir}, and
 * loaded from there. A copy that is there already, with the same content, is used again: two
 * programs can start at once, and Windows, which cannot delete a library in use, does not keep one
 * copy for each start.
 */
final class NativeLibrary {
  /** The system property that names a native library of one's own. */
  static final String FILE_PROPERTY = "dev.lindera.library.file";

  /** The environment variable that names a native library of one's own. */
  static final String FILE_VARIABLE = "LINDERA_JAVA_LIBRARY_FILE";

  /** The system property of the directory the library of the jar is copied to. */
  static final String DIRECTORY_PROPERTY = "dev.lindera.library.dir";

  private static boolean loaded;

  private NativeLibrary() {}

  /** Loads the library, once. */
  static synchronized void load() {
    if (loaded) {
      return;
    }
    Path file = fileOfOne();
    String source;
    if (file != null) {
      if (!Files.isRegularFile(file)) {
        throw new UnsatisfiedLinkError(
            "The native library of Lindera "
                + file
                + " does not exist ("
                + FILE_PROPERTY
                + " or "
                + FILE_VARIABLE
                + " names it)");
      }
      source = file + " (" + FILE_PROPERTY + " or " + FILE_VARIABLE + ")";
    } else {
      file = extract();
      source = file.toString();
    }
    try {
      System.load(file.toAbsolutePath().toString());
    } catch (LinkageError | IllegalCallerException e) {
      UnsatisfiedLinkError error =
          new UnsatisfiedLinkError(
              "Lindera cannot load its native library "
                  + source
                  + ": "
                  + e.getMessage()
                  + ". "
                  + hint());
      error.initCause(e);
      throw error;
    }
    loaded = true;
  }

  /** What to check when the library does not load. */
  private static String hint() {
    return "On Linux the library needs glibc (on musl, such as Alpine, build the library and name"
        + " it with "
        + FILE_PROPERTY
        + " or "
        + FILE_VARIABLE
        + "); on Java 24 and later the native access of the module must not be denied"
        + " (--enable-native-access=ALL-UNNAMED, or dev.lindera on the module path)";
  }

  /** The library of one's own the property or the variable names, or null. */
  private static @Nullable Path fileOfOne() {
    String name = System.getProperty(FILE_PROPERTY);
    if (name == null || name.isEmpty()) {
      name = System.getenv(FILE_VARIABLE);
    }
    return name == null || name.isEmpty() ? null : Path.of(name);
  }

  /**
   * The directory of a platform in the jar, {@code <os>-<arch>}, or null for a platform the jar has
   * no library for.
   */
  static @Nullable String platform(String osName, String osArch) {
    String os = osName.toLowerCase(Locale.ROOT);
    String arch = osArch.toLowerCase(Locale.ROOT);
    String system;
    if (os.startsWith("linux")) {
      system = "linux";
    } else if (os.startsWith("mac") || os.startsWith("darwin")) {
      system = "macos";
    } else if (os.startsWith("windows")) {
      system = "windows";
    } else {
      return null;
    }
    String cpu =
        switch (arch) {
          case "amd64", "x86_64" -> "x86_64";
          case "aarch64", "arm64" -> "aarch64";
          default -> null;
        };
    return cpu == null ? null : system + "-" + cpu;
  }

  /** The file name of the library on a system, as Cargo names it. */
  static String fileName(String platform) {
    if (platform.startsWith("windows")) {
      return "lindera_java.dll";
    }
    return platform.startsWith("macos") ? "liblindera_java.dylib" : "liblindera_java.so";
  }

  /** Copies the library of the platform out of the jar, and returns where it is. */
  private static Path extract() {
    String osName = System.getProperty("os.name", "");
    String osArch = System.getProperty("os.arch", "");
    String platform = platform(osName, osArch);
    if (platform == null) {
      throw new UnsatisfiedLinkError(
          "The jar of Lindera has no native library for "
              + osName
              + " on "
              + osArch
              + ": build one, and name it with "
              + FILE_PROPERTY
              + " or "
              + FILE_VARIABLE);
    }
    String name = fileName(platform);
    String resource = "native/" + platform + "/" + name;
    byte[] library;
    try (InputStream in = NativeLibrary.class.getResourceAsStream(resource)) {
      if (in == null) {
        throw new UnsatisfiedLinkError(
            "The jar of Lindera has no native library for "
                + platform
                + " (dev/lindera/"
                + resource
                + "): build one, and name it with "
                + FILE_PROPERTY
                + " or "
                + FILE_VARIABLE);
      }
      library = in.readAllBytes();
    } catch (IOException e) {
      throw linkError("cannot read the native library dev/lindera/" + resource + " of the jar", e);
    }
    String digest = sha256(library);
    String base = System.getProperty(DIRECTORY_PROPERTY);
    if (base == null || base.isEmpty()) {
      base = System.getProperty("java.io.tmpdir");
    }
    Path directory =
        Path.of(base).resolve("lindera-" + Version.VERSION + "-" + digest.substring(0, 16));
    Path target = directory.resolve(name);
    try {
      if (Files.isRegularFile(target) && sha256(Files.readAllBytes(target)).equals(digest)) {
        return target;
      }
      Files.createDirectories(directory);
      Path temporary = Files.createTempFile(directory, name, ".tmp");
      try {
        Files.write(temporary, library);
        try {
          Files.move(temporary, target, StandardCopyOption.ATOMIC_MOVE);
        } catch (AtomicMoveNotSupportedException e) {
          Files.move(temporary, target, StandardCopyOption.REPLACE_EXISTING);
        }
      } catch (IOException e) {
        // Another program may have put the same library there meanwhile.
        if (Files.isRegularFile(target) && sha256(Files.readAllBytes(target)).equals(digest)) {
          return target;
        }
        throw e;
      } finally {
        Files.deleteIfExists(temporary);
      }
      return target;
    } catch (IOException e) {
      throw linkError(
          "cannot copy the native library to "
              + directory
              + " (set "
              + DIRECTORY_PROPERTY
              + " to a directory a library can be loaded from)",
          e);
    }
  }

  private static UnsatisfiedLinkError linkError(String message, Exception cause) {
    UnsatisfiedLinkError error = new UnsatisfiedLinkError("Lindera " + message + ": " + cause);
    error.initCause(cause);
    return error;
  }

  private static String sha256(byte[] bytes) {
    try {
      return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes));
    } catch (NoSuchAlgorithmException e) {
      throw new IllegalStateException("SHA-256 is a required algorithm of every Java platform", e);
    }
  }
}

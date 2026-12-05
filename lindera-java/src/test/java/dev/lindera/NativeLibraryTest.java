package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import javax.tools.JavaCompiler;
import javax.tools.ToolProvider;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

/** How the native library is found and loaded, and how a failure to load is told. */
class NativeLibraryTest {
  @Test
  void thePlatformOfTheJar() {
    assertEquals("linux-x86_64", NativeLibrary.platform("Linux", "amd64"));
    assertEquals("linux-aarch64", NativeLibrary.platform("Linux", "aarch64"));
    assertEquals("macos-aarch64", NativeLibrary.platform("Mac OS X", "aarch64"));
    assertEquals("macos-x86_64", NativeLibrary.platform("Mac OS X", "x86_64"));
    assertEquals("windows-x86_64", NativeLibrary.platform("Windows 11", "amd64"));
    assertEquals("windows-aarch64", NativeLibrary.platform("Windows 11", "aarch64"));
    assertNull(NativeLibrary.platform("FreeBSD", "amd64"));
    assertNull(NativeLibrary.platform("Linux", "riscv64"));
    assertEquals("liblindera_java.so", NativeLibrary.fileName("linux-x86_64"));
    assertEquals("liblindera_java.dylib", NativeLibrary.fileName("macos-aarch64"));
    assertEquals("lindera_java.dll", NativeLibrary.fileName("windows-x86_64"));
  }

  /** What a JVM of its own prints when it loads the library with these arguments. */
  private static String probe(String classPath, String... properties)
      throws IOException, InterruptedException {
    List<String> command = new ArrayList<>();
    command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
    command.add("--enable-native-access=ALL-UNNAMED");
    for (String property : properties) {
      command.add("-D" + property);
    }
    command.add("-cp");
    command.add(classPath);
    command.add(LoadProbe.class.getName());
    ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
    builder.environment().remove(NativeLibrary.FILE_VARIABLE);
    Process process = builder.start();
    String printed = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
    assertTrue(process.waitFor(60, TimeUnit.SECONDS), "the JVM did not end");
    return printed.trim();
  }

  private static String library() {
    return System.getProperty(NativeLibrary.FILE_PROPERTY, "");
  }

  @Test
  void theLibraryTheSettingNames() throws Exception {
    String printed =
        probe(System.getProperty("java.class.path"), NativeLibrary.FILE_PROPERTY + "=" + library());
    assertEquals("version " + Lindera.packageVersion(), printed);
  }

  @Test
  void aLibraryThatIsNotThereIsNamed(@TempDir Path directory) throws Exception {
    Path missing = directory.resolve("no-such-library");
    String printed =
        probe(System.getProperty("java.class.path"), NativeLibrary.FILE_PROPERTY + "=" + missing);
    assertTrue(printed.startsWith("error "), printed);
    assertTrue(printed.contains(missing.toString()), printed);
  }

  @Test
  void aJavaLibraryOfAnotherVersionDoesNotLoad(@TempDir Path directory) throws Exception {
    // dev.lindera.Version of another version, before the classes of the library on the class
    // path: the native library refuses to load, and says why.
    Path source = directory.resolve("src/dev/lindera/Version.java");
    Files.createDirectories(source.getParent());
    Files.writeString(
        source,
        "package dev.lindera; final class Version { static final String VERSION = \"0.0.1\";"
            + " private Version() {} }");
    Path classes = directory.resolve("classes");
    JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
    assertEquals(
        0, compiler.run(null, null, null, "-d", classes.toString(), source.toString()), "javac");
    String classPath = classes + File.pathSeparator + System.getProperty("java.class.path");
    String printed = probe(classPath, NativeLibrary.FILE_PROPERTY + "=" + library());
    assertTrue(printed.startsWith("error "), printed);
    assertTrue(printed.contains("the Java library 0.0.1"), printed);
    assertTrue(printed.contains("must be the same version"), printed);
  }
}

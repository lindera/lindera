package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;
import java.util.stream.Stream;
import javax.tools.ToolProvider;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

/**
 * The example {@code examples/embed}, as a program has it: compiled, in a jar with the files of a
 * dictionary, and run in a JVM of its own.
 */
class EmbedExampleTest {
  @TempDir Path directory;

  /** What a program printed, and how it ended. */
  private record Ended(int status, String output, String error) {}

  /** The jar of the example, with the files of a dictionary in its resources. */
  private Path jar(Map<String, byte[]> dictionary) throws IOException {
    Path classes = directory.resolve("classes");
    int status =
        ToolProvider.getSystemJavaCompiler()
            .run(
                null,
                null,
                null,
                "-encoding",
                "UTF-8",
                "-cp",
                System.getProperty("java.class.path"),
                "-d",
                classes.toString(),
                TestSupport.repositoryFile("lindera-java", "examples", "embed", "Embed.java")
                    .toString());
    assertEquals(0, status, "the example does not compile");
    Path jar = directory.resolve("embed.jar");
    try (OutputStream file = Files.newOutputStream(jar);
        JarOutputStream entries = new JarOutputStream(file);
        Stream<Path> compiled = Files.list(classes)) {
      for (Path each : compiled.toList()) {
        entries.putNextEntry(new JarEntry(each.getFileName().toString()));
        entries.write(Files.readAllBytes(each));
      }
      for (Map.Entry<String, byte[]> each : dictionary.entrySet()) {
        entries.putNextEntry(new JarEntry("lindera-ipadic/" + each.getKey()));
        entries.write(each.getValue());
      }
    }
    return jar;
  }

  /** Runs the example of a jar, with the Java library of the tests. */
  private Ended run(Path jar) throws IOException, InterruptedException {
    // The arguments of a command line of Windows are in the code page of the system, which may not
    // have Japanese: the text is the one in the source of the example.
    ProcessBuilder builder = TestSupport.program("Embed", jar.toString());
    builder.command().add(1, "-Dstdout.encoding=UTF-8");
    builder.command().add(1, "-Dstderr.encoding=UTF-8");
    Path error = directory.resolve("error.txt");
    builder.redirectError(error.toFile());
    Process process = builder.start();
    String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
    assertTrue(process.waitFor(60, TimeUnit.SECONDS), "the JVM did not end");
    return new Ended(process.exitValue(), output, Files.readString(error));
  }

  @Test
  void itTokenizesWithTheDictionaryOfItsResources() throws Exception {
    Path small = TestSupport.buildSmallDictionary(directory.resolve("dictionary"));
    StringBuilder expected = new StringBuilder();
    try (Dictionary dictionary = Dictionary.load(small.toString());
        Tokenizer tokenizer = Tokenizer.create(dictionary)) {
      List<Token> tokens = tokenizer.tokenize("関西国際空港限定トートバッグ");
      assertTrue(tokens.size() > 1, "one token");
      for (Token token : tokens) {
        expected.append(token.surface()).append('\t');
        expected.append(String.join(",", token.details())).append('\n');
      }
    }
    Ended ended = run(jar(TestSupport.files(small)));
    assertEquals(0, ended.status(), ended.error());
    assertEquals(
        expected.append("EOS").toString().lines().toList(), ended.output().lines().toList());
  }

  @Test
  void itSaysWhichFileItsResourcesDoNotHave() throws Exception {
    Path small = TestSupport.buildSmallDictionary(directory.resolve("dictionary"));
    Map<String, byte[]> files = TestSupport.files(small);
    files.remove("unk.bin");
    Ended ended = run(jar(files));
    assertEquals(1, ended.status(), ended.error());
    assertTrue(
        ended
            .error()
            .lines()
            .anyMatch(line ->
                line.startsWith("DICTIONARY: Failed to load dictionary from bytes: ")
                    && line.contains("have no unk.bin")),
        ended.error());
    assertEquals("", ended.output());
  }
}

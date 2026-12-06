package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import org.junit.jupiter.api.Test;

/** The documentation quotes the example as it is. */
class DocsTest {
  /** The first code block of Java of a page. */
  private static String firstJavaBlock(Path page) throws IOException {
    String text = Files.readString(page).replace("\r\n", "\n");
    int start = text.indexOf("```java\n");
    assertTrue(start >= 0, page + " has no code block of Java");
    start += "```java\n".length();
    int end = text.indexOf("```\n", start);
    return text.substring(start, end);
  }

  @Test
  void theQuickStartQuotesTheExample() throws IOException {
    String example =
        Files.readString(
                TestSupport.repositoryFile("lindera-java", "examples", "tokenize", "Tokenize.java"))
            .replace("\r\n", "\n");
    for (String book : new String[] {"docs/src", "docs/ja/src"}) {
      Path page =
          TestSupport.repositoryFile(book).resolve(Path.of("lindera-java", "quickstart.md"));
      assertEquals(example, firstJavaBlock(page), page.toString());
    }
  }
}

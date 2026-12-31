package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.regex.Pattern;
import org.junit.jupiter.api.Test;

/** The documentation quotes the examples as they are. */
class DocsTest {
  /** The code blocks of Java of a page. */
  private static List<String> javaBlocks(Path page) throws IOException {
    String text = Files.readString(page).replace("\r\n", "\n");
    return Pattern.compile("^```java\n(.*?)^```$", Pattern.DOTALL | Pattern.MULTILINE)
        .matcher(text)
        .results()
        .map(block -> block.group(1))
        .toList();
  }

  /** A page quotes a program once, in both books. */
  private static void quotes(String name, String... example) throws IOException {
    String program =
        Files.readString(TestSupport.repositoryFile("lindera-java", example)).replace("\r\n", "\n");
    for (String book : new String[] {"docs/src", "docs/ja/src"}) {
      Path page = TestSupport.repositoryFile(book).resolve(Path.of("lindera-java", name));
      assertEquals(
          List.of(program),
          javaBlocks(page).stream().filter(block -> block.contains("void main(")).toList(),
          page.toString());
    }
  }

  @Test
  void theQuickStartQuotesTheExample() throws IOException {
    quotes("quickstart.md", "examples", "tokenize", "Tokenize.java");
  }

  @Test
  void theDictionariesInMemoryQuoteTheExample() throws IOException {
    quotes("dictionary_management.md", "examples", "embed", "Embed.java");
  }
}

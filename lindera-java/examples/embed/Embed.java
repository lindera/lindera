// Tokenizes a text with a dictionary that is in the resources of the program,
// and prints each token with its details, one per line.
//
//     java --enable-native-access=ALL-UNNAMED Embed [<text>]
//
// The files of a built dictionary are in the directory lindera-ipadic of the
// resources (src/main/resources/lindera-ipadic in a project), and so in the
// jar of the program, which then needs no directory for the dictionary.

import dev.lindera.Dictionary;
import dev.lindera.LinderaException;
import dev.lindera.Token;
import dev.lindera.Tokenizer;
import java.io.IOException;
import java.io.InputStream;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

public final class Embed {
  // The files a dictionary is loaded from. A program cannot list its
  // resources, so it has their names.
  private static final List<String> FILES =
      List.of(
          "metadata.json",
          "char_def.bin",
          "matrix.mtx",
          "dict.trie",
          "dict.valsidx",
          "dict.vals",
          "dict.wordsidx",
          "dict.words",
          "unk.bin");

  public static void main(String[] args) throws IOException {
    String text = args.length > 0 ? args[0] : "関西国際空港限定トートバッグ";

    // The dictionary is one like any other.
    try (Dictionary dictionary = Dictionary.loadFromBytes(resources("/lindera-ipadic"));
        Tokenizer tokenizer = Tokenizer.create(dictionary)) {
      for (Token token : tokenizer.tokenize(text)) {
        System.out.println(token.surface() + "\t" + String.join(",", token.details()));
      }
      System.out.println("EOS");
    } catch (LinderaException e) {
      System.err.println(e.kind() + ": " + e.getMessage());
      System.exit(1);
    }
  }

  // The content of each file of a dictionary by its name, from a directory of
  // the resources. A file that is not there is left out: loadFromBytes names
  // it.
  private static Map<String, byte[]> resources(String directory) throws IOException {
    Map<String, byte[]> files = new HashMap<>();
    for (String name : FILES) {
      try (InputStream content = Embed.class.getResourceAsStream(directory + "/" + name)) {
        if (content != null) {
          files.put(name, content.readAllBytes());
        }
      }
    }
    return files;
  }
}

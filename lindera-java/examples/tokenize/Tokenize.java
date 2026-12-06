// Tokenizes a text and prints each token with its details, one per line, as
// `lindera tokenize` does.
//
//     java --enable-native-access=ALL-UNNAMED Tokenize <dictionary> [<text>]
//
// <dictionary> is the path of a directory that holds a built dictionary, or
// "embedded://<name>" for a dictionary the native library was built with.

import dev.lindera.LinderaException;
import dev.lindera.Token;
import dev.lindera.Tokenizer;
import dev.lindera.TokenizerBuilder;

public final class Tokenize {
  public static void main(String[] args) {
    if (args.length < 1) {
      System.err.println("usage: Tokenize <dictionary> [<text>]");
      System.exit(2);
    }
    String dictionary = args[0];
    String text = args.length > 1 ? args[1] : "関西国際空港限定トートバッグ";

    // A builder collects the settings; the tokenizer is built from them.
    // try-with-resources closes both, which frees the memory of the library.
    try (TokenizerBuilder builder = new TokenizerBuilder().setDictionary(dictionary);
        Tokenizer tokenizer = builder.build()) {
      // The tokens are Java values: there is nothing to free after them.
      for (Token token : tokenizer.tokenize(text)) {
        System.out.println(token.surface() + "\t" + String.join(",", token.details()));
      }
      System.out.println("EOS");
    } catch (LinderaException e) {
      System.err.println(e.kind() + ": " + e.getMessage());
      System.exit(1);
    }
  }
}

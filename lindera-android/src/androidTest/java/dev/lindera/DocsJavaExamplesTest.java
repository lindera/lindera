package dev.lindera;

import static org.junit.Assert.assertEquals;

import androidx.test.ext.junit.runners.AndroidJUnit4;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.IOException;
import java.io.PrintStream;
import org.junit.Test;
import org.junit.runner.RunWith;

/** The Java code of the documentation (docs/src/lindera-android), as DocsExamplesTest.kt. */
@RunWith(AndroidJUnit4.class)
public class DocsJavaExamplesTest {
  @Test
  public void theQuickStart() throws IOException {
    File directory = TestFiles.dictionary().toFile();
    PrintStream before = System.out;
    ByteArrayOutputStream printed = new ByteArrayOutputStream();
    System.setOut(new PrintStream(printed, true, "UTF-8"));
    try {
      try (Dictionary dictionary = Dictionary.load(directory.getPath());
          Tokenizer tokenizer = Tokenizer.create(dictionary)) {
        for (Token token : tokenizer.tokenize("関西国際空港限定トートバッグ")) {
          System.out.println(token.surface() + "\t" + String.join(",", token.details()));
        }
      }
    } finally {
      System.setOut(before);
    }
    assertEquals(
        "関西国際空港\t名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー\n"
            + "限定\t名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ\n"
            + "トートバッグ\t名詞,一般,*,*,*,*,*,*,*\n",
        printed.toString("UTF-8"));
  }
}

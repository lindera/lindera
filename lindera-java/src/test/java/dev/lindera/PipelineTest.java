package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.List;
import java.util.stream.Collectors;
import org.junit.jupiter.api.Test;

/**
 * The examples of the Text Processing Pipeline page
 * (docs/src/lindera-java/text_processing_pipeline.md and its Japanese page): the code of the page,
 * and what each filter of its tables does.
 */
class PipelineTest {
  private static String surfaces(Tokenizer tokenizer, String text) {
    return tokenizer.tokenize(text).stream().map(Token::surface).collect(Collectors.joining(" / "));
  }

  /** The surfaces of a text with IPADIC and one filter. */
  private static String filtered(boolean character, String kind, String args, String text) {
    try (TokenizerBuilder builder = TestSupport.ipadicBuilder()) {
      if (character) {
        builder.appendCharacterFilter(kind, args);
      } else {
        builder.appendTokenFilter(kind, args);
      }
      try (Tokenizer tokenizer = builder.build()) {
        return surfaces(tokenizer, text);
      }
    }
  }

  @Test
  void appendingAFilter() {
    try (TokenizerBuilder builder =
            new TokenizerBuilder()
                .setDictionary("embedded://ipadic")
                .appendTokenFilter("japanese_stop_tags", "{\"tags\": [\"助詞,係助詞\", \"助動詞\"]}");
        Tokenizer tokenizer = builder.build()) {
      assertEquals("東京 / 晴れ", surfaces(tokenizer, "東京は晴れです"));
    }
  }

  @Test
  void theFiltersOfTheTables() {
    assertEquals("Lindera", filtered(true, "unicode_normalize", "{\"kind\": \"nfkc\"}", "Ｌｉｎｄｅｒａ"));
    assertEquals(
        "Lindera / は",
        filtered(true, "mapping", "{\"mapping\": {\"リンデラ\": \"Lindera\"}}", "リンデラは"));
    assertEquals(
        "時時",
        filtered(
            true,
            "japanese_iteration_mark",
            "{\"normalize_kanji\": true, \"normalize_kana\": true}",
            "時々"));
    assertEquals("lindera", filtered(false, "lowercase", "", "Lindera"));
    assertEquals("食べる / た", filtered(false, "japanese_base_form", "", "食べた"));
    assertEquals(
        "東京 / 晴れ",
        filtered(
            false,
            "japanese_stop_tags",
            "{\"tags\": [\"助詞,格助詞,一般\", \"助詞,係助詞\", \"助詞,連体化\", \"助動詞\"]}",
            "東京は晴れです"));
    assertEquals(
        "形態素", filtered(false, "japanese_keep_tags", "{\"tags\": [\"名詞,一般\"]}", "形態素解析を行う"));
    assertEquals("ライブラリ", filtered(false, "japanese_katakana_stem", "{\"min\": 3}", "ライブラリー"));
  }

  @Test
  void theCompletePipeline() {
    try (TokenizerBuilder builder =
            new TokenizerBuilder()
                .setDictionary("embedded://ipadic")
                // Full-width letters become half-width (NFKC).
                .appendCharacterFilter("unicode_normalize", "{\"kind\": \"nfkc\"}")
                // Iteration marks become the characters they repeat.
                .appendCharacterFilter(
                    "japanese_iteration_mark",
                    "{\"normalize_kanji\": true, \"normalize_kana\": true}")
                // An inflected word becomes its base form.
                .appendTokenFilter("japanese_base_form")
                // Particles, auxiliary verbs and punctuation are removed.
                .appendTokenFilter(
                    "japanese_stop_tags",
                    """
                    {"tags": ["助詞,格助詞,一般", "助詞,係助詞", "助詞,連体化", "助動詞", "記号,句点", "記号,読点"]}
                    """)
                // Letters become lower case.
                .appendTokenFilter("lowercase");
        Tokenizer tokenizer = builder.build()) {
      List<String> lines =
          tokenizer.tokenize("Ｌｉｎｄｅｒａは形態素解析を行うライブラリです。").stream()
              .map(token -> token.surface() + "\t" + String.join(",", token.details()))
              .toList();
      assertEquals(
          List.of(
              "lindera\t名詞,固有名詞,組織,*,*,*,*,*,*",
              "形態素\t名詞,一般,*,*,*,*,形態素,ケイタイソ,ケイタイソ",
              "解析\t名詞,サ変接続,*,*,*,*,解析,カイセキ,カイセキ",
              "行う\t動詞,自立,*,*,五段・ワ行促音便,基本形,行う,オコナウ,オコナウ",
              "ライブラリ\t名詞,一般,*,*,*,*,ライブラリ,ライブラリ,ライブラリ"),
          lines);
    }
  }
}

package dev.lindera;

import java.nio.ByteBuffer;
import java.nio.CharBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

/**
 * Strings to UTF-8, for the native library. A string with a lone surrogate has no UTF-8, and is
 * refused rather than replaced: the library would read another text than the one it was given.
 */
final class Utf8 {
  private Utf8() {}

  /**
   * The UTF-8 of a string.
   *
   * @throws IllegalArgumentException the string has a lone surrogate
   */
  static byte[] encode(String text, String what) {
    try {
      ByteBuffer bytes =
          StandardCharsets.UTF_8
              .newEncoder()
              .onMalformedInput(CodingErrorAction.REPORT)
              .onUnmappableCharacter(CodingErrorAction.REPORT)
              .encode(CharBuffer.wrap(text));
      return Arrays.copyOfRange(
          bytes.array(), bytes.arrayOffset(), bytes.arrayOffset() + bytes.limit());
    } catch (CharacterCodingException e) {
      throw new IllegalArgumentException(what + " has a lone surrogate, which has no UTF-8", e);
    }
  }
}

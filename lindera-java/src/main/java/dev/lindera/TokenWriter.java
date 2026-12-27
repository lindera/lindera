package dev.lindera;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.CharBuffer;
import java.nio.charset.CharsetEncoder;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.Objects;

/**
 * Packs the tokens a program gives to a token filter into one {@code byte[]}, in the format {@link
 * TokenReader} reads. The details of a token of the library that nothing has read are copied as the
 * bytes they are, and stay unread.
 */
final class TokenWriter {
  /** The largest array every JVM makes. */
  private static final int MAX_LENGTH = Integer.MAX_VALUE - 8;

  /** The two numbers before the details of a token: how many they are, and how many bytes. */
  private static final int DETAILS_HEAD = 2 * Integer.BYTES;

  private final CharsetEncoder encoder =
      StandardCharsets.UTF_8
          .newEncoder()
          .onMalformedInput(CodingErrorAction.REPORT)
          .onUnmappableCharacter(CodingErrorAction.REPORT);
  private ByteBuffer buffer;

  private TokenWriter(int capacity) {
    buffer = ByteBuffer.allocate(capacity).order(ByteOrder.LITTLE_ENDIAN);
  }

  /**
   * The bytes of tokens.
   *
   * @throws LinderaException a number of a token is negative, which none of the library is; the
   *     library checks the rest
   * @throws IllegalArgumentException a string of a token has a lone surrogate, or the strings are
   *     too long for one call
   */
  static byte[] tokens(List<Token> tokens) {
    TokenWriter writer = new TokenWriter(Integer.BYTES + 128 * Math.min(tokens.size(), 1 << 16));
    // The count comes last, as another thread could change the list meanwhile.
    writer.buffer.putInt(0);
    int count = 0;
    for (Token token : tokens) {
      writer.token(count, Objects.requireNonNull(token, "a token of tokens"));
      count++;
    }
    writer.buffer.putInt(0, count);
    byte[] bytes = new byte[writer.buffer.position()];
    writer.buffer.flip();
    writer.buffer.get(bytes);
    return bytes;
  }

  private void token(int index, Token token) {
    room(7 * Integer.BYTES + 1);
    number(index, "start", token.start());
    number(index, "end", token.end());
    // Both are known, or none is: -1.
    buffer.putInt(token.byteStart());
    buffer.putInt(token.byteEnd());
    number(index, "position", token.position());
    number(index, "positionLength", token.positionLength());
    buffer.putInt((int) token.wordId());
    Dependency dependency = token.dependency().orElse(null);
    buffer.put(
        (byte)
            ((token.isUnknown() ? TokenReader.UNKNOWN : 0)
                | (dependency == null ? 0 : TokenReader.DEPENDENCY)));
    if (dependency != null) {
      room(3 * Integer.BYTES + 1 + Double.BYTES);
      number(index, "dependency.sentence", dependency.sentence());
      number(index, "dependency.bunsetsu", dependency.bunsetsu());
      if (dependency.head().isPresent()) {
        number(index, "dependency.head", dependency.head().getAsInt());
      } else {
        buffer.putInt(-1);
      }
      buffer.put((byte) dependency.role().ordinal());
      buffer.putDouble(dependency.score());
    }
    text(index, "surface", token.surface());
    byte[] unread = token.unreadDetails();
    if (unread == null) {
      details(index, token.details());
    } else {
      int at = token.detailsAt() - DETAILS_HEAD;
      int length =
          DETAILS_HEAD
              + ByteBuffer.wrap(unread)
                  .order(ByteOrder.LITTLE_ENDIAN)
                  .getInt(token.detailsAt() - Integer.BYTES);
      room(length);
      buffer.put(unread, at, length);
    }
  }

  private void details(int index, List<String> details) {
    room(DETAILS_HEAD);
    buffer.putInt(details.size());
    int at = buffer.position();
    buffer.putInt(0);
    for (String detail : details) {
      text(index, "details", detail);
    }
    buffer.putInt(at, buffer.position() - at - Integer.BYTES);
  }

  /** A number the library has no negative one of. */
  private void number(int index, String name, int value) {
    if (value < 0) {
      throw new LinderaException(
          LinderaException.Kind.INVALID_ARGUMENT,
          "tokens[" + index + "]." + name + " is negative: " + value);
    }
    buffer.putInt(value);
  }

  /** A string: the length of its UTF-8, and its UTF-8. */
  private void text(int index, String name, String text) {
    // A UTF-16 code unit is at most 3 bytes.
    room(Integer.BYTES + 3L * text.length());
    int at = buffer.position();
    buffer.putInt(0);
    encoder.reset();
    if (encoder.encode(CharBuffer.wrap(text), buffer, true).isError()) {
      throw new IllegalArgumentException(
          "tokens[" + index + "]." + name + " has a lone surrogate, which has no UTF-8");
    }
    buffer.putInt(at, buffer.position() - at - Integer.BYTES);
  }

  /** Makes room for more bytes. */
  private void room(long length) {
    if (buffer.remaining() >= length) {
      return;
    }
    long needed = buffer.position() + length;
    if (needed > MAX_LENGTH) {
      throw new IllegalArgumentException("The strings of the tokens are too long for one call");
    }
    ByteBuffer larger =
        ByteBuffer.allocate((int) Math.min(MAX_LENGTH, Math.max(needed, 2L * buffer.capacity())))
            .order(ByteOrder.LITTLE_ENDIAN);
    buffer.flip();
    larger.put(buffer);
    buffer = larger;
  }
}

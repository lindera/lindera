package dev.lindera;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.OptionalInt;
import org.jspecify.annotations.Nullable;

/**
 * Reads the tokens the native library packs into one {@code byte[]} (the format is in {@code
 * lindera-java/src/pack.rs}).
 */
final class TokenReader {
  private static final int UNKNOWN = 1;
  private static final int DEPENDENCY = 2;

  private TokenReader() {}

  /**
   * The tokens of a text.
   *
   * @throws LinderaException the library gave no result
   */
  static List<Token> tokens(byte @Nullable [] bytes) {
    if (bytes == null) {
      throw new LinderaException(LinderaException.Kind.RUNTIME, "The library gave no tokens");
    }
    ByteBuffer buffer = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
    Token[] tokens = new Token[buffer.getInt()];
    for (int i = 0; i < tokens.length; i++) {
      tokens[i] = token(buffer, bytes);
    }
    return List.of(tokens);
  }

  private static Token token(ByteBuffer buffer, byte[] bytes) {
    int start = buffer.getInt();
    int end = buffer.getInt();
    int byteStart = buffer.getInt();
    int byteEnd = buffer.getInt();
    int position = buffer.getInt();
    int positionLength = buffer.getInt();
    int wordId = buffer.getInt();
    int flags = buffer.get();
    Dependency dependency = null;
    if ((flags & DEPENDENCY) != 0) {
      int sentence = buffer.getInt();
      int bunsetsu = buffer.getInt();
      int head = buffer.getInt();
      BunsetsuRole role = BunsetsuRole.ofCode(buffer.get());
      double score = buffer.getDouble();
      dependency =
          new Dependency(
              sentence,
              bunsetsu,
              head < 0 ? OptionalInt.empty() : OptionalInt.of(head),
              role,
              score);
    }
    String surface = text(buffer, bytes);
    int detailsCount = buffer.getInt();
    int detailsLength = buffer.getInt();
    int detailsAt = buffer.position();
    buffer.position(detailsAt + detailsLength);
    return new Token(
        surface,
        start,
        end,
        byteStart,
        byteEnd,
        position,
        positionLength,
        wordId,
        (flags & UNKNOWN) != 0,
        dependency,
        bytes,
        detailsAt,
        detailsCount);
  }

  private static String text(ByteBuffer buffer, byte[] bytes) {
    int length = buffer.getInt();
    String text = new String(bytes, buffer.position(), length, StandardCharsets.UTF_8);
    buffer.position(buffer.position() + length);
    return text;
  }

  /** The details of a token, from where they start in the bytes of its text. */
  static List<String> details(byte[] bytes, int at, int count) {
    ByteBuffer buffer = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).position(at);
    String[] details = new String[count];
    for (int i = 0; i < count; i++) {
      details[i] = text(buffer, bytes);
    }
    return List.of(details);
  }
}

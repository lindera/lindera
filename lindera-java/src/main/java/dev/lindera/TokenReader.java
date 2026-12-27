package dev.lindera;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.List;
import java.util.OptionalInt;
import java.util.function.Function;
import org.jspecify.annotations.Nullable;

/**
 * Reads the tokens the native library packs into one {@code byte[]} (the format is in {@code
 * lindera-java/src/pack.rs}).
 */
final class TokenReader {
  /** The flags of a token. */
  static final int UNKNOWN = 1;

  static final int DEPENDENCY = 2;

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
    return tokens(bytes, 0);
  }

  /** The tokens of a text, from an offset of the bytes (after the cost of a result). */
  private static List<Token> tokens(byte[] bytes, int at) {
    ByteBuffer buffer = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
    // Not chained: on Android, position() returns a Buffer.
    buffer.position(at);
    Token[] tokens = new Token[buffer.getInt()];
    for (int i = 0; i < tokens.length; i++) {
      tokens[i] = token(buffer, bytes);
    }
    return List.of(tokens);
  }

  /**
   * What a character filter made of a text: the filtered text, then the number of the corrections
   * of its offsets and three numbers each, the offset and what it is as a start and as an end.
   */
  static FilteredText filteredText(byte @Nullable [] bytes) {
    if (bytes == null) {
      throw new LinderaException(LinderaException.Kind.RUNTIME, "The library gave no text");
    }
    ByteBuffer buffer = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
    String text = text(buffer, bytes);
    int count = buffer.getInt();
    int[] offsets = new int[count];
    int[] starts = new int[count];
    int[] ends = new int[count];
    for (int i = 0; i < count; i++) {
      offsets[i] = buffer.getInt();
      starts[i] = buffer.getInt();
      ends[i] = buffer.getInt();
    }
    return new FilteredText(text, offsets, starts, ends);
  }

  /** The surfaces of the tokens of a text. */
  static List<SurfaceToken> surfaces(byte @Nullable [] bytes) {
    if (bytes == null) {
      throw new LinderaException(LinderaException.Kind.RUNTIME, "The library gave no tokens");
    }
    ByteBuffer buffer = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
    SurfaceToken[] tokens = new SurfaceToken[buffer.getInt()];
    for (int i = 0; i < tokens.length; i++) {
      int start = buffer.getInt();
      int end = buffer.getInt();
      int byteStart = buffer.getInt();
      int byteEnd = buffer.getInt();
      tokens[i] = new SurfaceToken(text(buffer, bytes), start, end, byteStart, byteEnd);
    }
    return List.of(tokens);
  }

  /**
   * The N best results of a text: their number, then each as its length and its bytes, which are
   * copied into an array each, so that a token keeps the bytes of its own result alone.
   */
  static List<NBestResult> nbest(byte @Nullable [] bytes) {
    if (bytes == null) {
      throw new LinderaException(LinderaException.Kind.RUNTIME, "The library gave no results");
    }
    ByteBuffer buffer = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
    NBestResult[] results = new NBestResult[buffer.getInt()];
    for (int i = 0; i < results.length; i++) {
      int length = buffer.getInt();
      int at = buffer.position();
      byte[] result = Arrays.copyOfRange(bytes, at, at + length);
      buffer.position(at + length);
      long cost = ByteBuffer.wrap(result).order(ByteOrder.LITTLE_ENDIAN).getLong();
      results[i] = new NBestResult(tokens(result, 8), cost);
    }
    return List.of(results);
  }

  /** A list of strings: their number, then each as its length and its UTF-8. */
  static List<String> strings(byte @Nullable [] bytes) {
    if (bytes == null) {
      throw new LinderaException(LinderaException.Kind.RUNTIME, "The library gave no list");
    }
    ByteBuffer buffer = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
    String[] strings = new String[buffer.getInt()];
    for (int i = 0; i < strings.length; i++) {
      strings[i] = text(buffer, bytes);
    }
    return List.of(strings);
  }

  /**
   * The definition of a field: its index, the ordinal of its type, then its name and its
   * description, if any, as a list of strings.
   */
  static @Nullable FieldDefinition field(byte @Nullable [] bytes) {
    if (bytes == null) {
      return null;
    }
    ByteBuffer buffer = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
    int index = buffer.getInt();
    FieldType type = FieldType.values()[buffer.get()];
    List<String> texts = strings(Arrays.copyOfRange(bytes, buffer.position(), bytes.length));
    return new FieldDefinition(index, texts.get(0), type, texts.size() > 1 ? texts.get(1) : null);
  }

  /** What each text of a batch gave. */
  static <T> List<T> each(byte @Nullable [][] arrays, int count, Function<byte[], T> read) {
    if (arrays == null || arrays.length != count) {
      throw new LinderaException(
          LinderaException.Kind.RUNTIME, "The library gave no result for each text of the batch");
    }
    Object[] read_ = new Object[count];
    for (int i = 0; i < count; i++) {
      read_[i] = read.apply(arrays[i]);
    }
    @SuppressWarnings("unchecked")
    List<T> list = (List<T>) List.of(read_);
    return list;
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
    ByteBuffer buffer = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
    // Not chained: on Android, position() returns a Buffer.
    buffer.position(at);
    String[] details = new String[count];
    for (int i = 0; i < count; i++) {
      details[i] = text(buffer, bytes);
    }
    return List.of(details);
  }
}

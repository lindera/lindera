package dev.lindera;

import java.util.List;
import java.util.Optional;
import org.jspecify.annotations.Nullable;

/**
 * A token of a text: its surface, where it is in the text, and its details from the dictionary.
 *
 * <p>A token is a value of Java: it holds nothing of the native library. Its details are made
 * strings when they are first read; until then the token keeps the bytes of the tokens of its text,
 * which the tokens of one call share. Threads may read a token at the same time.
 */
public final class Token {
  private final String surface;
  private final int start;
  private final int end;
  private final int byteStart;
  private final int byteEnd;
  private final int position;
  private final int positionLength;
  private final int wordId;
  private final boolean unknown;
  private final @Nullable Dependency dependency;

  /** The bytes of the tokens of the text, until the details are read; then null. */
  private byte @Nullable [] bytes;

  private final int detailsAt;
  private final int detailsCount;
  private volatile @Nullable List<String> details;

  Token(
      String surface,
      int start,
      int end,
      int byteStart,
      int byteEnd,
      int position,
      int positionLength,
      int wordId,
      boolean unknown,
      @Nullable Dependency dependency,
      byte[] bytes,
      int detailsAt,
      int detailsCount) {
    this.surface = surface;
    this.start = start;
    this.end = end;
    this.byteStart = byteStart;
    this.byteEnd = byteEnd;
    this.position = position;
    this.positionLength = positionLength;
    this.wordId = wordId;
    this.unknown = unknown;
    this.dependency = dependency;
    this.bytes = bytes;
    this.detailsAt = detailsAt;
    this.detailsCount = detailsCount;
  }

  /**
   * The surface of the token: its text, as the filters left it.
   *
   * @return the surface
   */
  public String surface() {
    return surface;
  }

  /**
   * The start of the token in the text that was tokenized, as an index of the Java string (UTF-16
   * code units). {@code text.substring(token.start(), token.end())} is the range of the token,
   * which is its surface unless a filter rewrote the surface.
   *
   * @return the start
   */
  public int start() {
    return start;
  }

  /**
   * The end of the token in the text that was tokenized, as an index of the Java string
   * (exclusive).
   *
   * @return the end
   */
  public int end() {
    return end;
  }

  /**
   * The start of the token in the UTF-8 of the text, as the library gives it.
   *
   * @return the byte offset of the start
   */
  public int byteStart() {
    return byteStart;
  }

  /**
   * The end of the token in the UTF-8 of the text (exclusive).
   *
   * @return the byte offset of the end
   */
  public int byteEnd() {
    return byteEnd;
  }

  /**
   * The position of the token in the text: 0 for the first token, one more for each after it.
   *
   * @return the position
   */
  public int position() {
    return position;
  }

  /**
   * The number of positions the token spans: 1, or more for a token a filter merged from several
   * (such as {@code japanese_compound_word}).
   *
   * @return the number of positions
   */
  public int positionLength() {
    return positionLength;
  }

  /**
   * The ID of the word in the dictionary, an unsigned 32-bit number.
   *
   * @return the ID
   */
  public long wordId() {
    return Integer.toUnsignedLong(wordId);
  }

  /**
   * Whether the word is unknown: the dictionary does not have it, and the library made it from the
   * characters of the text.
   *
   * @return whether the word is unknown
   */
  public boolean isUnknown() {
    return unknown;
  }

  /**
   * The details of the word from the dictionary, such as the part of speech and the reading of
   * IPADIC. The list cannot be changed, and is the same list each time.
   *
   * @return the details
   */
  public List<String> details() {
    List<String> read = details;
    if (read == null) {
      synchronized (this) {
        read = details;
        if (read == null) {
          byte[] source = bytes;
          read =
              TokenReader.details(source == null ? new byte[0] : source, detailsAt, detailsCount);
          details = read;
          bytes = null;
        }
      }
    }
    return read;
  }

  /**
   * The bunsetsu of the token and what it depends on, which the token filter {@code
   * japanese_dependency} writes; empty without that filter.
   *
   * @return the dependency
   */
  public Optional<Dependency> dependency() {
    return Optional.ofNullable(dependency);
  }

  /** The surface. */
  @Override
  public String toString() {
    return surface;
  }
}

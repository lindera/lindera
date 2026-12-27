package dev.lindera;

import java.util.List;
import java.util.Objects;
import java.util.Optional;
import org.jspecify.annotations.Nullable;

/**
 * A token of a text: its surface, where it is in the text, and its details from the dictionary. A
 * {@link Tokenizer} gives them, and a program can make them itself ({@link #builder}), for a {@link
 * TokenFilter}.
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

  /**
   * The bytes of the tokens of the text, until the details are read; then null, as for a token a
   * program made.
   */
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

  private Token(Builder builder) {
    surface = builder.surface;
    start = builder.start;
    end = builder.end;
    byteStart = -1;
    byteEnd = -1;
    position = builder.position;
    positionLength = builder.positionLength;
    wordId = (int) builder.wordId;
    unknown = builder.unknown;
    dependency = builder.dependency;
    details = builder.details;
    detailsAt = 0;
    detailsCount = 0;
  }

  /**
   * A builder of a token that a program makes itself: from the tokens of another analyzer, for
   * example. Such a token has no offsets in UTF-8 ({@link #byteStart} and {@link #byteEnd} are -1).
   *
   * <p>The numbers are checked when a token filter is applied to the token, not here.
   *
   * @param surface the surface
   * @param start the start in the text, as an index of the Java string
   * @param end the end in the text (exclusive), as an index of the Java string
   * @param position the position of the token in the text, from 0
   * @return the builder, for a token of one position with the word ID 0, a known word, with no
   *     details and no dependency
   */
  public static Builder builder(String surface, int start, int end, int position) {
    return new Builder(Objects.requireNonNull(surface, "surface"), start, end, position);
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
   * @return the byte offset of the start, or -1 when it is not known: for a token a program made,
   *     and one a token filter made from it
   */
  public int byteStart() {
    return byteStart;
  }

  /**
   * The end of the token in the UTF-8 of the text (exclusive).
   *
   * @return the byte offset of the end, or -1 when it is not known, as {@link #byteStart}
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

  /**
   * The bytes that hold the details while nothing has read them, in the format of {@link
   * TokenReader}, or null when {@link #details} has them.
   */
  byte @Nullable [] unreadDetails() {
    if (details != null) {
      return null;
    }
    synchronized (this) {
      return bytes;
    }
  }

  /** Where the first detail starts in {@link #unreadDetails}. */
  int detailsAt() {
    return detailsAt;
  }

  /** The surface. */
  @Override
  public String toString() {
    return surface;
  }

  /** A builder of a {@link Token}. */
  public static final class Builder {
    private static final long MAX_WORD_ID = 0xFFFF_FFFFL;

    private final String surface;
    private final int start;
    private final int end;
    private final int position;
    private int positionLength = 1;
    private long wordId;
    private boolean unknown;
    private List<String> details = List.of();
    private @Nullable Dependency dependency;

    private Builder(String surface, int start, int end, int position) {
      this.surface = surface;
      this.start = start;
      this.end = end;
      this.position = position;
    }

    /**
     * The number of positions the token spans.
     *
     * @param positionLength the number of positions; 1 by default
     * @return this builder
     */
    public Builder positionLength(int positionLength) {
      this.positionLength = positionLength;
      return this;
    }

    /**
     * The ID of the word in the dictionary.
     *
     * @param wordId the ID, an unsigned 32-bit number; 0 by default
     * @return this builder
     * @throws IllegalArgumentException the ID is not an unsigned 32-bit number
     */
    public Builder wordId(long wordId) {
      if (wordId < 0 || wordId > MAX_WORD_ID) {
        throw new IllegalArgumentException("wordId is not between 0 and 4294967295: " + wordId);
      }
      this.wordId = wordId;
      return this;
    }

    /**
     * Whether the dictionary does not have the word.
     *
     * @param unknown whether the word is unknown; false by default
     * @return this builder
     */
    public Builder unknown(boolean unknown) {
      this.unknown = unknown;
      return this;
    }

    /**
     * The details of the word, in the order of the schema of the dictionary.
     *
     * @param details the details, which are copied; none by default
     * @return this builder
     */
    public Builder details(List<String> details) {
      this.details = List.copyOf(Objects.requireNonNull(details, "details"));
      return this;
    }

    /**
     * The bunsetsu of the token and what it depends on, which the token filter {@code
     * japanese_dependency_pair} reads.
     *
     * @param dependency the dependency, or null for none
     * @return this builder
     */
    public Builder dependency(@Nullable Dependency dependency) {
      this.dependency = dependency;
      return this;
    }

    /**
     * The token.
     *
     * @return the token
     */
    public Token build() {
      return new Token(this);
    }
  }
}

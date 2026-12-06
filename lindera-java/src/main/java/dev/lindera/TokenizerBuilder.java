package dev.lindera;

import java.lang.ref.Cleaner;
import java.nio.file.Path;
import java.util.Objects;
import java.util.concurrent.locks.ReentrantLock;
import java.util.function.LongConsumer;

/**
 * The settings of a tokenizer: the dictionary, the treatment of whitespace, and the character
 * filters and token filters, from which {@link #build} makes a {@link Tokenizer}.
 *
 * <p>The setters return the builder, so that they chain. The builder holds memory of the native
 * library, which {@link #close} frees; a tokenizer it built does not need it. Threads may share a
 * builder: its calls take turns.
 *
 * <pre>{@code
 * try (TokenizerBuilder builder = new TokenizerBuilder().setDictionary("embedded://ipadic");
 *     Tokenizer tokenizer = builder.build()) {
 *   for (Token token : tokenizer.tokenize("関西国際空港限定トートバッグ")) {
 *     System.out.println(token.surface());
 *   }
 * }
 * }</pre>
 */
public final class TokenizerBuilder implements AutoCloseable {
  private final ReentrantLock lock = new ReentrantLock();
  private final NativeHandle handle;
  private final Cleaner.Cleanable cleanable;

  /**
   * A builder with the default settings, or those of the configuration file that the environment
   * variable {@code LINDERA_CONFIG_FILE} names.
   *
   * @throws LinderaException the configuration file cannot be read
   */
  public TokenizerBuilder() {
    this(Native.builderNew());
  }

  private TokenizerBuilder(long address) {
    handle = new NativeHandle(address, Native::builderFree, "builder");
    cleanable = handle.register(this);
  }

  /**
   * A builder with the settings of a YAML configuration file.
   *
   * @param path the file
   * @return the builder
   * @throws LinderaException the file cannot be read or parsed
   */
  public static TokenizerBuilder fromFile(Path path) {
    Objects.requireNonNull(path, "path");
    return new TokenizerBuilder(Native.builderFromFile(Utf8.encode(path.toString(), "path")));
  }

  private TokenizerBuilder change(LongConsumer call) {
    lock.lock();
    try {
      handle.accept(call);
    } finally {
      lock.unlock();
    }
    return this;
  }

  /**
   * The dictionary: a directory that holds a built dictionary, or {@code embedded://<name>}.
   *
   * @param uri the dictionary
   * @return this builder
   */
  public TokenizerBuilder setDictionary(String uri) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(uri, "uri"), "uri");
    return change(address -> Native.builderSetDictionary(address, bytes));
  }

  /**
   * The mode of the segmenter.
   *
   * @param mode the mode
   * @return this builder
   */
  public TokenizerBuilder setMode(Mode mode) {
    int[] ints = Objects.requireNonNull(mode, "mode").ints();
    return change(address -> Native.builderSetMode(address, ints));
  }

  /**
   * A user dictionary, which the tokenizer loads with the metadata of its dictionary when it is
   * built.
   *
   * @param uri a CSV file of words, or a built user dictionary
   * @return this builder
   */
  public TokenizerBuilder setUserDictionary(String uri) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(uri, "uri"), "uri");
    return change(address -> Native.builderSetUserDictionary(address, bytes));
  }

  /**
   * Whether whitespace is kept as tokens.
   *
   * @param keep whether to keep it
   * @return this builder
   */
  public TokenizerBuilder setKeepWhitespace(boolean keep) {
    return change(address -> Native.builderSetKeepWhitespace(address, keep));
  }

  /**
   * Whether whitespace between words is skipped, instead of the default of the dictionary.
   *
   * @param skip whether to skip it
   * @return this builder
   */
  public TokenizerBuilder setSkipWhitespace(boolean skip) {
    return change(address -> Native.builderSetSkipWhitespace(address, skip));
  }

  /**
   * Skips whitespace as the dictionary does by default.
   *
   * @return this builder
   */
  public TokenizerBuilder resetSkipWhitespace() {
    return change(Native::builderResetSkipWhitespace);
  }

  /**
   * The characters that break a word, instead of the default of the dictionary.
   *
   * @param characters the characters
   * @return this builder
   */
  public TokenizerBuilder setBreakCharacters(String characters) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(characters, "characters"), "characters");
    return change(address -> Native.builderSetBreakCharacters(address, bytes));
  }

  /**
   * Breaks words as the dictionary does by default.
   *
   * @return this builder
   */
  public TokenizerBuilder resetBreakCharacters() {
    return change(Native::builderResetBreakCharacters);
  }

  /**
   * The space penalty, as the configuration file writes it, in JSON: {@code true} for the rules of
   * the dictionary, {@code false} for none, {@code null} for the default, or an object with the
   * rules.
   *
   * @param json the space penalty
   * @return this builder
   * @throws LinderaException the JSON is not valid, or not a space penalty
   */
  public TokenizerBuilder setSpacePenaltyJson(String json) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(json, "json"), "json");
    return change(address -> Native.builderSetSpacePenalty(address, bytes));
  }

  /**
   * Appends a character filter, with no arguments.
   *
   * @param kind the kind of the filter, such as {@code unicode_normalize}
   * @return this builder
   */
  public TokenizerBuilder appendCharacterFilter(String kind) {
    return appendCharacterFilter(kind, "");
  }

  /**
   * Appends a character filter. The kind and the arguments are checked when the tokenizer is built.
   *
   * @param kind the kind of the filter, such as {@code unicode_normalize}
   * @param argsJson its arguments, as a JSON object, such as {@code {"kind": "nfkc"}}
   * @return this builder
   * @throws LinderaException the arguments are not a JSON object
   */
  public TokenizerBuilder appendCharacterFilter(String kind, String argsJson) {
    byte[] kindBytes = Utf8.encode(Objects.requireNonNull(kind, "kind"), "kind");
    byte[] args = Utf8.encode(Objects.requireNonNull(argsJson, "argsJson"), "argsJson");
    return change(address -> Native.builderAppendCharacterFilter(address, kindBytes, args));
  }

  /**
   * Appends a token filter, with no arguments.
   *
   * @param kind the kind of the filter, such as {@code lowercase}
   * @return this builder
   */
  public TokenizerBuilder appendTokenFilter(String kind) {
    return appendTokenFilter(kind, "");
  }

  /**
   * Appends a token filter. The kind and the arguments are checked when the tokenizer is built.
   *
   * @param kind the kind of the filter, such as {@code japanese_stop_tags}
   * @param argsJson its arguments, as a JSON object, such as {@code {"tags": ["助詞"]}}
   * @return this builder
   * @throws LinderaException the arguments are not a JSON object
   */
  public TokenizerBuilder appendTokenFilter(String kind, String argsJson) {
    byte[] kindBytes = Utf8.encode(Objects.requireNonNull(kind, "kind"), "kind");
    byte[] args = Utf8.encode(Objects.requireNonNull(argsJson, "argsJson"), "argsJson");
    return change(address -> Native.builderAppendTokenFilter(address, kindBytes, args));
  }

  /**
   * Makes a tokenizer with the settings. The builder can build more.
   *
   * @return the tokenizer
   * @throws LinderaException the dictionary cannot be loaded, or a filter cannot be made
   * @throws IllegalStateException the builder is closed
   */
  public Tokenizer build() {
    lock.lock();
    try {
      return new Tokenizer(handle.apply(Native::builderBuild));
    } finally {
      lock.unlock();
    }
  }

  /** Frees the builder. A second close does nothing. */
  @Override
  public void close() {
    cleanable.clean();
  }
}

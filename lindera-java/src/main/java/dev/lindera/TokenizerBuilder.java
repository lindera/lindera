package dev.lindera;

import java.nio.file.Path;
import java.util.Map;
import java.util.Objects;
import java.util.concurrent.locks.ReentrantLock;
import java.util.function.LongConsumer;
import org.jspecify.annotations.Nullable;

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
  private final Cleanable cleanable;

  /**
   * A builder with the default settings, or those of the configuration file that the environment
   * variable {@code LINDERA_CONFIG_FILE} names. A library should use {@link #fromConfig(Map)},
   * which does not read the environment.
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

  /**
   * A builder with the settings of a configuration, without reading the environment.
   *
   * @param config what a configuration file holds, by its keys {@code segmenter}, {@code
   *     character_filters} and {@code token_filters}, each of which can be left out: strings,
   *     numbers, booleans, null, and collections, arrays and maps of these. An empty map is a
   *     builder without settings.
   * @return the builder
   * @throws IllegalArgumentException a value has no JSON
   * @throws LinderaException the {@code segmenter} is not a map
   */
  public static TokenizerBuilder fromConfig(Map<String, ?> config) {
    return new TokenizerBuilder(Native.builderFromConfig(JsonWriter.object(config, "config")));
  }

  /**
   * A builder with the settings of a configuration, as {@link #fromConfig(Map)}, from JSON.
   *
   * @param configJson the configuration, as a JSON object, such as {@code {"segmenter":
   *     {"dictionary": "embedded://ipadic"}}}
   * @return the builder
   * @throws LinderaException the configuration, or its {@code segmenter}, is not a JSON object
   */
  public static TokenizerBuilder fromConfig(String configJson) {
    byte[] config = Utf8.encode(Objects.requireNonNull(configJson, "configJson"), "configJson");
    return new TokenizerBuilder(Native.builderFromConfig(config));
  }

  /** Calls the library with the builder and an object it takes a copy of, by its owner. */
  private TokenizerBuilder give(Object owner, NativeHandle object, Giver giver) {
    try {
      return change(address -> object.accept(given -> giver.give(address, given)));
    } finally {
      // A call that waits for its turn must not see the object closed by the cleaner because the
      // program does not hold it any more.
      Cleaners.keepReachable(owner);
    }
  }

  /** Gives an object of the library to a builder. */
  @FunctionalInterface
  private interface Giver {
    void give(long builder, long object);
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
   * A dictionary that is loaded, instead of the path of one. The dictionary that is set last
   * counts.
   *
   * @param dictionary the dictionary, which the builder shares: it may be closed after, and be set
   *     on several builders
   * @return this builder
   * @throws IllegalStateException the builder or the dictionary is closed
   */
  public TokenizerBuilder setDictionary(Dictionary dictionary) {
    Objects.requireNonNull(dictionary, "dictionary");
    return give(dictionary, dictionary.handle(), Native::builderSetDictionaryInstance);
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
   * A user dictionary that is loaded, instead of the path of one. The user dictionary that is set
   * last counts.
   *
   * @param userDictionary the user dictionary, which the builder copies: it may be closed after,
   *     and be set on several builders
   * @return this builder
   * @throws IllegalStateException the builder or the user dictionary is closed
   */
  public TokenizerBuilder setUserDictionary(UserDictionary userDictionary) {
    Objects.requireNonNull(userDictionary, "userDictionary");
    return give(userDictionary, userDictionary.handle(), Native::builderSetUserDictionaryInstance);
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
    return setSpacePenalty(Utf8.encode(Objects.requireNonNull(json, "json"), "json"));
  }

  private TokenizerBuilder setSpacePenalty(byte[] json) {
    return change(address -> Native.builderSetSpacePenalty(address, json));
  }

  /**
   * Whether the space penalty applies.
   *
   * @param enabled true for the rules of the dictionary, which must have some, and false for none
   * @return this builder
   */
  public TokenizerBuilder setSpacePenalty(boolean enabled) {
    return setSpacePenaltyJson(String.valueOf(enabled));
  }

  /**
   * The rules of the space penalty, as values: a list {@code rules} of maps with {@code pos} and
   * {@code cost}.
   *
   * @param penalty the rules, or null for the default: those of the dictionary, if it has any
   * @return this builder
   * @throws IllegalArgumentException a value has no JSON
   * @throws LinderaException the values are not a space penalty
   */
  public TokenizerBuilder setSpacePenalty(@Nullable Map<String, ?> penalty) {
    return setSpacePenalty(penalty == null ? new byte[0] : JsonWriter.object(penalty, "penalty"));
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
    return appendCharacterFilter(
        kind, Utf8.encode(Objects.requireNonNull(argsJson, "argsJson"), "argsJson"));
  }

  /**
   * Appends a character filter, with its arguments as values. The kind and the arguments are
   * checked when the tokenizer is built.
   *
   * @param kind the kind of the filter, such as {@code unicode_normalize}
   * @param args its arguments, by their names: strings, numbers, booleans, null, and collections,
   *     arrays and maps of these
   * @return this builder
   * @throws IllegalArgumentException an argument has no JSON
   */
  public TokenizerBuilder appendCharacterFilter(String kind, Map<String, ?> args) {
    return appendCharacterFilter(kind, JsonWriter.object(args, "args"));
  }

  private TokenizerBuilder appendCharacterFilter(String kind, byte[] args) {
    byte[] kindBytes = Utf8.encode(Objects.requireNonNull(kind, "kind"), "kind");
    return change(address -> Native.builderAppendCharacterFilter(address, kindBytes, args));
  }

  /**
   * Appends a character filter that is an object. It runs where it was appended, among those that
   * were appended by their names.
   *
   * @param filter the filter, of which the builder takes a copy: it may be closed after, and be
   *     appended to several builders
   * @return this builder
   * @throws IllegalStateException the builder or the filter is closed
   */
  public TokenizerBuilder appendCharacterFilter(CharacterFilter filter) {
    Objects.requireNonNull(filter, "filter");
    return give(filter, filter.handle(), Native::builderAppendCharacterFilterInstance);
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
    return appendTokenFilter(
        kind, Utf8.encode(Objects.requireNonNull(argsJson, "argsJson"), "argsJson"));
  }

  /**
   * Appends a token filter, with its arguments as values. The kind and the arguments are checked
   * when the tokenizer is built.
   *
   * @param kind the kind of the filter, such as {@code japanese_stop_tags}
   * @param args its arguments, by their names: strings, numbers, booleans, null, and collections,
   *     arrays and maps of these
   * @return this builder
   * @throws IllegalArgumentException an argument has no JSON
   */
  public TokenizerBuilder appendTokenFilter(String kind, Map<String, ?> args) {
    return appendTokenFilter(kind, JsonWriter.object(args, "args"));
  }

  private TokenizerBuilder appendTokenFilter(String kind, byte[] args) {
    byte[] kindBytes = Utf8.encode(Objects.requireNonNull(kind, "kind"), "kind");
    return change(address -> Native.builderAppendTokenFilter(address, kindBytes, args));
  }

  /**
   * Appends a token filter that is an object. It runs where it was appended, among those that were
   * appended by their names.
   *
   * @param filter the filter, of which the builder takes a copy: it may be closed after, and be
   *     appended to several builders
   * @return this builder
   * @throws IllegalStateException the builder or the filter is closed
   */
  public TokenizerBuilder appendTokenFilter(TokenFilter filter) {
    Objects.requireNonNull(filter, "filter");
    return give(filter, filter.handle(), Native::builderAppendTokenFilterInstance);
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

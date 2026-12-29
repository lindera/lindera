package dev.lindera;

import java.util.List;
import java.util.Map;
import java.util.Objects;

/**
 * A token filter on its own: it changes, joins or removes tokens, as it does after a tokenizer with
 * the filter tokenized a text.
 *
 * <p>A filter does not change after it is made. It can be applied to the tokens of any number of
 * texts, by several threads at the same time, and appended to several builders ({@link
 * TokenizerBuilder#appendTokenFilter(TokenFilter)}). It holds memory of the native library, which
 * {@link #close} frees; the tokens it gave and the builders it was appended to do not need it
 * after.
 *
 * <pre>{@code
 * try (TokenFilter stopTags =
 *     TokenFilter.create("japanese_stop_tags", Map.of("tags", List.of("助詞,係助詞")))) {
 *   List<Token> tokens = stopTags.apply(tokenizer.tokenize(text), dictionary);
 * }
 * }</pre>
 */
public final class TokenFilter implements AutoCloseable {
  private final NativeHandle handle;
  private final Cleanable cleanable;

  private TokenFilter(long address) {
    handle = new NativeHandle(address, Native::tokenFilterFree, "token filter");
    cleanable = handle.register(this);
  }

  private static TokenFilter create(String kind, byte[] args) {
    return new TokenFilter(
        Native.tokenFilterNew(Utf8.encode(Objects.requireNonNull(kind, "kind"), "kind"), args));
  }

  /**
   * Makes a token filter, with no arguments.
   *
   * @param kind the kind of the filter, such as {@code lowercase}
   * @return the filter
   * @throws LinderaException the kind is not that of a token filter, or the filter needs arguments
   */
  public static TokenFilter create(String kind) {
    return create(kind, new byte[0]);
  }

  /**
   * Makes a token filter, with its arguments as JSON.
   *
   * <p>Some mistakes, such as an argument that the filter does not know, are ignored with a warning
   * in v7, and will be errors in v8.0.0.
   *
   * @param kind the kind of the filter, such as {@code japanese_stop_tags}
   * @param argsJson its arguments, as a JSON object, such as {@code {"tags": ["助詞,係助詞"]}}
   * @return the filter
   * @throws LinderaException the kind is not that of a token filter, the filter cannot work with
   *     the arguments, or a file they name cannot be read
   */
  public static TokenFilter create(String kind, String argsJson) {
    return create(kind, Utf8.encode(Objects.requireNonNull(argsJson, "argsJson"), "argsJson"));
  }

  /**
   * Makes a token filter, with its arguments as values.
   *
   * <p>Some mistakes, such as an argument that the filter does not know, are ignored with a warning
   * in v7, and will be errors in v8.0.0.
   *
   * @param kind the kind of the filter, such as {@code japanese_stop_tags}
   * @param args its arguments, by their names: strings, numbers, booleans, null, and collections,
   *     arrays and maps of these
   * @return the filter
   * @throws IllegalArgumentException an argument has no JSON
   * @throws LinderaException the kind is not that of a token filter, the filter cannot work with
   *     the arguments, or a file they name cannot be read
   */
  public static TokenFilter create(String kind, Map<String, ?> args) {
    return create(kind, JsonWriter.object(args, "args"));
  }

  /**
   * Applies the filter to tokens, in the order of the text: those of a {@link Tokenizer}, or tokens
   * a program made itself ({@link Token#builder}).
   *
   * <p>The filter reads the name of the dictionary and its schema, which names the details. The
   * details of the tokens are taken as they are, and a word is never looked up again.
   *
   * @param tokens the tokens, which are not changed
   * @param dictionary the dictionary the tokens are from
   * @return the filtered tokens, in a list that cannot be changed
   * @throws IllegalArgumentException a string of a token has a lone surrogate, which has no UTF-8
   * @throws IllegalStateException the filter or the dictionary is closed
   * @throws LinderaException of the kind {@link LinderaException.Kind#INVALID_ARGUMENT}: a token
   *     cannot be one, as it ends before its start, has a negative number, or has the position
   *     length 0
   */
  public List<Token> apply(List<Token> tokens, Dictionary dictionary) {
    Objects.requireNonNull(tokens, "tokens");
    Objects.requireNonNull(dictionary, "dictionary");
    byte[] bytes = TokenWriter.tokens(tokens);
    return TokenReader.tokens(
        handle.apply(address ->
            dictionary
                .handle()
                .apply(dictionaryAddress ->
                    Native.tokenFilterApply(address, bytes, dictionaryAddress))));
  }

  /** The handle, for the calls that take the filter. */
  NativeHandle handle() {
    return handle;
  }

  /** Frees the filter. A second close does nothing. */
  @Override
  public void close() {
    cleanable.clean();
  }
}

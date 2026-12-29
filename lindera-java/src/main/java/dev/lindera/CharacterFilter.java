package dev.lindera;

import java.util.Map;
import java.util.Objects;

/**
 * A character filter on its own: it changes a text, as it does before a tokenizer with the filter
 * tokenizes the text.
 *
 * <p>A filter does not change after it is made. It can be applied to any number of texts, by
 * several threads at the same time, and appended to several builders ({@link
 * TokenizerBuilder#appendCharacterFilter(CharacterFilter)}). It holds memory of the native library,
 * which {@link #close} frees; the texts it gave and the builders it was appended to do not need it
 * after.
 *
 * <pre>{@code
 * try (CharacterFilter normalize =
 *     CharacterFilter.create("unicode_normalize", Map.of("kind", "nfkc"))) {
 *   FilteredText filtered = normalize.apply("Ｌｉｎｄｅｒａ");
 *   System.out.println(filtered.text());
 * }
 * }</pre>
 */
public final class CharacterFilter implements AutoCloseable {
  private final NativeHandle handle;
  private final Cleanable cleanable;

  private CharacterFilter(long address) {
    handle = new NativeHandle(address, Native::characterFilterFree, "character filter");
    cleanable = handle.register(this);
  }

  private static CharacterFilter create(String kind, byte[] args) {
    return new CharacterFilter(
        Native.characterFilterNew(Utf8.encode(Objects.requireNonNull(kind, "kind"), "kind"), args));
  }

  /**
   * Makes a character filter, with no arguments.
   *
   * @param kind the kind of the filter, such as {@code japanese_iteration_mark}
   * @return the filter
   * @throws LinderaException the kind is not that of a character filter, or the filter needs
   *     arguments
   */
  public static CharacterFilter create(String kind) {
    return create(kind, new byte[0]);
  }

  /**
   * Makes a character filter, with its arguments as JSON.
   *
   * <p>Some mistakes, such as an argument that the filter does not know, are ignored with a warning
   * in v7, and will be errors in v8.0.0.
   *
   * @param kind the kind of the filter, such as {@code unicode_normalize}
   * @param argsJson its arguments, as a JSON object, such as {@code {"kind": "nfkc"}}
   * @return the filter
   * @throws LinderaException the kind is not that of a character filter, or the filter cannot work
   *     with the arguments
   */
  public static CharacterFilter create(String kind, String argsJson) {
    return create(kind, Utf8.encode(Objects.requireNonNull(argsJson, "argsJson"), "argsJson"));
  }

  /**
   * Makes a character filter, with its arguments as values.
   *
   * <p>Some mistakes, such as an argument that the filter does not know, are ignored with a warning
   * in v7, and will be errors in v8.0.0.
   *
   * @param kind the kind of the filter, such as {@code unicode_normalize}
   * @param args its arguments, by their names: strings, numbers, booleans, null, and collections,
   *     arrays and maps of these
   * @return the filter
   * @throws IllegalArgumentException an argument has no JSON
   * @throws LinderaException the kind is not that of a character filter, or the filter cannot work
   *     with the arguments
   */
  public static CharacterFilter create(String kind, Map<String, ?> args) {
    return create(kind, JsonWriter.object(args, "args"));
  }

  /**
   * Applies the filter to a text.
   *
   * @param text the text
   * @return the filtered text
   * @throws IllegalArgumentException the text has a lone surrogate, which has no UTF-8
   * @throws IllegalStateException the filter is closed
   */
  public FilteredText apply(String text) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(text, "text"), "text");
    return TokenReader.filteredText(
        handle.apply(address -> Native.characterFilterApply(address, bytes)));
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

package dev.lindera;

import java.lang.ref.Cleaner;
import java.util.Objects;

/**
 * A dictionary of Lindera, loaded from a directory or embedded in the native library.
 *
 * <p>It holds memory of the native library, which {@link #close} frees; one that is not closed is
 * freed when the garbage collector finds it unreachable, but the garbage collector does not see
 * that memory. Threads may use one dictionary at the same time.
 */
public final class Dictionary implements AutoCloseable {
  private final NativeHandle handle;
  private final Cleaner.Cleanable cleanable;

  private Dictionary(long address) {
    handle = new NativeHandle(address, Native::dictionaryFree, "dictionary");
    cleanable = handle.register(this);
  }

  /**
   * Loads a dictionary.
   *
   * @param uri a directory that holds a built dictionary, or {@code embedded://<name>} for a
   *     dictionary the native library embeds, such as {@code embedded://ipadic}
   * @return the dictionary
   * @throws LinderaException the dictionary cannot be found or loaded
   * @throws IllegalArgumentException the URI has a lone surrogate
   */
  public static Dictionary load(String uri) {
    Objects.requireNonNull(uri, "uri");
    return new Dictionary(Native.dictionaryLoad(Utf8.encode(uri, "uri")));
  }

  /**
   * The name of the dictionary, from its metadata, such as {@code ipadic}.
   *
   * @return the name
   * @throws IllegalStateException the dictionary is closed
   */
  public String name() {
    return handle.apply(Native::dictionaryName);
  }

  /**
   * The encoding of the source files of the dictionary, from its metadata, such as {@code UTF-8}.
   *
   * @return the encoding
   * @throws IllegalStateException the dictionary is closed
   */
  public String encoding() {
    return handle.apply(Native::dictionaryEncoding);
  }

  /**
   * A copy of the metadata of the dictionary.
   *
   * @return the metadata, which the caller closes
   * @throws IllegalStateException the dictionary is closed
   */
  public Metadata metadata() {
    return new Metadata(handle.apply(Native::dictionaryMetadata));
  }

  /** The handle, for the calls that take the dictionary. */
  NativeHandle handle() {
    return handle;
  }

  /**
   * Frees the dictionary. A tokenizer made with it keeps what it needs of it. A second close does
   * nothing.
   */
  @Override
  public void close() {
    cleanable.clean();
  }
}

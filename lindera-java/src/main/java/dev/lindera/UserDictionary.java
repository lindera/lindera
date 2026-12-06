package dev.lindera;

import java.lang.ref.Cleaner;
import java.util.Objects;

/**
 * A user dictionary: words a program adds to those of a dictionary, from a CSV file or a built user
 * dictionary.
 *
 * <p>It holds memory of the native library, which {@link #close} frees; a tokenizer made with it
 * keeps a copy. Threads may use one user dictionary at the same time.
 */
public final class UserDictionary implements AutoCloseable {
  private final NativeHandle handle;
  private final Cleaner.Cleanable cleanable;

  private UserDictionary(long address) {
    handle = new NativeHandle(address, Native::userDictionaryFree, "user dictionary");
    cleanable = handle.register(this);
  }

  /**
   * Loads a user dictionary with the metadata of a dictionary, which tells how to read its CSV.
   *
   * @param uri a CSV file of words, or a built user dictionary
   * @param dictionary the dictionary it adds words to
   * @return the user dictionary
   * @throws LinderaException the user dictionary cannot be read
   * @throws IllegalStateException the dictionary is closed
   */
  public static UserDictionary loadFor(String uri, Dictionary dictionary) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(uri, "uri"), "uri");
    Objects.requireNonNull(dictionary, "dictionary");
    return new UserDictionary(
        dictionary.handle().apply(address -> Native.userDictionaryLoadFor(bytes, address)));
  }

  /** The handle, for the calls that take the user dictionary. */
  NativeHandle handle() {
    return handle;
  }

  /** Frees the user dictionary. A second close does nothing. */
  @Override
  public void close() {
    cleanable.clean();
  }
}

package dev.lindera;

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
  private final Cleanable cleanable;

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

  /**
   * Loads a user dictionary with a metadata, which tells how to read its CSV.
   *
   * @param uri a CSV file of words, or a built user dictionary
   * @param metadata the metadata
   * @return the user dictionary
   * @throws LinderaException the user dictionary cannot be read
   * @throws IllegalStateException the metadata is closed
   */
  public static UserDictionary load(String uri, Metadata metadata) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(uri, "uri"), "uri");
    Objects.requireNonNull(metadata, "metadata");
    return new UserDictionary(metadata.read(address -> Native.userDictionaryLoad(bytes, address)));
  }

  /**
   * Loads a user dictionary from the content of a CSV file for a dictionary, as {@link #loadFor}
   * loads one from the path of the file.
   *
   * <p>The CSV is built with the metadata of the dictionary, and its context IDs are checked
   * against the connection matrix of the dictionary. The library copies what it keeps of the
   * content.
   *
   * @param csv the content of a CSV file of words, in UTF-8
   * @param dictionary the dictionary it adds words to
   * @return the user dictionary
   * @throws LinderaException the content is not a CSV of a user dictionary for the dictionary
   *     ({@link LinderaException.Kind#PARSE}; the message names the line of a context ID outside
   *     the connection matrix), or more than 255 rows have the same surface ({@link
   *     LinderaException.Kind#BUILD})
   * @throws IllegalStateException the dictionary is closed
   */
  public static UserDictionary loadFromBytesFor(byte[] csv, Dictionary dictionary) {
    Objects.requireNonNull(csv, "csv");
    Objects.requireNonNull(dictionary, "dictionary");
    return new UserDictionary(
        dictionary.handle().apply(address -> Native.userDictionaryLoadFromBytesFor(csv, address)));
  }

  /**
   * Loads a user dictionary from the content of a CSV file with a metadata, as {@link #load} loads
   * one from the path of the file.
   *
   * <p>The context IDs are not checked here, but when a tokenizer is made with the user dictionary.
   * The library copies what it keeps of the content.
   *
   * @param csv the content of a CSV file of words, in UTF-8
   * @param metadata the metadata, normally that of the dictionary it adds words to
   * @return the user dictionary
   * @throws LinderaException the content is not a CSV of a user dictionary ({@link
   *     LinderaException.Kind#PARSE}), or more than 255 rows have the same surface ({@link
   *     LinderaException.Kind#BUILD})
   * @throws IllegalStateException the metadata is closed
   */
  public static UserDictionary loadFromBytes(byte[] csv, Metadata metadata) {
    Objects.requireNonNull(csv, "csv");
    Objects.requireNonNull(metadata, "metadata");
    return new UserDictionary(
        metadata.read(address -> Native.userDictionaryLoadFromBytes(csv, address)));
  }

  /**
   * Loads a user dictionary from the content of a {@code .bin} file, which {@link
   * DictionaryBuilder#buildUserDictionaryFor} or {@link DictionaryBuilder#buildUserDictionary}
   * wrote. The library copies what it keeps of the content.
   *
   * @param bin the content of the file
   * @return the user dictionary
   * @throws LinderaException the content is not a user dictionary that the library reads ({@link
   *     LinderaException.Kind#PARSE})
   */
  public static UserDictionary loadBinFromBytes(byte[] bin) {
    Objects.requireNonNull(bin, "bin");
    return new UserDictionary(Native.userDictionaryLoadBinFromBytes(bin));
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

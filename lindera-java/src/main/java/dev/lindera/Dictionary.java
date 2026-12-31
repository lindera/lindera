package dev.lindera;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Objects;

/**
 * A dictionary of Lindera, loaded from a directory or from the contents of its files, or embedded
 * in the native library.
 *
 * <p>It holds memory of the native library, which {@link #close} frees; one that is not closed is
 * freed when the garbage collector finds it unreachable, but the garbage collector does not see
 * that memory. Threads may use one dictionary at the same time.
 */
public final class Dictionary implements AutoCloseable {
  private final NativeHandle handle;
  private final Cleanable cleanable;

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
   * Loads a dictionary from the contents of its files, for a program that has them but no directory
   * with them: in the resources of a JAR, or in an object storage.
   *
   * <p>Where there is a directory, prefer {@link #load}: it maps the large files into memory, while
   * a dictionary loaded from bytes stays in memory as a whole. The library copies the contents, so
   * the program can change the arrays, or let go of them, when the method returns.
   *
   * @param files the content of each file by its name in the directory of a built dictionary:
   *     {@code metadata.json}, {@code char_def.bin}, {@code matrix.mtx}, {@code dict.trie}, {@code
   *     dict.valsidx}, {@code dict.vals}, {@code dict.wordsidx}, {@code dict.words} and {@code
   *     unk.bin}. Other files, such as {@code NOTICE.txt}, are ignored
   * @return the dictionary
   * @throws LinderaException a file is missing ({@link LinderaException.Kind#DICTIONARY}), which
   *     the message names, or the dictionary has another format version than the library reads or a
   *     content that cannot be read ({@link LinderaException.Kind#PARSE})
   * @throws IllegalArgumentException the name of a file has a lone surrogate
   */
  public static Dictionary loadFromBytes(Map<String, byte[]> files) {
    Objects.requireNonNull(files, "files");
    List<byte[]> names = new ArrayList<>();
    List<byte[]> contents = new ArrayList<>();
    for (Map.Entry<String, byte[]> file : files.entrySet()) {
      // The messages have the name of the file: a map need not have an order.
      String name = Objects.requireNonNull(file.getKey(), "the name of a file");
      names.add(Utf8.encode(name, "the name of the file '" + name + "'"));
      contents.add(
          Objects.requireNonNull(file.getValue(), "the content of the file '" + name + "'"));
    }
    return new Dictionary(
        Native.dictionaryLoadFromBytes(
            names.toArray(new byte[0][]), contents.toArray(new byte[0][])));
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

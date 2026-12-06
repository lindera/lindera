package dev.lindera;

import java.lang.ref.Cleaner;
import java.nio.file.Path;
import java.util.Objects;
import java.util.Optional;
import java.util.concurrent.locks.ReentrantLock;
import java.util.function.LongConsumer;
import java.util.function.LongFunction;

/**
 * The metadata of a dictionary: its name and encoding, the defaults of the words of a user
 * dictionary, how its CSV is read, and the schemas of its records. The building of dictionaries and
 * the loading of user dictionaries read it.
 *
 * <p>It holds memory of the native library, which {@link #close} frees. Threads may share a
 * metadata: its calls take turns.
 */
public final class Metadata implements AutoCloseable {
  private static final int NAME = 0;
  private static final int ENCODING = 1;
  private static final int DEFAULT_FIELD_VALUE = 2;
  private static final int DEFAULT_WORD_COST = 0;
  private static final int DEFAULT_LEFT_CONTEXT_ID = 1;
  private static final int DEFAULT_RIGHT_CONTEXT_ID = 2;
  private static final int FLEXIBLE_CSV = 3;
  private static final int SKIP_INVALID_COST_OR_ID = 4;

  private final ReentrantLock lock = new ReentrantLock();
  private final NativeHandle handle;
  private final Cleaner.Cleanable cleanable;

  /** The default metadata. */
  public Metadata() {
    this(Native.metadataNew());
  }

  Metadata(long address) {
    handle = new NativeHandle(address, Native::metadataFree, "metadata");
    cleanable = handle.register(this);
  }

  /**
   * The metadata of a JSON file, as a dictionary has it in {@code metadata.json}.
   *
   * @param path the file
   * @return the metadata
   * @throws LinderaException the file cannot be read ({@code IO}) or parsed ({@code PARSE})
   */
  public static Metadata load(Path path) {
    Objects.requireNonNull(path, "path");
    return new Metadata(Native.metadataLoad(Utf8.encode(path.toString(), "path")));
  }

  /** Calls the library under the lock, for a call that reads. */
  <T> T read(LongFunction<T> call) {
    lock.lock();
    try {
      return handle.apply(call);
    } finally {
      lock.unlock();
    }
  }

  private void write(LongConsumer call) {
    lock.lock();
    try {
      handle.accept(call);
    } finally {
      lock.unlock();
    }
  }

  private String string(int field) {
    return read(address -> Native.metadataString(address, field));
  }

  private void setString(int field, String value, String what) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(value, what), what);
    write(address -> Native.metadataSetString(address, field, bytes));
  }

  private int number(int field) {
    return read(address -> Native.metadataInt(address, field));
  }

  private void setNumber(int field, int value) {
    write(address -> Native.metadataSetInt(address, field, value));
  }

  /**
   * The name of the dictionary.
   *
   * @return the name
   */
  public String name() {
    return string(NAME);
  }

  /**
   * Sets the name of the dictionary.
   *
   * @param name the name
   */
  public void setName(String name) {
    setString(NAME, name, "name");
  }

  /**
   * The encoding of the source files of the dictionary, such as {@code EUC-JP}.
   *
   * @return the encoding
   */
  public String encoding() {
    return string(ENCODING);
  }

  /**
   * Sets the encoding of the source files of the dictionary.
   *
   * @param encoding the encoding
   */
  public void setEncoding(String encoding) {
    setString(ENCODING, encoding, "encoding");
  }

  /**
   * The cost of a word of a user dictionary that gives none.
   *
   * @return the cost
   */
  public short defaultWordCost() {
    return (short) number(DEFAULT_WORD_COST);
  }

  /**
   * Sets the cost of a word of a user dictionary that gives none.
   *
   * @param cost the cost
   */
  public void setDefaultWordCost(short cost) {
    setNumber(DEFAULT_WORD_COST, cost);
  }

  /**
   * The left context id of a word of a user dictionary that gives none, from 0 to 65535.
   *
   * @return the id
   */
  public int defaultLeftContextId() {
    return number(DEFAULT_LEFT_CONTEXT_ID);
  }

  /**
   * Sets the left context id of a word of a user dictionary that gives none.
   *
   * @param id the id, from 0 to 65535
   * @throws LinderaException the id is out of that range ({@code INVALID_ARGUMENT})
   */
  public void setDefaultLeftContextId(int id) {
    setNumber(DEFAULT_LEFT_CONTEXT_ID, id);
  }

  /**
   * The right context id of a word of a user dictionary that gives none, from 0 to 65535.
   *
   * @return the id
   */
  public int defaultRightContextId() {
    return number(DEFAULT_RIGHT_CONTEXT_ID);
  }

  /**
   * Sets the right context id of a word of a user dictionary that gives none.
   *
   * @param id the id, from 0 to 65535
   * @throws LinderaException the id is out of that range ({@code INVALID_ARGUMENT})
   */
  public void setDefaultRightContextId(int id) {
    setNumber(DEFAULT_RIGHT_CONTEXT_ID, id);
  }

  /**
   * The value of a field a record of a user dictionary does not give, such as {@code *}.
   *
   * @return the value
   */
  public String defaultFieldValue() {
    return string(DEFAULT_FIELD_VALUE);
  }

  /**
   * Sets the value of a field a record of a user dictionary does not give.
   *
   * @param value the value
   */
  public void setDefaultFieldValue(String value) {
    setString(DEFAULT_FIELD_VALUE, value, "value");
  }

  /**
   * Whether the records of the CSV may have different numbers of columns.
   *
   * @return whether the CSV is flexible
   */
  public boolean flexibleCsv() {
    return number(FLEXIBLE_CSV) != 0;
  }

  /**
   * Sets whether the records of the CSV may have different numbers of columns.
   *
   * @param flexible whether the CSV is flexible
   */
  public void setFlexibleCsv(boolean flexible) {
    setNumber(FLEXIBLE_CSV, flexible ? 1 : 0);
  }

  /**
   * Whether a record whose cost or context id is not a number is skipped, instead of failing the
   * build.
   *
   * @return whether such a record is skipped
   */
  public boolean skipInvalidCostOrId() {
    return number(SKIP_INVALID_COST_OR_ID) != 0;
  }

  /**
   * Sets whether a record whose cost or context id is not a number is skipped.
   *
   * @param skip whether such a record is skipped
   */
  public void setSkipInvalidCostOrId(boolean skip) {
    setNumber(SKIP_INVALID_COST_OR_ID, skip ? 1 : 0);
  }

  /**
   * The space penalty of the dictionary, as JSON.
   *
   * @return the space penalty, or empty for none
   */
  public Optional<String> spacePenaltyJson() {
    return Optional.ofNullable(read(Native::metadataSpacePenaltyJson));
  }

  /**
   * A copy of the schema of the records of the dictionary.
   *
   * @return the schema, which the caller closes
   */
  public Schema dictionarySchema() {
    long schema = read(address -> Native.metadataSchema(address, false));
    return new Schema(schema);
  }

  /**
   * Sets the schema of the records of the dictionary, as a copy of a schema.
   *
   * @param schema the schema
   * @throws IllegalStateException the schema is closed
   */
  public void setDictionarySchema(Schema schema) {
    setSchema(false, schema);
  }

  /**
   * A copy of the schema of the records of a user dictionary.
   *
   * @return the schema, which the caller closes
   */
  public Schema userDictionarySchema() {
    long schema = read(address -> Native.metadataSchema(address, true));
    return new Schema(schema);
  }

  /**
   * Sets the schema of the records of a user dictionary, as a copy of a schema.
   *
   * @param schema the schema
   * @throws IllegalStateException the schema is closed
   */
  public void setUserDictionarySchema(Schema schema) {
    setSchema(true, schema);
  }

  private void setSchema(boolean user, Schema schema) {
    Objects.requireNonNull(schema, "schema");
    write(address ->
        schema
            .handle()
            .accept(schemaAddress -> Native.metadataSetSchema(address, user, schemaAddress)));
  }

  /** Frees the metadata. A second close does nothing. */
  @Override
  public void close() {
    cleanable.clean();
  }
}

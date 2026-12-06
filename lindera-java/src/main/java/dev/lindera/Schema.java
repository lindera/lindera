package dev.lindera;

import java.lang.ref.Cleaner;
import java.util.List;
import java.util.Objects;
import java.util.Optional;
import java.util.OptionalInt;

/**
 * The fields of the records of a dictionary: the surface, the context ids, the cost, and the fields
 * of the details of a word. A schema does not change.
 *
 * <p>It holds memory of the native library, which {@link #close} frees. Threads may read one schema
 * at the same time.
 */
public final class Schema implements AutoCloseable {
  private final NativeHandle handle;
  private final Cleaner.Cleanable cleanable;

  Schema(long address) {
    handle = new NativeHandle(address, Native::schemaFree, "schema");
    cleanable = handle.register(this);
  }

  /**
   * A schema of fields, in the order of the columns of a record.
   *
   * @param fields the names of the fields
   * @throws IllegalArgumentException a name has a lone surrogate
   */
  public Schema(List<String> fields) {
    this(newSchema(fields));
  }

  private static long newSchema(List<String> fields) {
    Strings strings = Strings.of(Objects.requireNonNull(fields, "fields"), "field");
    return Native.schemaNew(strings.bytes(), strings.ends());
  }

  /**
   * The schema of the dictionaries of Lindera (the 13 fields of IPADIC).
   *
   * @return the schema
   */
  public static Schema defaults() {
    return new Schema(Native.schemaDefault());
  }

  /**
   * The number of fields.
   *
   * @return the number
   */
  public int fieldCount() {
    return fields().size();
  }

  /**
   * The names of the fields, in order.
   *
   * @return the names, in a list that cannot be changed
   */
  public List<String> fields() {
    return TokenReader.strings(handle.apply(address -> Native.schemaFields(address, false)));
  }

  /**
   * The names of the fields of the details of a word: the fields after the cost.
   *
   * @return the names, in a list that cannot be changed
   */
  public List<String> customFields() {
    return TokenReader.strings(handle.apply(address -> Native.schemaFields(address, true)));
  }

  /**
   * The index of a field.
   *
   * @param name the name of the field
   * @return the index, or empty when the schema has no such field
   */
  public OptionalInt indexOf(String name) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(name, "name"), "name");
    int index = handle.apply(address -> Native.schemaFieldIndex(address, bytes));
    return index < 0 ? OptionalInt.empty() : OptionalInt.of(index);
  }

  /**
   * The name of the field at an index.
   *
   * @param index the index
   * @return the name, or empty when the schema has no field there
   */
  public Optional<String> nameAt(int index) {
    return Optional.ofNullable(handle.apply(address -> Native.schemaFieldName(address, index)));
  }

  /**
   * The definition of a field.
   *
   * @param name the name of the field
   * @return the definition, or empty when the schema has no such field
   */
  public Optional<FieldDefinition> field(String name) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(name, "name"), "name");
    return Optional.ofNullable(
        TokenReader.field(handle.apply(address -> Native.schemaField(address, bytes))));
  }

  /**
   * Checks that a record fits the schema: as many columns as the fields at least, and the surface,
   * the context ids and the cost not empty.
   *
   * @param record the columns of the record
   * @throws LinderaException the record does not fit (of the kind {@code VALIDATION})
   */
  public void validateRecord(List<String> record) {
    Strings strings = Strings.of(Objects.requireNonNull(record, "record"), "column");
    handle.accept(address -> Native.schemaValidateRecord(address, strings.bytes(), strings.ends()));
  }

  /** The handle, for the calls that take the schema. */
  NativeHandle handle() {
    return handle;
  }

  /** Frees the schema. A second close does nothing. */
  @Override
  public void close() {
    cleanable.clean();
  }

  /** A list of strings as the native library takes them: their UTF-8 in one array, and the ends. */
  record Strings(byte[] bytes, int[] ends) {
    static Strings of(List<String> list, String what) {
      byte[][] each = new byte[list.size()][];
      long length = 0;
      for (int i = 0; i < each.length; i++) {
        String text = Objects.requireNonNull(list.get(i), what + " " + i);
        each[i] = Utf8.encode(text, what + " " + i);
        length += each[i].length;
      }
      if (length > Integer.MAX_VALUE - 8) {
        throw new IllegalArgumentException("The strings take more than 2 GiB of UTF-8");
      }
      byte[] bytes = new byte[(int) length];
      int[] ends = new int[each.length];
      int at = 0;
      for (int i = 0; i < each.length; i++) {
        System.arraycopy(each[i], 0, bytes, at, each[i].length);
        at += each[i].length;
        ends[i] = at;
      }
      return new Strings(bytes, ends);
    }
  }
}

package dev.lindera;

import java.lang.reflect.Array;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.util.Collection;
import java.util.Map;
import java.util.Objects;
import org.jspecify.annotations.Nullable;

/**
 * Writes the settings a program gives as Java values, such as the arguments of a filter, as the
 * JSON text the native library takes: the library needs no dependency on a library of JSON.
 */
final class JsonWriter {
  /** How deep the values can be nested: as deep as the native library reads. */
  private static final int MAX_DEPTH = 127;

  private final StringBuilder json = new StringBuilder();
  private final String what;

  private JsonWriter(String what) {
    this.what = what;
  }

  /**
   * The JSON object of a map, in UTF-8.
   *
   * @throws IllegalArgumentException a value has no JSON
   */
  static byte[] object(Map<String, ?> values, String what) {
    return Utf8.encode(text(values, what), what);
  }

  /**
   * The JSON object of a map. A lone surrogate of a string is still in it: {@link Utf8} refuses it.
   *
   * @throws IllegalArgumentException a value has no JSON
   */
  static String text(Map<String, ?> values, String what) {
    JsonWriter writer = new JsonWriter(what);
    writer.map(Objects.requireNonNull(values, what), 1);
    return writer.json.toString();
  }

  private void value(@Nullable Object value, int depth) {
    if (value == null || value instanceof Boolean) {
      json.append(value);
    } else if (value instanceof String text) {
      string(text);
    } else if (isNumber(value)) {
      // The strings of these numbers are numbers of JSON.
      json.append(value);
    } else if (value instanceof Map<?, ?> values) {
      map(values, depth + 1);
    } else if (value instanceof Collection<?> values) {
      open('[', depth + 1);
      String separator = "";
      for (Object item : values) {
        json.append(separator);
        value(item, depth + 1);
        separator = ",";
      }
      json.append(']');
    } else if (value.getClass().isArray()) {
      open('[', depth + 1);
      for (int i = 0; i < Array.getLength(value); i++) {
        json.append(i == 0 ? "" : ",");
        value(Array.get(value, i), depth + 1);
      }
      json.append(']');
    } else {
      throw new IllegalArgumentException(
          what + " has a value without JSON, of " + value.getClass() + ": " + value);
    }
  }

  private static boolean isNumber(Object value) {
    return value instanceof Integer
        || value instanceof Long
        || value instanceof Short
        || value instanceof Byte
        || value instanceof BigInteger
        || value instanceof BigDecimal
        || (value instanceof Double number && Double.isFinite(number))
        || (value instanceof Float number && Float.isFinite(number));
  }

  private void map(Map<?, ?> values, int depth) {
    open('{', depth);
    String separator = "";
    for (Map.Entry<?, ?> entry : values.entrySet()) {
      json.append(separator);
      // A map without its type arguments can have other keys.
      if (!(entry.getKey() instanceof String key)) {
        throw new IllegalArgumentException(
            what + " has a map with a key that is not a string: " + entry.getKey());
      }
      string(key);
      json.append(':');
      value(entry.getValue(), depth);
      separator = ",";
    }
    json.append('}');
  }

  /** Starts an array or an object, whose nesting is checked: one that holds itself has no end. */
  private void open(char bracket, int depth) {
    if (depth > MAX_DEPTH) {
      throw new IllegalArgumentException(
          what + " has values nested more than " + MAX_DEPTH + " deep");
    }
    json.append(bracket);
  }

  private void string(String text) {
    json.append('"');
    for (int i = 0; i < text.length(); i++) {
      char c = text.charAt(i);
      if (c == '"' || c == '\\') {
        json.append('\\').append(c);
      } else if (c < ' ') {
        json.append(c < 0x10 ? "\\u000" : "\\u00").append(Integer.toHexString(c));
      } else {
        json.append(c);
      }
    }
    json.append('"');
  }
}

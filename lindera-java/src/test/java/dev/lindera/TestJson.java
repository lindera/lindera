package dev.lindera;

import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import org.jspecify.annotations.Nullable;

/**
 * Reads JSON as Java values, for the tests: the cases that every binding runs, and what the library
 * writes. A number is a {@link BigDecimal}, an object a map in the order of the text.
 */
final class TestJson {
  private final String text;
  private int at;

  private TestJson(String text) {
    this.text = text;
  }

  /** The value of a JSON text. */
  static @Nullable Object parse(String text) {
    TestJson json = new TestJson(text);
    Object value = json.value();
    json.space();
    if (json.at != text.length()) {
      throw json.error("the end");
    }
    return value;
  }

  /** The object of a value. */
  @SuppressWarnings("unchecked")
  static Map<String, @Nullable Object> object(@Nullable Object value) {
    return (Map<String, @Nullable Object>) value;
  }

  /** The objects of an array. */
  @SuppressWarnings("unchecked")
  static List<Map<String, @Nullable Object>> objects(@Nullable Object value) {
    return (List<Map<String, @Nullable Object>>) value;
  }

  private IllegalStateException error(String wanted) {
    return new IllegalStateException("no JSON at " + at + ": " + wanted + " is expected");
  }

  private void space() {
    while (at < text.length() && " \t\r\n".indexOf(text.charAt(at)) >= 0) {
      at++;
    }
  }

  private boolean next(String token) {
    space();
    boolean found = text.startsWith(token, at);
    at += found ? token.length() : 0;
    return found;
  }

  private void need(String token) {
    if (!next(token)) {
      throw error(token);
    }
  }

  private @Nullable Object value() {
    if (next("{")) {
      Map<String, @Nullable Object> object = new LinkedHashMap<>();
      for (boolean more = !next("}"); more; more = !next("}")) {
        if (!object.isEmpty()) {
          need(",");
        }
        need("\"");
        String key = string();
        need(":");
        object.put(key, value());
      }
      return object;
    }
    if (next("[")) {
      List<@Nullable Object> array = new ArrayList<>();
      for (boolean more = !next("]"); more; more = !next("]")) {
        if (!array.isEmpty()) {
          need(",");
        }
        array.add(value());
      }
      return array;
    }
    if (next("\"")) {
      return string();
    }
    if (next("null")) {
      return null;
    }
    if (next("true")) {
      return true;
    }
    if (next("false")) {
      return false;
    }
    int start = at;
    while (at < text.length() && "+-.0123456789Ee".indexOf(text.charAt(at)) >= 0) {
      at++;
    }
    if (start == at) {
      throw error("a value");
    }
    return new BigDecimal(text.substring(start, at));
  }

  private String string() {
    StringBuilder string = new StringBuilder();
    while (true) {
      char c = text.charAt(at++);
      if (c == '"') {
        return string.toString();
      }
      if (c != '\\') {
        string.append(c);
        continue;
      }
      char escape = text.charAt(at++);
      if (escape == 'u') {
        string.append((char) Integer.parseInt(text.substring(at, at + 4), 16));
        at += 4;
      } else {
        int plain = "bfnrt".indexOf(escape);
        string.append(plain < 0 ? escape : "\b\f\n\r\t".charAt(plain));
      }
    }
  }
}

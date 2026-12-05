package dev.lindera;

/**
 * A failure of Lindera: its {@link Kind} and a message. Lindera throws it for what fails in the
 * library (a dictionary that cannot be loaded, an argument the library refuses, a panic), and the
 * exceptions of Java for what Java tells before it calls the library (a null argument, a closed
 * object).
 */
public final class LinderaException extends RuntimeException {
  private static final long serialVersionUID = 1L;

  /** The kind of a failure. */
  public enum Kind {
    /** An argument the library refuses. */
    INVALID_ARGUMENT(1),
    /** A dictionary that cannot be found, loaded or resolved. */
    DICTIONARY(2),
    /** A dictionary or a tokenizer that cannot be built. */
    BUILD(3),
    /** A file that cannot be read or written. */
    IO(4),
    /** Text that cannot be parsed: a configuration, a metadata, a CSV. */
    PARSE(5),
    /** A record that does not fit its schema. */
    VALIDATION(6),
    /** A failure while the library runs, and a feature the library was built without. */
    RUNTIME(7),
    /** A panic inside the library, which the library caught. */
    PANIC(8),
    /** A native library that is not the one of this version of the Java library. */
    INCOMPATIBLE_LIBRARY(256);

    private final int code;

    Kind(int code) {
      this.code = code;
    }

    /**
     * The kind of a code, as the native library gives it: the statuses of the C API of Lindera. An
     * unknown code is {@link #RUNTIME}.
     */
    static Kind ofCode(int code) {
      for (Kind kind : values()) {
        if (kind.code == code) {
          return kind;
        }
      }
      return RUNTIME;
    }
  }

  /** The kind of the failure. */
  private final Kind kind;

  /**
   * A failure of a kind, with a message.
   *
   * @param kind the kind
   * @param message the message
   */
  public LinderaException(Kind kind, String message) {
    super(message);
    this.kind = kind;
  }

  /** Called by the native library, with the code of the kind. */
  LinderaException(int code, String message) {
    this(Kind.ofCode(code), message);
  }

  /**
   * The kind of the failure.
   *
   * @return the kind
   */
  public Kind kind() {
    return kind;
  }
}

package dev.lindera;

/** What a token is in its bunsetsu, as the token filter {@code japanese_dependency} writes it. */
public enum BunsetsuRole {
  /** The head of the bunsetsu, the word that carries its meaning. */
  HEAD,
  /** A function word of the bunsetsu, such as a particle. */
  FUNCTION,
  /** The head and a function word at once. */
  HEAD_FUNCTION,
  /** Neither, such as a punctuation mark. */
  OTHER;

  /** The role of a code of the native library, the ordinal. */
  static BunsetsuRole ofCode(int code) {
    BunsetsuRole[] roles = values();
    return code >= 0 && code < roles.length ? roles[code] : OTHER;
  }
}

package dev.lindera;

/** The type of a field of the records of a dictionary. */
public enum FieldType {
  /** The surface, the text of the word. */
  SURFACE,
  /** The left context id, which the connection matrix reads. */
  LEFT_CONTEXT_ID,
  /** The right context id, which the connection matrix reads. */
  RIGHT_CONTEXT_ID,
  /** The cost of the word, which the segmenter adds on a path. */
  COST,
  /** A field of the details of the word, such as its part of speech. */
  CUSTOM
}

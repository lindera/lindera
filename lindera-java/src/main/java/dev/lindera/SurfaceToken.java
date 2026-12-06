package dev.lindera;

import java.util.Objects;

/**
 * A token of {@link Tokenizer#tokenizeSurfaces}: its surface and where it is, without the details
 * of the dictionary, which the library then does not read.
 *
 * @param surface the surface of the token
 * @param start the start in the text, as an index of the Java string
 * @param end the end in the text, as an index of the Java string (exclusive)
 * @param byteStart the start in the UTF-8 of the text
 * @param byteEnd the end in the UTF-8 of the text (exclusive)
 */
public record SurfaceToken(String surface, int start, int end, int byteStart, int byteEnd) {
  /** Checks the surface. */
  public SurfaceToken {
    Objects.requireNonNull(surface, "surface");
  }

  /** The surface. */
  @Override
  public String toString() {
    return surface;
  }
}

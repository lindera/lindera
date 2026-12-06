package dev.lindera;

import java.util.Objects;
import java.util.OptionalInt;

/**
 * The bunsetsu of a token and what that bunsetsu depends on, which the token filter {@code
 * japanese_dependency} writes.
 *
 * @param sentence the number of the sentence in the text, from 0
 * @param bunsetsu the number of the bunsetsu of the token in its sentence, from 0
 * @param head the number of the bunsetsu it depends on, or empty for the last bunsetsu of a
 *     sentence
 * @param role what the token is in its bunsetsu
 * @param score the score of the decision that attached the bunsetsu to its head
 */
public record Dependency(
    int sentence, int bunsetsu, OptionalInt head, BunsetsuRole role, double score) {
  /** Checks the components. */
  public Dependency {
    Objects.requireNonNull(head, "head");
    Objects.requireNonNull(role, "role");
  }
}

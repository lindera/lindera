package dev.lindera;

import java.util.List;
import java.util.Objects;

/**
 * One of the N best tokenizations of a text: its tokens and its cost, lower for a better one.
 *
 * @param tokens the tokens, in a list that cannot be changed
 * @param cost the cost of the path of the tokens
 */
public record NBestResult(List<Token> tokens, long cost) {
  /** Keeps a list of the tokens that cannot be changed. */
  public NBestResult {
    tokens = List.copyOf(Objects.requireNonNull(tokens, "tokens"));
  }
}

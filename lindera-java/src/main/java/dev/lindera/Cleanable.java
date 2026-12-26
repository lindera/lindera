package dev.lindera;

/**
 * An action of {@code Cleaners}, which runs once: when its owner is no longer reachable, or when it
 * is cleaned. As {@code java.lang.ref.Cleaner.Cleanable}, which Android lacks below API level 33.
 */
@FunctionalInterface
interface Cleanable {
  /** Runs the action, unless it has run. */
  void clean();
}

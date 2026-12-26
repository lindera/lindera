package dev.lindera;

import java.lang.ref.Cleaner;
import java.lang.ref.Reference;

/**
 * Runs an action when an object is no longer reachable: on the desktop, the {@link Cleaner} of
 * Java. The Android library has a class of the same name of its own (lindera-android), as Android
 * has no {@code Cleaner} below API level 33.
 */
final class Cleaners {
  private static final Cleaner CLEANER = Cleaner.create();

  private Cleaners() {}

  /**
   * Runs an action once, when the owner is no longer reachable or when the {@link Cleanable} is
   * cleaned.
   *
   * @param owner the object; the action must not refer to it
   * @param action the action
   * @return what runs the action now
   */
  static Cleanable register(Object owner, Runnable action) {
    return CLEANER.register(owner, action)::clean;
  }

  /**
   * Keeps an object reachable up to this call, so that its action does not run before.
   *
   * @param object the object
   */
  static void keepReachable(Object object) {
    Reference.reachabilityFence(object);
  }
}

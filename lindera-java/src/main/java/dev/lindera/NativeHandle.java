package dev.lindera;

import java.lang.ref.Cleaner;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.LongConsumer;
import java.util.function.LongFunction;

/**
 * An object of the native library, by its address, and its lifetime: it is freed once, after it is
 * closed and after the last call that uses it has returned, as a {@code SafeHandle} of .NET is.
 *
 * <p>A call takes the address with {@link #acquire} and gives it back with {@link #release}, in a
 * {@code finally}. {@link #close} marks the handle closed and does not wait: a call that is running
 * keeps the object, and the last {@code release} frees it. A call after {@code close} throws {@link
 * IllegalStateException}.
 *
 * <p>The object that owns a handle registers it with the {@link Cleaner} ({@link #register}), which
 * closes it when the owner is no longer reachable. The action holds the handle alone, never the
 * owner. The JIT may let the owner become unreachable while one of its calls runs, once the call
 * has the address; the cleaner then closes the handle during the call, which, as any {@code close}
 * during a call, leaves the object to the {@code release} of the call. The count, and not the
 * reachability of the owner, keeps the object for a call.
 */
final class NativeHandle {
  /** Frees an object of the native library. */
  @FunctionalInterface
  interface Free {
    void free(long address);
  }

  private static final Cleaner CLEANER = Cleaner.create();

  private final long address;
  private final Free free;
  private final String what;

  /** The owner, and each call that uses the object. */
  private final AtomicInteger users = new AtomicInteger(1);

  private final AtomicBoolean closed = new AtomicBoolean();

  /**
   * The handle of an object the native library made.
   *
   * @throws LinderaException the library gave no object (0)
   */
  NativeHandle(long address, Free free, String what) {
    if (address == 0) {
      throw new LinderaException(LinderaException.Kind.RUNTIME, "The library gave no " + what);
    }
    this.address = address;
    this.free = free;
    this.what = what;
  }

  /**
   * Runs an action when an owner is no longer reachable: the action holds what it frees, never the
   * owner. For an owner of several handles (a tokenizer and its copies).
   */
  static Cleaner.Cleanable register(Object owner, Runnable action) {
    return CLEANER.register(owner, action);
  }

  /**
   * Calls the library with the address, between {@link #acquire} and {@link #release}.
   *
   * @throws IllegalStateException the handle is closed
   */
  <T> T apply(LongFunction<T> call) {
    long address = acquire();
    try {
      return call.apply(address);
    } finally {
      release();
    }
  }

  /**
   * Calls the library with the address, between {@link #acquire} and {@link #release}.
   *
   * @throws IllegalStateException the handle is closed
   */
  void accept(LongConsumer call) {
    long address = acquire();
    try {
      call.accept(address);
    } finally {
      release();
    }
  }

  /** Closes this handle when the owner is no longer reachable. */
  Cleaner.Cleanable register(Object owner) {
    return CLEANER.register(owner, this::close);
  }

  /**
   * The address, for a call; {@link #release} gives it back.
   *
   * @throws IllegalStateException the handle is closed
   */
  long acquire() {
    if (closed.get()) {
      throw closedError();
    }
    while (true) {
      int count = users.get();
      if (count == 0) {
        throw closedError();
      }
      if (users.compareAndSet(count, count + 1)) {
        return address;
      }
    }
  }

  /** Gives back the address of a call; the last user frees the object. */
  void release() {
    if (users.decrementAndGet() == 0) {
      free.free(address);
    }
  }

  /** Closes the handle: the object is freed now, or when the last call returns. */
  void close() {
    if (closed.compareAndSet(false, true)) {
      release();
    }
  }

  /** Whether the handle is closed. */
  boolean isClosed() {
    return closed.get();
  }

  private IllegalStateException closedError() {
    return new IllegalStateException("The " + what + " is closed");
  }
}

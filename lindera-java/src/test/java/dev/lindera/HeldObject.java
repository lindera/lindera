package dev.lindera;

import java.lang.ref.Cleaner;

/**
 * An object of the test hooks of the native library, owned as the objects of the library are: a
 * {@link NativeHandle}, registered with the cleaner, used by each call between {@code acquire} and
 * {@code release}.
 */
final class HeldObject implements AutoCloseable {
  /** The value each object holds (VALUE of src/test_hooks.rs). */
  static final long VALUE = 0x004c_494e_4445_5241L;

  private final NativeHandle handle;
  private final Cleaner.Cleanable cleanable;

  HeldObject() {
    handle = new NativeHandle(Native.testObjectNew(), Native::testObjectFree, "test object");
    cleanable = handle.register(this);
  }

  /** Waits in the library, then reads the object there. */
  long hold(int millis) {
    long address = handle.acquire();
    try {
      return Native.testObjectHold(address, millis);
    } finally {
      handle.release();
    }
  }

  @Override
  public void close() {
    cleanable.clean();
  }
}

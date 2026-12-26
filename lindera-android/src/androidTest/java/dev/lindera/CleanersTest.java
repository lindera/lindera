package dev.lindera;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import androidx.test.ext.junit.runners.AndroidJUnit4;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.BooleanSupplier;
import org.junit.Test;
import org.junit.runner.RunWith;

/**
 * The cleaner of the Android library, which is its own: the objects of the library that are not
 * closed are freed when they are no longer reachable. The objects are those of the test hooks,
 * whose frees the library counts.
 */
@RunWith(AndroidJUnit4.class)
public class CleanersTest {
  /** An object of the test hooks, owned as the objects of the library are. */
  private static final class HeldObject {
    private final NativeHandle handle =
        new NativeHandle(Native.testObjectNew(), Native::testObjectFree, "test object");
    private final Cleanable cleanable = handle.register(this);
  }

  /** Collects the garbage until the condition holds, for up to 50 seconds. */
  private static void collectUntil(BooleanSupplier condition) throws InterruptedException {
    long deadline = System.nanoTime() + 50_000_000_000L;
    while (!condition.getAsBoolean() && System.nanoTime() < deadline) {
      Runtime.getRuntime().gc();
      Thread.sleep(20);
    }
  }

  @Test
  public void objectsThatAreNotClosedAreFreed() throws InterruptedException {
    HeldObject held = new HeldObject();
    long before = Native.testFreedCount();
    int made = 1000;
    for (int i = 0; i < made; i++) {
      new HeldObject();
    }
    // One may still be in a register of this thread.
    collectUntil(() -> Native.testFreedCount() - before >= made - 1);
    long freed = Native.testFreedCount() - before;
    assertTrue(freed + " of " + made + " objects were freed", freed >= made - 1 && freed <= made);
    // The one that is reachable is not.
    assertFalse(held.handle.isClosed());
    held.cleanable.clean();
    assertTrue(held.handle.isClosed());
  }

  @Test
  public void anActionRunsOnce() throws InterruptedException {
    AtomicInteger runs = new AtomicInteger();
    AtomicInteger others = new AtomicInteger();
    Cleaners.register(new Object(), runs::incrementAndGet).clean();
    Cleanable twice = Cleaners.register(new Object(), runs::incrementAndGet);
    twice.clean();
    twice.clean();
    // An action that fails does not stop the ones after it.
    for (int i = 0; i < 100; i++) {
      Cleaners.register(
          new Object(),
          () -> {
            others.incrementAndGet();
            throw new IllegalStateException("an action that fails");
          });
    }
    collectUntil(() -> others.get() >= 99);
    assertTrue(others.get() + " of 100 actions ran", others.get() >= 99);
    assertEquals(2, runs.get());
  }
}

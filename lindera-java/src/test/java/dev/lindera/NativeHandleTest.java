package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.time.Duration;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Timeout;
import org.junit.jupiter.api.parallel.Isolated;

/**
 * The lifetimes of the objects of the native library: closed, closed during a call (which is also
 * what the cleaner does when the owner becomes unreachable during a call), and left to the cleaner.
 * The objects are those of the test hooks, whose frees the library counts.
 *
 * <p>Isolated: the counts are of every object of the process.
 */
@Isolated
class NativeHandleTest {
  @Test
  void anObjectIsFreedOnceWhenItIsClosed() {
    long before = Native.testFreedCount();
    HeldObject object = new HeldObject();
    assertEquals(HeldObject.VALUE, object.hold(0));
    object.close();
    object.close();
    assertEquals(before + 1, Native.testFreedCount());
    IllegalStateException e = assertThrows(IllegalStateException.class, () -> object.hold(0));
    assertEquals("The test object is closed", e.getMessage());

    // The handle itself, closed twice without the cleanable, which runs its action once: the
    // cleaner and an explicit close may both reach it.
    NativeHandle handle =
        new NativeHandle(Native.testObjectNew(), Native::testObjectFree, "test object");
    handle.close();
    handle.close();
    assertTrue(handle.isClosed());
    assertEquals(before + 2, Native.testFreedCount());
  }

  @Test
  @Timeout(30)
  void anObjectClosedDuringACallIsFreedWhenTheCallReturns() throws Exception {
    long before = Native.testFreedCount();
    HeldObject object = new HeldObject();
    CountDownLatch calling = new CountDownLatch(1);
    ExecutorService executor = Executors.newSingleThreadExecutor();
    try {
      Future<Long> call =
          executor.submit(() -> {
            calling.countDown();
            return object.hold(500);
          });
      calling.await();
      // Let the call enter the library before the object is closed.
      Thread.sleep(100);
      object.close();
      assertEquals(before, Native.testFreedCount(), "the object is freed while a call uses it");
      // The call reads the object after the close: it was not freed.
      assertEquals(HeldObject.VALUE, call.get());
      assertEquals(before + 1, Native.testFreedCount());
    } finally {
      executor.shutdownNow();
    }
  }

  @Test
  @Timeout(60)
  void objectsThatAreNotClosedAreFreedByTheCleaner() throws Exception {
    long before = Native.testFreedCount();
    int made = 1000;
    for (int i = 0; i < made; i++) {
      new HeldObject().hold(0);
    }
    // System.gc() is a request: ask until the cleaner has freed most of them.
    long deadline = System.nanoTime() + Duration.ofSeconds(50).toNanos();
    while (Native.testFreedCount() - before < made / 2 && System.nanoTime() < deadline) {
      System.gc();
      Thread.sleep(20);
    }
    long freed = Native.testFreedCount() - before;
    assertTrue(freed >= made / 2, "the cleaner freed " + freed + " of " + made + " objects");
  }
}

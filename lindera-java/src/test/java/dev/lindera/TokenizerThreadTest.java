package dev.lindera;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.lang.ref.WeakReference;
import java.time.Duration;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Timeout;

/** One tokenizer, called by threads at the same time, closed and left to the cleaner. */
class TokenizerThreadTest {
  private static final String TEXT = "東京都に住んでいます。すもももももももものうち。";

  private static List<String> surfaces(List<Token> tokens) {
    return tokens.stream().map(Token::surface).toList();
  }

  @Test
  @Timeout(120)
  void threadsTokenizeWithOneTokenizerAtTheSameTime() throws Exception {
    int threads = 16;
    ExecutorService executor = Executors.newFixedThreadPool(threads);
    try (Tokenizer tokenizer = TestSupport.ipadicTokenizer()) {
      List<String> expected = surfaces(tokenizer.tokenize(TEXT));
      CountDownLatch start = new CountDownLatch(1);
      List<Future<List<List<String>>>> calls = new ArrayList<>();
      for (int t = 0; t < threads; t++) {
        calls.add(
            executor.submit(() -> {
              start.await();
              List<List<String>> seen = new ArrayList<>();
              for (int i = 0; i < 200; i++) {
                seen.add(surfaces(tokenizer.tokenize(TEXT)));
              }
              return seen;
            }));
      }
      start.countDown();
      for (Future<List<List<String>>> call : calls) {
        for (List<String> seen : call.get()) {
          assertEquals(expected, seen);
        }
      }
      // The copies run the calls in parallel, up to the number of processors.
      int copies = tokenizer.copyCount();
      int processors = Runtime.getRuntime().availableProcessors();
      assertTrue(copies >= 1 && copies <= processors, copies + " copies, " + processors + " cpus");
      if (processors > 1) {
        assertTrue(copies > 1, "the calls of 16 threads made no copy");
      }
    } finally {
      executor.shutdownNow();
    }
  }

  @Test
  @Timeout(60)
  void aCallThatWaitsForACopyThrowsWhenTheTokenizerIsClosed() throws Exception {
    // A limit of one copy, taken by this test: the call of another thread waits for it.
    Tokenizer.Copies copies =
        new Tokenizer.Copies(
            new NativeHandle(Native.testObjectNew(), Native::testObjectFree, "test object"), 1);
    NativeHandle taken = copies.take();
    // The call that took it is in the library.
    long address = taken.acquire();
    ExecutorService executor = Executors.newSingleThreadExecutor();
    try {
      Future<NativeHandle> waiting = executor.submit(copies::take);
      Thread.sleep(200);
      assertTrue(!waiting.isDone(), "the second call did not wait for the copy");
      long freed = Native.testFreedCount();
      copies.close();
      ExecutionException e = assertThrows(ExecutionException.class, waiting::get);
      assertInstanceOf(IllegalStateException.class, e.getCause());
      assertEquals("The tokenizer is closed", e.getCause().getMessage());
      // The copy that was taken is freed when its call returns, not before.
      assertEquals(freed, Native.testFreedCount());
      assertEquals(HeldObject.VALUE, Native.testObjectHold(address, 0));
      taken.release();
      assertEquals(freed + 1, Native.testFreedCount());
      copies.give(taken);
    } finally {
      executor.shutdownNow();
    }
  }

  @Test
  @Timeout(60)
  void aTokenizerClosedDuringCallsLetsThemFinish() throws Exception {
    int threads = 8;
    ExecutorService executor = Executors.newFixedThreadPool(threads);
    Tokenizer tokenizer = TestSupport.ipadicTokenizer();
    try {
      String text = TEXT.repeat(200);
      CountDownLatch started = new CountDownLatch(threads);
      List<Future<Integer>> calls = new ArrayList<>();
      for (int t = 0; t < threads; t++) {
        calls.add(
            executor.submit(() -> {
              started.countDown();
              int done = 0;
              try {
                while (true) {
                  tokenizer.tokenize(text);
                  done++;
                }
              } catch (IllegalStateException closed) {
                return done;
              }
            }));
      }
      started.await();
      Thread.sleep(100);
      tokenizer.close();
      for (Future<Integer> call : calls) {
        // Each thread stops with the exception of a closed tokenizer, and nothing else.
        assertTrue(call.get() >= 0);
      }
    } finally {
      executor.shutdownNow();
    }
  }

  @Test
  @Timeout(60)
  void aTokenizerThatIsNotClosedIsClosedByTheCleaner() throws Exception {
    Left left = leaveATokenizer();
    Tokenizer.Copies copies = left.copies();
    WeakReference<Tokenizer> reference = left.reference();
    long deadline = System.nanoTime() + Duration.ofSeconds(50).toNanos();
    while (!closed(copies) && System.nanoTime() < deadline) {
      System.gc();
      Thread.sleep(20);
    }
    assertTrue(reference.get() == null, "the tokenizer is still reachable");
    assertTrue(closed(copies), "the cleaner did not close the copies of the tokenizer");
  }

  /** The copies of a tokenizer that is not closed, and a weak reference to it. */
  private record Left(Tokenizer.Copies copies, WeakReference<Tokenizer> reference) {}

  /**
   * Makes a tokenizer and leaves it, in a frame of its own: a local variable of the test would keep
   * it reachable for the interpreter.
   */
  private static Left leaveATokenizer() {
    Tokenizer tokenizer = TestSupport.ipadicTokenizer();
    tokenizer.tokenize("東京");
    return new Left(tokenizer.copies(), new WeakReference<>(tokenizer));
  }

  private static boolean closed(Tokenizer.Copies copies) {
    try {
      copies.give(copies.take());
      return false;
    } catch (IllegalStateException e) {
      return true;
    }
  }
}

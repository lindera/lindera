package dev.lindera;

import java.lang.ref.Cleaner;
import java.lang.ref.Reference;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.concurrent.locks.Condition;
import java.util.concurrent.locks.ReentrantLock;

/**
 * Tokenizes texts with a dictionary and the settings of a {@link TokenizerBuilder}.
 *
 * <p>Threads may tokenize with one tokenizer at the same time, and their calls run in parallel. A
 * tokenizer of the native library serves one call at a time, so the tokenizer keeps copies of it,
 * which share the dictionary: it makes one when a call finds none free, up to the number of
 * processors when the tokenizer was made, and a call beyond that waits for a copy. Each copy has a
 * copy of the user dictionary, if any.
 *
 * <p>The tokenizer holds memory of the native library, which {@link #close} frees. A call that runs
 * when the tokenizer is closed finishes; a call that waits for a copy, and a call after the close,
 * throw {@link IllegalStateException}. One that is not closed is freed when the garbage collector
 * finds it unreachable, but the garbage collector does not see that memory.
 */
public final class Tokenizer implements AutoCloseable {
  private final Copies copies;
  private final Cleaner.Cleanable cleanable;

  Tokenizer(long address) {
    copies =
        new Copies(
            new NativeHandle(address, Native::tokenizerFree, "tokenizer"),
            Runtime.getRuntime().availableProcessors());
    cleanable = NativeHandle.register(this, copies::close);
  }

  /**
   * The tokens of a text.
   *
   * @param text the text
   * @return the tokens, in a list that cannot be changed
   * @throws IllegalArgumentException the text has a lone surrogate, which has no UTF-8
   * @throws IllegalStateException the tokenizer is closed
   * @throws LinderaException the library fails
   */
  public List<Token> tokenize(String text) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(text, "text"), "text");
    try {
      NativeHandle copy = copies.take();
      try {
        return TokenReader.tokens(copy.apply(address -> Native.tokenizerTokenize(address, bytes)));
      } finally {
        copies.give(copy);
      }
    } finally {
      // A call that waits for a copy must not see the tokenizer closed by the cleaner because the
      // JIT no longer needs this object.
      Reference.reachabilityFence(this);
    }
  }

  /** The number of copies the tokenizer has made, the first included (for the tests). */
  int copyCount() {
    return copies.count();
  }

  /** The copies (for the tests). */
  Copies copies() {
    return copies;
  }

  /** Frees the tokenizer and its copies. A second close does nothing. */
  @Override
  public void close() {
    cleanable.clean();
  }

  /**
   * The copies of a tokenizer of the native library. It is what the cleaner closes: it holds the
   * handles, and not the tokenizer.
   */
  static final class Copies {
    private final ReentrantLock lock = new ReentrantLock();
    private final Condition returned = lock.newCondition();
    private final NativeHandle first;
    private final List<NativeHandle> all = new ArrayList<>();
    private final ArrayDeque<NativeHandle> free = new ArrayDeque<>();
    private final int limit;
    private int making;
    private boolean closed;

    Copies(NativeHandle first, int limit) {
      this.first = first;
      this.limit = Math.max(1, limit);
      all.add(first);
      free.push(first);
    }

    /**
     * A copy no other call uses: a free one, a new one below the limit, or the first one another
     * call gives back.
     */
    NativeHandle take() {
      lock.lock();
      try {
        while (true) {
          if (closed) {
            throw closedError();
          }
          NativeHandle copy = free.poll();
          if (copy != null) {
            return copy;
          }
          if (all.size() + making < limit) {
            making++;
            break;
          }
          returned.awaitUninterruptibly();
        }
      } finally {
        lock.unlock();
      }
      // A copy is made outside the lock: it takes a while, and the other calls go on.
      NativeHandle copy = null;
      try {
        copy =
            new NativeHandle(
                first.apply(Native::tokenizerClone), Native::tokenizerFree, "tokenizer");
      } finally {
        lock.lock();
        try {
          making--;
          if (copy == null) {
            returned.signal();
          } else if (closed) {
            copy.close();
          } else {
            all.add(copy);
          }
        } finally {
          lock.unlock();
        }
      }
      if (copy.isClosed()) {
        throw closedError();
      }
      return copy;
    }

    /** Gives back a copy a call took. */
    void give(NativeHandle copy) {
      lock.lock();
      try {
        if (!closed) {
          free.push(copy);
          returned.signal();
        }
      } finally {
        lock.unlock();
      }
    }

    int count() {
      lock.lock();
      try {
        return all.size();
      } finally {
        lock.unlock();
      }
    }

    /**
     * Closes the copies: each is freed now, or when the call that uses it returns. The calls that
     * wait for a copy throw.
     */
    void close() {
      lock.lock();
      try {
        if (closed) {
          return;
        }
        closed = true;
        for (NativeHandle copy : all) {
          copy.close();
        }
        free.clear();
        returned.signalAll();
      } finally {
        lock.unlock();
      }
    }

    private static IllegalStateException closedError() {
      return new IllegalStateException("The tokenizer is closed");
    }
  }
}

package dev.lindera;

import java.lang.ref.Cleaner;
import java.lang.ref.Reference;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.concurrent.locks.Condition;
import java.util.concurrent.locks.ReentrantLock;
import java.util.function.LongFunction;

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
   * A tokenizer of a dictionary that is loaded, with no filter: a builder makes one with filters.
   *
   * @param dictionary the dictionary, which the tokenizer shares: it may be closed after
   * @param options the mode, a user dictionary and the space penalty
   * @return the tokenizer
   * @throws LinderaException the space penalty is not valid
   * @throws IllegalStateException the dictionary or the user dictionary is closed
   */
  public static Tokenizer create(Dictionary dictionary, TokenizerOptions options) {
    Objects.requireNonNull(dictionary, "dictionary");
    Objects.requireNonNull(options, "options");
    int[] mode = options.mode().ints();
    byte[] spacePenalty = Utf8.encode(options.spacePenaltyJson().orElse(""), "spacePenaltyJson");
    UserDictionary userDictionary = options.userDictionary().orElse(null);
    long address =
        dictionary
            .handle()
            .apply(dictionaryAddress ->
                userDictionary == null
                    ? Native.tokenizerNew(dictionaryAddress, mode, 0, spacePenalty)
                    : userDictionary
                        .handle()
                        .apply(userAddress ->
                            Native.tokenizerNew(
                                dictionaryAddress, mode, userAddress, spacePenalty)));
    return new Tokenizer(address);
  }

  /**
   * A tokenizer of a dictionary that is loaded, in the normal mode.
   *
   * @param dictionary the dictionary
   * @return the tokenizer
   */
  public static Tokenizer create(Dictionary dictionary) {
    return create(dictionary, TokenizerOptions.defaults());
  }

  /** Calls the library with a copy of the tokenizer that no other call uses. */
  private <T> T withCopy(LongFunction<T> call) {
    try {
      NativeHandle copy = copies.take();
      try {
        return copy.apply(call);
      } finally {
        copies.give(copy);
      }
    } finally {
      // A call that waits for a copy must not see the tokenizer closed by the cleaner because the
      // JIT no longer needs this object.
      Reference.reachabilityFence(this);
    }
  }

  /**
   * Calls the library with the first tokenizer, which keeps the threads of the batches: the batches
   * of one tokenizer take turns in the library.
   */
  private <T> T withFirst(LongFunction<T> call) {
    try {
      return copies.first().apply(call);
    } finally {
      Reference.reachabilityFence(this);
    }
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
    return TokenReader.tokens(withCopy(address -> Native.tokenizerTokenize(address, bytes)));
  }

  /**
   * The surfaces of the tokens of a text, without the details of the dictionary, which the library
   * then does not read.
   *
   * @param text the text
   * @return the tokens, in a list that cannot be changed
   * @throws IllegalArgumentException the text has a lone surrogate
   * @throws IllegalStateException the tokenizer is closed
   */
  public List<SurfaceToken> tokenizeSurfaces(String text) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(text, "text"), "text");
    return TokenReader.surfaces(
        withCopy(address -> Native.tokenizerTokenizeSurfaces(address, bytes)));
  }

  /**
   * The N best tokenizations of a text, the best first.
   *
   * @param text the text
   * @param n the most results
   * @param options whether the results are unique, and a cost threshold
   * @return the results, in a list that cannot be changed
   * @throws IllegalArgumentException n is not positive, or the text has a lone surrogate
   * @throws IllegalStateException the tokenizer is closed
   */
  public List<NBestResult> tokenizeNBest(String text, int n, NBestOptions options) {
    byte[] bytes = Utf8.encode(Objects.requireNonNull(text, "text"), "text");
    checkN(n);
    Objects.requireNonNull(options, "options");
    return TokenReader.nbest(
        withCopy(address ->
            Native.tokenizerTokenizeNbest(
                address,
                bytes,
                n,
                options.unique(),
                options.costThreshold().isPresent(),
                options.costThreshold().orElse(0))));
  }

  /**
   * The N best tokenizations of a text, with the default settings.
   *
   * @param text the text
   * @param n the most results
   * @return the results
   */
  public List<NBestResult> tokenizeNBest(String text, int n) {
    return tokenizeNBest(text, n, NBestOptions.defaults());
  }

  /**
   * The tokens of several texts, on threads of the library, in the order of the texts.
   *
   * @param texts the texts
   * @param options the number of threads
   * @return the tokens of each text
   * @throws IllegalArgumentException a text has a lone surrogate
   * @throws IllegalStateException the tokenizer is closed
   */
  public List<List<Token>> tokenizeBatch(List<String> texts, BatchOptions options) {
    Batch batch = Batch.of(texts);
    int threads = Objects.requireNonNull(options, "options").maxThreads();
    byte[][] results =
        withFirst(
            address -> Native.tokenizerTokenizeBatch(address, batch.bytes, batch.ends, threads));
    return TokenReader.each(results, texts.size(), TokenReader::tokens);
  }

  /**
   * The tokens of several texts, with the default settings.
   *
   * @param texts the texts
   * @return the tokens of each text
   */
  public List<List<Token>> tokenizeBatch(List<String> texts) {
    return tokenizeBatch(texts, BatchOptions.defaults());
  }

  /**
   * The surfaces of the tokens of several texts, on threads of the library.
   *
   * @param texts the texts
   * @param options the number of threads
   * @return the tokens of each text
   */
  public List<List<SurfaceToken>> tokenizeSurfacesBatch(List<String> texts, BatchOptions options) {
    Batch batch = Batch.of(texts);
    int threads = Objects.requireNonNull(options, "options").maxThreads();
    byte[][] results =
        withFirst(address ->
            Native.tokenizerTokenizeSurfacesBatch(address, batch.bytes, batch.ends, threads));
    return TokenReader.each(results, texts.size(), TokenReader::surfaces);
  }

  /**
   * The surfaces of the tokens of several texts, with the default settings.
   *
   * @param texts the texts
   * @return the tokens of each text
   */
  public List<List<SurfaceToken>> tokenizeSurfacesBatch(List<String> texts) {
    return tokenizeSurfacesBatch(texts, BatchOptions.defaults());
  }

  /**
   * The N best tokenizations of several texts, on threads of the library.
   *
   * @param texts the texts
   * @param n the most results of each text
   * @param nbest whether the results are unique, and a cost threshold
   * @param options the number of threads
   * @return the results of each text
   */
  public List<List<NBestResult>> tokenizeNBestBatch(
      List<String> texts, int n, NBestOptions nbest, BatchOptions options) {
    Batch batch = Batch.of(texts);
    checkN(n);
    Objects.requireNonNull(nbest, "nbest");
    int threads = Objects.requireNonNull(options, "options").maxThreads();
    byte[][] results =
        withFirst(address ->
            Native.tokenizerTokenizeNbestBatch(
                address,
                batch.bytes,
                batch.ends,
                n,
                nbest.unique(),
                nbest.costThreshold().isPresent(),
                nbest.costThreshold().orElse(0),
                threads));
    return TokenReader.each(results, texts.size(), TokenReader::nbest);
  }

  /**
   * The N best tokenizations of several texts, with the default settings.
   *
   * @param texts the texts
   * @param n the most results of each text
   * @return the results of each text
   */
  public List<List<NBestResult>> tokenizeNBestBatch(List<String> texts, int n) {
    return tokenizeNBestBatch(texts, n, NBestOptions.defaults(), BatchOptions.defaults());
  }

  private static void checkN(int n) {
    if (n <= 0) {
      throw new IllegalArgumentException("The number of results must be positive: " + n);
    }
  }

  /** The texts of a batch, as the library takes them: their UTF-8 in one array, and the ends. */
  private record Batch(byte[] bytes, int[] ends) {
    static Batch of(List<String> texts) {
      Objects.requireNonNull(texts, "texts");
      byte[][] each = new byte[texts.size()][];
      long length = 0;
      for (int i = 0; i < each.length; i++) {
        String text = Objects.requireNonNull(texts.get(i), "a text of the batch");
        each[i] = Utf8.encode(text, "text " + i);
        length += each[i].length;
      }
      if (length > Integer.MAX_VALUE - 8) {
        throw new IllegalArgumentException("The texts of the batch take more than 2 GiB of UTF-8");
      }
      byte[] bytes = new byte[(int) length];
      int[] ends = new int[each.length];
      int at = 0;
      for (int i = 0; i < each.length; i++) {
        System.arraycopy(each[i], 0, bytes, at, each[i].length);
        at += each[i].length;
        ends[i] = at;
      }
      return new Batch(bytes, ends);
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

    /** The first tokenizer, which the batches use. */
    NativeHandle first() {
      return first;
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

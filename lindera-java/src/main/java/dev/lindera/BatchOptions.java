package dev.lindera;

/**
 * The settings of the methods that tokenize several texts in one call: the number of threads of the
 * library they run on. Made with {@link #builder}.
 */
public final class BatchOptions {
  private static final BatchOptions DEFAULTS = builder().build();

  private final int maxThreads;

  private BatchOptions(Builder builder) {
    maxThreads = builder.maxThreads;
  }

  /**
   * The default settings: as many threads as the system has processors.
   *
   * @return the settings
   */
  public static BatchOptions defaults() {
    return DEFAULTS;
  }

  /**
   * A builder of settings, with the defaults.
   *
   * @return the builder
   */
  public static Builder builder() {
    return new Builder();
  }

  /**
   * The most threads a batch runs on; 0 for as many as the system has processors.
   *
   * @return the number of threads
   */
  public int maxThreads() {
    return maxThreads;
  }

  /** A builder of {@link BatchOptions}. */
  public static final class Builder {
    private int maxThreads;

    private Builder() {}

    /**
     * The most threads a batch runs on; 0 for as many as the system has processors.
     *
     * @param maxThreads the number of threads
     * @return this builder
     * @throws IllegalArgumentException the number is negative
     */
    public Builder maxThreads(int maxThreads) {
      if (maxThreads < 0) {
        throw new IllegalArgumentException("The number of threads is negative: " + maxThreads);
      }
      this.maxThreads = maxThreads;
      return this;
    }

    /**
     * The settings.
     *
     * @return the settings
     */
    public BatchOptions build() {
      return new BatchOptions(this);
    }
  }
}

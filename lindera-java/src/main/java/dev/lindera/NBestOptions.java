package dev.lindera;

import java.util.OptionalLong;

/**
 * The settings of the N best tokenizations: whether the results must differ in their segmentation,
 * and a cost above which a result is left out. Made with {@link #builder}.
 */
public final class NBestOptions {
  private static final NBestOptions DEFAULTS = builder().build();

  private final boolean unique;
  private final OptionalLong costThreshold;

  private NBestOptions(Builder builder) {
    unique = builder.unique;
    costThreshold = builder.costThreshold;
  }

  /**
   * The default settings: results that may share their segmentation, and no cost threshold.
   *
   * @return the settings
   */
  public static NBestOptions defaults() {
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
   * Whether two results never have the same segmentation (they may differ in their details
   * otherwise).
   *
   * @return whether the results are unique
   */
  public boolean unique() {
    return unique;
  }

  /**
   * The cost above the best one beyond which a result is left out.
   *
   * @return the threshold, or empty for none
   */
  public OptionalLong costThreshold() {
    return costThreshold;
  }

  /** A builder of {@link NBestOptions}. */
  public static final class Builder {
    private boolean unique;
    private OptionalLong costThreshold = OptionalLong.empty();

    private Builder() {}

    /**
     * Whether two results never have the same segmentation.
     *
     * @param unique whether the results are unique
     * @return this builder
     */
    public Builder unique(boolean unique) {
      this.unique = unique;
      return this;
    }

    /**
     * The cost above the best one beyond which a result is left out.
     *
     * @param costThreshold the threshold
     * @return this builder
     */
    public Builder costThreshold(long costThreshold) {
      this.costThreshold = OptionalLong.of(costThreshold);
      return this;
    }

    /**
     * The settings.
     *
     * @return the settings
     */
    public NBestOptions build() {
      return new NBestOptions(this);
    }
  }
}

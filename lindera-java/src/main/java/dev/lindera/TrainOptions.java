package dev.lindera;

import java.util.Objects;
import java.util.Optional;
import java.util.OptionalDouble;
import java.util.OptionalLong;
import org.jspecify.annotations.Nullable;

/**
 * The settings of a training, as the options of {@code lindera dictionary train}. What is not set
 * is the default of the library. Made with {@link #builder}; the values are checked by the library
 * when the training starts.
 */
public final class TrainOptions {
  private static final TrainOptions DEFAULTS = builder().build();

  private final OptionalDouble lambda;
  private final OptionalLong maxIterations;
  private final int maxThreads;
  private final @Nullable Regularization regularization;
  private final OptionalDouble elasticNetL1Ratio;
  private final OptionalDouble eta;

  private TrainOptions(Builder builder) {
    lambda = builder.lambda;
    maxIterations = builder.maxIterations;
    maxThreads = builder.maxThreads;
    regularization = builder.regularization;
    elasticNetL1Ratio = builder.elasticNetL1Ratio;
    eta = builder.eta;
  }

  /**
   * The defaults of the library.
   *
   * @return the settings
   */
  public static TrainOptions defaults() {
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
   * The strength of the regularization ({@code --lambda}).
   *
   * @return the lambda, or empty for the default
   */
  public OptionalDouble lambda() {
    return lambda;
  }

  /**
   * The most iterations of the optimization ({@code --max-iter}).
   *
   * @return the number, or empty for the default
   */
  public OptionalLong maxIterations() {
    return maxIterations;
  }

  /**
   * The number of threads of the training; 0 for as many as the system has processors.
   *
   * @return the number of threads
   */
  public int maxThreads() {
    return maxThreads;
  }

  /**
   * The regularization ({@code --regularization}).
   *
   * @return the regularization, or empty for the default
   */
  public Optional<Regularization> regularization() {
    return Optional.ofNullable(regularization);
  }

  /**
   * The share of L1 in the elastic net, from 0 to 1 ({@code --elastic-net-l1-ratio}).
   *
   * @return the ratio, or empty for the default
   */
  public OptionalDouble elasticNetL1Ratio() {
    return elasticNetL1Ratio;
  }

  /**
   * The tolerance of the convergence of the optimization ({@code --eta}).
   *
   * @return the eta, or empty for the default
   */
  public OptionalDouble eta() {
    return eta;
  }

  /** A builder of {@link TrainOptions}. */
  public static final class Builder {
    private OptionalDouble lambda = OptionalDouble.empty();
    private OptionalLong maxIterations = OptionalLong.empty();
    private int maxThreads;
    private @Nullable Regularization regularization;
    private OptionalDouble elasticNetL1Ratio = OptionalDouble.empty();
    private OptionalDouble eta = OptionalDouble.empty();

    private Builder() {}

    /**
     * The strength of the regularization.
     *
     * @param lambda the lambda
     * @return this builder
     */
    public Builder lambda(double lambda) {
      this.lambda = OptionalDouble.of(lambda);
      return this;
    }

    /**
     * The most iterations of the optimization.
     *
     * @param maxIterations the number
     * @return this builder
     * @throws IllegalArgumentException the number is negative
     */
    public Builder maxIterations(long maxIterations) {
      if (maxIterations < 0) {
        throw new IllegalArgumentException("The most iterations is negative: " + maxIterations);
      }
      this.maxIterations = OptionalLong.of(maxIterations);
      return this;
    }

    /**
     * The number of threads of the training; 0 for as many as the system has processors.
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
     * The regularization.
     *
     * @param regularization the regularization
     * @return this builder
     */
    public Builder regularization(Regularization regularization) {
      this.regularization = Objects.requireNonNull(regularization, "regularization");
      return this;
    }

    /**
     * The share of L1 in the elastic net, from 0 to 1.
     *
     * @param ratio the ratio
     * @return this builder
     */
    public Builder elasticNetL1Ratio(double ratio) {
      this.elasticNetL1Ratio = OptionalDouble.of(ratio);
      return this;
    }

    /**
     * The tolerance of the convergence of the optimization.
     *
     * @param eta the eta
     * @return this builder
     */
    public Builder eta(double eta) {
      this.eta = OptionalDouble.of(eta);
      return this;
    }

    /**
     * The settings.
     *
     * @return the settings
     */
    public TrainOptions build() {
      return new TrainOptions(this);
    }
  }
}

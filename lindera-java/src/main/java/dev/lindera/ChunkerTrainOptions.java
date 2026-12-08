package dev.lindera;

import java.nio.file.Path;
import java.util.Objects;
import java.util.Optional;
import java.util.OptionalDouble;
import java.util.OptionalLong;
import org.jspecify.annotations.Nullable;

/**
 * The settings of the training of the chunker of a dependency model, as the options of {@code
 * lindera dependency train-chunker}. What is not set is the default of the command. Made with
 * {@link #builder}; the values are checked by the library when the training starts.
 */
public final class ChunkerTrainOptions {
  private static final ChunkerTrainOptions DEFAULTS = builder().build();

  private final @Nullable String dictionary;
  private final @Nullable Path template;
  private final @Nullable String columns;
  private final @Nullable Regularization regularization;
  private final OptionalDouble lambda;
  private final OptionalLong maxIterations;
  private final OptionalDouble eta;
  private final int maxThreads;
  private final boolean sentencesOnly;

  private ChunkerTrainOptions(Builder builder) {
    dictionary = builder.dictionary;
    template = builder.template;
    columns = builder.columns;
    regularization = builder.regularization;
    lambda = builder.lambda;
    maxIterations = builder.maxIterations;
    eta = builder.eta;
    maxThreads = builder.maxThreads;
    sentencesOnly = builder.sentencesOnly;
  }

  /**
   * The defaults of the command.
   *
   * @return the settings
   */
  public static ChunkerTrainOptions defaults() {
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
   * The dictionary the model is for ({@code --dictionary-name}): {@code ipadic}, {@code unidic},
   * {@code unidic-cwj} or {@code unidic-csj}, in lower case.
   *
   * @return the name, or empty for {@code ipadic}
   */
  public Optional<String> dictionary() {
    return Optional.ofNullable(dictionary);
  }

  /**
   * A file with the template of the features, in the format of CRF++ ({@code --template}).
   *
   * @return the file, or empty for the template of the dictionary
   */
  public Optional<Path> template() {
    return Optional.ofNullable(template);
  }

  /**
   * The columns the template reads, as {@code surface,pos,cform} ({@code --columns}).
   *
   * @return the columns, or empty for those of the dictionary
   */
  public Optional<String> columns() {
    return Optional.ofNullable(columns);
  }

  /**
   * The regularization ({@code --regularization}): {@link Regularization#L1} or {@link
   * Regularization#L2}.
   *
   * @return the regularization, or empty for L1
   */
  public Optional<Regularization> regularization() {
    return Optional.ofNullable(regularization);
  }

  /**
   * The strength of the regularization ({@code --lambda}).
   *
   * @return the lambda, or empty for the one of the dictionary (0.5, and 0.25 with UniDic)
   */
  public OptionalDouble lambda() {
    return lambda;
  }

  /**
   * The most iterations of the optimization ({@code --max-iterations}).
   *
   * @return the number, or empty for 1000
   */
  public OptionalLong maxIterations() {
    return maxIterations;
  }

  /**
   * The tolerance of the convergence of the optimization ({@code --eta}).
   *
   * @return the eta, or empty for 0.00005
   */
  public OptionalDouble eta() {
    return eta;
  }

  /**
   * The number of threads of the training; 0 for as many as the system has processors. The model
   * does not depend on it.
   *
   * @return the number of threads
   */
  public int maxThreads() {
    return maxThreads;
  }

  /**
   * Whether the training reads the sentences alone, without the texts made from them ({@code
   * --sentences-only}).
   *
   * @return whether it does
   */
  public boolean sentencesOnly() {
    return sentencesOnly;
  }

  /** A builder of {@link ChunkerTrainOptions}. */
  public static final class Builder {
    private @Nullable String dictionary;
    private @Nullable Path template;
    private @Nullable String columns;
    private @Nullable Regularization regularization;
    private OptionalDouble lambda = OptionalDouble.empty();
    private OptionalLong maxIterations = OptionalLong.empty();
    private OptionalDouble eta = OptionalDouble.empty();
    private int maxThreads;
    private boolean sentencesOnly;

    private Builder() {}

    /**
     * The dictionary the model is for.
     *
     * @param dictionary the name
     * @return this builder
     */
    public Builder dictionary(String dictionary) {
      this.dictionary = Objects.requireNonNull(dictionary, "dictionary");
      return this;
    }

    /**
     * A file with the template of the features.
     *
     * @param template the file
     * @return this builder
     */
    public Builder template(Path template) {
      this.template = Objects.requireNonNull(template, "template");
      return this;
    }

    /**
     * The columns the template reads.
     *
     * @param columns the columns
     * @return this builder
     */
    public Builder columns(String columns) {
      this.columns = Objects.requireNonNull(columns, "columns");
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
     * Whether the training reads the sentences alone.
     *
     * @param sentencesOnly whether it does
     * @return this builder
     */
    public Builder sentencesOnly(boolean sentencesOnly) {
      this.sentencesOnly = sentencesOnly;
      return this;
    }

    /**
     * The settings.
     *
     * @return the settings
     */
    public ChunkerTrainOptions build() {
      return new ChunkerTrainOptions(this);
    }
  }
}

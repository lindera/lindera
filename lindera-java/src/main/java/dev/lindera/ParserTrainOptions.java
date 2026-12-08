package dev.lindera;

import java.nio.file.Path;
import java.util.Objects;
import java.util.Optional;
import java.util.OptionalDouble;
import java.util.OptionalInt;
import java.util.OptionalLong;
import org.jspecify.annotations.Nullable;

/**
 * The settings of the training of the parser of a dependency model, as the options of {@code
 * lindera dependency train-parser}. What is not set is the default of the command. Made with {@link
 * #builder}; the values are checked by the library when the training starts.
 */
public final class ParserTrainOptions {
  private static final ParserTrainOptions DEFAULTS = builder().build();

  private final @Nullable Path chunker;
  private final @Nullable String dictionary;
  private final @Nullable String features;
  private final @Nullable ParserAlgorithm algorithm;
  private final OptionalDouble cost;
  private final OptionalInt iterations;
  private final boolean averaged;
  private final @Nullable ParserPairs pairs;
  private final OptionalInt minSupport;
  private final OptionalInt bits;
  private final OptionalInt minCount;
  private final OptionalDouble pairThreshold;
  private final @Nullable ParserQuantization quantization;
  private final OptionalLong seed;

  private ParserTrainOptions(Builder builder) {
    chunker = builder.chunker;
    dictionary = builder.dictionary;
    features = builder.features;
    algorithm = builder.algorithm;
    cost = builder.cost;
    iterations = builder.iterations;
    averaged = builder.averaged;
    pairs = builder.pairs;
    minSupport = builder.minSupport;
    bits = builder.bits;
    minCount = builder.minCount;
    pairThreshold = builder.pairThreshold;
    quantization = builder.quantization;
    seed = builder.seed;
  }

  /**
   * The defaults of the command.
   *
   * @return the settings
   */
  public static ParserTrainOptions defaults() {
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
   * The model file of a chunker for the same dictionary, which the model file the training writes
   * starts from ({@code --chunker}).
   *
   * @return the file, or empty for a model file with the parser alone
   */
  public Optional<Path> chunker() {
    return Optional.ofNullable(chunker);
  }

  /**
   * The dictionary the model is for ({@code --dictionary-name}), as for the chunker.
   *
   * @return the name, or empty for {@code ipadic}
   */
  public Optional<String> dictionary() {
    return Optional.ofNullable(dictionary);
  }

  /**
   * The groups of features, separated by commas ({@code --features}).
   *
   * @return the groups, or empty for every group but {@code agree}
   */
  public Optional<String> features() {
    return Optional.ofNullable(features);
  }

  /**
   * The algorithm ({@code --algorithm}).
   *
   * @return the algorithm, or empty for {@link ParserAlgorithm#DUAL_COORDINATE_DESCENT}
   */
  public Optional<ParserAlgorithm> algorithm() {
    return Optional.ofNullable(algorithm);
  }

  /**
   * The most one training decision adds to the weights ({@code --cost}).
   *
   * @return the cost, or empty for the one of the algorithm (0.0015 for dual coordinate descent,
   *     0.001 for passive-aggressive training)
   */
  public OptionalDouble cost() {
    return cost;
  }

  /**
   * For passive-aggressive training, the passes over the training decisions ({@code --iterations}).
   *
   * @return the number, or empty for 10
   */
  public OptionalInt iterations() {
    return iterations;
  }

  /**
   * For passive-aggressive training, whether the weights are averaged after every decision ({@code
   * --averaged}).
   *
   * @return whether they are
   */
  public boolean averaged() {
    return averaged;
  }

  /**
   * The table of the weights of the pairs of features ({@code --pairs}).
   *
   * @return the table, or empty for {@link ParserPairs#HASHED}
   */
  public Optional<ParserPairs> pairs() {
    return Optional.ofNullable(pairs);
  }

  /**
   * For {@link ParserPairs#EXACT}, the training decisions a pair has to be in to get a weight
   * ({@code --min-support}).
   *
   * @return the number, or empty for 1
   */
  public OptionalInt minSupport() {
    return minSupport;
  }

  /**
   * For {@link ParserPairs#HASHED}, the bits of the table, which has 2^bits weights ({@code
   * --bits}).
   *
   * @return the number, or empty for 22
   */
  public OptionalInt bits() {
    return bits;
  }

  /**
   * The training decisions a feature has to be in to be used ({@code --min-count}).
   *
   * @return the number, or empty for 1
   */
  public OptionalInt minCount() {
    return minCount;
  }

  /**
   * For {@link ParserPairs#EXACT}, a pair whose weight is closer to 0 is left out ({@code
   * --pair-threshold}).
   *
   * @return the threshold, or empty for 0
   */
  public OptionalDouble pairThreshold() {
    return pairThreshold;
  }

  /**
   * How the weights are written in the model file ({@code --quantization}).
   *
   * @return the quantization, or empty for {@link ParserQuantization#I8}
   */
  public Optional<ParserQuantization> quantization() {
    return Optional.ofNullable(quantization);
  }

  /**
   * For dual coordinate descent, the seed of the order of the training decisions ({@code --seed}).
   *
   * @return the seed, or empty for 1
   */
  public OptionalLong seed() {
    return seed;
  }

  /** A builder of {@link ParserTrainOptions}. */
  public static final class Builder {
    private @Nullable Path chunker;
    private @Nullable String dictionary;
    private @Nullable String features;
    private @Nullable ParserAlgorithm algorithm;
    private OptionalDouble cost = OptionalDouble.empty();
    private OptionalInt iterations = OptionalInt.empty();
    private boolean averaged;
    private @Nullable ParserPairs pairs;
    private OptionalInt minSupport = OptionalInt.empty();
    private OptionalInt bits = OptionalInt.empty();
    private OptionalInt minCount = OptionalInt.empty();
    private OptionalDouble pairThreshold = OptionalDouble.empty();
    private @Nullable ParserQuantization quantization;
    private OptionalLong seed = OptionalLong.empty();

    private Builder() {}

    /** A count that is not negative, or an {@link IllegalArgumentException}. */
    private static OptionalInt count(String what, int value) {
      if (value < 0) {
        throw new IllegalArgumentException("The " + what + " is negative: " + value);
      }
      return OptionalInt.of(value);
    }

    /**
     * The model file of a chunker for the same dictionary.
     *
     * @param chunker the file
     * @return this builder
     */
    public Builder chunker(Path chunker) {
      this.chunker = Objects.requireNonNull(chunker, "chunker");
      return this;
    }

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
     * The groups of features.
     *
     * @param features the groups, separated by commas
     * @return this builder
     */
    public Builder features(String features) {
      this.features = Objects.requireNonNull(features, "features");
      return this;
    }

    /**
     * The algorithm.
     *
     * @param algorithm the algorithm
     * @return this builder
     */
    public Builder algorithm(ParserAlgorithm algorithm) {
      this.algorithm = Objects.requireNonNull(algorithm, "algorithm");
      return this;
    }

    /**
     * The most one training decision adds to the weights.
     *
     * @param cost the cost
     * @return this builder
     */
    public Builder cost(double cost) {
      this.cost = OptionalDouble.of(cost);
      return this;
    }

    /**
     * For passive-aggressive training, the passes over the training decisions.
     *
     * @param iterations the number
     * @return this builder
     * @throws IllegalArgumentException the number is negative
     */
    public Builder iterations(int iterations) {
      this.iterations = count("number of passes", iterations);
      return this;
    }

    /**
     * For passive-aggressive training, whether the weights are averaged.
     *
     * @param averaged whether they are
     * @return this builder
     */
    public Builder averaged(boolean averaged) {
      this.averaged = averaged;
      return this;
    }

    /**
     * The table of the weights of the pairs of features.
     *
     * @param pairs the table
     * @return this builder
     */
    public Builder pairs(ParserPairs pairs) {
      this.pairs = Objects.requireNonNull(pairs, "pairs");
      return this;
    }

    /**
     * For {@link ParserPairs#EXACT}, the training decisions a pair has to be in.
     *
     * @param minSupport the number
     * @return this builder
     * @throws IllegalArgumentException the number is negative
     */
    public Builder minSupport(int minSupport) {
      this.minSupport = count("support of a pair", minSupport);
      return this;
    }

    /**
     * For {@link ParserPairs#HASHED}, the bits of the table.
     *
     * @param bits the number, 1 to 30
     * @return this builder
     * @throws IllegalArgumentException the number is negative
     */
    public Builder bits(int bits) {
      this.bits = count("number of bits", bits);
      return this;
    }

    /**
     * The training decisions a feature has to be in to be used.
     *
     * @param minCount the number
     * @return this builder
     * @throws IllegalArgumentException the number is negative
     */
    public Builder minCount(int minCount) {
      this.minCount = count("count of a feature", minCount);
      return this;
    }

    /**
     * For {@link ParserPairs#EXACT}, the threshold under which a pair is left out.
     *
     * @param pairThreshold the threshold
     * @return this builder
     */
    public Builder pairThreshold(double pairThreshold) {
      this.pairThreshold = OptionalDouble.of(pairThreshold);
      return this;
    }

    /**
     * How the weights are written in the model file.
     *
     * @param quantization the quantization
     * @return this builder
     */
    public Builder quantization(ParserQuantization quantization) {
      this.quantization = Objects.requireNonNull(quantization, "quantization");
      return this;
    }

    /**
     * For dual coordinate descent, the seed of the order of the training decisions.
     *
     * @param seed the seed
     * @return this builder
     * @throws IllegalArgumentException the seed is negative
     */
    public Builder seed(long seed) {
      if (seed < 0) {
        throw new IllegalArgumentException("The seed is negative: " + seed);
      }
      this.seed = OptionalLong.of(seed);
      return this;
    }

    /**
     * The settings.
     *
     * @return the settings
     */
    public ParserTrainOptions build() {
      return new ParserTrainOptions(this);
    }
  }
}

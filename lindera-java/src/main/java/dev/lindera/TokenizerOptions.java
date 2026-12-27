package dev.lindera;

import java.util.Map;
import java.util.Objects;
import java.util.Optional;
import org.jspecify.annotations.Nullable;

/**
 * The settings of {@link Tokenizer#create}: the mode, a user dictionary and the space penalty. What
 * is not set is what the library does by default. Made with {@link #builder}, so that a setting can
 * be added later without breaking the programs that use the others.
 */
public final class TokenizerOptions {
  private static final TokenizerOptions DEFAULTS = builder().build();

  private final Mode mode;
  private final @Nullable UserDictionary userDictionary;
  private final @Nullable String spacePenaltyJson;

  private TokenizerOptions(Builder builder) {
    mode = builder.mode;
    userDictionary = builder.userDictionary;
    spacePenaltyJson = builder.spacePenaltyJson;
  }

  /**
   * The default settings: the normal mode, no user dictionary, the default space penalty.
   *
   * @return the settings
   */
  public static TokenizerOptions defaults() {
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
   * The mode.
   *
   * @return the mode
   */
  public Mode mode() {
    return mode;
  }

  /**
   * The user dictionary.
   *
   * @return the user dictionary, or empty for none
   */
  public Optional<UserDictionary> userDictionary() {
    return Optional.ofNullable(userDictionary);
  }

  /**
   * The space penalty, as JSON.
   *
   * @return the space penalty, or empty for the default
   */
  public Optional<String> spacePenaltyJson() {
    return Optional.ofNullable(spacePenaltyJson);
  }

  /** A builder of {@link TokenizerOptions}. */
  public static final class Builder {
    private Mode mode = Mode.NORMAL;
    private @Nullable UserDictionary userDictionary;
    private @Nullable String spacePenaltyJson;

    private Builder() {}

    /**
     * The mode.
     *
     * @param mode the mode
     * @return this builder
     */
    public Builder mode(Mode mode) {
      this.mode = Objects.requireNonNull(mode, "mode");
      return this;
    }

    /**
     * A user dictionary, which the tokenizer copies: it may be closed after.
     *
     * @param userDictionary the user dictionary, or null for none
     * @return this builder
     */
    public Builder userDictionary(@Nullable UserDictionary userDictionary) {
      this.userDictionary = userDictionary;
      return this;
    }

    /**
     * The space penalty, as {@link TokenizerBuilder#setSpacePenaltyJson} takes it.
     *
     * @param spacePenaltyJson the space penalty, or null for the default
     * @return this builder
     */
    public Builder spacePenaltyJson(@Nullable String spacePenaltyJson) {
      this.spacePenaltyJson = spacePenaltyJson;
      return this;
    }

    /**
     * Whether the space penalty applies, as {@link TokenizerBuilder#setSpacePenalty(boolean)} takes
     * it. The space penalty that is set last counts, as JSON or as values.
     *
     * @param enabled whether it applies
     * @return this builder
     */
    public Builder spacePenalty(boolean enabled) {
      return spacePenaltyJson(String.valueOf(enabled));
    }

    /**
     * The rules of the space penalty, as {@link TokenizerBuilder#setSpacePenalty(Map)} takes them.
     * The space penalty that is set last counts, as JSON or as values.
     *
     * @param penalty the rules, or null for the default
     * @return this builder
     * @throws IllegalArgumentException a value has no JSON
     */
    public Builder spacePenalty(@Nullable Map<String, ?> penalty) {
      return spacePenaltyJson(penalty == null ? null : JsonWriter.text(penalty, "penalty"));
    }

    /**
     * The settings.
     *
     * @return the settings
     */
    public TokenizerOptions build() {
      return new TokenizerOptions(this);
    }
  }
}

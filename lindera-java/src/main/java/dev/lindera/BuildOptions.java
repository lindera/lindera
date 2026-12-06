package dev.lindera;

import java.nio.file.Path;
import java.util.Objects;
import java.util.Optional;
import org.jspecify.annotations.Nullable;

/**
 * The settings of {@link DictionaryBuilder#build}: a file of the frequencies of the context ids, by
 * which the builder numbers them. Made with {@link #builder}.
 */
public final class BuildOptions {
  private static final BuildOptions DEFAULTS = builder().build();

  private final @Nullable Path contextIdFreqFile;

  private BuildOptions(Builder builder) {
    contextIdFreqFile = builder.contextIdFreqFile;
  }

  /**
   * The default settings: no file of frequencies.
   *
   * @return the settings
   */
  public static BuildOptions defaults() {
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
   * The file of the frequencies of the context ids.
   *
   * @return the file, or empty for none
   */
  public Optional<Path> contextIdFreqFile() {
    return Optional.ofNullable(contextIdFreqFile);
  }

  /** A builder of {@link BuildOptions}. */
  public static final class Builder {
    private @Nullable Path contextIdFreqFile;

    private Builder() {}

    /**
     * The file of the frequencies of the context ids, as {@code lindera dictionary build
     * --context-id-freq-file} takes it.
     *
     * @param file the file, or null for none
     * @return this builder
     */
    public Builder contextIdFreqFile(@Nullable Path file) {
      this.contextIdFreqFile = file;
      return this;
    }

    /**
     * The settings.
     *
     * @return the settings
     */
    public BuildOptions build() {
      return new BuildOptions(this);
    }
  }

  /** The file as the native library takes it: empty for none. */
  String contextIdFreqFileArgument() {
    return contextIdFreqFile == null ? "" : Objects.requireNonNull(contextIdFreqFile).toString();
  }
}

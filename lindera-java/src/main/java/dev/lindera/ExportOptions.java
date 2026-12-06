package dev.lindera;

import java.nio.file.Path;
import java.util.Optional;
import org.jspecify.annotations.Nullable;

/**
 * The settings of {@link Trainer#exportModel}: a metadata file to write with the source files. Made
 * with {@link #builder}.
 */
public final class ExportOptions {
  private static final ExportOptions DEFAULTS = builder().build();

  private final @Nullable Path metadataFile;

  private ExportOptions(Builder builder) {
    metadataFile = builder.metadataFile;
  }

  /**
   * The default settings: no metadata file.
   *
   * @return the settings
   */
  public static ExportOptions defaults() {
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
   * The metadata file the export completes and writes as {@code metadata.json}.
   *
   * @return the file, or empty for none
   */
  public Optional<Path> metadataFile() {
    return Optional.ofNullable(metadataFile);
  }

  /** A builder of {@link ExportOptions}. */
  public static final class Builder {
    private @Nullable Path metadataFile;

    private Builder() {}

    /**
     * A metadata file the export completes and writes as {@code metadata.json}.
     *
     * @param metadataFile the file, or null for none
     * @return this builder
     */
    public Builder metadataFile(@Nullable Path metadataFile) {
      this.metadataFile = metadataFile;
      return this;
    }

    /**
     * The settings.
     *
     * @return the settings
     */
    public ExportOptions build() {
      return new ExportOptions(this);
    }
  }
}

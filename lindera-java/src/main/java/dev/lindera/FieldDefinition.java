package dev.lindera;

import java.util.Objects;
import org.jspecify.annotations.Nullable;

/**
 * A field of the records of a dictionary, as its schema defines it.
 *
 * @param index the index of the field in a record, from 0
 * @param name the name of the field
 * @param type the type of the field
 * @param description what the field holds, or null when the schema does not say
 */
public record FieldDefinition(
    int index, String name, FieldType type, @Nullable String description) {
  /** Checks the components. */
  public FieldDefinition {
    Objects.requireNonNull(name, "name");
    Objects.requireNonNull(type, "type");
  }
}

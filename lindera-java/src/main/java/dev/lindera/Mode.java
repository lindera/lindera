package dev.lindera;

import java.util.Objects;
import java.util.Optional;
import org.jspecify.annotations.Nullable;

/**
 * The mode of the segmenter: {@link #NORMAL}, which reads the words of the dictionary as they are,
 * or the decompose mode, which splits long words with a {@link Penalty}. A mode is a value.
 */
public final class Mode {
  /** The normal mode. */
  public static final Mode NORMAL = new Mode(null);

  /** The decompose mode with the default penalty. */
  public static final Mode DECOMPOSE = new Mode(Penalty.defaults());

  /** The penalty of the decompose mode, or null for the normal mode. */
  private final @Nullable Penalty penalty;

  private Mode(@Nullable Penalty penalty) {
    this.penalty = penalty;
  }

  /**
   * The decompose mode with a penalty.
   *
   * @param penalty the penalty
   * @return the mode
   */
  public static Mode decomposeWith(Penalty penalty) {
    return new Mode(Objects.requireNonNull(penalty, "penalty"));
  }

  /**
   * The mode of a name, {@code normal} or {@code decompose}, as the configuration file writes it.
   *
   * @param name the name
   * @return the mode
   * @throws LinderaException the name is of no mode
   */
  public static Mode parse(String name) {
    int[] ints = Native.modeParse(Utf8.encode(Objects.requireNonNull(name, "name"), "name"));
    return ints[0] == 0 ? NORMAL : decomposeWith(new Penalty(ints[1], ints[2], ints[3], ints[4]));
  }

  /**
   * Whether the mode decomposes.
   *
   * @return whether it is the decompose mode
   */
  public boolean isDecompose() {
    return penalty != null;
  }

  /**
   * The penalty of the decompose mode; empty for the normal mode.
   *
   * @return the penalty
   */
  public Optional<Penalty> penalty() {
    return Optional.ofNullable(penalty);
  }

  /** The mode as five numbers, for the native library. */
  int[] ints() {
    Penalty p = penalty;
    if (p == null) {
      return new int[] {0, 0, 0, 0, 0};
    }
    return new int[] {
      1,
      p.kanjiPenaltyLengthThreshold(),
      p.kanjiPenaltyLengthPenalty(),
      p.otherPenaltyLengthThreshold(),
      p.otherPenaltyLengthPenalty()
    };
  }

  /** The name of the mode, {@code normal} or {@code decompose}. */
  @Override
  public String toString() {
    return penalty == null ? "normal" : "decompose";
  }

  /** Two modes are equal when both are normal, or both decompose with equal penalties. */
  @Override
  public boolean equals(@Nullable Object other) {
    return other instanceof Mode mode && Objects.equals(penalty, mode.penalty);
  }

  @Override
  public int hashCode() {
    return Objects.hashCode(penalty);
  }
}

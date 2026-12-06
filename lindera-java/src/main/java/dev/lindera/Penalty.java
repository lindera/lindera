package dev.lindera;

/**
 * The penalty of the decompose mode: a word longer than a threshold costs more, so that the
 * segmenter prefers to split it into shorter words.
 *
 * @param kanjiPenaltyLengthThreshold the length from which a word of kanji costs more
 * @param kanjiPenaltyLengthPenalty what each character beyond it costs
 * @param otherPenaltyLengthThreshold the length from which another word costs more
 * @param otherPenaltyLengthPenalty what each character beyond it costs
 */
public record Penalty(
    int kanjiPenaltyLengthThreshold,
    int kanjiPenaltyLengthPenalty,
    int otherPenaltyLengthThreshold,
    int otherPenaltyLengthPenalty) {
  /**
   * Checks the thresholds.
   *
   * @throws IllegalArgumentException a threshold is negative
   */
  public Penalty {
    if (kanjiPenaltyLengthThreshold < 0 || otherPenaltyLengthThreshold < 0) {
      throw new IllegalArgumentException(
          "A threshold of the penalty is negative: "
              + kanjiPenaltyLengthThreshold
              + ", "
              + otherPenaltyLengthThreshold);
    }
  }

  /**
   * The penalty of the decompose mode when none is given, which the library defines.
   *
   * @return the default penalty
   */
  public static Penalty defaults() {
    int[] ints = Native.penaltyDefault();
    return new Penalty(ints[0], ints[1], ints[2], ints[3]);
  }
}

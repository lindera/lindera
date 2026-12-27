package dev.lindera;

/**
 * What a character filter made of a text ({@link CharacterFilter#apply}): the filtered text, and
 * where its offsets are in the text before the filter. It holds nothing of the native library.
 *
 * <p>After several character filters, correct an offset with the text of the last one first.
 */
public final class FilteredText {
  private final String text;

  /**
   * How the offsets are corrected: from each of these offsets of the filtered text on, by one
   * difference. The first is 0, and they increase.
   */
  private final int[] offsets;

  /** Where each of the offsets is in the text before the filter, for the start of a token. */
  private final int[] starts;

  /** Where each of the offsets is in the text before the filter, for the end of a token. */
  private final int[] ends;

  FilteredText(String text, int[] offsets, int[] starts, int[] ends) {
    this.text = text;
    this.offsets = offsets;
    this.starts = starts;
    this.ends = ends;
  }

  /**
   * The filtered text.
   *
   * @return the text
   */
  public String text() {
    return text;
  }

  /**
   * Where an offset of the filtered text is in the text before the filter, as a tokenizer with the
   * filter corrects the {@link Token#start} of its tokens. Both are indexes of Java strings (UTF-16
   * code units).
   *
   * <p>An offset between the characters the filter wrote for one character is the start of that
   * character; {@link #correctEndOffset} gives its end, and the same as this method for every other
   * offset.
   *
   * @param offset the offset; a negative one is taken as 0, and one past the end of the filtered
   *     text as its end
   * @return the offset in the text before the filter
   */
  public int correctOffset(int offset) {
    return correct(offset, starts);
  }

  /**
   * Where the end of a token of the filtered text is in the text before the filter, as a tokenizer
   * with the filter corrects the {@link Token#end} of its tokens.
   *
   * <p>It differs from {@link #correctOffset} only for an offset between the characters the filter
   * wrote for one character, which is the end of that character.
   *
   * @param offset the offset; a negative one is taken as 0, and one past the end of the filtered
   *     text as its end
   * @return the offset in the text before the filter
   */
  public int correctEndOffset(int offset) {
    return correct(offset, ends);
  }

  private int correct(int offset, int[] corrected) {
    int at = Math.max(0, Math.min(offset, text.length()));
    // The last correction whose offset is not greater; the first has the offset 0.
    int low = 0;
    int high = offsets.length;
    while (high - low > 1) {
      int middle = (low + high) >>> 1;
      if (offsets[middle] <= at) {
        low = middle;
      } else {
        high = middle;
      }
    }
    return corrected[low] + (at - offsets[low]);
  }

  /** The filtered text. */
  @Override
  public String toString() {
    return text;
  }
}

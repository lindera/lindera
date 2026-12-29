/// This module defines character filters and utilities for handling text transformations
/// in the Lindera library. It includes various character filters such as Japanese iteration
/// mark filter, mapping filter, regex filter, and unicode normalization filter. The module
/// also provides functionality to load character filters from configuration values or CLI flags,
/// and utilities to manage text offsets during transformations.
///
/// # Offset Mapping System
///
/// The offset mapping system tracks how character positions change during text filtering,
/// allowing accurate mapping between filtered text positions and original text positions.
/// This is essential for maintaining correct token byte offsets in tokenization.
///
/// ## How Offset Mapping Works
///
/// When text is transformed by character filters, each transformation is recorded as a
/// `Transformation` that captures:
/// - Original text byte range (before filtering)  
/// - Filtered text byte range (after filtering)
///
/// ### Example: "１０㍑" → "10リットル"
///
/// ```text
/// Original:  "１０㍑"
/// Positions:  0-3  3-6  6-9     (byte positions)
///              ↓    ↓    ↓
/// Filtered:  "10リットル"  
/// Positions:  0-1  1-2  2-14    (byte positions)
/// ```
///
/// This creates three transformations:
/// 1. "１" (0-3) → "1" (0-1)
/// 2. "０" (3-6) → "0" (1-2)
/// 3. "㍑" (6-9) → "リットル" (2-14)
///
/// ### Position Correction
///
/// To map a filtered text position back to the original:
/// 1. Find which transformation range contains the position
/// 2. Calculate the corresponding position in the original text
/// 3. Return the original text position
///
/// ```rust
/// # use lindera_analysis::character_filter::{OffsetMapping, Transformation};
/// # let mut mapping = OffsetMapping::new();
/// # mapping.add_transformation(Transformation::new(0, 3, 0, 1));
/// # mapping.add_transformation(Transformation::new(3, 6, 1, 2));
/// # mapping.add_transformation(Transformation::new(6, 9, 2, 14));
/// # let text = "10リットル";
/// // "リットル" is the bytes 2 to 14 of the filtered text, and "㍑" the
/// // bytes 6 to 9 of the original text.
/// assert_eq!(mapping.correct_start_offset(2, text.len()), 6);
/// assert_eq!(mapping.correct_end_offset(14, text.len()), 9);
/// ```
///
/// Where a filter deleted characters, one position in the filtered text stands
/// for two in the original text: the one before the deleted characters, where a
/// token ends, and the one after them, where the next token starts. So the start
/// and the end of a token are corrected by two methods:
///
/// ```rust
/// # use lindera_analysis::character_filter::CharacterFilter;
/// # use lindera_analysis::character_filter::regex::RegexCharacterFilter;
/// # fn main() -> lindera_segmenter::LinderaResult<()> {
/// let original = "<b>東京</b>都";
/// let mut text = original.to_string();
/// let mapping = RegexCharacterFilter::new("</?b>", "")?.apply(&mut text)?;
/// assert_eq!(text, "東京都");
///
/// // The position 6 is the end of "東京" and the start of "都".
/// let end = mapping.correct_end_offset(6, text.len());
/// let start = mapping.correct_start_offset(6, text.len());
/// assert_eq!(&original[end..start], "</b>");
/// # Ok(())
/// # }
/// ```
///
/// This ensures that tokenizer can provide accurate byte offsets relative to the original
/// input text, even after multiple character transformations.
///
/// # Modules
/// - `japanese_iteration_mark`: Contains the Japanese iteration mark character filter.
/// - `mapping`: Contains the mapping character filter.
/// - `regex`: Contains the regex character filter.
/// - `unicode_normalize`: Contains the unicode normalization character filter.
///
/// # Traits
/// - `CharacterFilter`: A trait for character filters that can be applied to text.
/// - `CharacterFilterClone`: A trait for cloning character filters.
///
/// # Structs
/// - `BoxCharacterFilter`: A boxed character filter that implements `Deref` to `CharacterFilter`.
/// - `CharacterFilterLoader`: A loader for character filters from configuration values or CLI flags.
/// - `OffsetMapping`: A modern structure for tracking position changes during text filtering.
/// - `Transformation`: A record of text transformation with original and filtered positions.
///
/// # Functions
/// No public utility functions are exposed, as all offset management is handled through OffsetMapping.
pub mod japanese_iteration_mark;
pub mod mapping;
pub mod regex;
pub mod unicode_normalize;

use std::ops::Deref;

use serde_json::Value;

use crate::character_filter::japanese_iteration_mark::{
    JAPANESE_ITERATION_MARK_CHARACTER_FILTER_NAME, JapaneseIterationMarkCharacterFilter,
};
use crate::character_filter::mapping::{MAPPING_CHARACTER_FILTER_NAME, MappingCharacterFilter};
use crate::character_filter::regex::{REGEX_CHARACTER_FILTER_NAME, RegexCharacterFilter};
use crate::character_filter::unicode_normalize::{
    UNICODE_NORMALIZE_CHARACTER_FILTER_NAME, UnicodeNormalizeCharacterFilter,
};
use crate::parse_cli_flag;
use lindera_segmenter::LinderaResult;
use lindera_segmenter::error::LinderaErrorKind;

/// A transformation record for offset mapping between original and filtered text.
///
/// This structure captures a single text transformation, recording how a specific
/// segment of the original text maps to a segment in the filtered text.
///
/// # Example
///
/// For the transformation "㍑" → "リットル":
/// ```rust
/// # use lindera_analysis::character_filter::Transformation;
/// let transformation = Transformation::new(
///     6, 9,    // original: "㍑" at bytes 6-9
///     2, 14    // filtered: "リットル" at bytes 2-14  
/// );
/// ```
///
/// This allows precise mapping between any position in the filtered text
/// back to the corresponding position in the original text.
#[derive(Debug, Clone, PartialEq)]
pub struct Transformation {
    /// Start position in the original text (in bytes)
    pub original_start: usize,
    /// End position in the original text (in bytes)
    pub original_end: usize,
    /// Start position in the filtered text (in bytes)
    pub filtered_start: usize,
    /// End position in the filtered text (in bytes)
    pub filtered_end: usize,
}

impl Transformation {
    pub fn new(
        original_start: usize,
        original_end: usize,
        filtered_start: usize,
        filtered_end: usize,
    ) -> Self {
        Self {
            original_start,
            original_end,
            filtered_start,
            filtered_end,
        }
    }

    /// Where a position inside the filtered range is in the original range.
    ///
    /// # Arguments
    ///
    /// * `offset` - Byte position in the filtered text, in the filtered range
    ///   or at one of its ends.
    ///
    /// # Returns
    ///
    /// The position as far into the original range as `offset` is into the
    /// filtered range, in proportion to their lengths. When one of the ranges
    /// is empty, it is the start of the original range.
    fn original_offset(&self, offset: usize) -> usize {
        let original_len = self.original_end - self.original_start;
        let filtered_len = self.filtered_end - self.filtered_start;
        if original_len == 0 || filtered_len == 0 {
            return self.original_start;
        }
        let ratio = (offset - self.filtered_start) as f64 / filtered_len as f64;
        self.original_start + (ratio * original_len as f64).round() as usize
    }
}

/// Offset mapping structure for tracking position changes during text filtering.
///
/// This structure maintains a list of all text transformations that occurred during
/// character filtering, enabling accurate position mapping between filtered and original text.
///
/// # Usage Pattern
///
/// 1. **Record transformations** during filtering:
/// ```rust
/// # use lindera_analysis::character_filter::{OffsetMapping, Transformation};
/// let mut mapping = OffsetMapping::new();
/// // When "㍑" → "リットル" transformation occurs:
/// mapping.add_transformation(Transformation::new(6, 9, 2, 14));
/// ```
///
/// 2. **Correct positions** from filtered to original:
/// ```rust,no_run
/// # use lindera_analysis::character_filter::OffsetMapping;
/// # let mapping = OffsetMapping::new();
/// # let filtered_pos = 0;
/// # let text = String::new();
/// let original_start = mapping.correct_start_offset(filtered_pos, text.len());
/// let original_end = mapping.correct_end_offset(filtered_pos, text.len());
/// ```
///
/// # Multi-Filter Support
///
/// When multiple character filters are applied, their mappings are composed:
/// ```rust,no_run
/// # use lindera_analysis::character_filter::OffsetMapping;
/// # let mapping1 = OffsetMapping::new();
/// # let mapping2 = OffsetMapping::new();
/// let combined_mapping = mapping1.compose(mapping2);
/// ```
///
/// This ensures accurate position tracking through complex filter chains.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OffsetMapping {
    /// List of transformations applied to the text
    pub transformations: Vec<Transformation>,
    /// Cumulative `(original_len - filtered_len)` diff after each
    /// transformation, i.e. `cumulative_diffs[i]` is the sum of diffs for
    /// `transformations[0..=i]`. Kept in sync with `transformations` by
    /// `add_transformation`/`with_transformations`/`compose`, and used by
    /// the corrections to answer in O(log n) instead of rescanning the full
    /// transformation list.
    cumulative_diffs: Vec<i64>,
}

/// Compute the cumulative diff sums for a transformation list, in the same
/// order as `OffsetMapping::cumulative_diffs`.
fn compute_cumulative_diffs(transformations: &[Transformation]) -> Vec<i64> {
    let mut cumulative_diffs = Vec::with_capacity(transformations.len());
    let mut cumulative = 0i64;
    for t in transformations {
        let original_len = (t.original_end - t.original_start) as i64;
        let filtered_len = (t.filtered_end - t.filtered_start) as i64;
        cumulative += original_len - filtered_len;
        cumulative_diffs.push(cumulative);
    }
    cumulative_diffs
}

impl OffsetMapping {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_transformations(transformations: Vec<Transformation>) -> Self {
        let cumulative_diffs = compute_cumulative_diffs(&transformations);
        Self {
            transformations,
            cumulative_diffs,
        }
    }

    /// Add a transformation to the mapping
    pub fn add_transformation(&mut self, transformation: Transformation) {
        let original_len = (transformation.original_end - transformation.original_start) as i64;
        let filtered_len = (transformation.filtered_end - transformation.filtered_start) as i64;
        let diff = original_len - filtered_len;
        let cumulative = self.cumulative_diffs.last().copied().unwrap_or(0) + diff;
        self.cumulative_diffs.push(cumulative);
        self.transformations.push(transformation);
    }

    /// Check if this mapping is empty (no transformations)
    pub fn is_empty(&self) -> bool {
        self.transformations.is_empty()
    }

    /// The length of the text the filter read, from that of the text it
    /// wrote.
    ///
    /// # Arguments
    ///
    /// * `filtered_len` - The length in bytes of the filtered text.
    ///
    /// # Returns
    ///
    /// The length in bytes of the text before the filter.
    pub(crate) fn original_len(&self, filtered_len: usize) -> usize {
        let diff = self.cumulative_diffs.last().copied().unwrap_or(0);
        (filtered_len as i64 + diff) as usize
    }

    /// Correct the start of a token in the filtered text to its position in
    /// the original text.
    ///
    /// Where characters were deleted at `offset`, this is the position after
    /// them, as the token starts after them. Everywhere else it is what
    /// [`Self::correct_end_offset`] gives.
    ///
    /// # Arguments
    ///
    /// * `offset` - Byte position in the filtered text
    /// * `text_len` - Length of the filtered text (used for boundary validation)
    ///
    /// # Returns
    ///
    /// The corresponding byte position in the original text.
    ///
    /// # Algorithm
    ///
    /// 1. Find the last transformation that starts at or before the offset
    /// 2. If the offset is inside its filtered range, map it to the
    ///    corresponding position in the original range
    /// 3. If the offset is at the end of the range or after it, adjust by the
    ///    cumulative difference up to that transformation
    ///
    /// # Example
    ///
    /// ```rust
    /// # use lindera_analysis::character_filter::{OffsetMapping, Transformation};
    /// // For "東京</b>都" → "東京都" with the deletion recorded
    /// let mut mapping = OffsetMapping::new();
    /// mapping.add_transformation(Transformation::new(6, 10, 6, 6));
    ///
    /// // Position 6 in "東京都" ("都" start) is after "</b>"
    /// assert_eq!(mapping.correct_start_offset(6, 9), 10);
    /// // As the end of "東京" it is before "</b>"
    /// assert_eq!(mapping.correct_end_offset(6, 9), 6);
    /// ```
    pub fn correct_start_offset(&self, offset: usize, text_len: usize) -> usize {
        // Boundary check: if offset is beyond text length, clamp to text length
        let clamped_offset = offset.min(text_len);

        // The transformations are ordered as in `correct_end_offset`. Of those
        // at the offset, the last one is the one the token starts in or after.
        let idx = self
            .transformations
            .partition_point(|t| t.filtered_start <= clamped_offset);
        let Some(last) = idx.checked_sub(1) else {
            return offset;
        };

        let transformation = &self.transformations[last];
        if clamped_offset < transformation.filtered_end {
            return transformation.original_offset(clamped_offset);
        }

        // Preserve an overshoot in the original text space.
        (clamped_offset as i64 + self.cumulative_diffs[last]) as usize + (offset - clamped_offset)
    }

    /// Correct the end of a token in the filtered text to its position in the
    /// original text.
    ///
    /// Where characters were deleted at `offset`, this is the position before
    /// them, as the token ends before them. Everywhere else it is what
    /// [`Self::correct_start_offset`] gives.
    ///
    /// # Arguments
    ///
    /// * `offset` - Byte position in the filtered text
    /// * `text_len` - Length of the filtered text (used for boundary validation)
    ///
    /// # Returns
    ///
    /// The corresponding byte position in the original text.
    ///
    /// # Algorithm
    ///
    /// 1. If no transformations exist, return the offset unchanged
    /// 2. Find the transformation whose filtered range contains the offset
    /// 3. Map the offset to the corresponding position in the original range
    /// 4. If offset is outside all transformation ranges, adjust by cumulative differences
    ///
    /// # Example
    ///
    /// ```rust
    /// # use lindera_analysis::character_filter::{OffsetMapping, Transformation};
    /// // For "１０㍑" → "10リットル" with transformations recorded
    /// let mut mapping = OffsetMapping::new();
    /// mapping.add_transformation(Transformation::new(0, 3, 0, 1));
    /// mapping.add_transformation(Transformation::new(3, 6, 1, 2));
    /// mapping.add_transformation(Transformation::new(6, 9, 2, 14));
    ///
    /// // Position 14 in "10リットル" ("リットル" end) is the end of "㍑"
    /// assert_eq!(mapping.correct_end_offset(14, 14), 9);
    /// ```
    pub fn correct_end_offset(&self, offset: usize, text_len: usize) -> usize {
        if self.transformations.is_empty() {
            return offset;
        }

        // Boundary check: if offset is beyond text length, clamp to text length
        let clamped_offset = offset.min(text_len);

        // transformations are non-overlapping and appended in strictly
        // increasing filtered_start/filtered_end order (an invariant the
        // original linear scan below also depended on). Binary search for
        // the first transformation whose filtered_end >= clamped_offset --
        // this is exactly the transformation the old scan would have
        // stopped at first, whether the offset falls inside it or before it.
        let idx = self
            .transformations
            .partition_point(|t| t.filtered_end < clamped_offset);

        if let Some(transformation) = self.transformations.get(idx) {
            if clamped_offset >= transformation.filtered_start {
                return transformation.original_offset(clamped_offset);
            }

            // Offset is before this transformation: apply the cumulative
            // diff of every transformation before it (O(1) lookup).
            let prev_cumulative = if idx == 0 {
                0
            } else {
                self.cumulative_diffs[idx - 1]
            };
            return (clamped_offset as i64 + prev_cumulative) as usize;
        }

        // Offset is after all transformations - apply the total cumulative diff.
        let total_diff = *self.cumulative_diffs.last().unwrap();
        let corrected = (clamped_offset as i64 + total_diff) as usize;

        // Handle case where original offset was beyond text length
        if offset > text_len {
            // Preserve the overshoot in the original text space
            let overshoot = offset - text_len;
            corrected + overshoot
        } else {
            corrected
        }
    }

    /// Correct the range of a token in the filtered text to its range in the
    /// original text.
    ///
    /// The two ends are corrected by [`Self::correct_start_offset`] and
    /// [`Self::correct_end_offset`]. An empty range where characters were
    /// deleted would then end before it starts; it stays empty, at the start.
    /// Such a range comes from a later filter that wrote many bytes for one:
    /// a token of a few of them has no byte of the text that filter read.
    ///
    /// # Arguments
    ///
    /// * `start` - Start of the token in the filtered text (in bytes)
    /// * `end` - End of the token in the filtered text (in bytes)
    /// * `text_len` - Length of the filtered text (used for boundary validation)
    ///
    /// # Returns
    ///
    /// The start and the end in the original text (in bytes).
    pub(crate) fn correct_range(
        &self,
        start: usize,
        end: usize,
        text_len: usize,
    ) -> (usize, usize) {
        let start = self.correct_start_offset(start, text_len);
        (start, self.correct_end_offset(end, text_len).max(start))
    }

    /// Correct a position in filtered text to the corresponding position in original text.
    ///
    /// Where characters were deleted at `offset`, this is the position before
    /// them, which is right for the end of a token only.
    ///
    /// # Arguments
    ///
    /// * `offset` - Byte position in the filtered text
    /// * `text_len` - Length of the filtered text (used for boundary validation)
    ///
    /// # Returns
    ///
    /// The corresponding byte position in the original text.
    #[deprecated(
        since = "7.5.0",
        note = "will be removed in v8.0.0; use `correct_start_offset` for the start of a token and `correct_end_offset` for its end"
    )]
    pub fn correct_offset(&self, offset: usize, text_len: usize) -> usize {
        self.correct_end_offset(offset, text_len)
    }

    /// Compose this mapping with another mapping (for chaining filters)
    pub fn compose(self, other: OffsetMapping) -> OffsetMapping {
        if other.transformations.is_empty() {
            return self;
        }
        if self.transformations.is_empty() {
            return other;
        }

        let mut combined_transformations = self.transformations;
        combined_transformations.extend(other.transformations);

        OffsetMapping::with_transformations(combined_transformations)
    }
}

/// The `CharacterFilter` trait defines an interface for filters that preprocess text before tokenization.
///
/// # Required Methods
///
/// - `name(&self) -> &str`:
///   - Returns the name of the character filter. This can be used for identification or logging purposes.
///
/// - `apply_with_offset_mapping(&self, text: &mut String) -> LinderaResult<OffsetMapping>`:
///   - Applies the character filter to the provided mutable string `text`.
///   - It returns a result containing an `OffsetMapping` which tracks all text transformations
///     performed by the filter, allowing precise position mapping between original and filtered text.
///
/// # Trait Bounds
///
/// - `'static`: The filter must have a `'static` lifetime, meaning it does not contain any references with shorter lifetimes.
/// - `Send` and `Sync`: These bounds ensure that the filter can be safely used in multi-threaded contexts, allowing filters to be shared or sent across threads.
///
/// # Cloneability
///
/// - This trait requires the `CharacterFilterClone` trait, which is typically used to allow cloning of trait objects that implement `CharacterFilter`. This enables dynamic dispatch of cloned filters.
pub trait CharacterFilter: 'static + Send + Sync + CharacterFilterClone {
    fn name(&self) -> &str;
    fn apply(&self, text: &mut String) -> LinderaResult<OffsetMapping>;
}

/// A struct that holds a boxed `CharacterFilter` trait object.
///
/// `BoxCharacterFilter` wraps a `Box<dyn CharacterFilter + 'static + Send + Sync>`, allowing for dynamic dispatch of character filters while ensuring they are thread-safe and have a `'static` lifetime.
///
/// # Fields
///
/// - `0: Box<dyn CharacterFilter + 'static + Send + Sync>`:
///   - The boxed character filter trait object, which can be any type that implements the `CharacterFilter` trait. This allows for runtime polymorphism, meaning different character filter implementations can be stored in the same collection or passed around generically.
///
/// # Trait Bounds
///
/// - `CharacterFilter`: The wrapped object must implement the `CharacterFilter` trait, which defines the interface for applying filters to text.
/// - `'static`: The wrapped object must have a `'static` lifetime, meaning it can live for the duration of the program and does not borrow from temporary data.
/// - `Send` and `Sync`: These bounds ensure the filter can be shared between threads and sent across thread boundaries, making it safe for concurrent use.
///
/// # Example Usage
///
/// `BoxCharacterFilter` allows you to store and use different types of character filters dynamically, making it easier to apply multiple filters without needing to know their concrete types at compile time.
pub struct BoxCharacterFilter(Box<dyn CharacterFilter + 'static + Send + Sync>);

impl Deref for BoxCharacterFilter {
    type Target = dyn CharacterFilter;

    fn deref(&self) -> &dyn CharacterFilter {
        &*self.0
    }
}

impl<T: CharacterFilter> From<T> for BoxCharacterFilter {
    fn from(character_filter: T) -> BoxCharacterFilter {
        BoxCharacterFilter(Box::new(character_filter))
    }
}

pub trait CharacterFilterClone {
    fn box_clone(&self) -> BoxCharacterFilter;
}

impl<T: CharacterFilter + Clone + 'static> CharacterFilterClone for T {
    fn box_clone(&self) -> BoxCharacterFilter {
        BoxCharacterFilter::from(self.clone())
    }
}

pub struct CharacterFilterLoader {}

impl CharacterFilterLoader {
    /// Loads a character filter based on the specified kind and configuration value.
    ///
    /// # Arguments
    ///
    /// * `kind` - A string slice representing the type of the character filter to be loaded. This string must match one of the supported filter types.
    /// * `value` - A `serde_json::Value` that contains the configuration for the filter. The structure of this value depends on the filter type.
    ///
    /// # Returns
    ///
    /// Returns a `LinderaResult<BoxCharacterFilter>`, which is a boxed character filter, or an error if the filter type is unsupported or if the configuration fails to load.
    ///
    /// # Supported Filters
    ///
    /// - `JAPANESE_ITERATION_MARK_CHARACTER_FILTER_NAME`: Loads a `JapaneseIterationMarkCharacterFilter`.
    /// - `MAPPING_CHARACTER_FILTER_NAME`: Loads a `MappingCharacterFilter`.
    /// - `REGEX_CHARACTER_FILTER_NAME`: Loads a `RegexCharacterFilter`.
    /// - `UNICODE_NORMALIZE_CHARACTER_FILTER_NAME`: Loads a `UnicodeNormalizeCharacterFilter`.
    ///
    /// # Errors
    ///
    /// - If the `kind` does not match any of the supported filters, an error is returned.
    /// - If the filter cannot work with the configuration (`value`), an error is returned during deserialization. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0.
    ///
    /// # Details
    ///
    /// - This function uses the `kind` argument to determine which specific character filter to load. It matches the `kind` string to a filter name, deserializes the `value` into the appropriate filter configuration, and then constructs the corresponding filter.
    /// - If the `kind` does not match any supported filters, the function returns a deserialization error with an appropriate error message.
    pub fn load_from_value(kind: &str, value: &Value) -> LinderaResult<BoxCharacterFilter> {
        let character_filter = match kind {
            JAPANESE_ITERATION_MARK_CHARACTER_FILTER_NAME => {
                BoxCharacterFilter::from(JapaneseIterationMarkCharacterFilter::from_config(value)?)
            }
            MAPPING_CHARACTER_FILTER_NAME => {
                BoxCharacterFilter::from(MappingCharacterFilter::from_config(value)?)
            }
            REGEX_CHARACTER_FILTER_NAME => {
                BoxCharacterFilter::from(RegexCharacterFilter::from_config(value)?)
            }
            UNICODE_NORMALIZE_CHARACTER_FILTER_NAME => {
                BoxCharacterFilter::from(UnicodeNormalizeCharacterFilter::from_config(value)?)
            }
            _ => {
                return Err(LinderaErrorKind::Deserialize
                    .with_error(anyhow::anyhow!("unsupported character filter: {kind}")));
            }
        };

        Ok(character_filter)
    }

    /// Loads a character filter based on a CLI flag string.
    ///
    /// # Arguments
    ///
    /// * `cli_flag` - A string slice representing the command-line interface (CLI) flag used to specify the character filter. The flag typically contains both the filter kind and its arguments.
    ///
    /// # Returns
    ///
    /// Returns a `LinderaResult<BoxCharacterFilter>`, which is a boxed character filter, or an error if the CLI flag is invalid or the filter configuration cannot be loaded.
    ///
    /// # Process
    ///
    /// 1. **Parse CLI flag**:
    ///    - The `parse_cli_flag` function is called to extract the filter kind and its arguments from the `cli_flag` string.
    /// 2. **Load filter from parsed values**:
    ///    - The filter kind and arguments are passed to `load_from_value`, which constructs the appropriate character filter based on the parsed values.
    ///
    /// # Errors
    ///
    /// - If the CLI flag cannot be parsed, an error is returned: a flag is `<name>`, for a filter
    ///   with no arguments, or `<name>:<JSON of the arguments>`.
    /// - If the filter kind is not supported, or the filter cannot work with its configuration, an error is returned during the filter loading process. Some mistakes, such as an argument that the filter does not know, are ignored with a warning in v7, and will be errors in v8.0.0.
    ///
    /// # Details
    ///
    /// - The CLI flag is parsed into a filter kind and arguments. These are then used to load the appropriate character filter using the `load_from_value` function.
    pub fn load_from_cli_flag(cli_flag: &str) -> LinderaResult<BoxCharacterFilter> {
        let (kind, args) = parse_cli_flag("character", cli_flag)?;

        let character_filter = Self::load_from_value(kind, &args)?;

        Ok(character_filter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transformation() {
        let transformation = Transformation::new(0, 3, 0, 1);
        assert_eq!(transformation.original_start, 0);
        assert_eq!(transformation.original_end, 3);
        assert_eq!(transformation.filtered_start, 0);
        assert_eq!(transformation.filtered_end, 1);
    }

    #[test]
    fn test_offset_mapping_empty() {
        let mapping = OffsetMapping::new();
        assert!(mapping.is_empty());

        // Empty mapping should not change offsets
        for correct in [
            OffsetMapping::correct_start_offset,
            OffsetMapping::correct_end_offset,
        ] {
            assert_eq!(5, correct(&mapping, 5, 10));
            assert_eq!(0, correct(&mapping, 0, 10));
        }
    }

    #[test]
    fn test_offset_mapping_with_transformation() {
        let mut mapping = OffsetMapping::new();
        mapping.add_transformation(Transformation::new(0, 3, 0, 1));

        assert!(!mapping.is_empty());

        // Test offset correction for shortening transformation (0-3) -> (0-1)
        for correct in [
            OffsetMapping::correct_start_offset,
            OffsetMapping::correct_end_offset,
        ] {
            assert_eq!(0, correct(&mapping, 0, 8)); // Start maps to start
            assert_eq!(3, correct(&mapping, 1, 8)); // End of filtered maps to end of original
            assert_eq!(5, correct(&mapping, 3, 8)); // After transformation, add diff
        }
    }

    #[test]
    fn test_offset_mapping_multiple_transformations_boundaries() {
        // Locks in the binary-search rewrite's boundary conditions against
        // three transformations covering all four cases the linear scan
        // used to handle: inside a transformation, before a transformation
        // (but after a previous one), after all transformations (within
        // and beyond text_len), and exactly on a filtered_start/filtered_end
        // boundary.
        let mut mapping = OffsetMapping::new();
        // T0: original[0,2) "AB" -> filtered[0,1) "X" (shrink, diff = +1)
        mapping.add_transformation(Transformation::new(0, 2, 0, 1));
        // T1: original[4,5) "C" -> filtered[3,6) "YYY" (expand, diff = -2)
        mapping.add_transformation(Transformation::new(4, 5, 3, 6));
        // T2: original[7,9) "DE" -> filtered[8,9) "Z" (shrink, diff = +1)
        mapping.add_transformation(Transformation::new(7, 9, 8, 9));

        // filtered text is longer than the last transformation's end
        let text_len = 12;

        for correct in [
            OffsetMapping::correct_start_offset,
            OffsetMapping::correct_end_offset,
        ] {
            // Inside T0 (filtered_start and filtered_end boundaries)
            assert_eq!(0, correct(&mapping, 0, text_len));
            assert_eq!(2, correct(&mapping, 1, text_len));

            // Between T0 and T1 (before T1, cumulative diff of T0 only)
            assert_eq!(3, correct(&mapping, 2, text_len));

            // Inside T1 (filtered_start and filtered_end boundaries)
            assert_eq!(4, correct(&mapping, 3, text_len));
            assert_eq!(5, correct(&mapping, 6, text_len));

            // Between T1 and T2 (before T2, cumulative diff of T0+T1)
            assert_eq!(6, correct(&mapping, 7, text_len));

            // Inside T2 (filtered_start and filtered_end boundaries)
            assert_eq!(7, correct(&mapping, 8, text_len));
            assert_eq!(9, correct(&mapping, 9, text_len));

            // After all transformations, within text_len (total cumulative diff = 0)
            assert_eq!(10, correct(&mapping, 10, text_len));
            assert_eq!(12, correct(&mapping, 12, text_len));

            // Beyond text_len: clamped, then overshoot preserved
            assert_eq!(15, correct(&mapping, 15, text_len));
        }
    }

    /// Both corrections, for every offset of every sequence of up to five
    /// pieces of a text: kept, deleted, made shorter or longer, or inserted.
    /// The start of a token belongs to the piece of the byte after it, and the
    /// end of a token to the piece of the byte before it.
    #[test]
    fn test_offset_mapping_corrects_each_end_by_the_piece_it_is_in() {
        // The bytes in the original and in the filtered text. Two pieces of
        // as many bytes are two that a filter does not record.
        const PIECES: [(usize, usize); 6] = [(1, 1), (3, 3), (3, 0), (3, 1), (1, 4), (0, 2)];

        let mut sequences: Vec<Vec<(usize, usize)>> = vec![vec![]];
        let mut last = sequences.clone();
        for _ in 0..5 {
            last = last
                .iter()
                .flat_map(|sequence| PIECES.map(|piece| [sequence.as_slice(), &[piece]].concat()))
                .collect();
            sequences.extend_from_slice(&last);
        }

        let mut apart = 0;
        for sequence in &sequences {
            let mut mapping = OffsetMapping::new();
            // Where each piece starts and ends, in both texts.
            let mut pieces = Vec::new();
            let (mut original, mut filtered) = (0, 0);
            for &(original_len, filtered_len) in sequence {
                let piece = Transformation::new(
                    original,
                    original + original_len,
                    filtered,
                    filtered + filtered_len,
                );
                (original, filtered) = (piece.original_end, piece.filtered_end);
                if original_len != filtered_len {
                    mapping.add_transformation(piece.clone());
                }
                pieces.push(piece);
            }
            assert_eq!(mapping.original_len(filtered), original, "{sequence:?}");

            let mut previous = (0, 0);
            for offset in 0..=filtered {
                let start = pieces
                    .iter()
                    .find(|piece| (piece.filtered_start..piece.filtered_end).contains(&offset))
                    .map_or(original, |piece| piece.original_offset(offset));
                let end = pieces
                    .iter()
                    .find(|piece| (piece.filtered_start + 1..=piece.filtered_end).contains(&offset))
                    .map_or(0, |piece| piece.original_offset(offset));
                let corrected = (
                    mapping.correct_start_offset(offset, filtered),
                    mapping.correct_end_offset(offset, filtered),
                );
                assert_eq!(corrected, (start, end), "{offset} of {sequence:?}");

                // Neither decreases, and they differ at a deletion alone.
                assert!(corrected.0 >= previous.0 && corrected.1 >= previous.1);
                previous = corrected;
                let deleted = mapping
                    .transformations
                    .iter()
                    .any(|t| t.filtered_start == offset && t.filtered_end == offset);
                assert_eq!(start > end, deleted, "{offset} of {sequence:?}");
                apart += usize::from(deleted);

                // A range is never turned around, also when it is empty.
                for from in 0..=offset {
                    let range = mapping.correct_range(from, offset, filtered);
                    assert!(range.0 <= range.1, "{from}..{offset} of {sequence:?}");
                    if from < offset {
                        assert_eq!(
                            range,
                            (mapping.correct_start_offset(from, filtered), end),
                            "{from}..{offset} of {sequence:?}"
                        );
                    }
                }
            }
        }
        assert!(apart > 1000, "{apart}");
    }

    /// The deprecated method is the correction of an end, as it was before the
    /// two were told apart (#1722).
    #[test]
    #[allow(deprecated)]
    fn test_offset_mapping_deprecated_correct_offset() {
        let mut mapping = OffsetMapping::new();
        mapping.add_transformation(Transformation::new(0, 3, 0, 0));
        mapping.add_transformation(Transformation::new(9, 13, 6, 6));
        for (offset, corrected) in [(0, 0), (3, 6), (6, 9), (7, 14), (9, 16), (11, 18)] {
            assert_eq!(mapping.correct_offset(offset, 9), corrected);
            assert_eq!(mapping.correct_end_offset(offset, 9), corrected);
        }
        assert_eq!(mapping.correct_start_offset(0, 9), 3);
        assert_eq!(mapping.correct_start_offset(6, 9), 13);
        assert_eq!(mapping.correct_start_offset(11, 9), 18);
    }

    #[test]
    fn test_offset_mapping_compose() {
        let mut mapping1 = OffsetMapping::new();
        mapping1.add_transformation(Transformation::new(0, 3, 0, 1));

        let mut mapping2 = OffsetMapping::new();
        mapping2.add_transformation(Transformation::new(1, 2, 1, 4));

        let composed = mapping1.compose(mapping2);
        assert_eq!(composed.transformations.len(), 2);
    }

    #[test]
    fn a_flag_with_the_name_alone_loads_a_filter_without_arguments() {
        // The one character filter that has no argument.
        let filter = CharacterFilterLoader::load_from_cli_flag("japanese_iteration_mark").unwrap();
        assert_eq!(filter.name(), "japanese_iteration_mark");
        let with_object =
            CharacterFilterLoader::load_from_cli_flag("japanese_iteration_mark:{}").unwrap();
        assert_eq!(with_object.name(), "japanese_iteration_mark");
    }

    #[test]
    fn a_flag_with_the_name_alone_of_a_filter_that_requires_an_argument_gives_its_error() {
        for (kind, message) in [
            ("unicode_normalize", "missing kind config."),
            ("regex", "missing pattern config."),
            ("mapping", "mapping must be an object."),
            (
                "no_such_filter",
                "unsupported character filter: no_such_filter",
            ),
        ] {
            let error = CharacterFilterLoader::load_from_cli_flag(kind)
                .err()
                .unwrap();
            assert!(error.to_string().contains(message), "{kind}: {error}");
            // The same error as with the empty object.
            let with_object = CharacterFilterLoader::load_from_cli_flag(&format!("{kind}:{{}}"))
                .err()
                .unwrap();
            assert_eq!(error.to_string(), with_object.to_string(), "{kind}");
        }
    }

    #[test]
    fn a_flag_that_cannot_be_read_names_the_character_filter() {
        let error = CharacterFilterLoader::load_from_cli_flag("unicode_normalize:")
            .err()
            .unwrap();
        assert_eq!(error.kind(), LinderaErrorKind::Args);
        assert!(
            error.to_string().contains(
                "character filter `unicode_normalize:`: nothing follows the `:` of the filter unicode_normalize"
            ),
            "{error}"
        );
        let error = CharacterFilterLoader::load_from_cli_flag("unicode_normalize:{kind: nfkc}")
            .err()
            .unwrap();
        assert_eq!(error.kind(), LinderaErrorKind::Args);
        assert!(
            error.to_string().contains(
                "character filter `unicode_normalize:{kind: nfkc}`: the arguments of the filter unicode_normalize are not JSON"
            ),
            "{error}"
        );
        // With arguments, as before.
        let filter =
            CharacterFilterLoader::load_from_cli_flag(r#"unicode_normalize:{"kind": "nfkc"}"#)
                .unwrap();
        assert_eq!(filter.name(), "unicode_normalize");
    }
}

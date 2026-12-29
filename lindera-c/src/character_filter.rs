//! The character filters as objects of their own, and the text they give.

use std::sync::OnceLock;

use lindera_binding::{
    CoreCharacterFilter, CoreError, CoreFilteredText, CoreResult, OffsetCorrection, OffsetUnit,
};

use crate::error::{LinderaError, LinderaStatus};
use crate::string::{LinderaStr, text_arg};
use crate::tokenizer::filter_args;

/// A character filter on its own. `lindera_character_filter_new` makes one
/// and `lindera_character_filter_free` frees it.
///
/// A filter does not change after it is made: several threads may apply one
/// filter at the same time, and one filter can be appended to several
/// builders (`lindera_tokenizer_builder_append_character_filter_instance`).
pub struct LinderaCharacterFilter {
    /// The filter of lindera-binding.
    inner: CoreCharacterFilter,
}

impl LinderaCharacterFilter {
    /// The filter of lindera-binding this handle holds.
    pub(crate) fn inner(&self) -> &CoreCharacterFilter {
        &self.inner
    }
}

/// What a character filter made of a text, with the offsets of that text.
/// `lindera_character_filter_apply` gives one and
/// `lindera_filtered_text_free` frees it. It needs neither the filter nor the
/// text it was made from.
pub struct LinderaFilteredText {
    /// The filtered text of lindera-binding.
    inner: CoreFilteredText,
    /// What `lindera_filtered_text_corrections` lends, made by the first call.
    corrections: OnceLock<Vec<LinderaOffsetCorrection>>,
    /// The same for `lindera_filtered_text_corrections_utf16`.
    corrections_utf16: OnceLock<Vec<LinderaOffsetCorrection>>,
}

impl LinderaFilteredText {
    /// The correction of every offset, in bytes.
    ///
    /// # Returns
    ///
    /// The entries, by their offsets. The first is for the offset 0.
    fn corrections(&self) -> &[LinderaOffsetCorrection] {
        // In bytes the table does not depend on the text before the filter,
        // which the object does not have.
        self.corrections
            .get_or_init(|| self.table("", OffsetUnit::Utf8))
    }

    /// The correction of every offset, in code units of UTF-16.
    ///
    /// # Arguments
    ///
    /// * `original` - The text before the filter, which the first call reads.
    ///
    /// # Returns
    ///
    /// The entries, by their offsets. The first is for the offset 0.
    fn corrections_utf16(&self, original: &str) -> &[LinderaOffsetCorrection] {
        self.corrections_utf16
            .get_or_init(|| self.table(original, OffsetUnit::Utf16))
    }

    /// The table of lindera-binding, as the header has it.
    fn table(&self, original: &str, unit: OffsetUnit) -> Vec<LinderaOffsetCorrection> {
        self.inner
            .corrections(original, unit)
            .into_iter()
            .map(LinderaOffsetCorrection::from)
            .collect()
    }
}

/// From where on the offsets of a filtered text are corrected by one
/// difference: an entry of `lindera_filtered_text_corrections` and of
/// `lindera_filtered_text_corrections_utf16`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinderaOffsetCorrection {
    /// An offset in the filtered text.
    pub offset: usize,
    /// That offset in the text before the filter, for the start of a token.
    pub start: usize,
    /// The same for the end of a token. It is less than `start` where the
    /// filter deleted characters, which are before a start and after an end.
    /// In UTF-16 it is more than `start` where the filter replaced a character
    /// by several. Everywhere else it is `start`.
    pub end: usize,
}

impl From<OffsetCorrection> for LinderaOffsetCorrection {
    fn from(correction: OffsetCorrection) -> Self {
        Self {
            offset: correction.offset,
            start: correction.start,
            end: correction.end,
        }
    }
}

/// How the offsets of a filtered text are corrected: `len` entries at
/// `corrections`, by their offsets. They are valid until the filtered text
/// is freed.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaOffsetCorrections {
    /// The first entry, whose `offset` is 0, or null when there is none.
    pub corrections: *const LinderaOffsetCorrection,
    /// The number of entries.
    pub len: usize,
}

impl LinderaOffsetCorrections {
    /// The value that stands for no entries.
    const NONE: Self = Self {
        corrections: std::ptr::null(),
        len: 0,
    };
}

// The layout is part of the binary interface: a change needs a new
// `LINDERA_ABI_VERSION`.
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<LinderaOffsetCorrection>() == 24);
    assert!(size_of::<LinderaOffsetCorrections>() == 16);
};

/// Borrows the character filter behind a pointer.
///
/// # Arguments
///
/// * `filter` - The pointer a caller passed.
///
/// # Returns
///
/// The filter, or an invalid-argument error for null.
///
/// # Safety
///
/// `filter` is null or a character filter that was not freed.
pub(crate) unsafe fn character_filter_ref<'a>(
    filter: *const LinderaCharacterFilter,
) -> CoreResult<&'a LinderaCharacterFilter> {
    // SAFETY: by the contract of this function.
    unsafe { filter.as_ref() }.ok_or_else(|| CoreError::invalid_argument("filter is null"))
}

/// Makes a character filter, and stores it in `out`. `kind` (`kind_len`
/// bytes of UTF-8) is the name of the filter, for example
/// `unicode_normalize`, and `args_json` (`args_json_len` bytes) its arguments
/// as a JSON object, for example `{"kind":"nfkc"}`; an empty text is no
/// arguments.
///
/// Fails when the name is not that of a character filter, and when the filter
/// cannot work with the arguments. Some mistakes, such as an argument that the
/// filter does not know, are ignored with a warning in v7, and will be errors
/// in v8.0.0.
///
/// # Safety
///
/// `kind` and `args_json` are null with a length of 0, or point to that many
/// readable bytes. `out` and `error` are null or pointers the function may
/// write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_character_filter_new(
    kind: *const u8,
    kind_len: usize,
    args_json: *const u8,
    args_json_len: usize,
    out: *mut *mut LinderaCharacterFilter,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let kind = unsafe { text_arg("kind", kind, kind_len) }?;
        // SAFETY: by the contract of this function.
        let args = filter_args(unsafe { text_arg("args_json", args_json, args_json_len) }?)?;
        let filter = LinderaCharacterFilter {
            inner: CoreCharacterFilter::new(kind, &args)?,
        };
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(filter)) };
        Ok(())
    })
}

/// Frees a character filter. Null does nothing. The texts it gave and the
/// builders it was appended to do not need it.
///
/// # Safety
///
/// `filter` is null or a character filter a function of this library gave,
/// which was not freed before and which no other call is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_character_filter_free(filter: *mut LinderaCharacterFilter) {
    guard_or!((), {
        if !filter.is_null() {
            // SAFETY: by the contract of this function, `filter` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(filter) });
        }
    })
}

/// Applies a character filter to `text` (`text_len` bytes of UTF-8), and
/// stores the filtered text in `out`, which the caller frees with
/// `lindera_filtered_text_free`.
///
/// # Safety
///
/// `filter` is null or a character filter that was not freed. `text` is null
/// with a `text_len` of 0, or points to `text_len` readable bytes. `out` and
/// `error` are null or pointers the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_character_filter_apply(
    filter: *const LinderaCharacterFilter,
    text: *const u8,
    text_len: usize,
    out: *mut *mut LinderaFilteredText,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let filter = unsafe { character_filter_ref(filter) }?;
        // SAFETY: by the contract of this function.
        let text = unsafe { text_arg("text", text, text_len) }?;
        let filtered = LinderaFilteredText {
            inner: filter.inner.apply(text)?,
            corrections: OnceLock::new(),
            corrections_utf16: OnceLock::new(),
        };
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(filtered)) };
        Ok(())
    })
}

/// The filtered text. It is valid until the object is freed. For null it is
/// no string.
///
/// # Safety
///
/// `filtered_text` is null or a filtered text that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_filtered_text_text(
    filtered_text: *const LinderaFilteredText,
) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { filtered_text.as_ref() }.map_or(LinderaStr::NONE, |filtered_text| {
            LinderaStr::borrow(filtered_text.inner.text())
        })
    })
}

/// Where the start of a token of the filtered text is in the text before the
/// filter, as a tokenizer with the filter corrects it. Both are in bytes, as
/// `byte_start` of a token is.
///
/// Where the filter deleted characters, it is the offset after them, as the
/// token starts after them, and `lindera_filtered_text_correct_end_offset`
/// gives the one before them. Everywhere else the two give the same.
///
/// `offset` is an offset in the filtered text; one past the end is taken as
/// the end. After several character filters, correct an offset with the text
/// of the last one first. For null it is 0.
///
/// # Safety
///
/// `filtered_text` is null or a filtered text that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_filtered_text_correct_start_offset(
    filtered_text: *const LinderaFilteredText,
    offset: usize,
) -> usize {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { filtered_text.as_ref() }.map_or(0, |filtered_text| {
            filtered_text.inner.correct_start_offset(offset)
        })
    })
}

/// Where the end of a token of the filtered text is in the text before the
/// filter, as a tokenizer with the filter corrects it. Both are in bytes, as
/// `byte_end` of a token is.
///
/// Where the filter deleted characters, it is the offset before them. The
/// rest is as in `lindera_filtered_text_correct_start_offset`.
///
/// Where the filter deleted characters, the end of an empty range comes out
/// before its start. A tokenizer takes the start for both.
///
/// # Safety
///
/// `filtered_text` is null or a filtered text that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_filtered_text_correct_end_offset(
    filtered_text: *const LinderaFilteredText,
    offset: usize,
) -> usize {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { filtered_text.as_ref() }.map_or(0, |filtered_text| {
            filtered_text.inner.correct_end_offset(offset)
        })
    })
}

/// How `lindera_filtered_text_correct_start_offset` and
/// `lindera_filtered_text_correct_end_offset` correct every offset, as a
/// table: for a program that copies the filtered text out of the library and
/// corrects offsets without it.
///
/// An offset in the filtered text belongs to the last entry whose `offset` is
/// not greater. With `distance` as the difference of the two, it is
/// `start + distance` in the text before the filter for the start of a token,
/// and `end + distance` for the end of one. An offset past the end of the
/// filtered text has to be taken as the end first: the table does not know
/// where that is.
///
/// The first entry has the `offset` 0. A filter that changed no offset gives
/// that entry alone, with a `start` and an `end` of 0. The entries are valid
/// until the object is freed. For null there is no entry.
///
/// # Safety
///
/// `filtered_text` is null or a filtered text that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_filtered_text_corrections(
    filtered_text: *const LinderaFilteredText,
) -> LinderaOffsetCorrections {
    guard_or!(LinderaOffsetCorrections::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { filtered_text.as_ref() }.map_or(LinderaOffsetCorrections::NONE, |filtered_text| {
            let corrections = filtered_text.corrections();
            LinderaOffsetCorrections {
                corrections: corrections.as_ptr(),
                len: corrections.len(),
            }
        })
    })
}

/// The table of `lindera_filtered_text_corrections` in code units of UTF-16,
/// for a program whose strings count these, such as a binding for another
/// language.
///
/// `original` (`original_len` bytes of UTF-8) is the text the filter was
/// applied to, which the object does not keep. The first call reads it and
/// makes the table; later calls give the same table.
///
/// The table is read as the one in bytes, with offsets in `original`. UTF-16
/// cannot point inside a character, so where the filter replaced a character
/// by several, a start between these is moved to the start of the character,
/// and an end to its end. On a failure, `out->len` is 0.
///
/// # Safety
///
/// `filtered_text` is null or a filtered text that was not freed. `original`
/// is null with an `original_len` of 0, or points to `original_len` readable
/// bytes. `out` and `error` are null or pointers the function may write
/// through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_filtered_text_corrections_utf16(
    filtered_text: *const LinderaFilteredText,
    original: *const u8,
    original_len: usize,
    out: *mut LinderaOffsetCorrections,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { out.write(LinderaOffsetCorrections::NONE) };
        // SAFETY: by the contract of this function.
        let filtered_text = unsafe { filtered_text.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("filtered_text is null"))?;
        // SAFETY: by the contract of this function.
        let original = unsafe { text_arg("original", original, original_len) }?;
        let corrections = filtered_text.corrections_utf16(original);
        // SAFETY: as above.
        unsafe {
            out.write(LinderaOffsetCorrections {
                corrections: corrections.as_ptr(),
                len: corrections.len(),
            });
        }
        Ok(())
    })
}

/// Frees a filtered text, and with it what was read from it: the string and
/// the corrections. Null does nothing.
///
/// # Safety
///
/// `filtered_text` is null or a filtered text a function of this library
/// gave, which was not freed before and which no other call is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_filtered_text_free(filtered_text: *mut LinderaFilteredText) {
    guard_or!((), {
        if !filtered_text.is_null() {
            // SAFETY: by the contract of this function, `filtered_text` came
            // from `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(filtered_text) });
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_OK};
    use crate::test_support::{lend, outcome, text};

    /// Makes a character filter from its name and its arguments, which must
    /// succeed.
    fn new_filter(kind: &str, args: &str) -> *mut LinderaCharacterFilter {
        let mut filter = std::ptr::null_mut();
        let (kind, args) = (lend(kind), lend(args));
        // SAFETY: the texts are alive during the call, and `filter` can be
        // written.
        let (status, message) = outcome(|error| unsafe {
            lindera_character_filter_new(kind.ptr, kind.len, args.ptr, args.len, &mut filter, error)
        });
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        assert!(!filter.is_null());
        filter
    }

    /// Applies a filter to a text, which must succeed.
    fn apply(filter: *const LinderaCharacterFilter, input: &str) -> *mut LinderaFilteredText {
        let mut filtered = std::ptr::null_mut();
        // SAFETY: the filter and the text are alive during the call, and
        // `filtered` can be written.
        let (status, message) = outcome(|error| unsafe {
            lindera_character_filter_apply(
                filter,
                input.as_ptr(),
                input.len(),
                &mut filtered,
                error,
            )
        });
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        assert!(!filtered.is_null());
        filtered
    }

    #[test]
    fn a_filtered_text_outlives_its_filter_and_corrects_offsets() {
        let filter = new_filter("mapping", r#"{"mapping":{"㍿":"株式会社"}}"#);
        let input = String::from("㍿の本");
        let filtered = apply(filter, &input);
        drop(input);
        // SAFETY: the filter and the filtered text are alive, and freed once
        // each.
        unsafe {
            lindera_character_filter_free(filter);
            assert_eq!(text(lindera_filtered_text_text(filtered)), "株式会社の本");
            // The ends of ㍿, of の and of 本, and one past the end.
            for (offset, corrected) in [(0, 0), (12, 3), (15, 6), (18, 9), (usize::MAX, 9)] {
                assert_eq!(
                    lindera_filtered_text_correct_end_offset(filtered, offset),
                    corrected,
                    "{offset}"
                );
                // The filter deletes nothing, so a start gives the same.
                assert_eq!(
                    lindera_filtered_text_correct_start_offset(filtered, offset),
                    corrected,
                    "{offset}"
                );
            }
            lindera_filtered_text_free(filtered);
        }
    }

    /// The entries a filtered text lends.
    fn corrections(filtered: *const LinderaFilteredText) -> &'static [LinderaOffsetCorrection] {
        // SAFETY: the filtered text is alive, and the caller reads the
        // entries before it frees it.
        unsafe {
            let lent = lindera_filtered_text_corrections(filtered);
            std::slice::from_raw_parts(lent.corrections, lent.len)
        }
    }

    #[test]
    fn the_corrections_correct_every_offset() {
        // A longer replacement at the start, a shorter one after it, a
        // character that is removed, and one of as many bytes at the end.
        let filter = new_filter(
            "mapping",
            r#"{"mapping":{"㍿":"株式会社","リンデラ":"L","、":"","!":"."}}"#,
        );
        let input = "㍿のリンデラ、本!";
        let filtered = apply(filter, input);
        // SAFETY: the objects are alive, and freed once each.
        unsafe {
            lindera_character_filter_free(filter);
            let length = lindera_filtered_text_text(filtered).len;
            let entries = corrections(filtered);
            assert!(entries.len() > 3, "{entries:?}");
            assert_eq!((entries[0].offset, entries[0].start), (0, 0));
            // The entries are made once: the same are lent again.
            assert!(std::ptr::eq(entries, corrections(filtered)));
            for offset in 0..=length {
                let entry = entries
                    .iter()
                    .rfind(|entry| entry.offset <= offset)
                    .expect("the first entry is for the offset 0");
                let distance = offset - entry.offset;
                let start = lindera_filtered_text_correct_start_offset(filtered, offset);
                let end = lindera_filtered_text_correct_end_offset(filtered, offset);
                assert_eq!(entry.start + distance, start, "{offset}");
                assert_eq!(entry.end + distance, end, "{offset}");
                // The two differ at the removed character alone, by its bytes.
                let removed = if offset == "株式会社のL".len() {
                    "、".len()
                } else {
                    0
                };
                assert_eq!(start - end, removed, "{offset}");
            }
            lindera_filtered_text_free(filtered);
        }
    }

    /// The table of a filtered text in UTF-16.
    fn corrections_utf16(
        filtered: *const LinderaFilteredText,
        original: &str,
    ) -> LinderaOffsetCorrections {
        let mut out = LinderaOffsetCorrections::NONE;
        // SAFETY: the filtered text and the text are alive during the call,
        // and `out` can be written.
        let (status, message) = outcome(|error| unsafe {
            lindera_filtered_text_corrections_utf16(
                filtered,
                original.as_ptr(),
                original.len(),
                &mut out,
                error,
            )
        });
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        out
    }

    #[test]
    fn the_corrections_in_utf16_are_those_in_bytes() {
        // As above, with a character of two units of UTF-16 in both texts.
        let filter = new_filter(
            "mapping",
            r#"{"mapping":{"㍿":"株式会社","リンデラ":"L","、":"","😀":"𠮷野家"}}"#,
        );
        let input = "㍿の𠮷リンデラ、😀本";
        let filtered = apply(filter, input);
        // SAFETY: the objects are alive, and freed once each.
        unsafe {
            lindera_character_filter_free(filter);
            let output = text(lindera_filtered_text_text(filtered));
            let table = corrections_utf16(filtered, input);
            // The table is made once, and is not the one in bytes.
            assert!(std::ptr::eq(
                table.corrections,
                corrections_utf16(filtered, input).corrections
            ));
            assert!(!std::ptr::eq(
                table.corrections,
                corrections(filtered).as_ptr()
            ));
            let entries = std::slice::from_raw_parts(table.corrections, table.len);
            let units = |text: &str| text.encode_utf16().count();
            for byte in (0..=output.len()).filter(|byte| output.is_char_boundary(*byte)) {
                let offset = units(&output[..byte]);
                let entry = entries
                    .iter()
                    .rfind(|entry| entry.offset <= offset)
                    .expect("the first entry is for the offset 0");
                let distance = offset - entry.offset;
                // Inside a character that became several, a start is moved to
                // the start of the character and an end to its end.
                let start = lindera_filtered_text_correct_start_offset(filtered, byte);
                let start = input.floor_char_boundary(start);
                let end = lindera_filtered_text_correct_end_offset(filtered, byte);
                let end = input.ceil_char_boundary(end);
                assert_eq!(entry.start + distance, units(&input[..start]), "{byte}");
                assert_eq!(entry.end + distance, units(&input[..end]), "{byte}");
            }
            lindera_filtered_text_free(filtered);
        }
    }

    #[test]
    fn the_corrections_in_utf16_refuse_what_is_not_valid() {
        let filter = new_filter("mapping", r#"{"mapping":{"a":"b"}}"#);
        let filtered = apply(filter, "a");
        let not_utf8 = [0xe6, 0x9d];
        let given = LinderaOffsetCorrections {
            corrections: std::ptr::dangling(),
            len: 1,
        };
        // SAFETY: each pointer is null, or points to what is alive during its
        // call; the objects are freed once.
        unsafe {
            for (filtered, original, len, expected) in [
                (
                    std::ptr::null(),
                    std::ptr::null(),
                    0,
                    "filtered_text is null",
                ),
                (
                    filtered.cast_const(),
                    std::ptr::null(),
                    1,
                    "original is null",
                ),
                (
                    filtered.cast_const(),
                    not_utf8.as_ptr(),
                    2,
                    "original is not valid UTF-8",
                ),
            ] {
                let mut out = given;
                let (status, message) = outcome(|error| {
                    lindera_filtered_text_corrections_utf16(
                        filtered, original, len, &mut out, error,
                    )
                });
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT, "{expected}");
                assert!(message.starts_with(expected), "{message}");
                assert!(out.corrections.is_null() && out.len == 0, "{expected}");
            }
            let (status, message) = outcome(|error| {
                lindera_filtered_text_corrections_utf16(
                    filtered,
                    std::ptr::null(),
                    0,
                    std::ptr::null_mut(),
                    error,
                )
            });
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(message, "out is null");
            lindera_filtered_text_free(filtered);
            lindera_character_filter_free(filter);
        }
    }

    #[test]
    fn a_filter_that_changes_no_offset_gives_one_correction() {
        let filter = new_filter("mapping", r#"{"mapping":{"a":"b"}}"#);
        for input in ["", "リンデラ", "banana"] {
            let filtered = apply(filter, input);
            assert_eq!(
                corrections(filtered),
                [LinderaOffsetCorrection {
                    offset: 0,
                    start: 0,
                    end: 0
                }],
                "{input}"
            );
            // SAFETY: the filtered text is freed once.
            unsafe { lindera_filtered_text_free(filtered) };
        }
        // SAFETY: the filter is freed once.
        unsafe { lindera_character_filter_free(filter) };
    }

    #[test]
    fn an_empty_text_stays_empty() {
        let filter = new_filter("mapping", r#"{"mapping":{"a":"b"}}"#);
        let mut filtered = std::ptr::null_mut();
        // SAFETY: a null text with a length of 0 is the empty text; the
        // objects are freed once.
        unsafe {
            let (status, _) = outcome(|error| {
                lindera_character_filter_apply(filter, std::ptr::null(), 0, &mut filtered, error)
            });
            assert_eq!(status, LINDERA_STATUS_OK);
            assert_eq!(text(lindera_filtered_text_text(filtered)), "");
            assert_eq!(lindera_filtered_text_correct_start_offset(filtered, 1), 0);
            assert_eq!(lindera_filtered_text_correct_end_offset(filtered, 1), 0);
            lindera_filtered_text_free(filtered);
            lindera_character_filter_free(filter);
        }
    }

    #[test]
    fn what_is_not_a_character_filter_fails_when_it_is_made() {
        for (kind, args, expected) in [
            // The name of a token filter is no name of a character filter.
            ("lowercase", "", "lowercase"),
            ("mapping", "", "mapping"),
            ("mapping", "[]", "args_json must be a JSON object"),
            ("mapping", "{", "args_json is not valid JSON"),
            (
                "unicode_normalize",
                r#"{"kind":"nfx"}"#,
                "Invalid normalization kind",
            ),
        ] {
            let mut filter = std::ptr::null_mut();
            let (kind, args) = (lend(kind), lend(args));
            // SAFETY: the texts are alive during the call, and `filter` can
            // be written.
            let (status, message) = outcome(|error| unsafe {
                lindera_character_filter_new(
                    kind.ptr,
                    kind.len,
                    args.ptr,
                    args.len,
                    &mut filter,
                    error,
                )
            });
            assert_ne!(status, LINDERA_STATUS_OK, "{expected}");
            assert!(message.contains(expected), "{message}");
            assert!(filter.is_null(), "{expected}");
        }
    }

    #[test]
    fn null_and_bytes_that_are_not_utf8_are_refused() {
        let filter = new_filter("mapping", r#"{"mapping":{"a":"b"}}"#);
        let kind = lend("mapping");
        let args = lend(r#"{"mapping":{"a":"b"}}"#);
        let not_utf8 = [0xe6, 0x9d];
        let mut filtered = std::ptr::null_mut();
        let mut made = std::ptr::null_mut();
        // SAFETY: each pointer is null, or points to what is alive during
        // its call; the filter is freed once.
        unsafe {
            for (call, expected) in [
                (
                    outcome(|error| {
                        lindera_character_filter_new(
                            kind.ptr,
                            kind.len,
                            args.ptr,
                            args.len,
                            std::ptr::null_mut(),
                            error,
                        )
                    }),
                    "out is null",
                ),
                (
                    outcome(|error| {
                        lindera_character_filter_new(
                            not_utf8.as_ptr(),
                            2,
                            args.ptr,
                            args.len,
                            &mut made,
                            error,
                        )
                    }),
                    "kind is not valid UTF-8",
                ),
                (
                    outcome(|error| {
                        lindera_character_filter_new(
                            kind.ptr,
                            kind.len,
                            not_utf8.as_ptr(),
                            2,
                            &mut made,
                            error,
                        )
                    }),
                    "args_json is not valid UTF-8",
                ),
                (
                    outcome(|error| {
                        lindera_character_filter_apply(
                            std::ptr::null(),
                            kind.ptr,
                            kind.len,
                            &mut filtered,
                            error,
                        )
                    }),
                    "filter is null",
                ),
                (
                    outcome(|error| {
                        lindera_character_filter_apply(
                            filter,
                            kind.ptr,
                            kind.len,
                            std::ptr::null_mut(),
                            error,
                        )
                    }),
                    "out is null",
                ),
                (
                    outcome(|error| {
                        lindera_character_filter_apply(
                            filter,
                            not_utf8.as_ptr(),
                            2,
                            &mut filtered,
                            error,
                        )
                    }),
                    "text is not valid UTF-8",
                ),
            ] {
                assert_eq!(call.0, LINDERA_STATUS_INVALID_ARGUMENT, "{expected}");
                assert!(call.1.starts_with(expected), "{} / {expected}", call.1);
            }
            assert!(filtered.is_null() && made.is_null());

            assert!(lindera_filtered_text_text(std::ptr::null()).ptr.is_null());
            assert_eq!(
                lindera_filtered_text_correct_start_offset(std::ptr::null(), 3),
                0
            );
            assert_eq!(
                lindera_filtered_text_correct_end_offset(std::ptr::null(), 3),
                0
            );
            let none = lindera_filtered_text_corrections(std::ptr::null());
            assert!(none.corrections.is_null() && none.len == 0);
            lindera_filtered_text_free(std::ptr::null_mut());
            lindera_character_filter_free(std::ptr::null_mut());
            lindera_character_filter_free(filter);
        }
    }
}

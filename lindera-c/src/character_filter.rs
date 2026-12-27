//! The character filters as objects of their own, and the text they give.

use lindera_binding::{CoreCharacterFilter, CoreError, CoreFilteredText, CoreResult};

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
}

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
/// does not take the arguments.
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

/// Where an offset of the filtered text is in the text before the filter, as
/// a tokenizer with the filter corrects the offsets of its tokens. Both are
/// in bytes, as `byte_start` and `byte_end` of a token are.
///
/// `offset` is an offset in the filtered text; one past the end is taken as
/// the end. After several character filters, correct an offset with the text
/// of the last one first. For null it is 0.
///
/// # Safety
///
/// `filtered_text` is null or a filtered text that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_filtered_text_correct_offset(
    filtered_text: *const LinderaFilteredText,
    offset: usize,
) -> usize {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { filtered_text.as_ref() }.map_or(0, |filtered_text| {
            filtered_text.inner.correct_offset(offset)
        })
    })
}

/// Frees a filtered text, and with it the string that was read from it. Null
/// does nothing.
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
                    lindera_filtered_text_correct_offset(filtered, offset),
                    corrected,
                    "{offset}"
                );
            }
            lindera_filtered_text_free(filtered);
        }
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
            assert_eq!(lindera_filtered_text_correct_offset(filtered, 1), 0);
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
            assert_eq!(lindera_filtered_text_correct_offset(std::ptr::null(), 3), 0);
            lindera_filtered_text_free(std::ptr::null_mut());
            lindera_character_filter_free(std::ptr::null_mut());
            lindera_character_filter_free(filter);
        }
    }
}

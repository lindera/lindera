//! The builder of a tokenizer, and the tokenizer.

use std::path::Path;

use lindera_binding::{CoreError, CoreResult, CoreTokenizer, CoreTokenizerBuilder};
use serde_json::Value;

use crate::error::{LinderaError, LinderaStatus};
use crate::result::{LinderaResult, LinderaTokens};
use crate::string::text_arg;

/// A builder of a tokenizer: it collects the settings, and
/// `lindera_tokenizer_builder_build` builds a tokenizer from them.
/// `lindera_tokenizer_builder_new` and `lindera_tokenizer_builder_from_file`
/// make one, and `lindera_tokenizer_builder_free` frees it.
///
/// The functions that change a builder must not run at the same time on the
/// same builder.
pub struct LinderaTokenizerBuilder {
    /// The builder of lindera-binding.
    inner: CoreTokenizerBuilder,
}

/// A tokenizer. `lindera_tokenizer_builder_build` gives one and
/// `lindera_tokenizer_free` frees it.
///
/// Several threads may tokenize with the same tokenizer at the same time:
/// the calls take turns. For tokenizing in parallel, give each thread a
/// tokenizer of its own.
pub struct LinderaTokenizer {
    /// The tokenizer of lindera-binding.
    inner: CoreTokenizer,
}

/// Borrows the builder behind a pointer, to change it.
///
/// # Arguments
///
/// * `builder` - The pointer a caller passed.
///
/// # Returns
///
/// The builder, or an invalid-argument error for null.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed, which no other call
/// uses while the result is.
unsafe fn builder_mut<'a>(
    builder: *mut LinderaTokenizerBuilder,
) -> CoreResult<&'a mut LinderaTokenizerBuilder> {
    // SAFETY: by the contract of this function.
    unsafe { builder.as_mut() }.ok_or_else(|| CoreError::invalid_argument("builder is null"))
}

/// Reads the JSON arguments of a filter.
///
/// # Arguments
///
/// * `text` - The JSON text; empty for no arguments.
///
/// # Returns
///
/// The object, which is empty for an empty text, or an invalid-argument
/// error when the text is not JSON or is not a JSON object.
fn filter_args(text: &str) -> CoreResult<Value> {
    if text.is_empty() {
        return Ok(Value::Object(serde_json::Map::new()));
    }
    let value: Value = serde_json::from_str(text).map_err(|err| {
        CoreError::invalid_argument(format!("args_json is not valid JSON: {err}"))
    })?;
    if !value.is_object() {
        return Err(CoreError::invalid_argument(
            "args_json must be a JSON object",
        ));
    }
    Ok(value)
}

/// Makes a builder with the default settings, and stores it in `out`.
///
/// # Safety
///
/// `out` and `error` are null or pointers the function may write a pointer
/// through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_new(
    out: *mut *mut LinderaTokenizerBuilder,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        let builder = LinderaTokenizerBuilder {
            inner: CoreTokenizerBuilder::new()?,
        };
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(builder)) };
        Ok(())
    })
}

/// Makes a builder from a YAML configuration file, and stores it in `out`.
///
/// `path` is `path_len` bytes of UTF-8.
///
/// # Safety
///
/// `path` is null with a `path_len` of 0, or points to `path_len` readable
/// bytes. `out` and `error` are null or pointers the function may write a
/// pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_from_file(
    path: *const u8,
    path_len: usize,
    out: *mut *mut LinderaTokenizerBuilder,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let path = unsafe { text_arg("path", path, path_len) }?;
        let builder = LinderaTokenizerBuilder {
            inner: CoreTokenizerBuilder::from_file(Path::new(path))?,
        };
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(builder)) };
        Ok(())
    })
}

/// Frees a builder. Null does nothing. A tokenizer that was built from the
/// builder does not need it.
///
/// # Safety
///
/// `builder` is null or a builder a function of this library gave, which was
/// not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_free(builder: *mut LinderaTokenizerBuilder) {
    guard_or!((), {
        if !builder.is_null() {
            // SAFETY: by the contract of this function, `builder` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(builder) });
        }
    })
}

/// Sets the dictionary: `uri` is `uri_len` bytes of UTF-8, the path of a
/// directory that holds a built dictionary, or `embedded://<name>` for a
/// dictionary the library was built with. The dictionary is loaded when the
/// tokenizer is built.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `uri` is null with a
/// `uri_len` of 0, or points to `uri_len` readable bytes. `error` is null or
/// a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_set_dictionary(
    builder: *mut LinderaTokenizerBuilder,
    uri: *const u8,
    uri_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        // SAFETY: by the contract of this function.
        let uri = unsafe { text_arg("uri", uri, uri_len) }?;
        builder.inner.set_dictionary(uri);
        Ok(())
    })
}

/// Sets whether whitespace tokens are in the output. Kept whitespace also
/// stays in the lattice, so the other tokens can differ from those of the
/// default output, which skips whitespace as MeCab does.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_set_keep_whitespace(
    builder: *mut LinderaTokenizerBuilder,
    keep_whitespace: bool,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        builder.inner.set_keep_whitespace(keep_whitespace);
        Ok(())
    })
}

/// Sets whether whitespace is skipped in the lattice: `true` skips it, so
/// that the words on either side connect directly, as MeCab does; `false`
/// keeps it as a node of its own, which is still left out of the output.
/// The setting overrides the default of the dictionary and a configuration
/// file; `lindera_tokenizer_builder_reset_skip_whitespace` removes it. It
/// has no effect while whitespace tokens are kept.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_set_skip_whitespace(
    builder: *mut LinderaTokenizerBuilder,
    skip_whitespace: bool,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        builder.inner.set_skip_whitespace(Some(skip_whitespace));
        Ok(())
    })
}

/// Removes the setting of `lindera_tokenizer_builder_set_skip_whitespace`,
/// so that the default of the dictionary applies (skipping, except with
/// SudachiDict).
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_reset_skip_whitespace(
    builder: *mut LinderaTokenizerBuilder,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        builder.inner.set_skip_whitespace(None);
        Ok(())
    })
}

/// Sets the break characters: each character of `break_characters`
/// (`break_characters_len` bytes of UTF-8) becomes one. No unknown word, nor,
/// in decompose mode, any word of the dictionary, crosses a boundary between
/// a break character and another character. An empty text turns the rule
/// off, which gives the segmentation of MeCab;
/// `lindera_tokenizer_builder_reset_break_characters` restores the default.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `break_characters` is
/// null with a `break_characters_len` of 0, or points to
/// `break_characters_len` readable bytes. `error` is null or a pointer the
/// function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_set_break_characters(
    builder: *mut LinderaTokenizerBuilder,
    break_characters: *const u8,
    break_characters_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        // SAFETY: by the contract of this function.
        let break_characters =
            unsafe { text_arg("break_characters", break_characters, break_characters_len) }?;
        builder.inner.set_break_characters(Some(break_characters));
        Ok(())
    })
}

/// Removes the setting of `lindera_tokenizer_builder_set_break_characters`,
/// so that the default (the middle dot `・`) applies.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `error` is null or a
/// pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_reset_break_characters(
    builder: *mut LinderaTokenizerBuilder,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        builder.inner.set_break_characters(None);
        Ok(())
    })
}

/// Appends a character filter. `kind` (`kind_len` bytes of UTF-8) is the
/// name of the filter, for example `unicode_normalize`, and `args_json`
/// (`args_json_len` bytes) its arguments as a JSON object, for example
/// `{"kind":"nfkc"}`; an empty text is no arguments. The filters run in the
/// order they were appended. A name or arguments the filter does not accept
/// are reported when the tokenizer is built.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `kind` and `args_json`
/// are null with a length of 0, or point to that many readable bytes.
/// `error` is null or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_append_character_filter(
    builder: *mut LinderaTokenizerBuilder,
    kind: *const u8,
    kind_len: usize,
    args_json: *const u8,
    args_json_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        // SAFETY: by the contract of this function.
        let kind = unsafe { text_arg("kind", kind, kind_len) }?;
        // SAFETY: by the contract of this function.
        let args = filter_args(unsafe { text_arg("args_json", args_json, args_json_len) }?)?;
        builder.inner.append_character_filter(kind, &args);
        Ok(())
    })
}

/// Appends a token filter. `kind` (`kind_len` bytes of UTF-8) is the name of
/// the filter, for example `lowercase`, and `args_json` (`args_json_len`
/// bytes) its arguments as a JSON object, for example `{"min":2}` for
/// `length`; an empty text is no arguments. The filters run in the order
/// they were appended. A name or arguments the filter does not accept are
/// reported when the tokenizer is built.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `kind` and `args_json`
/// are null with a length of 0, or point to that many readable bytes.
/// `error` is null or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_append_token_filter(
    builder: *mut LinderaTokenizerBuilder,
    kind: *const u8,
    kind_len: usize,
    args_json: *const u8,
    args_json_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        // SAFETY: by the contract of this function.
        let kind = unsafe { text_arg("kind", kind, kind_len) }?;
        // SAFETY: by the contract of this function.
        let args = filter_args(unsafe { text_arg("args_json", args_json, args_json_len) }?)?;
        builder.inner.append_token_filter(kind, &args);
        Ok(())
    })
}

/// Builds a tokenizer from the settings of a builder, and stores it in
/// `out`. The builder is not changed, and can build again.
///
/// Fails when no dictionary is set, when the dictionary cannot be loaded, or
/// when a setting or a filter is not valid.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `out` and `error` are
/// null or pointers the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_build(
    builder: *const LinderaTokenizerBuilder,
    out: *mut *mut LinderaTokenizer,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("builder is null"))?;
        let tokenizer = LinderaTokenizer {
            inner: builder.inner.build()?,
        };
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(tokenizer)) };
        Ok(())
    })
}

/// Frees a tokenizer. Null does nothing. The results it gave stay valid
/// until each of them is freed.
///
/// # Safety
///
/// `tokenizer` is null or a tokenizer a function of this library gave, which
/// was not freed before and which no other call is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_free(tokenizer: *mut LinderaTokenizer) {
    guard_or!((), {
        if !tokenizer.is_null() {
            // SAFETY: by the contract of this function, `tokenizer` came
            // from `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(tokenizer) });
        }
    })
}

/// Tokenizes `text` (`text_len` bytes of UTF-8).
///
/// On success it stores a result in `out_result` and fills `out_tokens` with
/// the array of the tokens: `out_tokens->tokens[i]` for `i` below
/// `out_tokens->len`. Everything `out_tokens` points to belongs to the
/// result, and is valid until `lindera_result_free` frees it; the caller
/// frees the result once. A text without a token gives a result with a `len`
/// of 0.
///
/// On a failure, `*out_result` is null and `out_tokens->len` is 0.
///
/// # Safety
///
/// `tokenizer` is null or a tokenizer that was not freed. `text` is null
/// with a `text_len` of 0, or points to `text_len` readable bytes.
/// `out_result`, `out_tokens` and `error` are null or pointers the function
/// may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_tokenize(
    tokenizer: *const LinderaTokenizer,
    text: *const u8,
    text_len: usize,
    out_result: *mut *mut LinderaResult,
    out_tokens: *mut LinderaTokens,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // What a failure leaves behind, written before anything can fail.
        if !out_result.is_null() {
            // SAFETY: not null and, by the contract of this function,
            // writable.
            unsafe { *out_result = std::ptr::null_mut() };
        }
        if !out_tokens.is_null() {
            // SAFETY: as above.
            unsafe { *out_tokens = LinderaTokens::EMPTY };
        }
        if out_result.is_null() {
            return Err(CoreError::invalid_argument("out_result is null"));
        }
        if out_tokens.is_null() {
            return Err(CoreError::invalid_argument("out_tokens is null"));
        }
        // SAFETY: by the contract of this function.
        let tokenizer = unsafe { tokenizer.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("tokenizer is null"))?;
        // SAFETY: by the contract of this function.
        let text = unsafe { text_arg("text", text, text_len) }?;

        let views = tokenizer.inner.tokenize(text)?;
        let result = Box::new(LinderaResult::from_views(&views));
        // The arrays are in boxes of their own, so the pointers taken here
        // stay valid when the result moves into its raw pointer.
        let tokens = result.tokens();
        // SAFETY: both are not null and, by the contract of this function,
        // writable.
        unsafe {
            *out_tokens = tokens;
            *out_result = Box::into_raw(result);
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{
        LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_OK, lindera_error_free,
        lindera_error_message, lindera_error_status,
    };
    use crate::result::lindera_result_free;

    /// The message of an error the library gave, which is freed; `None`
    /// for null.
    fn take_message(error: *mut LinderaError) -> Option<String> {
        if error.is_null() {
            return None;
        }
        // SAFETY: `error` is a live error, freed once here.
        unsafe {
            let message = lindera_error_message(error);
            let text = std::str::from_utf8(std::slice::from_raw_parts(message.ptr, message.len))
                .unwrap()
                .to_string();
            lindera_error_free(error);
            Some(text)
        }
    }

    /// A new builder.
    fn new_builder() -> *mut LinderaTokenizerBuilder {
        let mut builder = std::ptr::null_mut();
        // SAFETY: `out` points to a local variable, and no error is asked
        // for.
        let status = unsafe { lindera_tokenizer_builder_new(&mut builder, std::ptr::null_mut()) };
        assert_eq!(status, LINDERA_STATUS_OK);
        assert!(!builder.is_null());
        builder
    }

    #[test]
    fn a_builder_is_made_and_freed() {
        let builder = new_builder();
        // SAFETY: the builder is freed once; null is allowed.
        unsafe {
            lindera_tokenizer_builder_free(builder);
            lindera_tokenizer_builder_free(std::ptr::null_mut());
        }
    }

    #[test]
    fn a_null_out_is_an_invalid_argument() {
        let mut error = std::ptr::null_mut();
        // SAFETY: `out` is null, which the function refuses.
        let status = unsafe { lindera_tokenizer_builder_new(std::ptr::null_mut(), &mut error) };
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        // SAFETY: `error` is a live error.
        assert_eq!(
            unsafe { lindera_error_status(error) },
            LINDERA_STATUS_INVALID_ARGUMENT
        );
        assert_eq!(take_message(error).as_deref(), Some("out is null"));

        // Without a place for the error object, the status alone.
        // SAFETY: both pointers are null, which the function allows.
        let status =
            unsafe { lindera_tokenizer_builder_new(std::ptr::null_mut(), std::ptr::null_mut()) };
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
    }

    #[test]
    fn a_null_builder_is_an_invalid_argument_for_every_setter() {
        let null = std::ptr::null_mut::<LinderaTokenizerBuilder>();
        let text = b"x";
        // SAFETY: the builder is null, which every function refuses; the
        // text pointers are valid.
        let statuses = unsafe {
            let mut errors = [std::ptr::null_mut::<LinderaError>(); 8];
            let statuses = [
                lindera_tokenizer_builder_set_dictionary(null, text.as_ptr(), 1, &mut errors[0]),
                lindera_tokenizer_builder_set_keep_whitespace(null, true, &mut errors[1]),
                lindera_tokenizer_builder_set_skip_whitespace(null, true, &mut errors[2]),
                lindera_tokenizer_builder_reset_skip_whitespace(null, &mut errors[3]),
                lindera_tokenizer_builder_set_break_characters(
                    null,
                    text.as_ptr(),
                    1,
                    &mut errors[4],
                ),
                lindera_tokenizer_builder_reset_break_characters(null, &mut errors[5]),
                lindera_tokenizer_builder_append_character_filter(
                    null,
                    text.as_ptr(),
                    1,
                    std::ptr::null(),
                    0,
                    &mut errors[6],
                ),
                lindera_tokenizer_builder_append_token_filter(
                    null,
                    text.as_ptr(),
                    1,
                    std::ptr::null(),
                    0,
                    &mut errors[7],
                ),
            ];
            for error in errors {
                assert_eq!(take_message(error).as_deref(), Some("builder is null"));
            }
            statuses
        };
        assert_eq!(statuses, [LINDERA_STATUS_INVALID_ARGUMENT; 8]);

        let mut tokenizer = std::ptr::null_mut();
        let mut error = std::ptr::null_mut();
        // SAFETY: the builder is null, which the function refuses.
        let status = unsafe { lindera_tokenizer_builder_build(null, &mut tokenizer, &mut error) };
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert!(tokenizer.is_null());
        assert_eq!(take_message(error).as_deref(), Some("builder is null"));
    }

    #[test]
    fn the_setters_take_their_values() {
        let builder = new_builder();
        let dictionary = b"embedded://ipadic";
        let breaks = "・／".as_bytes();
        // SAFETY: the builder is live and freed once at the end; the text
        // pointers are valid.
        unsafe {
            let null = std::ptr::null_mut();
            assert_eq!(
                lindera_tokenizer_builder_set_dictionary(
                    builder,
                    dictionary.as_ptr(),
                    dictionary.len(),
                    null
                ),
                LINDERA_STATUS_OK
            );
            assert_eq!(
                lindera_tokenizer_builder_set_keep_whitespace(builder, true, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(
                lindera_tokenizer_builder_set_skip_whitespace(builder, false, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(
                lindera_tokenizer_builder_reset_skip_whitespace(builder, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(
                lindera_tokenizer_builder_set_break_characters(
                    builder,
                    breaks.as_ptr(),
                    breaks.len(),
                    null
                ),
                LINDERA_STATUS_OK
            );
            // The empty text, which turns the rule off, is a value too.
            assert_eq!(
                lindera_tokenizer_builder_set_break_characters(builder, std::ptr::null(), 0, null),
                LINDERA_STATUS_OK
            );
            assert_eq!(
                lindera_tokenizer_builder_reset_break_characters(builder, null),
                LINDERA_STATUS_OK
            );
            lindera_tokenizer_builder_free(builder);
        }
    }

    #[test]
    fn filter_args_reads_an_object_or_nothing() {
        assert_eq!(filter_args("").unwrap(), serde_json::json!({}));
        assert_eq!(
            filter_args(r#"{"kind":"nfkc"}"#).unwrap(),
            serde_json::json!({"kind": "nfkc"})
        );
        let err = filter_args("{").unwrap_err();
        assert_eq!(err.kind(), lindera_binding::ErrorKind::InvalidArgument);
        assert!(
            err.message().starts_with("args_json is not valid JSON: "),
            "{}",
            err.message()
        );
        for not_an_object in ["[]", "null", "1", r#""text""#, "true"] {
            let err = filter_args(not_an_object).unwrap_err();
            assert_eq!(
                err.message(),
                "args_json must be a JSON object",
                "{not_an_object}"
            );
        }
    }

    #[test]
    fn filter_arguments_that_are_no_json_object_are_refused() {
        let builder = new_builder();
        let kind = b"lowercase";
        let args = b"[1]";
        let mut error = std::ptr::null_mut();
        // SAFETY: the builder is live and freed once; the text pointers are
        // valid.
        unsafe {
            let status = lindera_tokenizer_builder_append_token_filter(
                builder,
                kind.as_ptr(),
                kind.len(),
                args.as_ptr(),
                args.len(),
                &mut error,
            );
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(
                take_message(error).as_deref(),
                Some("args_json must be a JSON object")
            );
            lindera_tokenizer_builder_free(builder);
        }
    }

    #[test]
    fn building_without_a_dictionary_fails_with_a_message() {
        let builder = new_builder();
        let mut tokenizer = std::ptr::null_mut();
        let mut error = std::ptr::null_mut();
        // SAFETY: the builder is live and freed once.
        unsafe {
            let status = lindera_tokenizer_builder_build(builder, &mut tokenizer, &mut error);
            assert_ne!(status, LINDERA_STATUS_OK);
            assert!(tokenizer.is_null());
            assert_eq!(lindera_error_status(error), status);
            let message = take_message(error).unwrap();
            assert!(!message.is_empty());

            // A null `out` is refused before anything is built.
            let status = lindera_tokenizer_builder_build(
                builder,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            lindera_tokenizer_builder_free(builder);
        }
    }

    #[test]
    fn a_configuration_file_that_does_not_exist_is_an_error() {
        let path = b"/no/such/lindera.yml";
        let mut builder = std::ptr::null_mut();
        let mut error = std::ptr::null_mut();
        // SAFETY: the pointers are valid for the call.
        let status = unsafe {
            lindera_tokenizer_builder_from_file(path.as_ptr(), path.len(), &mut builder, &mut error)
        };
        assert_ne!(status, LINDERA_STATUS_OK);
        assert!(builder.is_null());
        assert!(take_message(error).is_some());
    }

    #[test]
    fn tokenize_refuses_null_arguments_and_leaves_empty_outputs() {
        let text = b"text";
        let mut result = std::ptr::dangling_mut::<LinderaResult>();
        let mut tokens = LinderaTokens {
            tokens: std::ptr::dangling(),
            len: 7,
            arena: crate::string::LinderaStr::NONE,
        };
        let mut error = std::ptr::null_mut();
        // SAFETY: the tokenizer is null, which the function refuses; the
        // other pointers are valid.
        unsafe {
            let status = lindera_tokenizer_tokenize(
                std::ptr::null(),
                text.as_ptr(),
                text.len(),
                &mut result,
                &mut tokens,
                &mut error,
            );
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(take_message(error).as_deref(), Some("tokenizer is null"));
            // The outputs are the empty values, not what they were.
            assert!(result.is_null());
            assert!(tokens.tokens.is_null());
            assert_eq!(tokens.len, 0);

            let mut error = std::ptr::null_mut();
            let status = lindera_tokenizer_tokenize(
                std::ptr::null(),
                text.as_ptr(),
                text.len(),
                std::ptr::null_mut(),
                &mut tokens,
                &mut error,
            );
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(take_message(error).as_deref(), Some("out_result is null"));

            let mut error = std::ptr::null_mut();
            let status = lindera_tokenizer_tokenize(
                std::ptr::null(),
                text.as_ptr(),
                text.len(),
                &mut result,
                std::ptr::null_mut(),
                &mut error,
            );
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(take_message(error).as_deref(), Some("out_tokens is null"));
            assert!(result.is_null());

            lindera_tokenizer_free(std::ptr::null_mut());
            lindera_result_free(std::ptr::null_mut());
        }
    }

    #[test]
    fn the_handles_can_cross_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        fn assert_send<T: Send>() {}
        // A tokenizer is used through a `const` pointer from several
        // threads; a builder is changed by one thread at a time.
        assert_send_sync::<LinderaTokenizer>();
        assert_send::<LinderaTokenizerBuilder>();
    }

    /// The tests with a dictionary: what the C functions give is what
    /// lindera-binding gives for the same settings.
    #[cfg(feature = "embed-ipadic")]
    mod ipadic {
        use lindera_binding::TokenView;

        use super::*;
        use crate::result::LINDERA_TOKEN_FLAG_UNKNOWN;

        /// A builder with the embedded IPADIC.
        fn ipadic_builder() -> *mut LinderaTokenizerBuilder {
            let builder = new_builder();
            let uri = b"embedded://ipadic";
            // SAFETY: the builder is live, and the text pointer valid.
            let status = unsafe {
                lindera_tokenizer_builder_set_dictionary(
                    builder,
                    uri.as_ptr(),
                    uri.len(),
                    std::ptr::null_mut(),
                )
            };
            assert_eq!(status, LINDERA_STATUS_OK);
            builder
        }

        /// Builds the tokenizer of a builder, which is freed.
        fn build(builder: *mut LinderaTokenizerBuilder) -> *mut LinderaTokenizer {
            let mut tokenizer = std::ptr::null_mut();
            let mut error = std::ptr::null_mut();
            // SAFETY: the builder is live and freed once here.
            unsafe {
                let status = lindera_tokenizer_builder_build(builder, &mut tokenizer, &mut error);
                assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                lindera_tokenizer_builder_free(builder);
            }
            assert!(!tokenizer.is_null());
            tokenizer
        }

        /// Tokenizes through the C function and copies the tokens out, as
        /// the views lindera-binding would give.
        fn tokenize(tokenizer: *const LinderaTokenizer, text: &str) -> Vec<TokenView> {
            let mut result = std::ptr::null_mut();
            let mut tokens = LinderaTokens::EMPTY;
            let mut error = std::ptr::null_mut();
            // SAFETY: the tokenizer is live, the pointers are valid, and
            // the result is freed once after its arrays are copied.
            unsafe {
                let status = lindera_tokenizer_tokenize(
                    tokenizer,
                    text.as_ptr(),
                    text.len(),
                    &mut result,
                    &mut tokens,
                    &mut error,
                );
                assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                assert!(!result.is_null());
                let array: &[crate::result::LinderaToken] = if tokens.len == 0 {
                    &[]
                } else {
                    std::slice::from_raw_parts(tokens.tokens, tokens.len)
                };
                let read = |string: crate::string::LinderaStr| {
                    std::str::from_utf8(std::slice::from_raw_parts(string.ptr, string.len))
                        .unwrap()
                        .to_string()
                };
                let views = array
                    .iter()
                    .map(|token| TokenView {
                        surface: read(token.surface),
                        byte_start: token.byte_start,
                        byte_end: token.byte_end,
                        position: token.position,
                        word_id: token.word_id,
                        is_unknown: token.flags & LINDERA_TOKEN_FLAG_UNKNOWN != 0,
                        details: std::slice::from_raw_parts(token.details, token.details_len)
                            .iter()
                            .map(|detail| read(*detail))
                            .collect(),
                        dependency: None,
                    })
                    .collect();
                lindera_result_free(result);
                views
            }
        }

        /// What lindera-binding gives for the same text and dictionary.
        fn expected(text: &str) -> Vec<TokenView> {
            let mut builder = CoreTokenizerBuilder::new().unwrap();
            builder.set_dictionary("embedded://ipadic");
            builder.build().unwrap().tokenize(text).unwrap()
        }

        /// Compares the fields of two lists of tokens.
        fn assert_same(given: &[TokenView], expected: &[TokenView], text: &str) {
            assert_eq!(given.len(), expected.len(), "{text}");
            for (given, expected) in given.iter().zip(expected) {
                assert_eq!(given.surface, expected.surface, "{text}");
                assert_eq!(given.byte_start, expected.byte_start, "{text}");
                assert_eq!(given.byte_end, expected.byte_end, "{text}");
                assert_eq!(given.position, expected.position, "{text}");
                assert_eq!(given.word_id, expected.word_id, "{text}");
                assert_eq!(given.is_unknown, expected.is_unknown, "{text}");
                assert_eq!(given.details, expected.details, "{text}");
            }
        }

        #[test]
        fn tokenize_gives_the_tokens_of_lindera_binding() {
            let tokenizer = build(ipadic_builder());
            for text in [
                "関西国際空港限定トートバッグ",
                "東京都に住んでいます。",
                "すもももももももものうち",
                "Lindera は形態素解析エンジンです。\n二行目",
                "😀",
                "",
            ] {
                let given = tokenize(tokenizer, text);
                assert_same(&given, &expected(text), text);
            }

            // The fields themselves, for one text, so that a mistake both
            // sides share would show.
            let tokens = tokenize(tokenizer, "関西国際空港限定トートバッグ");
            let surfaces: Vec<&str> = tokens.iter().map(|token| token.surface.as_str()).collect();
            assert_eq!(surfaces, ["関西国際空港", "限定", "トートバッグ"]);
            assert_eq!(
                tokens
                    .iter()
                    .map(|token| (token.byte_start, token.byte_end, token.position))
                    .collect::<Vec<_>>(),
                [(0, 18, 0), (18, 24, 1), (24, 42, 2)]
            );
            assert_eq!(
                tokens[0].details,
                [
                    "名詞",
                    "固有名詞",
                    "組織",
                    "*",
                    "*",
                    "*",
                    "関西国際空港",
                    "カンサイコクサイクウコウ",
                    "カンサイコクサイクーコー"
                ]
            );
            assert!(!tokens[0].is_unknown);
            // A word that is not in the dictionary has the details of its
            // line of unk.def.
            assert!(tokens[2].is_unknown);
            assert_eq!(
                tokens[2].details,
                ["名詞", "一般", "*", "*", "*", "*", "*", "*", "*"]
            );

            // SAFETY: the tokenizer is live and freed once.
            unsafe { lindera_tokenizer_free(tokenizer) };
        }

        #[test]
        fn the_settings_of_the_builder_reach_the_tokenizer() {
            // Kept whitespace is a token.
            let builder = ipadic_builder();
            // SAFETY: the builder is live.
            unsafe {
                lindera_tokenizer_builder_set_keep_whitespace(builder, true, std::ptr::null_mut());
            }
            let tokenizer = build(builder);
            let surfaces: Vec<String> = tokenize(tokenizer, "東京 都")
                .into_iter()
                .map(|token| token.surface)
                .collect();
            assert_eq!(surfaces, ["東京", " ", "都"]);
            // SAFETY: the tokenizer is live and freed once.
            unsafe { lindera_tokenizer_free(tokenizer) };

            // A character filter and a token filter, with their arguments.
            let builder = ipadic_builder();
            let normalize = b"unicode_normalize";
            let nfkc = br#"{"kind":"nfkc"}"#;
            let lowercase = b"lowercase";
            // SAFETY: the builder is live, and the text pointers valid.
            unsafe {
                assert_eq!(
                    lindera_tokenizer_builder_append_character_filter(
                        builder,
                        normalize.as_ptr(),
                        normalize.len(),
                        nfkc.as_ptr(),
                        nfkc.len(),
                        std::ptr::null_mut(),
                    ),
                    LINDERA_STATUS_OK
                );
                assert_eq!(
                    lindera_tokenizer_builder_append_token_filter(
                        builder,
                        lowercase.as_ptr(),
                        lowercase.len(),
                        std::ptr::null(),
                        0,
                        std::ptr::null_mut(),
                    ),
                    LINDERA_STATUS_OK
                );
            }
            let tokenizer = build(builder);
            let surfaces: Vec<String> = tokenize(tokenizer, "ＬＩＮＤＥＲＡ")
                .into_iter()
                .map(|token| token.surface)
                .collect();
            assert_eq!(surfaces, ["lindera"]);
            // SAFETY: the tokenizer is live and freed once.
            unsafe { lindera_tokenizer_free(tokenizer) };
        }

        /// Tokenizes `text` with a tokenizer whose builder `configure`
        /// changed, and returns the tokens.
        fn tokens_with(
            text: &str,
            configure: impl Fn(*mut LinderaTokenizerBuilder),
        ) -> Vec<TokenView> {
            let builder = ipadic_builder();
            configure(builder);
            let tokenizer = build(builder);
            let tokens = tokenize(tokenizer, text);
            // SAFETY: the tokenizer is live and freed once.
            unsafe { lindera_tokenizer_free(tokenizer) };
            tokens
        }

        #[test]
        fn the_break_characters_are_set_and_reset() {
            // 'レノン・ジョン' is not in IPADIC. With '・' as a break character
            // (the default), the unknown word stops at it; with none, the
            // katakana run is one unknown word, as in MeCab.
            let text = "レノン・ジョン";
            let surfaces = |configure: &dyn Fn(*mut LinderaTokenizerBuilder)| -> Vec<String> {
                tokens_with(text, configure)
                    .into_iter()
                    .map(|token| token.surface)
                    .collect()
            };
            let set = |builder: *mut LinderaTokenizerBuilder, characters: &str| {
                // SAFETY: the builder is live, and the text pointer valid.
                let status = unsafe {
                    lindera_tokenizer_builder_set_break_characters(
                        builder,
                        characters.as_ptr(),
                        characters.len(),
                        std::ptr::null_mut(),
                    )
                };
                assert_eq!(status, LINDERA_STATUS_OK);
            };
            let split = ["レノン", "・", "ジョン"];
            let whole = ["レノン・ジョン"];

            assert_eq!(surfaces(&|_| {}), split);
            assert_eq!(surfaces(&|builder| set(builder, "・")), split);
            assert_eq!(surfaces(&|builder| set(builder, "")), whole);
            // Another set replaces the default.
            assert_eq!(surfaces(&|builder| set(builder, "ー")), whole);
            // The reset restores the default.
            assert_eq!(
                surfaces(&|builder| {
                    set(builder, "");
                    // SAFETY: the builder is live.
                    let status = unsafe {
                        lindera_tokenizer_builder_reset_break_characters(
                            builder,
                            std::ptr::null_mut(),
                        )
                    };
                    assert_eq!(status, LINDERA_STATUS_OK);
                }),
                split
            );
        }

        #[test]
        fn skipping_whitespace_is_set_and_reset() {
            // With whitespace skipped (the default for IPADIC), 'が' connects
            // to the word before the space and reads as a particle (助詞), as
            // in MeCab; with the whitespace in the lattice it reads as a
            // conjunction (接続詞).
            let pos_of_ga = |configure: &dyn Fn(*mut LinderaTokenizerBuilder)| -> String {
                tokens_with("Google が 新しい", configure)
                    .into_iter()
                    .find(|token| token.surface == "が")
                    .expect("no token with the surface が")
                    .details[0]
                    .clone()
            };
            let set = |builder: *mut LinderaTokenizerBuilder, skip: bool| {
                // SAFETY: the builder is live.
                let status = unsafe {
                    lindera_tokenizer_builder_set_skip_whitespace(
                        builder,
                        skip,
                        std::ptr::null_mut(),
                    )
                };
                assert_eq!(status, LINDERA_STATUS_OK);
            };

            assert_eq!(pos_of_ga(&|_| {}), "助詞");
            assert_eq!(pos_of_ga(&|builder| set(builder, true)), "助詞");
            assert_eq!(pos_of_ga(&|builder| set(builder, false)), "接続詞");
            // The reset restores the default of the dictionary.
            assert_eq!(
                pos_of_ga(&|builder| {
                    set(builder, false);
                    // SAFETY: the builder is live.
                    let status = unsafe {
                        lindera_tokenizer_builder_reset_skip_whitespace(
                            builder,
                            std::ptr::null_mut(),
                        )
                    };
                    assert_eq!(status, LINDERA_STATUS_OK);
                }),
                "助詞"
            );
        }

        #[test]
        fn a_builder_from_a_configuration_file_has_its_settings() {
            // resources/config/lindera.yml: the embedded IPADIC, a mapping
            // of リンデラ to Lindera, and filters that drop the particles.
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../resources/config/lindera.yml"
            );
            let text = "リンデラは形態素解析エンジンです。";
            let mut builder = std::ptr::null_mut();
            let mut error = std::ptr::null_mut();
            // SAFETY: the pointers are valid for the call.
            let status = unsafe {
                lindera_tokenizer_builder_from_file(
                    path.as_ptr(),
                    path.len(),
                    &mut builder,
                    &mut error,
                )
            };
            assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
            let tokenizer = build(builder);
            let given = tokenize(tokenizer, text);
            // SAFETY: the tokenizer is live and freed once.
            unsafe { lindera_tokenizer_free(tokenizer) };

            let expected = CoreTokenizerBuilder::from_file(Path::new(path))
                .unwrap()
                .build()
                .unwrap()
                .tokenize(text)
                .unwrap();
            assert_same(&given, &expected, text);
            let surfaces: Vec<&str> = given.iter().map(|token| token.surface.as_str()).collect();
            assert_eq!(surfaces, ["Lindera", "形態素", "解析", "エンジン"]);
        }

        #[test]
        fn a_filter_that_does_not_exist_fails_the_build() {
            let builder = ipadic_builder();
            let kind = b"no_such_filter";
            let mut tokenizer = std::ptr::null_mut();
            let mut error = std::ptr::null_mut();
            // SAFETY: the builder is live and freed once.
            unsafe {
                assert_eq!(
                    lindera_tokenizer_builder_append_token_filter(
                        builder,
                        kind.as_ptr(),
                        kind.len(),
                        std::ptr::null(),
                        0,
                        std::ptr::null_mut(),
                    ),
                    LINDERA_STATUS_OK
                );
                let status = lindera_tokenizer_builder_build(builder, &mut tokenizer, &mut error);
                assert_ne!(status, LINDERA_STATUS_OK);
                assert!(tokenizer.is_null());
                let message = take_message(error).unwrap();
                assert!(message.contains("no_such_filter"), "{message}");
                lindera_tokenizer_builder_free(builder);
            }
        }

        #[test]
        fn a_builder_builds_twice_and_a_text_that_is_not_utf8_is_refused() {
            let builder = ipadic_builder();
            let mut first = std::ptr::null_mut();
            let mut second = std::ptr::null_mut();
            // SAFETY: the builder is live; each tokenizer is freed once.
            unsafe {
                assert_eq!(
                    lindera_tokenizer_builder_build(builder, &mut first, std::ptr::null_mut()),
                    LINDERA_STATUS_OK
                );
                assert_eq!(
                    lindera_tokenizer_builder_build(builder, &mut second, std::ptr::null_mut()),
                    LINDERA_STATUS_OK
                );
                lindera_tokenizer_builder_free(builder);
                assert_ne!(first, second);
                lindera_tokenizer_free(first);

                let not_utf8 = [0xe6, 0x9d];
                let mut result = std::ptr::null_mut();
                let mut tokens = LinderaTokens::EMPTY;
                let mut error = std::ptr::null_mut();
                let status = lindera_tokenizer_tokenize(
                    second,
                    not_utf8.as_ptr(),
                    not_utf8.len(),
                    &mut result,
                    &mut tokens,
                    &mut error,
                );
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                assert!(result.is_null());
                assert!(
                    take_message(error)
                        .unwrap()
                        .starts_with("text is not valid UTF-8")
                );
                lindera_tokenizer_free(second);
            }
        }

        #[test]
        fn several_threads_tokenize_with_one_tokenizer() {
            /// A pointer that is sent to the threads.
            struct Shared(*const LinderaTokenizer);
            // SAFETY: a tokenizer may be used from several threads through
            // a `const` pointer, which is what this test shows.
            unsafe impl Send for Shared {}
            unsafe impl Sync for Shared {}

            let tokenizer = build(ipadic_builder());
            let shared = Shared(tokenizer);
            let expected = expected("すもももももももものうち");
            std::thread::scope(|scope| {
                for _ in 0..8 {
                    scope.spawn(|| {
                        let shared = &shared;
                        for _ in 0..50 {
                            let given = tokenize(shared.0, "すもももももももものうち");
                            assert_same(&given, &expected, "threads");
                        }
                    });
                }
            });
            // SAFETY: the threads are joined; the tokenizer is freed once.
            unsafe { lindera_tokenizer_free(tokenizer) };
        }
    }
}

//! The builder of a tokenizer, and the tokenizer.

use std::num::NonZeroUsize;
use std::path::Path;

use lindera::mode::Mode;
use lindera_binding::{CoreError, CoreResult, CoreTokenizer, CoreTokenizerBuilder};
use serde_json::Value;

use crate::character_filter::{LinderaCharacterFilter, character_filter_ref};
use crate::dictionary::{LinderaDictionary, LinderaUserDictionary};
use crate::error::{LinderaError, LinderaStatus};
use crate::mode::LinderaMode;
use crate::part::{NbestPart, SurfacesPart, TokensPart};
use crate::result::{
    LinderaNbest, LinderaNbestBatch, LinderaResult, LinderaSurfaces, LinderaSurfacesBatch,
    LinderaTokens, LinderaTokensBatch,
};
use crate::string::{LinderaStr, strs_arg, text_arg};
use crate::token_filter::{LinderaTokenFilter, token_filter_ref};

/// A builder of a tokenizer: it collects the settings, and
/// `lindera_tokenizer_builder_build` builds a tokenizer from them.
/// `lindera_tokenizer_builder_new`, `lindera_tokenizer_builder_from_file` and
/// `lindera_tokenizer_builder_from_config` make one, and
/// `lindera_tokenizer_builder_free` frees it.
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
/// tokenizer of its own: `lindera_tokenizer_clone` makes one from a
/// tokenizer.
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
pub(crate) fn filter_args(text: &str) -> CoreResult<Value> {
    json_object_arg("args_json", text)
}

/// Reads an argument that is the text of a JSON object.
///
/// # Arguments
///
/// * `name` - The name of the argument, for the errors.
/// * `text` - The JSON text; empty for an empty object.
///
/// # Returns
///
/// The object, or an invalid-argument error when the text is not JSON or is
/// not a JSON object.
fn json_object_arg(name: &str, text: &str) -> CoreResult<Value> {
    if text.is_empty() {
        return Ok(Value::Object(serde_json::Map::new()));
    }
    let value: Value = serde_json::from_str(text)
        .map_err(|err| CoreError::invalid_argument(format!("{name} is not valid JSON: {err}")))?;
    if !value.is_object() {
        return Err(CoreError::invalid_argument(format!(
            "{name} must be a JSON object"
        )));
    }
    Ok(value)
}

/// Reads the JSON text of a space penalty setting.
///
/// # Arguments
///
/// * `text` - The JSON text; empty for `null`.
///
/// # Returns
///
/// The value, which is `null` for an empty text, or an invalid-argument
/// error when the text is not JSON. Whether the value is a setting
/// (`null`, a boolean or an object with `rules`) is checked where it is
/// applied.
fn space_penalty_arg(text: &str) -> CoreResult<Value> {
    if text.is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(text).map_err(|err| {
        CoreError::invalid_argument(format!("space_penalty_json is not valid JSON: {err}"))
    })
}

/// The number of threads of a batch a caller asked for.
///
/// # Arguments
///
/// * `max_threads` - The most threads to run on; 0 for the default.
///
/// # Returns
///
/// `None` for 0, which is the parallelism the system reports.
fn threads_arg(max_threads: usize) -> Option<NonZeroUsize> {
    NonZeroUsize::new(max_threads)
}

/// Runs a tokenization, or a token filter, and stores what it gives: the
/// result in `out_result`, and in `out` what the caller reads the result through.
/// Before anything can fail, both are given the values a failure leaves
/// behind (null, and `empty`).
///
/// # Arguments
///
/// * `out_result` - Where the result goes.
/// * `out` - Where the arrays of the result go.
/// * `out_name` - The name of the argument `out`, for the message of an
///   error.
/// * `empty` - The value of `out` after a failure.
/// * `run` - Tokenizes, or applies the filter, and packs the result.
/// * `read` - What the caller reads the result through.
///
/// # Returns
///
/// `Ok(())`, an invalid-argument error when `out_result` or `out` is null,
/// or the error of `run`.
///
/// # Safety
///
/// `out_result` and `out` are null or pointers that may be written through.
pub(crate) unsafe fn store_result<T>(
    out_result: *mut *mut LinderaResult,
    out: *mut T,
    out_name: &str,
    empty: T,
    run: impl FnOnce() -> CoreResult<LinderaResult>,
    read: impl FnOnce(&LinderaResult) -> T,
) -> CoreResult<()> {
    if !out_result.is_null() {
        // SAFETY: not null and, by the contract of this function, writable.
        unsafe { *out_result = std::ptr::null_mut() };
    }
    if !out.is_null() {
        // SAFETY: as above.
        unsafe { out.write(empty) };
    }
    if out_result.is_null() {
        return Err(CoreError::invalid_argument("out_result is null"));
    }
    if out.is_null() {
        return Err(CoreError::invalid_argument(format!("{out_name} is null")));
    }

    let result = Box::new(run()?);
    // The arrays are in buffers of their own (see `LinderaResult`), so the
    // pointers taken here stay valid when the result moves into its raw
    // pointer.
    let value = read(&result);
    // SAFETY: both are not null and, by the contract of this function,
    // writable.
    unsafe {
        out.write(value);
        *out_result = Box::into_raw(result);
    }
    Ok(())
}

/// Borrows the tokenizer behind a pointer.
///
/// # Arguments
///
/// * `tokenizer` - The pointer a caller passed.
///
/// # Returns
///
/// The tokenizer, or an invalid-argument error for null.
///
/// # Safety
///
/// `tokenizer` is null or a tokenizer that was not freed.
unsafe fn tokenizer_ref<'a>(
    tokenizer: *const LinderaTokenizer,
) -> CoreResult<&'a LinderaTokenizer> {
    // SAFETY: by the contract of this function.
    unsafe { tokenizer.as_ref() }.ok_or_else(|| CoreError::invalid_argument("tokenizer is null"))
}

/// Makes a builder with the default settings, or with those of the
/// configuration file that the environment variable `LINDERA_CONFIG_FILE`
/// names, and stores it in `out`. A library should use
/// `lindera_tokenizer_builder_from_config`, which does not read the
/// environment.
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

/// Makes a builder from a configuration, without reading the environment, and
/// stores it in `out`.
///
/// `config_json` is `config_json_len` bytes of UTF-8: a JSON object with what
/// a configuration file holds, `segmenter`, `character_filters` and
/// `token_filters`, each of which can be left out. An empty text and `{}` are
/// a builder without settings.
///
/// # Safety
///
/// `config_json` is null with a `config_json_len` of 0, or points to
/// `config_json_len` readable bytes. `out` and `error` are null or pointers
/// the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_from_config(
    config_json: *const u8,
    config_json_len: usize,
    out: *mut *mut LinderaTokenizerBuilder,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let config = unsafe { text_arg("config_json", config_json, config_json_len) }?;
        let config = json_object_arg("config_json", config)?;
        let builder = LinderaTokenizerBuilder {
            inner: CoreTokenizerBuilder::from_config(config)?,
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

/// Sets a dictionary that is loaded, in place of the one set before, of
/// either kind. The builder and its tokenizers share the data of the
/// dictionary, which is not loaded again: the caller still frees
/// `dictionary`, before or after them.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `dictionary` is null or
/// a dictionary that was not freed. `error` is null or a pointer the function
/// may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_set_dictionary_instance(
    builder: *mut LinderaTokenizerBuilder,
    dictionary: *const LinderaDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { dictionary.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("dictionary is null"))?;
        builder
            .inner
            .set_dictionary_instance(dictionary.inner().clone());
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
/// order they were appended. A name that is no filter, and arguments the filter
/// cannot work with, are reported when the tokenizer is built. Some mistakes,
/// such as an argument that the filter does not know, are ignored with a
/// warning in v7, and will be errors in v8.0.0.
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

/// Appends a character filter that `lindera_character_filter_new` made. It
/// runs where it was appended, before or after the filters appended by their
/// names. The builder does not need `filter` afterwards: the caller still
/// frees it, and can append it to other builders.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `filter` is null or a
/// character filter that was not freed. `error` is null or a pointer the
/// function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_append_character_filter_instance(
    builder: *mut LinderaTokenizerBuilder,
    filter: *const LinderaCharacterFilter,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        // SAFETY: by the contract of this function.
        let filter = unsafe { character_filter_ref(filter) }?;
        builder
            .inner
            .append_character_filter_instance(filter.inner().instance());
        Ok(())
    })
}

/// Appends a token filter. `kind` (`kind_len` bytes of UTF-8) is the name of
/// the filter, for example `lowercase`, and `args_json` (`args_json_len`
/// bytes) its arguments as a JSON object, for example `{"min":2}` for
/// `length`; an empty text is no arguments. The filters run in the order they
/// were appended. A name that is no filter, and arguments the filter cannot
/// work with, are reported when the tokenizer is built. Some mistakes, such as
/// an argument that the filter does not know, are ignored with a warning in v7,
/// and will be errors in v8.0.0.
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

/// Appends a token filter that `lindera_token_filter_new` made. It runs
/// where it was appended, before or after the filters appended by their
/// names. The builder does not need `filter` afterwards: the caller still
/// frees it, and can append it to other builders.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `filter` is null or a
/// token filter that was not freed. `error` is null or a pointer the
/// function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_append_token_filter_instance(
    builder: *mut LinderaTokenizerBuilder,
    filter: *const LinderaTokenFilter,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        // SAFETY: by the contract of this function.
        let filter = unsafe { token_filter_ref(filter) }?;
        builder
            .inner
            .append_token_filter_instance(filter.inner().instance());
        Ok(())
    })
}

/// Sets the mode, of which the builder takes a copy: the normal mode, or the
/// decompose mode with its penalty. The default is the normal mode.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `mode` is null or a
/// mode that was not freed. `error` is null or a pointer the function may
/// write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_set_mode(
    builder: *mut LinderaTokenizerBuilder,
    mode: *const LinderaMode,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        // SAFETY: by the contract of this function.
        let mode =
            unsafe { mode.as_ref() }.ok_or_else(|| CoreError::invalid_argument("mode is null"))?;
        builder.inner.set_mode(mode.inner());
        Ok(())
    })
}

/// Sets the user dictionary: `uri` is `uri_len` bytes of UTF-8, the path of
/// a `.csv` file, which is built with the metadata of the dictionary, or of a
/// `.bin` file that was built before. It is loaded when the tokenizer is
/// built.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `uri` is null with a
/// `uri_len` of 0, or points to `uri_len` readable bytes. `error` is null or
/// a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_set_user_dictionary(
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
        builder.inner.set_user_dictionary(uri);
        Ok(())
    })
}

/// Sets a user dictionary that is loaded, in place of the one set before, of
/// either kind. It is one that was loaded for the dictionary of the builder.
/// The builder takes a copy: the caller still frees `user_dictionary`, before
/// or after the builder and its tokenizers.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `user_dictionary` is
/// null or a user dictionary that was not freed. `error` is null or a pointer
/// the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_set_user_dictionary_instance(
    builder: *mut LinderaTokenizerBuilder,
    user_dictionary: *const LinderaUserDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        // SAFETY: by the contract of this function.
        let user_dictionary = unsafe { user_dictionary.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("user_dictionary is null"))?;
        builder
            .inner
            .set_user_dictionary_instance(user_dictionary.inner().clone());
        Ok(())
    })
}

/// Sets the left-space penalty (Korean), from JSON text (`json_len` bytes of
/// UTF-8):
///
/// - `null`, or an empty text: the default, which is the rules the
///   dictionary ships, if any (ko-dic ships those of mecab-ko-dic);
/// - `false`: no penalty;
/// - `true`: the rules of the dictionary, which must ship some;
/// - an object such as `{"rules":[{"pos":["JKS"],"cost":6000}]}`: these
///   rules.
///
/// Another value is `LINDERA_STATUS_INVALID_ARGUMENT`.
///
/// # Safety
///
/// `builder` is null or a builder that was not freed. `json` is null with a
/// `json_len` of 0, or points to `json_len` readable bytes. `error` is null
/// or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_builder_set_space_penalty(
    builder: *mut LinderaTokenizerBuilder,
    json: *const u8,
    json_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let builder = unsafe { builder_mut(builder) }?;
        // SAFETY: by the contract of this function.
        let setting = space_penalty_arg(unsafe { text_arg("json", json, json_len) }?)?;
        builder.inner.set_space_penalty(&setting)?;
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

/// Makes a tokenizer from a dictionary that is loaded, and stores it in
/// `out`. The tokenizer takes what it needs of the three objects, which the
/// caller still frees.
///
/// - `mode` is the mode; null is the normal mode.
/// - `user_dictionary` is a user dictionary; null is none. One whose words
///   the dictionary cannot hold (a context ID outside its connection matrix)
///   fails the call.
/// - `space_penalty_json` (`space_penalty_json_len` bytes of UTF-8) is the
///   left-space penalty, in the forms
///   `lindera_tokenizer_builder_set_space_penalty` takes; an empty text is
///   the default of the dictionary.
///
/// The tokenizer has no filters; a builder makes one with filters.
///
/// # Safety
///
/// `dictionary`, `mode` and `user_dictionary` are null or objects that were
/// not freed. `space_penalty_json` is null with a length of 0, or points to
/// that many readable bytes. `out` and `error` are null or pointers the
/// function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_new(
    dictionary: *const LinderaDictionary,
    mode: *const LinderaMode,
    user_dictionary: *const LinderaUserDictionary,
    space_penalty_json: *const u8,
    space_penalty_json_len: usize,
    out: *mut *mut LinderaTokenizer,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { dictionary.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("dictionary is null"))?;
        // SAFETY: by the contract of this function.
        let mode = unsafe { mode.as_ref() }.map_or(Mode::Normal, |mode| mode.inner().clone());
        // SAFETY: by the contract of this function.
        let user_dictionary = unsafe { user_dictionary.as_ref() }
            .map(|user_dictionary| user_dictionary.inner().clone());
        // SAFETY: by the contract of this function.
        let space_penalty = space_penalty_arg(unsafe {
            text_arg(
                "space_penalty_json",
                space_penalty_json,
                space_penalty_json_len,
            )
        }?)?;
        let tokenizer = LinderaTokenizer {
            inner: CoreTokenizer::from_segmenter_with_space_penalty(
                mode,
                dictionary.inner().clone(),
                user_dictionary,
                &space_penalty,
            )?,
        };
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(tokenizer)) };
        Ok(())
    })
}

/// Makes a copy of a tokenizer, and stores it in `out`: a tokenizer with the
/// same dictionary, mode, filters and settings, which gives the same tokens.
/// The caller frees it with `lindera_tokenizer_free`.
///
/// The calls on one tokenizer take turns, so threads that tokenize in
/// parallel each need a tokenizer of their own, and a copy is one that does
/// not load the dictionary again: it shares the dictionary of the tokenizer
/// it was made from, and has a copy of its user dictionary. Neither of the
/// two needs the other afterwards: they are freed in any order.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `tokenizer` or `out` is
/// null.
///
/// # Safety
///
/// `tokenizer` is null or a tokenizer that was not freed. `out` and `error`
/// are null or pointers the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_clone(
    tokenizer: *const LinderaTokenizer,
    out: *mut *mut LinderaTokenizer,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let tokenizer = unsafe { tokenizer_ref(tokenizer) }?;
        let copy = LinderaTokenizer {
            inner: tokenizer.inner.clone(),
        };
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(copy)) };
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
        // SAFETY: by the contract of this function.
        unsafe {
            store_result(
                out_result,
                out_tokens,
                "out_tokens",
                LinderaTokens::EMPTY,
                || {
                    let tokenizer = tokenizer_ref(tokenizer)?;
                    let text = text_arg("text", text, text_len)?;
                    let part = tokenizer
                        .inner
                        .tokenize_with(text, TokensPart::from_tokens)?;
                    Ok(LinderaResult::from_token_parts(vec![part]))
                },
                LinderaResult::tokens,
            )
        }
    })
}

/// Tokenizes `text` (`text_len` bytes of UTF-8) and gives the surfaces of
/// the tokens alone, without their details: the fast way for a caller that
/// needs the words and where they are, and no part of speech.
///
/// On success it stores a result in `out_result` and fills `out_surfaces`:
/// `out_surfaces->surfaces[i]` for `i` below `out_surfaces->len`, which are
/// the surfaces `lindera_tokenizer_tokenize` gives. Everything
/// `out_surfaces` points to belongs to the result, which the caller frees
/// once with `lindera_result_free`.
///
/// On a failure, `*out_result` is null and `out_surfaces->len` is 0.
///
/// # Safety
///
/// `tokenizer` is null or a tokenizer that was not freed. `text` is null
/// with a `text_len` of 0, or points to `text_len` readable bytes.
/// `out_result`, `out_surfaces` and `error` are null or pointers the
/// function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_tokenize_surfaces(
    tokenizer: *const LinderaTokenizer,
    text: *const u8,
    text_len: usize,
    out_result: *mut *mut LinderaResult,
    out_surfaces: *mut LinderaSurfaces,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe {
            store_result(
                out_result,
                out_surfaces,
                "out_surfaces",
                LinderaSurfaces::EMPTY,
                || {
                    let tokenizer = tokenizer_ref(tokenizer)?;
                    let text = text_arg("text", text, text_len)?;
                    let part = tokenizer
                        .inner
                        .tokenize_with(text, SurfacesPart::from_tokens)?;
                    Ok(LinderaResult::from_surface_parts(vec![part]))
                },
                LinderaResult::surfaces,
            )
        }
    })
}

/// Tokenizes `text` (`text_len` bytes of UTF-8) and gives up to `n`
/// tokenizations, the best first, each with its cost.
///
/// - `unique` leaves out a tokenization whose word boundaries are those of
///   one before it.
/// - `cost_threshold` is null, or points to a number: tokenizations that
///   cost more than the best one plus that number are left out.
///
/// On success it stores a result in `out_result` and fills `out_nbest`:
/// `out_nbest->results[i]` for `i` below `out_nbest->len`, each with its
/// `tokens` and its `cost`. Everything `out_nbest` points to belongs to the
/// result, which the caller frees once with `lindera_result_free`.
///
/// On a failure, `*out_result` is null and `out_nbest->len` is 0.
///
/// # Safety
///
/// `tokenizer` is null or a tokenizer that was not freed. `text` is null
/// with a `text_len` of 0, or points to `text_len` readable bytes.
/// `cost_threshold` is null or points to a readable number. `out_result`,
/// `out_nbest` and `error` are null or pointers the function may write
/// through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_tokenize_nbest(
    tokenizer: *const LinderaTokenizer,
    text: *const u8,
    text_len: usize,
    n: usize,
    unique: bool,
    cost_threshold: *const i64,
    out_result: *mut *mut LinderaResult,
    out_nbest: *mut LinderaNbest,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe {
            store_result(
                out_result,
                out_nbest,
                "out_nbest",
                LinderaNbest::EMPTY,
                || {
                    let tokenizer = tokenizer_ref(tokenizer)?;
                    let text = text_arg("text", text, text_len)?;
                    let cost_threshold = cost_threshold.as_ref().copied();
                    let part = tokenizer.inner.tokenize_nbest_with(
                        text,
                        n,
                        unique,
                        cost_threshold,
                        NbestPart::from_results,
                    )?;
                    Ok(LinderaResult::from_nbest_parts(vec![part]))
                },
                LinderaResult::nbest,
            )
        }
    })
}

/// Tokenizes each of `texts_len` texts as `lindera_tokenizer_tokenize` does,
/// on up to `max_threads` threads; 0 is the number of threads the system
/// reports. `texts[i]` is a pointer and a length, bytes of UTF-8.
///
/// On success it stores a result in `out_result` and fills `out_batch`:
/// `out_batch->texts[i]` for `i` below `out_batch->len`, the tokens of each
/// text in the order of `texts`. Everything `out_batch` points to belongs to
/// the one result, which the caller frees once with `lindera_result_free`.
///
/// On a failure (the first text that fails, in the order of `texts`),
/// `*out_result` is null and `out_batch->len` is 0.
///
/// # Safety
///
/// `tokenizer` is null or a tokenizer that was not freed. `texts` is null
/// with a `texts_len` of 0, or points to `texts_len` readable strings, each
/// null with a length of 0 or a pointer to that many readable bytes.
/// `out_result`, `out_batch` and `error` are null or pointers the function
/// may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_tokenize_batch(
    tokenizer: *const LinderaTokenizer,
    texts: *const LinderaStr,
    texts_len: usize,
    max_threads: usize,
    out_result: *mut *mut LinderaResult,
    out_batch: *mut LinderaTokensBatch,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe {
            store_result(
                out_result,
                out_batch,
                "out_batch",
                LinderaTokensBatch::EMPTY,
                || {
                    let tokenizer = tokenizer_ref(tokenizer)?;
                    let texts = strs_arg("texts", texts, texts_len)?;
                    Ok(LinderaResult::from_token_parts(
                        tokenizer.inner.tokenize_batch_with(
                            &texts,
                            threads_arg(max_threads),
                            |_, tokens| TokensPart::from_tokens(tokens),
                        )?,
                    ))
                },
                LinderaResult::tokens_batch,
            )
        }
    })
}

/// Tokenizes each of `texts_len` texts as
/// `lindera_tokenizer_tokenize_surfaces` does, on up to `max_threads`
/// threads; 0 is the number of threads the system reports.
///
/// On success it stores a result in `out_result` and fills `out_batch`:
/// `out_batch->texts[i]` for `i` below `out_batch->len`, the surfaces of
/// each text in the order of `texts`. The caller frees the one result once
/// with `lindera_result_free`.
///
/// On a failure, `*out_result` is null and `out_batch->len` is 0.
///
/// # Safety
///
/// As `lindera_tokenizer_tokenize_batch`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_tokenize_surfaces_batch(
    tokenizer: *const LinderaTokenizer,
    texts: *const LinderaStr,
    texts_len: usize,
    max_threads: usize,
    out_result: *mut *mut LinderaResult,
    out_batch: *mut LinderaSurfacesBatch,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe {
            store_result(
                out_result,
                out_batch,
                "out_batch",
                LinderaSurfacesBatch::EMPTY,
                || {
                    let tokenizer = tokenizer_ref(tokenizer)?;
                    let texts = strs_arg("texts", texts, texts_len)?;
                    Ok(LinderaResult::from_surface_parts(
                        tokenizer.inner.tokenize_batch_with(
                            &texts,
                            threads_arg(max_threads),
                            |_, tokens| SurfacesPart::from_tokens(tokens),
                        )?,
                    ))
                },
                LinderaResult::surfaces_batch,
            )
        }
    })
}

/// Tokenizes each of `texts_len` texts as `lindera_tokenizer_tokenize_nbest`
/// does, with the same `n`, `unique` and `cost_threshold` for every text, on
/// up to `max_threads` threads; 0 is the number of threads the system
/// reports.
///
/// On success it stores a result in `out_result` and fills `out_batch`:
/// `out_batch->texts[i]` for `i` below `out_batch->len`, the tokenizations
/// of each text in the order of `texts`. The caller frees the one result
/// once with `lindera_result_free`.
///
/// On a failure, `*out_result` is null and `out_batch->len` is 0.
///
/// # Safety
///
/// As `lindera_tokenizer_tokenize_batch`; `cost_threshold` is null or points
/// to a readable number.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_tokenizer_tokenize_nbest_batch(
    tokenizer: *const LinderaTokenizer,
    texts: *const LinderaStr,
    texts_len: usize,
    n: usize,
    unique: bool,
    cost_threshold: *const i64,
    max_threads: usize,
    out_result: *mut *mut LinderaResult,
    out_batch: *mut LinderaNbestBatch,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe {
            store_result(
                out_result,
                out_batch,
                "out_batch",
                LinderaNbestBatch::EMPTY,
                || {
                    let tokenizer = tokenizer_ref(tokenizer)?;
                    let texts = strs_arg("texts", texts, texts_len)?;
                    let cost_threshold = cost_threshold.as_ref().copied();
                    Ok(LinderaResult::from_nbest_parts(
                        tokenizer.inner.tokenize_nbest_batch_with(
                            &texts,
                            n,
                            unique,
                            cost_threshold,
                            threads_arg(max_threads),
                            |_, results| NbestPart::from_results(results),
                        )?,
                    ))
                },
                LinderaResult::nbest_batch,
            )
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character_filter::LinderaFilteredText;
    use crate::error::{
        LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_OK, lindera_error_free,
        lindera_error_message, lindera_error_status,
    };
    use crate::result::lindera_result_free;
    use crate::test_support::outcome;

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
            let mut errors = [std::ptr::null_mut::<LinderaError>(); 12];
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
                lindera_tokenizer_builder_set_dictionary_instance(
                    null,
                    std::ptr::null(),
                    &mut errors[8],
                ),
                lindera_tokenizer_builder_set_user_dictionary_instance(
                    null,
                    std::ptr::null(),
                    &mut errors[9],
                ),
                lindera_tokenizer_builder_append_character_filter_instance(
                    null,
                    std::ptr::null(),
                    &mut errors[10],
                ),
                lindera_tokenizer_builder_append_token_filter_instance(
                    null,
                    std::ptr::null(),
                    &mut errors[11],
                ),
            ];
            for error in errors {
                assert_eq!(take_message(error).as_deref(), Some("builder is null"));
            }
            statuses
        };
        assert_eq!(statuses, [LINDERA_STATUS_INVALID_ARGUMENT; 12]);

        let mut tokenizer = std::ptr::null_mut();
        let mut error = std::ptr::null_mut();
        // SAFETY: the builder is null, which the function refuses.
        let status = unsafe { lindera_tokenizer_builder_build(null, &mut tokenizer, &mut error) };
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert!(tokenizer.is_null());
        assert_eq!(take_message(error).as_deref(), Some("builder is null"));
    }

    #[test]
    fn a_null_object_is_an_invalid_argument_for_the_builder() {
        let builder = new_builder();
        // SAFETY: the builder is live and freed once; the null objects are
        // refused.
        unsafe {
            for ((status, message), expected) in [
                (
                    outcome(|error| {
                        lindera_tokenizer_builder_set_dictionary_instance(
                            builder,
                            std::ptr::null(),
                            error,
                        )
                    }),
                    "dictionary is null",
                ),
                (
                    outcome(|error| {
                        lindera_tokenizer_builder_set_user_dictionary_instance(
                            builder,
                            std::ptr::null(),
                            error,
                        )
                    }),
                    "user_dictionary is null",
                ),
                (
                    outcome(|error| {
                        lindera_tokenizer_builder_append_character_filter_instance(
                            builder,
                            std::ptr::null(),
                            error,
                        )
                    }),
                    "filter is null",
                ),
                (
                    outcome(|error| {
                        lindera_tokenizer_builder_append_token_filter_instance(
                            builder,
                            std::ptr::null(),
                            error,
                        )
                    }),
                    "filter is null",
                ),
            ] {
                assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                assert_eq!(message, expected);
            }
            lindera_tokenizer_builder_free(builder);
        }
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
        // A tokenizer, a filter and a filtered text are used through a
        // `const` pointer from several threads; a builder is changed by one
        // thread at a time.
        assert_send_sync::<LinderaTokenizer>();
        assert_send_sync::<LinderaCharacterFilter>();
        assert_send_sync::<LinderaFilteredText>();
        assert_send_sync::<LinderaTokenFilter>();
        assert_send::<LinderaTokenizerBuilder>();
    }

    #[test]
    fn space_penalty_arg_reads_json_or_nothing() {
        assert_eq!(space_penalty_arg("").unwrap(), Value::Null);
        assert_eq!(space_penalty_arg("null").unwrap(), Value::Null);
        assert_eq!(space_penalty_arg("true").unwrap(), Value::Bool(true));
        assert_eq!(space_penalty_arg("false").unwrap(), Value::Bool(false));
        assert_eq!(
            space_penalty_arg(r#"{"rules":[{"pos":["JKS"],"cost":6000}]}"#).unwrap(),
            serde_json::json!({"rules": [{"pos": ["JKS"], "cost": 6000}]})
        );
        let err = space_penalty_arg("{").unwrap_err();
        assert_eq!(err.kind(), lindera_binding::ErrorKind::InvalidArgument);
        assert!(
            err.message()
                .starts_with("space_penalty_json is not valid JSON: "),
            "{}",
            err.message()
        );
    }

    #[test]
    fn strs_arg_reads_each_text_and_names_the_one_that_is_not_valid() {
        let first = "東京";
        let second = "";
        let texts = [
            LinderaStr {
                ptr: first.as_ptr(),
                len: first.len(),
            },
            LinderaStr {
                ptr: second.as_ptr(),
                len: second.len(),
            },
            LinderaStr::NONE,
        ];
        // SAFETY: the array and its strings are live.
        let read = unsafe { strs_arg("texts", texts.as_ptr(), texts.len()) }.unwrap();
        assert_eq!(read, ["東京", "", ""]);

        // SAFETY: a null pointer is not read.
        unsafe {
            assert!(strs_arg("texts", std::ptr::null(), 0).unwrap().is_empty());
            let err = strs_arg("texts", std::ptr::null(), 2).unwrap_err();
            assert_eq!(err.message(), "texts is null with a length of 2");
            let err = strs_arg("texts", texts.as_ptr(), usize::MAX).unwrap_err();
            assert!(
                err.message()
                    .starts_with("the number of texts is too large"),
                "{}",
                err.message()
            );
        }

        let not_utf8 = [0xe6, 0x9d];
        let texts = [
            LinderaStr {
                ptr: first.as_ptr(),
                len: first.len(),
            },
            LinderaStr {
                ptr: not_utf8.as_ptr(),
                len: not_utf8.len(),
            },
        ];
        // SAFETY: the array and its strings are live.
        let err = unsafe { strs_arg("texts", texts.as_ptr(), texts.len()) }.unwrap_err();
        assert_eq!(err.kind(), lindera_binding::ErrorKind::InvalidArgument);
        assert!(
            err.message().starts_with("texts[1] is not valid UTF-8"),
            "{}",
            err.message()
        );
    }

    #[test]
    fn threads_arg_reads_zero_as_the_default() {
        assert_eq!(threads_arg(0), None);
        assert_eq!(threads_arg(1), NonZeroUsize::new(1));
        assert_eq!(threads_arg(3), NonZeroUsize::new(3));
    }

    #[test]
    fn every_form_of_tokenize_refuses_a_null_tokenizer_and_null_outputs() {
        let text = b"text";
        let texts = [LinderaStr {
            ptr: text.as_ptr(),
            len: text.len(),
        }];
        let null = std::ptr::null::<LinderaTokenizer>();
        // One call of each form with the arguments given, which returns the
        // status, the message and whether the outputs are the empty values.
        type Outcome = (LinderaStatus, Option<String>, bool);
        // The name of a form, the message for its null output, and its call.
        type Form<'a> = (&'a str, &'a str, &'a dyn Fn(bool, bool) -> Outcome);
        let surfaces = |result_is_null: bool, out_is_null: bool| -> Outcome {
            let mut result = std::ptr::dangling_mut::<LinderaResult>();
            let mut out = LinderaSurfaces {
                surfaces: std::ptr::dangling(),
                len: 7,
                arena: LinderaStr::NONE,
            };
            let mut error = std::ptr::null_mut();
            // SAFETY: the pointers are valid or null, which is refused.
            let status = unsafe {
                lindera_tokenizer_tokenize_surfaces(
                    null,
                    text.as_ptr(),
                    text.len(),
                    if result_is_null {
                        std::ptr::null_mut()
                    } else {
                        &mut result
                    },
                    if out_is_null {
                        std::ptr::null_mut()
                    } else {
                        &mut out
                    },
                    &mut error,
                )
            };
            let emptied = (result_is_null || result.is_null())
                && (out_is_null || (out.surfaces.is_null() && out.len == 0));
            (status, take_message(error), emptied)
        };
        let nbest = |result_is_null: bool, out_is_null: bool| -> Outcome {
            let mut result = std::ptr::dangling_mut::<LinderaResult>();
            let mut out = LinderaNbest {
                results: std::ptr::dangling(),
                len: 7,
            };
            let mut error = std::ptr::null_mut();
            // SAFETY: the pointers are valid or null, which is refused.
            let status = unsafe {
                lindera_tokenizer_tokenize_nbest(
                    null,
                    text.as_ptr(),
                    text.len(),
                    3,
                    false,
                    std::ptr::null(),
                    if result_is_null {
                        std::ptr::null_mut()
                    } else {
                        &mut result
                    },
                    if out_is_null {
                        std::ptr::null_mut()
                    } else {
                        &mut out
                    },
                    &mut error,
                )
            };
            let emptied = (result_is_null || result.is_null())
                && (out_is_null || (out.results.is_null() && out.len == 0));
            (status, take_message(error), emptied)
        };
        let batch = |result_is_null: bool, out_is_null: bool| -> Outcome {
            let mut result = std::ptr::dangling_mut::<LinderaResult>();
            let mut out = LinderaTokensBatch {
                texts: std::ptr::dangling(),
                len: 7,
            };
            let mut error = std::ptr::null_mut();
            // SAFETY: the pointers are valid or null, which is refused.
            let status = unsafe {
                lindera_tokenizer_tokenize_batch(
                    null,
                    texts.as_ptr(),
                    texts.len(),
                    0,
                    if result_is_null {
                        std::ptr::null_mut()
                    } else {
                        &mut result
                    },
                    if out_is_null {
                        std::ptr::null_mut()
                    } else {
                        &mut out
                    },
                    &mut error,
                )
            };
            let emptied = (result_is_null || result.is_null())
                && (out_is_null || (out.texts.is_null() && out.len == 0));
            (status, take_message(error), emptied)
        };
        let surfaces_batch = |result_is_null: bool, out_is_null: bool| -> Outcome {
            let mut result = std::ptr::dangling_mut::<LinderaResult>();
            let mut out = LinderaSurfacesBatch {
                texts: std::ptr::dangling(),
                len: 7,
            };
            let mut error = std::ptr::null_mut();
            // SAFETY: the pointers are valid or null, which is refused.
            let status = unsafe {
                lindera_tokenizer_tokenize_surfaces_batch(
                    null,
                    texts.as_ptr(),
                    texts.len(),
                    0,
                    if result_is_null {
                        std::ptr::null_mut()
                    } else {
                        &mut result
                    },
                    if out_is_null {
                        std::ptr::null_mut()
                    } else {
                        &mut out
                    },
                    &mut error,
                )
            };
            let emptied = (result_is_null || result.is_null())
                && (out_is_null || (out.texts.is_null() && out.len == 0));
            (status, take_message(error), emptied)
        };
        let nbest_batch = |result_is_null: bool, out_is_null: bool| -> Outcome {
            let mut result = std::ptr::dangling_mut::<LinderaResult>();
            let mut out = LinderaNbestBatch {
                texts: std::ptr::dangling(),
                len: 7,
            };
            let mut error = std::ptr::null_mut();
            // SAFETY: the pointers are valid or null, which is refused.
            let status = unsafe {
                lindera_tokenizer_tokenize_nbest_batch(
                    null,
                    texts.as_ptr(),
                    texts.len(),
                    3,
                    false,
                    std::ptr::null(),
                    0,
                    if result_is_null {
                        std::ptr::null_mut()
                    } else {
                        &mut result
                    },
                    if out_is_null {
                        std::ptr::null_mut()
                    } else {
                        &mut out
                    },
                    &mut error,
                )
            };
            let emptied = (result_is_null || result.is_null())
                && (out_is_null || (out.texts.is_null() && out.len == 0));
            (status, take_message(error), emptied)
        };

        let forms: [Form; 5] = [
            ("surfaces", "out_surfaces is null", &surfaces),
            ("nbest", "out_nbest is null", &nbest),
            ("batch", "out_batch is null", &batch),
            ("surfaces_batch", "out_batch is null", &surfaces_batch),
            ("nbest_batch", "out_batch is null", &nbest_batch),
        ];
        for (form, out_message, call) in forms {
            let invalid = LINDERA_STATUS_INVALID_ARGUMENT;
            assert_eq!(
                call(false, false),
                (invalid, Some("tokenizer is null".to_string()), true),
                "{form}"
            );
            assert_eq!(
                call(true, false),
                (invalid, Some("out_result is null".to_string()), true),
                "{form}"
            );
            assert_eq!(
                call(false, true),
                (invalid, Some(out_message.to_string()), true),
                "{form}"
            );
        }
    }

    #[test]
    fn the_new_setters_refuse_null_and_values_that_are_no_setting() {
        let builder = new_builder();
        let null_builder = std::ptr::null_mut::<LinderaTokenizerBuilder>();
        let text = b"x";
        let mode = crate::mode::lindera_mode_normal();
        // SAFETY: the builder and the mode are live, and each is freed once;
        // the null pointers are refused.
        unsafe {
            let mut error = std::ptr::null_mut();
            assert_eq!(
                lindera_tokenizer_builder_set_mode(builder, std::ptr::null(), &mut error),
                LINDERA_STATUS_INVALID_ARGUMENT
            );
            assert_eq!(take_message(error).as_deref(), Some("mode is null"));
            assert_eq!(
                lindera_tokenizer_builder_set_mode(builder, mode, std::ptr::null_mut()),
                LINDERA_STATUS_OK
            );

            let mut errors = [std::ptr::null_mut::<LinderaError>(); 3];
            let statuses = [
                lindera_tokenizer_builder_set_mode(null_builder, mode, &mut errors[0]),
                lindera_tokenizer_builder_set_user_dictionary(
                    null_builder,
                    text.as_ptr(),
                    1,
                    &mut errors[1],
                ),
                lindera_tokenizer_builder_set_space_penalty(
                    null_builder,
                    std::ptr::null(),
                    0,
                    &mut errors[2],
                ),
            ];
            assert_eq!(statuses, [LINDERA_STATUS_INVALID_ARGUMENT; 3]);
            for error in errors {
                assert_eq!(take_message(error).as_deref(), Some("builder is null"));
            }

            // The space penalty: the four forms, and what is none of them.
            for setting in [&b""[..], b"null", b"true", b"false"] {
                assert_eq!(
                    lindera_tokenizer_builder_set_space_penalty(
                        builder,
                        setting.as_ptr(),
                        setting.len(),
                        std::ptr::null_mut(),
                    ),
                    LINDERA_STATUS_OK,
                    "{setting:?}"
                );
            }
            let rules = br#"{"rules":[{"pos":["JKS"],"cost":6000}]}"#;
            assert_eq!(
                lindera_tokenizer_builder_set_space_penalty(
                    builder,
                    rules.as_ptr(),
                    rules.len(),
                    std::ptr::null_mut(),
                ),
                LINDERA_STATUS_OK
            );
            for (setting, message) in [
                (
                    &b"1"[..],
                    "space_penalty must be null, a boolean or an object",
                ),
                (
                    b"[true]",
                    "space_penalty must be null, a boolean or an object",
                ),
                (br#"{"rules":1}"#, "invalid space_penalty rules"),
                (b"{", "space_penalty_json is not valid JSON"),
            ] {
                let mut error = std::ptr::null_mut();
                assert_eq!(
                    lindera_tokenizer_builder_set_space_penalty(
                        builder,
                        setting.as_ptr(),
                        setting.len(),
                        &mut error,
                    ),
                    LINDERA_STATUS_INVALID_ARGUMENT,
                    "{setting:?}"
                );
                let given = take_message(error).unwrap();
                assert!(given.starts_with(message), "{given}");
            }

            crate::mode::lindera_mode_free(mode);
            lindera_tokenizer_builder_free(builder);
        }
    }

    #[test]
    fn a_tokenizer_from_handles_needs_a_dictionary_and_an_out() {
        let mut tokenizer = std::ptr::null_mut();
        let mut error = std::ptr::null_mut();
        // SAFETY: the dictionary is null, which the function refuses.
        unsafe {
            let status = lindera_tokenizer_new(
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                &mut tokenizer,
                &mut error,
            );
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert!(tokenizer.is_null());
            assert_eq!(take_message(error).as_deref(), Some("dictionary is null"));

            let mut error = std::ptr::null_mut();
            let status = lindera_tokenizer_new(
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                std::ptr::null_mut(),
                &mut error,
            );
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(take_message(error).as_deref(), Some("out is null"));
        }
    }

    #[test]
    fn a_copy_needs_a_tokenizer_and_an_out() {
        let mut copy = std::ptr::null_mut();
        let mut error = std::ptr::null_mut();
        // SAFETY: the tokenizer is null, which the function refuses.
        unsafe {
            let status = lindera_tokenizer_clone(std::ptr::null(), &mut copy, &mut error);
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert!(copy.is_null());
            assert_eq!(take_message(error).as_deref(), Some("tokenizer is null"));

            let mut error = std::ptr::null_mut();
            let status =
                lindera_tokenizer_clone(std::ptr::null(), std::ptr::null_mut(), &mut error);
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(take_message(error).as_deref(), Some("out is null"));
        }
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
                    .map(|token| {
                        let details: Vec<String> =
                            std::slice::from_raw_parts(token.details, token.details_len)
                                .iter()
                                .map(|detail| read(*detail))
                                .collect();
                        let mut view = TokenView::from_strings(
                            &read(token.surface),
                            details.iter().map(String::as_str),
                        );
                        view.byte_start = token.byte_start;
                        view.byte_end = token.byte_end;
                        view.position = token.position;
                        view.position_length = token.position_length;
                        view.word_id = token.word_id;
                        view.is_unknown = token.flags & LINDERA_TOKEN_FLAG_UNKNOWN != 0;
                        view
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
                assert_eq!(given.surface(), expected.surface(), "{text}");
                assert_eq!(given.byte_start, expected.byte_start, "{text}");
                assert_eq!(given.byte_end, expected.byte_end, "{text}");
                assert_eq!(given.position, expected.position, "{text}");
                assert_eq!(given.position_length, expected.position_length, "{text}");
                assert_eq!(given.word_id, expected.word_id, "{text}");
                assert_eq!(given.is_unknown, expected.is_unknown, "{text}");
                assert!(given.details().eq(expected.details()), "{text}");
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
            let surfaces: Vec<&str> = tokens.iter().map(|token| token.surface()).collect();
            assert_eq!(surfaces, ["関西国際空港", "限定", "トートバッグ"]);
            assert_eq!(
                tokens
                    .iter()
                    .map(|token| (token.byte_start, token.byte_end, token.position))
                    .collect::<Vec<_>>(),
                [(0, 18, 0), (18, 24, 1), (24, 42, 2)]
            );
            assert_eq!(
                tokens[0].details().collect::<Vec<_>>(),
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
                tokens[2].details().collect::<Vec<_>>(),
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
                .map(|token| token.surface().to_string())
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
                .map(|token| token.surface().to_string())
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
                    .map(|token| token.surface().to_string())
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
                    .find(|token| token.surface() == "が")
                    .expect("no token with the surface が")
                    .detail(0)
                    .unwrap_or_default()
                    .to_string()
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
            let surfaces: Vec<&str> = given.iter().map(|token| token.surface()).collect();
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

        /// The other forms of tokenizing, the mode, the user dictionary and
        /// a tokenizer from handles.
        mod forms {
            use lindera_binding::tokenizer::NbestViews;

            use super::*;
            use crate::dictionary::{
                lindera_dictionary_free, lindera_dictionary_load, lindera_user_dictionary_free,
                lindera_user_dictionary_load_for,
            };
            use crate::mode::{
                lindera_mode_decompose, lindera_mode_free, lindera_mode_normal,
                lindera_penalty_free, lindera_penalty_new,
                lindera_penalty_set_kanji_penalty_length_penalty,
                lindera_penalty_set_other_penalty_length_penalty,
                lindera_penalty_set_other_penalty_length_threshold,
            };
            use crate::result::{LinderaSurface, LinderaToken};

            /// The text of the tests of the modes, with what each mode gives
            /// (the values of the tests of the other bindings).
            const TEXT: &str = "関西国際空港限定トートバッグ";
            const NORMAL: [&str; 3] = ["関西国際空港", "限定", "トートバッグ"];
            const DECOMPOSE: [&str; 5] = ["関西", "国際", "空港", "限定", "トートバッグ"];
            /// With a threshold of 4 for the words that are not of kanji
            /// alone, which differs from both of the above.
            const SHORT_KATAKANA: [&str; 6] = ["関西", "国際", "空港", "限定", "トー", "トバッグ"];

            /// The texts of the tests of the batches: one of them empty.
            const TEXTS: [&str; 4] = [
                "関西国際空港限定トートバッグ",
                "",
                "すもももももももものうち",
                "東京都に住んでいます。",
            ];

            /// The file of a user dictionary of the repository.
            fn user_dictionary_csv() -> String {
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../resources/user_dict/ipadic_simple_userdic.csv"
                )
                .to_string()
            }

            /// Reads a string the library lent.
            fn read(string: LinderaStr) -> String {
                // SAFETY: the strings of the tests are read while their
                // result is alive.
                unsafe {
                    std::str::from_utf8(std::slice::from_raw_parts(string.ptr, string.len))
                        .unwrap()
                        .to_string()
                }
            }

            /// Copies the tokens of a list out, as the views lindera-binding
            /// gives.
            fn views_of(tokens: LinderaTokens) -> Vec<TokenView> {
                let array: &[LinderaToken] = if tokens.len == 0 {
                    &[]
                } else {
                    // SAFETY: the list has `len` tokens, and its result is
                    // alive.
                    unsafe { std::slice::from_raw_parts(tokens.tokens, tokens.len) }
                };
                array
                    .iter()
                    .map(|token| {
                        // SAFETY: the token has `details_len` details.
                        let details: Vec<String> =
                            unsafe { std::slice::from_raw_parts(token.details, token.details_len) }
                                .iter()
                                .map(|detail| read(*detail))
                                .collect();
                        let mut view = TokenView::from_strings(
                            &read(token.surface),
                            details.iter().map(String::as_str),
                        );
                        view.byte_start = token.byte_start;
                        view.byte_end = token.byte_end;
                        view.position = token.position;
                        view.position_length = token.position_length;
                        view.word_id = token.word_id;
                        view.is_unknown = token.flags & LINDERA_TOKEN_FLAG_UNKNOWN != 0;
                        view
                    })
                    .collect()
            }

            /// Copies the surfaces of a list out, with their positions.
            fn surfaces_of(surfaces: LinderaSurfaces) -> Vec<(String, usize, usize)> {
                let array: &[LinderaSurface] = if surfaces.len == 0 {
                    &[]
                } else {
                    // SAFETY: the list has `len` surfaces, and its result is
                    // alive.
                    unsafe { std::slice::from_raw_parts(surfaces.surfaces, surfaces.len) }
                };
                array
                    .iter()
                    .map(|surface| (read(surface.surface), surface.byte_start, surface.byte_end))
                    .collect()
            }

            /// Copies the N-best results of a text out.
            fn nbest_of(nbest: LinderaNbest) -> NbestViews {
                if nbest.len == 0 {
                    return Vec::new();
                }
                // SAFETY: the list has `len` results, and its result is
                // alive.
                unsafe { std::slice::from_raw_parts(nbest.results, nbest.len) }
                    .iter()
                    .map(|result| (views_of(result.tokens), result.cost))
                    .collect()
            }

            /// The surfaces and the positions of the tokens of a text.
            fn positions(views: &[TokenView]) -> Vec<(String, usize, usize)> {
                views
                    .iter()
                    .map(|view| (view.surface().to_string(), view.byte_start, view.byte_end))
                    .collect()
            }

            /// The surfaces of the tokens `tokenizer` gives for `text`.
            fn surfaces(tokenizer: *const LinderaTokenizer, text: &str) -> Vec<String> {
                tokenize(tokenizer, text)
                    .into_iter()
                    .map(|token| token.surface().to_string())
                    .collect()
            }

            /// The tokenizer of lindera-binding with the embedded IPADIC.
            fn core_tokenizer() -> CoreTokenizer {
                let mut builder = CoreTokenizerBuilder::new().unwrap();
                builder.set_dictionary("embedded://ipadic");
                builder.build().unwrap()
            }

            /// Compares two lists of N-best results.
            fn assert_same_nbest(given: &NbestViews, expected: &NbestViews, what: &str) {
                assert_eq!(given.len(), expected.len(), "{what}");
                for ((given, given_cost), (expected, expected_cost)) in given.iter().zip(expected) {
                    assert_eq!(given_cost, expected_cost, "{what}");
                    assert_same(given, expected, what);
                }
            }

            /// The texts of a batch as the strings the C functions take.
            fn strings(texts: &[&str]) -> Vec<LinderaStr> {
                texts
                    .iter()
                    .map(|text| LinderaStr {
                        ptr: text.as_ptr(),
                        len: text.len(),
                    })
                    .collect()
            }

            /// The embedded IPADIC as a dictionary handle.
            fn ipadic_dictionary() -> *mut LinderaDictionary {
                let uri = b"embedded://ipadic";
                let mut dictionary = std::ptr::null_mut();
                // SAFETY: the pointers are valid for the call.
                let status = unsafe {
                    lindera_dictionary_load(
                        uri.as_ptr(),
                        uri.len(),
                        &mut dictionary,
                        std::ptr::null_mut(),
                    )
                };
                assert_eq!(status, LINDERA_STATUS_OK);
                dictionary
            }

            /// A tokenizer from handles; the status, the tokenizer and the
            /// message of the error.
            fn new_tokenizer(
                dictionary: *const LinderaDictionary,
                mode: *const LinderaMode,
                user_dictionary: *const LinderaUserDictionary,
                space_penalty: &[u8],
            ) -> (LinderaStatus, *mut LinderaTokenizer, Option<String>) {
                let mut tokenizer = std::ptr::null_mut();
                let mut error = std::ptr::null_mut();
                // SAFETY: the handles are live or null, and the other
                // pointers valid for the call.
                let status = unsafe {
                    lindera_tokenizer_new(
                        dictionary,
                        mode,
                        user_dictionary,
                        space_penalty.as_ptr(),
                        space_penalty.len(),
                        &mut tokenizer,
                        &mut error,
                    )
                };
                (status, tokenizer, take_message(error))
            }

            #[test]
            fn the_surfaces_are_those_of_the_tokens() {
                let tokenizer = build(ipadic_builder());
                for text in TEXTS {
                    let mut result = std::ptr::null_mut();
                    let mut out = LinderaSurfaces::EMPTY;
                    let mut error = std::ptr::null_mut();
                    // SAFETY: the tokenizer is live, the pointers are valid,
                    // and the result is freed once after it is copied.
                    let given = unsafe {
                        let status = lindera_tokenizer_tokenize_surfaces(
                            tokenizer,
                            text.as_ptr(),
                            text.len(),
                            &mut result,
                            &mut out,
                            &mut error,
                        );
                        assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                        assert!(!result.is_null());
                        let given = surfaces_of(out);
                        lindera_result_free(result);
                        given
                    };
                    assert_eq!(given, positions(&tokenize(tokenizer, text)), "{text}");
                }
                // SAFETY: the tokenizer is live and freed once.
                unsafe { lindera_tokenizer_free(tokenizer) };
            }

            #[test]
            fn the_nbest_results_are_those_of_lindera_binding() {
                let tokenizer = build(ipadic_builder());
                let core = core_tokenizer();
                let text = "すもももももももものうち";
                let nbest = |n: usize, unique: bool, threshold: Option<i64>| -> NbestViews {
                    let mut result = std::ptr::null_mut();
                    let mut out = LinderaNbest::EMPTY;
                    let mut error = std::ptr::null_mut();
                    // SAFETY: the tokenizer is live, the pointers are valid
                    // (the threshold is null or a local number), and the
                    // result is freed once after it is copied.
                    unsafe {
                        let status = lindera_tokenizer_tokenize_nbest(
                            tokenizer,
                            text.as_ptr(),
                            text.len(),
                            n,
                            unique,
                            threshold
                                .as_ref()
                                .map_or(std::ptr::null(), |threshold| threshold as *const i64),
                            &mut result,
                            &mut out,
                            &mut error,
                        );
                        assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                        let given = nbest_of(out);
                        lindera_result_free(result);
                        given
                    }
                };

                for (n, unique, threshold) in [
                    (1, false, None),
                    (3, false, None),
                    (5, true, None),
                    (5, false, Some(0)),
                    (5, false, Some(1000)),
                    (0, false, None),
                ] {
                    let given = nbest(n, unique, threshold);
                    let expected = core.tokenize_nbest(text, n, unique, threshold).unwrap();
                    assert_same_nbest(&given, &expected, &format!("{n} {unique} {threshold:?}"));
                }

                // What the arguments mean, on the values themselves.
                let three = nbest(3, false, None);
                assert_eq!(three.len(), 3);
                assert!(three[0].1 <= three[1].1 && three[1].1 <= three[2].1);
                assert_same(&three[0].0, &tokenize(tokenizer, text), "the best");
                assert_ne!(positions(&three[0].0), positions(&three[1].0));
                assert!(nbest(0, false, None).is_empty());
                // Only the tokenizations as cheap as the best one.
                let cheapest = nbest(5, false, Some(0));
                assert!(!cheapest.is_empty() && cheapest.len() < 5);
                assert!(cheapest.iter().all(|(_, cost)| *cost == three[0].1));

                // SAFETY: the tokenizer is live and freed once.
                unsafe { lindera_tokenizer_free(tokenizer) };
            }

            #[test]
            fn a_batch_gives_what_each_text_gives_alone() {
                let tokenizer = build(ipadic_builder());
                let texts = strings(&TEXTS);
                for max_threads in [0, 1, 3] {
                    let mut result = std::ptr::null_mut();
                    let mut out = LinderaTokensBatch::EMPTY;
                    let mut error = std::ptr::null_mut();
                    // SAFETY: the tokenizer and the texts are live, the
                    // pointers are valid, and the result is freed once.
                    unsafe {
                        let status = lindera_tokenizer_tokenize_batch(
                            tokenizer,
                            texts.as_ptr(),
                            texts.len(),
                            max_threads,
                            &mut result,
                            &mut out,
                            &mut error,
                        );
                        assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                        assert_eq!(out.len, TEXTS.len());
                        let lists = std::slice::from_raw_parts(out.texts, out.len);
                        for (list, text) in lists.iter().zip(TEXTS) {
                            assert_same(&views_of(*list), &tokenize(tokenizer, text), text);
                        }
                        assert_eq!(lists[1].len, 0);
                        lindera_result_free(result);
                    }
                }

                // No text: a result, with no list.
                let mut result = std::ptr::null_mut();
                let mut out = LinderaTokensBatch::EMPTY;
                // SAFETY: the tokenizer is live, and the result freed once.
                unsafe {
                    let status = lindera_tokenizer_tokenize_batch(
                        tokenizer,
                        std::ptr::null(),
                        0,
                        0,
                        &mut result,
                        &mut out,
                        std::ptr::null_mut(),
                    );
                    assert_eq!(status, LINDERA_STATUS_OK);
                    assert!(!result.is_null());
                    assert_eq!(out.len, 0);
                    lindera_result_free(result);
                }

                // A text that is not UTF-8 fails the batch, with its index.
                let not_utf8 = [0xe6, 0x9d];
                let mut texts = strings(&TEXTS);
                texts[2] = LinderaStr {
                    ptr: not_utf8.as_ptr(),
                    len: not_utf8.len(),
                };
                let mut result = std::ptr::null_mut();
                let mut out = LinderaTokensBatch::EMPTY;
                let mut error = std::ptr::null_mut();
                // SAFETY: the tokenizer and the texts are live.
                unsafe {
                    let status = lindera_tokenizer_tokenize_batch(
                        tokenizer,
                        texts.as_ptr(),
                        texts.len(),
                        0,
                        &mut result,
                        &mut out,
                        &mut error,
                    );
                    assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                    assert!(result.is_null());
                    assert_eq!(out.len, 0);
                    let message = take_message(error).unwrap();
                    assert!(
                        message.starts_with("texts[2] is not valid UTF-8"),
                        "{message}"
                    );
                    lindera_tokenizer_free(tokenizer);
                }
            }

            /// The lines of 坊っちゃん (314 KB): input enough for a batch
            /// to start threads, which take 16 KiB each, with the empty
            /// lines between its paragraphs.
            fn bocchan() -> Vec<String> {
                let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../resources/bocchan.txt");
                std::fs::read_to_string(path)
                    .unwrap()
                    .lines()
                    .map(str::to_string)
                    .collect()
            }

            /// The batches of a large input run on threads, which pack the
            /// tokens of their texts: each text gets, field by field, what
            /// the views of lindera-binding give for it, in the order of the
            /// texts, whatever the number of threads.
            #[test]
            fn the_batches_on_threads_give_the_tokens_of_lindera_binding() {
                let tokenizer = build(ipadic_builder());
                let core = core_tokenizer();
                let lines = bocchan();
                let texts: Vec<&str> = lines.iter().map(String::as_str).collect();
                assert!(texts.concat().len() > 8 * 16 * 1024);
                assert!(texts.iter().any(|text| text.is_empty()));
                let strs = strings(&texts);
                // The N-best results of a share of the texts, still enough
                // for two threads.
                let nbest_texts = &texts[..texts.len() / 4];
                assert!(nbest_texts.concat().len() > 2 * 16 * 1024);
                let nbest_strs = strings(nbest_texts);

                let tokens: Vec<Vec<TokenView>> = texts
                    .iter()
                    .map(|text| core.tokenize(text).unwrap())
                    .collect();
                let nbest: Vec<NbestViews> = nbest_texts
                    .iter()
                    .map(|text| core.tokenize_nbest(text, 2, false, None).unwrap())
                    .collect();

                for max_threads in [0, 1, 2, 8] {
                    // SAFETY: the tokenizer and the texts are live, the
                    // pointers are valid, and each result is freed once,
                    // after its lists are read.
                    unsafe {
                        let mut result = std::ptr::null_mut();
                        let mut out = LinderaTokensBatch::EMPTY;
                        let mut error = std::ptr::null_mut();
                        let status = lindera_tokenizer_tokenize_batch(
                            tokenizer,
                            strs.as_ptr(),
                            strs.len(),
                            max_threads,
                            &mut result,
                            &mut out,
                            &mut error,
                        );
                        assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                        let lists = std::slice::from_raw_parts(out.texts, out.len);
                        assert_eq!(lists.len(), texts.len());
                        for ((list, expected), text) in lists.iter().zip(&tokens).zip(&texts) {
                            assert_same(&views_of(*list), expected, text);
                            assert_eq!(list.arena.ptr, lists[0].arena.ptr, "one block");
                        }
                        lindera_result_free(result);

                        let mut result = std::ptr::null_mut();
                        let mut out = LinderaSurfacesBatch::EMPTY;
                        let status = lindera_tokenizer_tokenize_surfaces_batch(
                            tokenizer,
                            strs.as_ptr(),
                            strs.len(),
                            max_threads,
                            &mut result,
                            &mut out,
                            &mut error,
                        );
                        assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                        let lists = std::slice::from_raw_parts(out.texts, out.len);
                        assert_eq!(lists.len(), texts.len());
                        for (list, expected) in lists.iter().zip(&tokens) {
                            assert_eq!(surfaces_of(*list), positions(expected));
                        }
                        lindera_result_free(result);

                        let mut result = std::ptr::null_mut();
                        let mut out = LinderaNbestBatch::EMPTY;
                        let status = lindera_tokenizer_tokenize_nbest_batch(
                            tokenizer,
                            nbest_strs.as_ptr(),
                            nbest_strs.len(),
                            2,
                            false,
                            std::ptr::null(),
                            max_threads,
                            &mut result,
                            &mut out,
                            &mut error,
                        );
                        assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                        let lists = std::slice::from_raw_parts(out.texts, out.len);
                        assert_eq!(lists.len(), nbest_texts.len());
                        for ((list, expected), text) in lists.iter().zip(&nbest).zip(nbest_texts) {
                            assert_same_nbest(&nbest_of(*list), expected, text);
                        }
                        lindera_result_free(result);
                    }
                }

                // SAFETY: the tokenizer is live and freed once.
                unsafe { lindera_tokenizer_free(tokenizer) };
            }

            #[test]
            fn the_batches_of_surfaces_and_of_nbest_give_what_each_text_gives_alone() {
                let tokenizer = build(ipadic_builder());
                let core = core_tokenizer();
                let texts = strings(&TEXTS);
                for max_threads in [0, 2] {
                    let mut result = std::ptr::null_mut();
                    let mut out = LinderaSurfacesBatch::EMPTY;
                    let mut error = std::ptr::null_mut();
                    // SAFETY: the tokenizer and the texts are live, the
                    // pointers are valid, and each result is freed once.
                    unsafe {
                        let status = lindera_tokenizer_tokenize_surfaces_batch(
                            tokenizer,
                            texts.as_ptr(),
                            texts.len(),
                            max_threads,
                            &mut result,
                            &mut out,
                            &mut error,
                        );
                        assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                        assert_eq!(out.len, TEXTS.len());
                        let lists = std::slice::from_raw_parts(out.texts, out.len);
                        for (list, text) in lists.iter().zip(TEXTS) {
                            assert_eq!(
                                surfaces_of(*list),
                                positions(&tokenize(tokenizer, text)),
                                "{text}"
                            );
                        }
                        lindera_result_free(result);

                        let mut result = std::ptr::null_mut();
                        let mut out = LinderaNbestBatch::EMPTY;
                        let mut error = std::ptr::null_mut();
                        let threshold = 2000_i64;
                        let status = lindera_tokenizer_tokenize_nbest_batch(
                            tokenizer,
                            texts.as_ptr(),
                            texts.len(),
                            3,
                            true,
                            &threshold,
                            max_threads,
                            &mut result,
                            &mut out,
                            &mut error,
                        );
                        assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                        assert_eq!(out.len, TEXTS.len());
                        let lists = std::slice::from_raw_parts(out.texts, out.len);
                        for (list, text) in lists.iter().zip(TEXTS) {
                            let expected =
                                core.tokenize_nbest(text, 3, true, Some(threshold)).unwrap();
                            assert_same_nbest(&nbest_of(*list), &expected, text);
                        }
                        lindera_result_free(result);
                    }
                }
                // SAFETY: the tokenizer is live and freed once.
                unsafe { lindera_tokenizer_free(tokenizer) };
            }

            #[test]
            fn a_tokenizer_from_handles_has_its_mode() {
                let dictionary = ipadic_dictionary();
                // SAFETY: the handles are live, and each is freed once.
                unsafe {
                    let normal = lindera_mode_normal();
                    let decompose = lindera_mode_decompose(std::ptr::null());
                    let penalty = lindera_penalty_new();
                    lindera_penalty_set_other_penalty_length_threshold(
                        penalty,
                        4,
                        std::ptr::null_mut(),
                    );
                    lindera_penalty_set_other_penalty_length_penalty(
                        penalty,
                        3000,
                        std::ptr::null_mut(),
                    );
                    let short_katakana = lindera_mode_decompose(penalty);
                    lindera_penalty_set_kanji_penalty_length_penalty(
                        penalty,
                        0,
                        std::ptr::null_mut(),
                    );
                    lindera_penalty_set_other_penalty_length_penalty(
                        penalty,
                        0,
                        std::ptr::null_mut(),
                    );
                    // Without length penalties, decompose mode keeps the
                    // compound whole, as normal mode does.
                    let no_penalty = lindera_mode_decompose(penalty);
                    lindera_penalty_free(penalty);

                    let cases: [(*const LinderaMode, &[&str]); 5] = [
                        (std::ptr::null(), &NORMAL),
                        (normal, &NORMAL),
                        (decompose, &DECOMPOSE),
                        (short_katakana, &SHORT_KATAKANA),
                        (no_penalty, &NORMAL),
                    ];
                    for (mode, expected) in cases {
                        let (status, tokenizer, message) =
                            new_tokenizer(dictionary, mode, std::ptr::null(), b"");
                        assert_eq!(status, LINDERA_STATUS_OK, "{message:?}");
                        assert_eq!(surfaces(tokenizer, TEXT), expected);
                        lindera_tokenizer_free(tokenizer);
                    }

                    // The tokenizer keeps what it needs: it works after the
                    // dictionary and the mode are freed.
                    let (_, tokenizer, _) =
                        new_tokenizer(dictionary, decompose, std::ptr::null(), b"");
                    for mode in [normal, decompose, short_katakana, no_penalty] {
                        lindera_mode_free(mode);
                    }
                    lindera_dictionary_free(dictionary);
                    assert_eq!(surfaces(tokenizer, TEXT), DECOMPOSE);
                    lindera_tokenizer_free(tokenizer);
                }
            }

            #[test]
            fn the_builder_takes_a_mode() {
                // SAFETY: the handles are live, and each is freed once.
                unsafe {
                    let decompose = lindera_mode_decompose(std::ptr::null());
                    let builder = ipadic_builder();
                    assert_eq!(
                        lindera_tokenizer_builder_set_mode(
                            builder,
                            decompose,
                            std::ptr::null_mut()
                        ),
                        LINDERA_STATUS_OK
                    );
                    // The builder has a copy: the mode is freed before the
                    // tokenizer is built.
                    lindera_mode_free(decompose);
                    let tokenizer = build(builder);
                    assert_eq!(surfaces(tokenizer, TEXT), DECOMPOSE);
                    lindera_tokenizer_free(tokenizer);

                    let tokenizer = build(ipadic_builder());
                    assert_eq!(surfaces(tokenizer, TEXT), NORMAL);
                    lindera_tokenizer_free(tokenizer);
                }
            }

            #[test]
            fn a_user_dictionary_adds_its_words() {
                let text = "東京スカイツリーの最寄り駅";
                let csv = user_dictionary_csv();
                let dictionary = ipadic_dictionary();
                // SAFETY: the handles are live, and each is freed once.
                unsafe {
                    // Without the user dictionary the word is several.
                    let (_, plain, _) =
                        new_tokenizer(dictionary, std::ptr::null(), std::ptr::null(), b"");
                    let baseline = surfaces(plain, text);
                    assert_ne!(baseline[0], "東京スカイツリー", "{baseline:?}");
                    lindera_tokenizer_free(plain);

                    let mut user_dictionary = std::ptr::null_mut();
                    let mut error = std::ptr::null_mut();
                    let status = lindera_user_dictionary_load_for(
                        csv.as_ptr(),
                        csv.len(),
                        dictionary,
                        &mut user_dictionary,
                        &mut error,
                    );
                    assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                    let (status, tokenizer, message) =
                        new_tokenizer(dictionary, std::ptr::null(), user_dictionary, b"");
                    assert_eq!(status, LINDERA_STATUS_OK, "{message:?}");
                    // The tokenizer has a copy of the user dictionary.
                    lindera_user_dictionary_free(user_dictionary);
                    lindera_dictionary_free(dictionary);
                    let tokens = tokenize(tokenizer, text);
                    assert_eq!(tokens[0].surface(), "東京スカイツリー");
                    assert_eq!(tokens[0].detail(0), Some("カスタム名詞"));
                    lindera_tokenizer_free(tokenizer);

                    // The builder takes the path of the file.
                    let builder = ipadic_builder();
                    assert_eq!(
                        lindera_tokenizer_builder_set_user_dictionary(
                            builder,
                            csv.as_ptr(),
                            csv.len(),
                            std::ptr::null_mut(),
                        ),
                        LINDERA_STATUS_OK
                    );
                    let tokenizer = build(builder);
                    assert_eq!(surfaces(tokenizer, text)[0], "東京スカイツリー");
                    lindera_tokenizer_free(tokenizer);
                }
            }

            /// Makes a copy of a tokenizer.
            fn copy_of(tokenizer: *const LinderaTokenizer) -> *mut LinderaTokenizer {
                let mut copy = std::ptr::null_mut();
                let mut error = std::ptr::null_mut();
                // SAFETY: the tokenizer is live, and the pointers valid.
                let status = unsafe { lindera_tokenizer_clone(tokenizer, &mut copy, &mut error) };
                assert_eq!(status, LINDERA_STATUS_OK, "{:?}", take_message(error));
                assert!(!copy.is_null());
                copy
            }

            #[test]
            fn a_copy_tokenizes_as_the_tokenizer_it_was_made_from() {
                let text = "東京スカイツリーの最寄り駅";
                let csv = user_dictionary_csv();
                let builder = ipadic_builder();
                // SAFETY: the builder is live; each tokenizer is freed once,
                // and the copy is used after the tokenizer it was made from
                // is freed.
                unsafe {
                    assert_eq!(
                        lindera_tokenizer_builder_set_user_dictionary(
                            builder,
                            csv.as_ptr(),
                            csv.len(),
                            std::ptr::null_mut(),
                        ),
                        LINDERA_STATUS_OK
                    );
                    let tokenizer = build(builder);
                    let expected = tokenize(tokenizer, text);
                    // The setting of the builder shows in the tokens.
                    assert_eq!(expected[0].surface(), "東京スカイツリー");

                    let copy = copy_of(tokenizer);
                    assert_ne!(copy, tokenizer);
                    lindera_tokenizer_free(tokenizer);
                    assert_same(&tokenize(copy, text), &expected, "the copy");

                    // A copy of the copy, freed after it.
                    let second = copy_of(copy);
                    lindera_tokenizer_free(copy);
                    assert_same(&tokenize(second, text), &expected, "the copy of the copy");
                    lindera_tokenizer_free(second);
                }
            }

            #[test]
            fn each_thread_tokenizes_with_a_copy_of_its_own() {
                /// A tokenizer that is moved to a thread.
                struct Owned(*mut LinderaTokenizer);
                // SAFETY: any thread may use and free a tokenizer.
                unsafe impl Send for Owned {}

                let tokenizer = build(ipadic_builder());
                let expected = expected("すもももももももものうち");
                let copies: Vec<Owned> = (0..8).map(|_| Owned(copy_of(tokenizer))).collect();
                // SAFETY: the copies do not need the tokenizer they were
                // made from.
                unsafe { lindera_tokenizer_free(tokenizer) };
                std::thread::scope(|scope| {
                    for copy in copies {
                        let expected = &expected;
                        scope.spawn(move || {
                            let copy = copy;
                            for _ in 0..50 {
                                let given = tokenize(copy.0, "すもももももももものうち");
                                assert_same(&given, expected, "a thread with a copy");
                            }
                            // SAFETY: the thread owns the copy, and frees it
                            // once.
                            unsafe { lindera_tokenizer_free(copy.0) };
                        });
                    }
                });
            }

            #[test]
            fn the_space_penalty_of_a_dictionary_without_rules() {
                // IPADIC ships no rules: `true`, which requires them, fails
                // where the setting is applied; the other forms do not.
                let dictionary = ipadic_dictionary();
                // SAFETY: the handles are live, and each is freed once.
                unsafe {
                    for setting in [&b""[..], b"null", b"false"] {
                        let (status, tokenizer, message) =
                            new_tokenizer(dictionary, std::ptr::null(), std::ptr::null(), setting);
                        assert_eq!(status, LINDERA_STATUS_OK, "{setting:?} {message:?}");
                        lindera_tokenizer_free(tokenizer);
                    }
                    let (status, tokenizer, message) =
                        new_tokenizer(dictionary, std::ptr::null(), std::ptr::null(), b"true");
                    assert_ne!(status, LINDERA_STATUS_OK);
                    assert!(tokenizer.is_null());
                    assert!(message.is_some());
                    let (status, tokenizer, message) =
                        new_tokenizer(dictionary, std::ptr::null(), std::ptr::null(), b"[1]");
                    assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
                    assert!(tokenizer.is_null());
                    assert!(
                        message
                            .unwrap()
                            .starts_with("space_penalty must be null, a boolean or an object")
                    );
                    lindera_dictionary_free(dictionary);

                    // The builder: `true` is reported when the tokenizer is
                    // built, and `false` builds.
                    for (setting, builds) in [(&b"true"[..], false), (b"false", true)] {
                        let builder = ipadic_builder();
                        assert_eq!(
                            lindera_tokenizer_builder_set_space_penalty(
                                builder,
                                setting.as_ptr(),
                                setting.len(),
                                std::ptr::null_mut(),
                            ),
                            LINDERA_STATUS_OK
                        );
                        let mut tokenizer = std::ptr::null_mut();
                        let status = lindera_tokenizer_builder_build(
                            builder,
                            &mut tokenizer,
                            std::ptr::null_mut(),
                        );
                        assert_eq!(status == LINDERA_STATUS_OK, builds, "{setting:?}");
                        lindera_tokenizer_free(tokenizer);
                        lindera_tokenizer_builder_free(builder);
                    }
                }
            }
        }
    }
}

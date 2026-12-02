//! Loading a dictionary.

use lindera::dictionary::{Dictionary, load_dictionary};
use lindera_binding::CoreError;

use crate::error::{LinderaError, LinderaStatus};
use crate::string::{LinderaStr, text_arg};

/// A dictionary that is loaded. `lindera_dictionary_load` gives one and
/// `lindera_dictionary_free` frees it.
pub struct LinderaDictionary {
    /// The dictionary of lindera.
    inner: Dictionary,
}

/// Loads a dictionary, and stores it in `out`.
///
/// `uri` is `uri_len` bytes of UTF-8: the path of a directory that holds a
/// built dictionary, or `embedded://<name>` (for example
/// `embedded://ipadic`) for a dictionary the library was built with.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null or `uri`
/// is not UTF-8, with `LINDERA_STATUS_IO` when the path does not exist, and
/// with `LINDERA_STATUS_DICTIONARY` when the library was not built with the
/// embedded dictionary that is named.
///
/// # Safety
///
/// `uri` is null with a `uri_len` of 0, or points to `uri_len` readable
/// bytes. `out` and `error` are null or pointers the function may write a
/// pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_dictionary_load(
    uri: *const u8,
    uri_len: usize,
    out: *mut *mut LinderaDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let uri = unsafe { text_arg("uri", uri, uri_len) }?;
        let inner = load_dictionary(uri).map_err(|err| {
            let err = CoreError::from(err);
            CoreError::new(
                err.kind(),
                format!("Failed to load dictionary from '{uri}': {err}"),
            )
        })?;
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(LinderaDictionary { inner })) };
        Ok(())
    })
}

/// Frees a dictionary. Null does nothing. A tokenizer that was built from
/// the dictionary keeps what it needs of it.
///
/// # Safety
///
/// `dictionary` is null or a dictionary a function of this library gave,
/// which was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_dictionary_free(dictionary: *mut LinderaDictionary) {
    guard_or!((), {
        if !dictionary.is_null() {
            // SAFETY: by the contract of this function, `dictionary` came
            // from `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(dictionary) });
        }
    })
}

/// The name of a dictionary, from its metadata (for example `"ipadic"`). It
/// is valid until the dictionary is freed. No string for null.
///
/// # Safety
///
/// `dictionary` is null or a dictionary that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_dictionary_metadata_name(
    dictionary: *const LinderaDictionary,
) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        match unsafe { dictionary.as_ref() } {
            Some(dictionary) => LinderaStr::borrow(&dictionary.inner.metadata.name),
            None => LinderaStr::NONE,
        }
    })
}

/// The character encoding the metadata of a dictionary records (for example
/// `"UTF-8"`). It is valid until the dictionary is freed. No string for
/// null.
///
/// # Safety
///
/// `dictionary` is null or a dictionary that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_dictionary_metadata_encoding(
    dictionary: *const LinderaDictionary,
) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        match unsafe { dictionary.as_ref() } {
            Some(dictionary) => LinderaStr::borrow(&dictionary.inner.metadata.encoding),
            None => LinderaStr::NONE,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{
        LINDERA_STATUS_DICTIONARY, LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_IO,
        LINDERA_STATUS_OK, lindera_error_free, lindera_error_message, lindera_error_status,
    };

    /// Loads a dictionary and returns the status, the handle and the
    /// message of the error, which is freed.
    fn load(uri: &[u8]) -> (LinderaStatus, *mut LinderaDictionary, Option<String>) {
        let mut dictionary = std::ptr::null_mut();
        let mut error = std::ptr::null_mut();
        // SAFETY: the pointer and the length are those of `uri`, and the
        // two others point to local variables.
        let status = unsafe {
            lindera_dictionary_load(uri.as_ptr(), uri.len(), &mut dictionary, &mut error)
        };
        let message = if error.is_null() {
            None
        } else {
            // SAFETY: `error` is a live error, freed once here.
            unsafe {
                assert_eq!(lindera_error_status(error), status);
                let message = lindera_error_message(error);
                let text =
                    std::str::from_utf8(std::slice::from_raw_parts(message.ptr, message.len))
                        .unwrap()
                        .to_string();
                lindera_error_free(error);
                Some(text)
            }
        };
        (status, dictionary, message)
    }

    #[test]
    fn a_dictionary_that_does_not_exist_is_an_error_with_its_uri() {
        let (status, dictionary, message) = load(b"/no/such/dictionary");
        assert_eq!(status, LINDERA_STATUS_IO);
        assert!(dictionary.is_null());
        let message = message.unwrap();
        assert!(
            message.starts_with("Failed to load dictionary from '/no/such/dictionary': "),
            "{message}"
        );

        let (status, dictionary, message) = load(b"embedded://no-such-dictionary");
        assert_eq!(status, LINDERA_STATUS_DICTIONARY, "{message:?}");
        assert!(dictionary.is_null());
    }

    #[test]
    fn a_uri_that_is_not_utf8_is_an_invalid_argument() {
        let (status, dictionary, message) = load(&[0xff, 0xfe]);
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert!(dictionary.is_null());
        assert!(message.unwrap().starts_with("uri is not valid UTF-8"));
    }

    #[test]
    fn a_null_out_is_an_invalid_argument() {
        let uri = b"embedded://ipadic";
        // SAFETY: `out` is null, which the function refuses before it loads.
        let status = unsafe {
            lindera_dictionary_load(
                uri.as_ptr(),
                uri.len(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
    }

    #[test]
    fn null_is_no_dictionary() {
        // SAFETY: null is allowed by each of the three functions.
        unsafe {
            assert!(
                lindera_dictionary_metadata_name(std::ptr::null())
                    .ptr
                    .is_null()
            );
            assert!(
                lindera_dictionary_metadata_encoding(std::ptr::null())
                    .ptr
                    .is_null()
            );
            lindera_dictionary_free(std::ptr::null_mut());
        }
    }

    #[cfg(feature = "embed-ipadic")]
    #[test]
    fn an_embedded_dictionary_is_loaded_with_its_metadata() {
        let (status, dictionary, message) = load(b"embedded://ipadic");
        assert_eq!(status, LINDERA_STATUS_OK, "{message:?}");
        assert!(!dictionary.is_null());
        // SAFETY: `dictionary` is a live dictionary, freed once at the end.
        unsafe {
            let name = lindera_dictionary_metadata_name(dictionary);
            assert_eq!(std::slice::from_raw_parts(name.ptr, name.len), b"ipadic");
            let encoding = lindera_dictionary_metadata_encoding(dictionary);
            assert_eq!(
                std::slice::from_raw_parts(encoding.ptr, encoding.len),
                b"UTF-8"
            );
            lindera_dictionary_free(dictionary);
        }
    }
}

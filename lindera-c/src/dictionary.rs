//! Loading a dictionary and a user dictionary.

use lindera::dictionary::{Dictionary, UserDictionary, load_dictionary, load_user_dictionary_for};
use lindera_binding::CoreError;

use crate::error::{LinderaError, LinderaStatus};
use crate::string::{LinderaStr, text_arg};

/// A dictionary that is loaded. `lindera_dictionary_load` gives one and
/// `lindera_dictionary_free` frees it.
pub struct LinderaDictionary {
    /// The dictionary of lindera.
    inner: Dictionary,
}

impl LinderaDictionary {
    /// The dictionary of lindera this handle holds.
    pub(crate) fn inner(&self) -> &Dictionary {
        &self.inner
    }
}

/// A user dictionary that is loaded: words a program adds to those of a
/// dictionary. `lindera_user_dictionary_load_for` gives one and
/// `lindera_user_dictionary_free` frees it.
pub struct LinderaUserDictionary {
    /// The user dictionary of lindera.
    inner: UserDictionary,
}

impl LinderaUserDictionary {
    /// The user dictionary of lindera this handle holds.
    pub(crate) fn inner(&self) -> &UserDictionary {
        &self.inner
    }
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

/// Loads a user dictionary for a dictionary, and stores it in `out`.
///
/// `uri` is `uri_len` bytes of UTF-8: the path of a `.csv` file, which is
/// built with the metadata of `dictionary` and checked against its
/// connection matrix, or of a `.bin` file, a user dictionary that was built
/// before. A line of a CSV that the dictionary cannot hold (a context ID
/// outside its matrix, for one) fails the call, with the line and the
/// surface in the message.
///
/// # Safety
///
/// `uri` is null with a `uri_len` of 0, or points to `uri_len` readable
/// bytes. `dictionary` is null or a dictionary that was not freed. `out` and
/// `error` are null or pointers the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_user_dictionary_load_for(
    uri: *const u8,
    uri_len: usize,
    dictionary: *const LinderaDictionary,
    out: *mut *mut LinderaUserDictionary,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let uri = unsafe { text_arg("uri", uri, uri_len) }?;
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { dictionary.as_ref() }
            .ok_or_else(|| CoreError::invalid_argument("dictionary is null"))?;
        let inner = load_user_dictionary_for(uri, &dictionary.inner).map_err(|err| {
            let err = CoreError::from(err);
            CoreError::new(
                err.kind(),
                format!("Failed to load user dictionary from '{uri}': {err}"),
            )
        })?;
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(LinderaUserDictionary { inner })) };
        Ok(())
    })
}

/// Frees a user dictionary. Null does nothing. A tokenizer that was made
/// with the user dictionary has a copy of it.
///
/// # Safety
///
/// `user_dictionary` is null or a user dictionary a function of this library
/// gave, which was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_user_dictionary_free(user_dictionary: *mut LinderaUserDictionary) {
    guard_or!((), {
        if !user_dictionary.is_null() {
            // SAFETY: by the contract of this function, `user_dictionary`
            // came from `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(user_dictionary) });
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

    #[test]
    fn a_user_dictionary_needs_a_dictionary_and_an_out() {
        let uri = b"userdic.csv";
        let mut user_dictionary = std::ptr::null_mut();
        let mut error = std::ptr::null_mut();
        // SAFETY: the dictionary is null, which the function refuses, and
        // each error is freed once.
        unsafe {
            let status = lindera_user_dictionary_load_for(
                uri.as_ptr(),
                uri.len(),
                std::ptr::null(),
                &mut user_dictionary,
                &mut error,
            );
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert!(user_dictionary.is_null());
            let message = lindera_error_message(error);
            assert_eq!(
                std::slice::from_raw_parts(message.ptr, message.len),
                b"dictionary is null"
            );
            lindera_error_free(error);

            let status = lindera_user_dictionary_load_for(
                uri.as_ptr(),
                uri.len(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            lindera_user_dictionary_free(std::ptr::null_mut());
        }
    }

    #[cfg(feature = "embed-ipadic")]
    #[test]
    fn a_user_dictionary_is_loaded_for_a_dictionary_and_its_errors_name_the_file() {
        /// Loads a user dictionary for `dictionary`; the status, the handle
        /// and the message of the error, which is freed.
        fn load_for(
            uri: &str,
            dictionary: *const LinderaDictionary,
        ) -> (LinderaStatus, *mut LinderaUserDictionary, Option<String>) {
            let mut user_dictionary = std::ptr::null_mut();
            let mut error = std::ptr::null_mut();
            // SAFETY: the dictionary is live and the pointers are valid; the
            // error is freed once.
            unsafe {
                let status = lindera_user_dictionary_load_for(
                    uri.as_ptr(),
                    uri.len(),
                    dictionary,
                    &mut user_dictionary,
                    &mut error,
                );
                let message = (!error.is_null()).then(|| {
                    let message = lindera_error_message(error);
                    let text =
                        std::str::from_utf8(std::slice::from_raw_parts(message.ptr, message.len))
                            .unwrap()
                            .to_string();
                    lindera_error_free(error);
                    text
                });
                (status, user_dictionary, message)
            }
        }

        let (status, dictionary, _) = load(b"embedded://ipadic");
        assert_eq!(status, LINDERA_STATUS_OK);

        let csv = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../resources/user_dict/ipadic_simple_userdic.csv"
        );
        let (status, user_dictionary, message) = load_for(csv, dictionary);
        assert_eq!(status, LINDERA_STATUS_OK, "{message:?}");
        assert!(!user_dictionary.is_null());
        // SAFETY: the user dictionary is live and freed once.
        unsafe { lindera_user_dictionary_free(user_dictionary) };

        // A file that does not exist: the message has the path.
        let (status, user_dictionary, message) = load_for("/no/such/userdic.csv", dictionary);
        assert_ne!(status, LINDERA_STATUS_OK);
        assert!(user_dictionary.is_null());
        let message = message.unwrap();
        assert!(
            message.starts_with("Failed to load user dictionary from '/no/such/userdic.csv': "),
            "{message}"
        );

        // A line the dictionary cannot hold: line 2 has the context IDs
        // 60000, far outside the 1316 x 1316 connection matrix of IPADIC.
        // The message names the line and the surface.
        let path = std::env::temp_dir().join(format!(
            "lindera-c-userdic-{}-out-of-range.csv",
            std::process::id()
        ));
        std::fs::write(
            &path,
            "東京タワー,1288,1288,-1000,名詞,固有名詞,一般,*,*,*,東京タワー,トウキョウタワー,トウキョウタワー\n\
             東京スカイツリー,60000,60000,-1000,名詞,固有名詞,一般,*,*,*,東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー\n",
        )
        .unwrap();
        let (status, user_dictionary, message) = load_for(path.to_str().unwrap(), dictionary);
        std::fs::remove_file(&path).unwrap();
        assert_ne!(status, LINDERA_STATUS_OK);
        assert!(user_dictionary.is_null());
        let message = message.unwrap();
        assert!(
            message.contains("line 2 (surface: '東京スカイツリー')"),
            "{message}"
        );
        assert!(
            message.contains("left context id 60000 is out of range"),
            "{message}"
        );

        // SAFETY: the dictionary is live and freed once.
        unsafe { lindera_dictionary_free(dictionary) };
    }
}

//! Statuses and error objects.

use std::ffi::c_char;

use lindera_binding::ErrorKind;

use crate::string::LinderaStr;

/// What a function that can fail returns: `LINDERA_STATUS_OK`, or the kind
/// of the failure (one of the `LINDERA_STATUS_*` constants).
pub type LinderaStatus = u32;

/// The call succeeded.
pub const LINDERA_STATUS_OK: LinderaStatus = 0;
/// An argument is not valid.
pub const LINDERA_STATUS_INVALID_ARGUMENT: LinderaStatus = 1;
/// A dictionary could not be found, loaded or resolved.
pub const LINDERA_STATUS_DICTIONARY: LinderaStatus = 2;
/// A tokenizer or another component could not be built.
pub const LINDERA_STATUS_BUILD: LinderaStatus = 3;
/// An input or output operation failed.
pub const LINDERA_STATUS_IO: LinderaStatus = 4;
/// Data could not be parsed or decoded.
pub const LINDERA_STATUS_PARSE: LinderaStatus = 5;
/// A schema or a record is not valid.
pub const LINDERA_STATUS_VALIDATION: LinderaStatus = 6;
/// A failure of no other kind.
pub const LINDERA_STATUS_RUNTIME: LinderaStatus = 7;
/// The library panicked, which is a bug of the library. What the call did
/// before the panic is not undone; the objects it was given can still be
/// freed.
pub const LINDERA_STATUS_PANIC: LinderaStatus = 8;

/// An error: the status of the failed call and a message. A function gives
/// one through its `error` argument, and `lindera_error_free` frees it.
pub struct LinderaError {
    /// The status the failed call returned.
    status: LinderaStatus,
    /// The message.
    message: String,
}

impl LinderaError {
    /// Makes an error.
    ///
    /// # Arguments
    ///
    /// * `status` - The status of the failed call.
    /// * `message` - The message.
    pub(crate) fn new(status: LinderaStatus, message: String) -> Self {
        Self { status, message }
    }
}

/// The status that stands for an error kind of lindera-binding.
///
/// # Arguments
///
/// * `kind` - The kind.
///
/// # Returns
///
/// One of `LINDERA_STATUS_INVALID_ARGUMENT` to `LINDERA_STATUS_RUNTIME`.
pub(crate) fn status_of(kind: ErrorKind) -> LinderaStatus {
    match kind {
        ErrorKind::InvalidArgument => LINDERA_STATUS_INVALID_ARGUMENT,
        ErrorKind::Dictionary => LINDERA_STATUS_DICTIONARY,
        ErrorKind::Build => LINDERA_STATUS_BUILD,
        ErrorKind::Io => LINDERA_STATUS_IO,
        ErrorKind::Parse => LINDERA_STATUS_PARSE,
        ErrorKind::Validation => LINDERA_STATUS_VALIDATION,
        ErrorKind::Runtime => LINDERA_STATUS_RUNTIME,
    }
}

/// The name of a status, as text that ends with a NUL.
///
/// # Arguments
///
/// * `status` - The status.
///
/// # Returns
///
/// The name with its NUL, or `"unknown\0"` for a value that is no status.
fn status_name(status: LinderaStatus) -> &'static str {
    match status {
        LINDERA_STATUS_OK => "ok\0",
        LINDERA_STATUS_INVALID_ARGUMENT => "invalid_argument\0",
        LINDERA_STATUS_DICTIONARY => "dictionary\0",
        LINDERA_STATUS_BUILD => "build\0",
        LINDERA_STATUS_IO => "io\0",
        LINDERA_STATUS_PARSE => "parse\0",
        LINDERA_STATUS_VALIDATION => "validation\0",
        LINDERA_STATUS_RUNTIME => "runtime\0",
        LINDERA_STATUS_PANIC => "panic\0",
        _ => "unknown\0",
    }
}

/// Frees an error. Null does nothing.
///
/// # Safety
///
/// `error` is null or an error a function of this library gave, which was
/// not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_error_free(error: *mut LinderaError) {
    guard_or!((), {
        if !error.is_null() {
            // SAFETY: by the contract of this function, `error` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(error) });
        }
    })
}

/// The status of an error: the one the failed call returned.
/// `LINDERA_STATUS_OK` for null.
///
/// # Safety
///
/// `error` is null or an error that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_error_status(error: *const LinderaError) -> LinderaStatus {
    guard_or!(LINDERA_STATUS_PANIC, {
        // SAFETY: by the contract of this function.
        match unsafe { error.as_ref() } {
            Some(error) => error.status,
            None => LINDERA_STATUS_OK,
        }
    })
}

/// The message of an error. It is valid until the error is freed. No string
/// for null.
///
/// # Safety
///
/// `error` is null or an error that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_error_message(error: *const LinderaError) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        match unsafe { error.as_ref() } {
            Some(error) => LinderaStr::borrow(&error.message),
            None => LinderaStr::NONE,
        }
    })
}

/// The name of a status, in lower case (`"ok"`, `"invalid_argument"`,
/// `"dictionary"`, `"build"`, `"io"`, `"parse"`, `"validation"`,
/// `"runtime"`, `"panic"`), or `"unknown"` for a value that is no status. The
/// text ends with a NUL and is static.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_status_name(status: LinderaStatus) -> *const c_char {
    guard_or!(std::ptr::null(), { status_name(status).as_ptr().cast() })
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;

    use super::*;

    /// Reads a static name the library returned.
    fn name(status: LinderaStatus) -> &'static str {
        let ptr = lindera_status_name(status);
        assert!(!ptr.is_null());
        // SAFETY: the function returns static text that ends with a NUL.
        unsafe { CStr::from_ptr(ptr) }.to_str().unwrap()
    }

    #[test]
    fn status_of_maps_each_kind_to_its_status() {
        let cases = [
            (ErrorKind::InvalidArgument, LINDERA_STATUS_INVALID_ARGUMENT),
            (ErrorKind::Dictionary, LINDERA_STATUS_DICTIONARY),
            (ErrorKind::Build, LINDERA_STATUS_BUILD),
            (ErrorKind::Io, LINDERA_STATUS_IO),
            (ErrorKind::Parse, LINDERA_STATUS_PARSE),
            (ErrorKind::Validation, LINDERA_STATUS_VALIDATION),
            (ErrorKind::Runtime, LINDERA_STATUS_RUNTIME),
        ];
        for (kind, status) in cases {
            assert_eq!(status_of(kind), status, "{kind}");
            // The name of a status is the name lindera-binding gives its kind.
            assert_eq!(name(status), kind.as_str(), "{kind}");
        }
    }

    #[test]
    fn the_statuses_are_the_numbers_of_the_header() {
        // These numbers are part of the binary interface.
        assert_eq!(
            [
                LINDERA_STATUS_OK,
                LINDERA_STATUS_INVALID_ARGUMENT,
                LINDERA_STATUS_DICTIONARY,
                LINDERA_STATUS_BUILD,
                LINDERA_STATUS_IO,
                LINDERA_STATUS_PARSE,
                LINDERA_STATUS_VALIDATION,
                LINDERA_STATUS_RUNTIME,
                LINDERA_STATUS_PANIC,
            ],
            [0, 1, 2, 3, 4, 5, 6, 7, 8]
        );
    }

    #[test]
    fn status_name_names_ok_panic_and_an_unknown_value() {
        assert_eq!(name(LINDERA_STATUS_OK), "ok");
        assert_eq!(name(LINDERA_STATUS_PANIC), "panic");
        assert_eq!(name(9), "unknown");
        assert_eq!(name(u32::MAX), "unknown");
    }

    #[test]
    fn an_error_gives_its_status_and_its_message() {
        let error = Box::into_raw(Box::new(LinderaError::new(
            LINDERA_STATUS_DICTIONARY,
            "辞書がありません".to_string(),
        )));
        // SAFETY: `error` is a live error, freed once at the end.
        unsafe {
            assert_eq!(lindera_error_status(error), LINDERA_STATUS_DICTIONARY);
            let message = lindera_error_message(error);
            let bytes = std::slice::from_raw_parts(message.ptr, message.len);
            assert_eq!(bytes, "辞書がありません".as_bytes());
            lindera_error_free(error);
        }
    }

    #[test]
    fn null_is_no_error() {
        // SAFETY: null is allowed by each of the three functions.
        unsafe {
            assert_eq!(lindera_error_status(std::ptr::null()), LINDERA_STATUS_OK);
            let message = lindera_error_message(std::ptr::null());
            assert!(message.ptr.is_null());
            assert_eq!(message.len, 0);
            lindera_error_free(std::ptr::null_mut());
        }
    }
}

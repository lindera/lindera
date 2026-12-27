//! What the unit tests of the schema, of the metadata, of the builds and of
//! the filters share: reading what the library lends, and the error of a call.

use crate::error::{
    LINDERA_STATUS_OK, LinderaError, LinderaStatus, lindera_error_free, lindera_error_message,
    lindera_error_status,
};
use crate::string::{LinderaStr, LinderaStrs};

/// Reads a string the library lent.
///
/// # Arguments
///
/// * `string` - The string, which is not the one that stands for no string.
///
/// # Returns
///
/// The text. The lifetime is for the convenience of the tests, which read
/// it while the object it was read from is alive.
pub(crate) fn text(string: LinderaStr) -> &'static str {
    assert!(!string.ptr.is_null(), "no string");
    // SAFETY: the pointer and the length are those of a string the library
    // lent, which the test reads while its object is alive.
    unsafe { std::str::from_utf8(std::slice::from_raw_parts(string.ptr, string.len)).unwrap() }
}

/// Reads the strings the library lent.
///
/// # Arguments
///
/// * `strs` - The strings.
///
/// # Returns
///
/// The texts, in their order; none for the value that stands for no
/// strings, whose pointer must be null.
pub(crate) fn texts(strs: LinderaStrs) -> Vec<&'static str> {
    if strs.len == 0 {
        assert!(strs.ptr.is_null(), "no strings have a null pointer");
        return Vec::new();
    }
    // SAFETY: the pointer and the length are those of strings the library
    // lent, which the test reads while their object is alive.
    unsafe { std::slice::from_raw_parts(strs.ptr, strs.len) }
        .iter()
        .map(|string| text(*string))
        .collect()
}

/// Lends a text to the library, as a caller of the C functions does.
///
/// # Arguments
///
/// * `text` - The text, which the test keeps alive during the call.
///
/// # Returns
///
/// The pointer and the length of `text`.
pub(crate) fn lend(text: &str) -> LinderaStr {
    LinderaStr {
        ptr: text.as_ptr(),
        len: text.len(),
    }
}

/// Runs a call that takes `LinderaError **`, and reads and frees its error.
///
/// # Arguments
///
/// * `call` - The call, given the pointer to pass as `error`.
///
/// # Returns
///
/// The status and the message of the error; the empty message for
/// `LINDERA_STATUS_OK`, which must come without an error, as a failure must
/// come with one of its status.
pub(crate) fn outcome(
    call: impl FnOnce(*mut *mut LinderaError) -> LinderaStatus,
) -> (LinderaStatus, String) {
    let mut error = std::ptr::null_mut();
    let status = call(&mut error);
    if status == LINDERA_STATUS_OK {
        assert!(error.is_null(), "a success stored an error");
        return (status, String::new());
    }
    assert!(!error.is_null(), "a failure stored no error");
    // SAFETY: `error` is a live error, read and then freed once.
    unsafe {
        assert_eq!(lindera_error_status(error), status);
        let message = text(lindera_error_message(error)).to_string();
        lindera_error_free(error);
        (status, message)
    }
}

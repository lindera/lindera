//! Strings at the boundary: text the caller passes, and text the library
//! lends.

use lindera_binding::{CoreError, CoreResult};

/// A string: `len` bytes of UTF-8 at `ptr`, with no NUL at the end.
///
/// One the library gives is lent: it is valid until the object it was read
/// from is freed, and `ptr` is null, with a `len` of 0, when there is no
/// string. One a caller passes (the texts of a batch) is read during the call
/// alone.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaStr {
    /// The first byte, or null when there is no string.
    pub ptr: *const u8,
    /// The number of bytes.
    pub len: usize,
}

impl LinderaStr {
    /// The value that stands for no string.
    pub(crate) const NONE: Self = Self {
        ptr: std::ptr::null(),
        len: 0,
    };

    /// Lends `text`.
    ///
    /// # Arguments
    ///
    /// * `text` - The text, which must live as long as the caller of the C
    ///   function may read the result.
    ///
    /// # Returns
    ///
    /// The pointer and the length of `text`.
    pub(crate) fn borrow(text: &str) -> Self {
        Self {
            ptr: text.as_ptr(),
            len: text.len(),
        }
    }
}

/// Reads the text a caller passed as a pointer and a length.
///
/// # Arguments
///
/// * `name` - The name of the argument, for the message of an error.
/// * `ptr` - The first byte. Null is the empty text when `len` is 0.
/// * `len` - The number of bytes.
///
/// # Returns
///
/// The text, or an invalid-argument error when `ptr` is null with a `len`
/// that is not 0, when `len` is more than `isize::MAX`, or when the bytes are
/// not UTF-8.
///
/// # Safety
///
/// When `ptr` is not null, it points to `len` bytes that are readable and
/// not written for as long as the result is used.
pub(crate) unsafe fn text_arg<'a>(name: &str, ptr: *const u8, len: usize) -> CoreResult<&'a str> {
    if ptr.is_null() {
        if len == 0 {
            return Ok("");
        }
        return Err(CoreError::invalid_argument(format!(
            "{name} is null with a length of {len}"
        )));
    }
    if len > isize::MAX as usize {
        return Err(CoreError::invalid_argument(format!(
            "the length of {name} is too large: {len}"
        )));
    }
    // SAFETY: `ptr` is not null and, by the contract of this function, points
    // to `len` readable bytes; `len` fits in `isize`.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(bytes)
        .map_err(|err| CoreError::invalid_argument(format!("{name} is not valid UTF-8: {err}")))
}

#[cfg(test)]
mod tests {
    use lindera_binding::ErrorKind;

    use super::*;

    #[test]
    fn text_arg_reads_utf8_with_a_nul_inside() {
        let text = "東京\0都";
        // SAFETY: the pointer and the length are those of `text`.
        let read = unsafe { text_arg("text", text.as_ptr(), text.len()) }.unwrap();
        assert_eq!(read, text);
    }

    #[test]
    fn text_arg_reads_null_as_the_empty_text() {
        // SAFETY: a null pointer is not read.
        let read = unsafe { text_arg("text", std::ptr::null(), 0) }.unwrap();
        assert_eq!(read, "");
    }

    #[test]
    fn text_arg_refuses_null_with_a_length() {
        // SAFETY: a null pointer is not read.
        let err = unsafe { text_arg("text", std::ptr::null(), 3) }.unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidArgument);
        assert_eq!(err.message(), "text is null with a length of 3");
    }

    #[test]
    fn text_arg_refuses_a_length_over_isize_max() {
        let byte = 0u8;
        // SAFETY: the length is refused before a byte is read.
        let err = unsafe { text_arg("text", &byte, usize::MAX) }.unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidArgument);
    }

    #[test]
    fn text_arg_refuses_bytes_that_are_not_utf8() {
        let bytes = [0xe6, 0x9d];
        // SAFETY: the pointer and the length are those of `bytes`.
        let err = unsafe { text_arg("uri", bytes.as_ptr(), bytes.len()) }.unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidArgument);
        assert!(
            err.message().starts_with("uri is not valid UTF-8"),
            "{}",
            err.message()
        );
    }

    #[test]
    fn borrow_lends_the_bytes_of_the_text() {
        let text = String::from("形態素");
        let lent = LinderaStr::borrow(&text);
        assert_eq!(lent.ptr, text.as_ptr());
        assert_eq!(lent.len, 9);
        assert!(LinderaStr::NONE.ptr.is_null());
        assert_eq!(LinderaStr::NONE.len, 0);
    }
}

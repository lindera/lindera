//! The builder of a tokenizer.

use lindera_binding::{CoreError, CoreTokenizerBuilder};

use crate::error::{LinderaError, LinderaStatus};

/// A builder of a tokenizer: it collects the settings, and a tokenizer is
/// built from them. `lindera_tokenizer_builder_new` makes one and
/// `lindera_tokenizer_builder_free` frees it.
pub struct LinderaTokenizerBuilder {
    /// The builder of lindera-binding.
    #[allow(dead_code)]
    inner: CoreTokenizerBuilder,
}

/// Makes a builder with the default settings, and stores it in `out`.
///
/// # Safety
///
/// `out` is null or a pointer the function may write a pointer through;
/// `error` too.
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

/// Frees a builder. Null does nothing.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{
        LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_OK, lindera_error_free,
        lindera_error_message, lindera_error_status,
    };

    #[test]
    fn a_builder_is_made_and_freed() {
        let mut builder = std::ptr::null_mut();
        let mut error = std::ptr::null_mut();
        // SAFETY: both pointers are to local variables, and the builder is
        // freed once.
        unsafe {
            let status = lindera_tokenizer_builder_new(&mut builder, &mut error);
            assert_eq!(status, LINDERA_STATUS_OK);
            assert!(!builder.is_null());
            assert!(error.is_null());
            lindera_tokenizer_builder_free(builder);
            lindera_tokenizer_builder_free(std::ptr::null_mut());
        }
    }

    #[test]
    fn a_null_out_is_an_invalid_argument() {
        let mut error = std::ptr::null_mut();
        // SAFETY: `out` is null, which the function refuses, and the error
        // is freed once.
        unsafe {
            let status = lindera_tokenizer_builder_new(std::ptr::null_mut(), &mut error);
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
            assert_eq!(lindera_error_status(error), LINDERA_STATUS_INVALID_ARGUMENT);
            let message = lindera_error_message(error);
            assert_eq!(
                std::slice::from_raw_parts(message.ptr, message.len),
                b"out is null"
            );
            lindera_error_free(error);

            // Without a place for the error object, the status alone.
            let status = lindera_tokenizer_builder_new(std::ptr::null_mut(), std::ptr::null_mut());
            assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        }
    }
}

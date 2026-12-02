//! The guards every exported function runs its body in.
//!
//! A panic that leaves an `extern "C"` function aborts the process (Rust
//! 1.81), so the body of each exported function is one call of
//! `guard_status!` or `guard_or!`, which catches it.

use std::any::Any;
use std::panic::{AssertUnwindSafe, UnwindSafe, catch_unwind};

use lindera_binding::CoreResult;

use crate::error::{LINDERA_STATUS_OK, LINDERA_STATUS_PANIC, LinderaError, LinderaStatus};

/// Runs the body of a function that returns a status.
///
/// # Arguments
///
/// * `error` - Where the error object goes on a failure, or null.
/// * `body` - The body, which returns a `CoreResult<()>`.
macro_rules! guard_status {
    ($error:expr, $body:block) => {
        $crate::guard::run_status(
            $error,
            ::std::panic::AssertUnwindSafe(|| -> ::lindera_binding::CoreResult<()> { $body }),
        )
    };
}

/// Runs the body of a function that returns a value, with the value a panic
/// gives.
///
/// # Arguments
///
/// * `fallback` - The value of the function when the body panics.
/// * `body` - The body.
macro_rules! guard_or {
    ($fallback:expr, $body:block) => {
        $crate::guard::run_or($fallback, ::std::panic::AssertUnwindSafe(|| $body))
    };
}

/// The message of a panic payload.
fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&'static str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "a panic without a message".to_string()
    }
}

/// Drops a panic payload. A payload whose drop panics again is leaked, so
/// that no panic leaves the guard.
fn drop_payload(payload: Box<dyn Any + Send>) {
    if let Err(second) = catch_unwind(AssertUnwindSafe(move || drop(payload))) {
        std::mem::forget(second);
    }
}

/// Runs `body`, and turns its error or its panic into a status and an error
/// object.
///
/// # Arguments
///
/// * `error` - Where the error object goes on a failure, or null.
/// * `body` - The body of the exported function.
///
/// # Returns
///
/// `LINDERA_STATUS_OK`, the status of the error, or `LINDERA_STATUS_PANIC`.
pub(crate) fn run_status<F>(error: *mut *mut LinderaError, body: F) -> LinderaStatus
where
    F: FnOnce() -> CoreResult<()> + UnwindSafe,
{
    let (status, message) = match catch_unwind(body) {
        Ok(Ok(())) => return LINDERA_STATUS_OK,
        Ok(Err(err)) => (
            crate::error::status_of(err.kind()),
            err.message().to_string(),
        ),
        Err(payload) => {
            let message = panic_message(payload.as_ref());
            drop_payload(payload);
            (LINDERA_STATUS_PANIC, message)
        }
    };
    if !error.is_null() {
        // SAFETY: the caller gives null or a pointer it may write through.
        unsafe { *error = Box::into_raw(Box::new(LinderaError::new(status, message))) };
    }
    status
}

/// Runs `body`, and returns `fallback` when it panics.
///
/// # Arguments
///
/// * `fallback` - The value a panic gives.
/// * `body` - The body of the exported function.
///
/// # Returns
///
/// The value of the body, or `fallback`.
pub(crate) fn run_or<T, F>(fallback: T, body: F) -> T
where
    F: FnOnce() -> T + UnwindSafe,
{
    match catch_unwind(body) {
        Ok(value) => value,
        Err(payload) => {
            drop_payload(payload);
            fallback
        }
    }
}

#[cfg(test)]
mod tests {
    use lindera_binding::CoreError;

    use super::*;
    use crate::error::{LINDERA_STATUS_DICTIONARY, LINDERA_STATUS_VALIDATION};

    /// Runs `body` in `run_status` and returns the status with the error
    /// object the guard stored, read and freed.
    fn status_and_error<F>(body: F) -> (LinderaStatus, Option<(LinderaStatus, String)>)
    where
        F: FnOnce() -> CoreResult<()> + UnwindSafe,
    {
        let mut error: *mut LinderaError = std::ptr::null_mut();
        let status = run_status(&mut error, body);
        if error.is_null() {
            return (status, None);
        }
        // SAFETY: the guard stored a live error, which is freed once here.
        unsafe {
            let stored = crate::error::lindera_error_status(error);
            let message = crate::error::lindera_error_message(error);
            let text = std::str::from_utf8(std::slice::from_raw_parts(message.ptr, message.len))
                .unwrap()
                .to_string();
            crate::error::lindera_error_free(error);
            (status, Some((stored, text)))
        }
    }

    #[test]
    fn run_status_returns_ok_and_stores_no_error() {
        assert_eq!(status_and_error(|| Ok(())), (LINDERA_STATUS_OK, None));
    }

    #[test]
    fn run_status_turns_an_error_into_its_status_and_an_object() {
        let (status, error) = status_and_error(|| Err(CoreError::dictionary("no dictionary")));
        assert_eq!(status, LINDERA_STATUS_DICTIONARY);
        assert_eq!(
            error,
            Some((LINDERA_STATUS_DICTIONARY, "no dictionary".to_string()))
        );
    }

    #[test]
    fn run_status_turns_a_panic_into_the_panic_status() {
        // The three payloads a panic can carry: a literal, a formatted
        // message, and a value that is no text.
        let (status, error) = status_and_error(|| panic!("a literal"));
        assert_eq!(status, LINDERA_STATUS_PANIC);
        assert_eq!(error, Some((LINDERA_STATUS_PANIC, "a literal".to_string())));

        let (status, error) = status_and_error(|| panic!("number {}", 7));
        assert_eq!(status, LINDERA_STATUS_PANIC);
        assert_eq!(error, Some((LINDERA_STATUS_PANIC, "number 7".to_string())));

        let (status, error) = status_and_error(|| std::panic::panic_any(7_u32));
        assert_eq!(status, LINDERA_STATUS_PANIC);
        assert_eq!(
            error,
            Some((
                LINDERA_STATUS_PANIC,
                "a panic without a message".to_string()
            ))
        );
    }

    #[test]
    fn run_status_stores_nothing_through_a_null_pointer() {
        let status = run_status(std::ptr::null_mut(), || {
            Err(CoreError::validation("not valid"))
        });
        assert_eq!(status, LINDERA_STATUS_VALIDATION);
        let status = run_status(std::ptr::null_mut(), || panic!("with no place for it"));
        assert_eq!(status, LINDERA_STATUS_PANIC);
    }

    #[test]
    fn run_or_returns_the_value_or_the_fallback_of_a_panic() {
        assert_eq!(run_or(0, || 5), 5);
        assert_eq!(run_or(9, || -> i32 { panic!("a panic") }), 9);
    }

    // Not under Miri: the payload of the second panic is leaked on purpose
    // (see `drop_payload`), which Miri reports as a leak.
    #[test]
    #[cfg_attr(miri, ignore)]
    fn a_payload_that_panics_when_dropped_does_not_leave_the_guard() {
        /// A payload whose drop panics.
        struct PanicsOnDrop;
        impl Drop for PanicsOnDrop {
            fn drop(&mut self) {
                panic!("the payload panics again");
            }
        }
        let status = run_status(std::ptr::null_mut(), || std::panic::panic_any(PanicsOnDrop));
        assert_eq!(status, LINDERA_STATUS_PANIC);
        assert_eq!(
            run_or(3, || -> i32 { std::panic::panic_any(PanicsOnDrop) }),
            3
        );
    }

    #[test]
    fn the_macros_run_a_body() {
        let mut error: *mut LinderaError = std::ptr::null_mut();
        let status = guard_status!(&mut error, { Ok(()) });
        assert_eq!(status, LINDERA_STATUS_OK);
        assert!(error.is_null());
        let value = guard_or!(1, { 2 });
        assert_eq!(value, 2);
    }
}

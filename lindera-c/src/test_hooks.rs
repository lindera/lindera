//! Functions for the tests alone, behind the feature `test-hooks`. They are
//! not in the header.

use crate::error::{LinderaError, LinderaStatus};

/// Panics inside the guard, to show a panic becomes `LINDERA_STATUS_PANIC`.
///
/// # Safety
///
/// `error` is null or a pointer the function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_test_panic(error: *mut *mut LinderaError) -> LinderaStatus {
    guard_status!(error, { panic!("a panic forced by a test") })
}

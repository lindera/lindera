//! The warnings of Lindera, such as those about a mistake in a configuration
//! (#1728), in the log of Android, which `adb logcat` shows.
//!
//! Elsewhere they go to stderr, which Android discards for an app.

use std::ffi::{CStr, CString, c_char, c_int};

/// The priority of a warning, `ANDROID_LOG_WARN` of `android/log.h`.
const ANDROID_LOG_WARN: c_int = 5;

/// The tag of the lines, by which `adb logcat -s lindera` selects them.
const TAG: &CStr = c"lindera";

// `liblog`, which the NDK has for every API level.
#[link(name = "log")]
unsafe extern "C" {
    /// Writes a line to the log. Returns 1 if it was written, or an error.
    fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}

/// Sends the warnings to the log from now on.
pub fn send_warnings() {
    lindera::config::set_warning_writer(write_warning);
}

/// Writes a warning to the log.
///
/// # Arguments
///
/// * `warning` - The warning. What follows a NUL in it is left out, as the
///   log takes a C string.
fn write_warning(warning: &str) {
    let end = warning.find('\0').unwrap_or(warning.len());
    let Ok(text) = CString::new(&warning[..end]) else {
        return;
    };
    // SAFETY: both are C strings that live until the function returns. A line
    // that could not be written is dropped, as one to a closed stderr is.
    unsafe {
        __android_log_write(ANDROID_LOG_WARN, TAG.as_ptr(), text.as_ptr());
    }
}

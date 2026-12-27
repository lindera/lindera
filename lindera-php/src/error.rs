//! Error types for Lindera operations.
//!
//! This module provides error conversion from Lindera errors to PHP exceptions.

use ext_php_rs::exception::PhpException;
use ext_php_rs::zend::ce;

/// Makes the message of an exception from an error.
///
/// ext-php-rs cannot throw a message that holds a NUL byte, and throws a
/// plain `Error` in its place. A name that a program gives can hold one, so
/// it is written as `\0`, as PHP escapes it.
///
/// # Arguments
///
/// * `err` - Error implementing Display trait.
///
/// # Returns
///
/// The message, without a NUL byte.
fn message(err: impl std::fmt::Display) -> String {
    err.to_string().replace('\0', "\\0")
}

/// Converts a displayable error into a PHP exception.
///
/// # Arguments
///
/// * `err` - Error implementing Display trait.
///
/// # Returns
///
/// A `PhpException` wrapping the error message.
pub fn lindera_err(err: impl std::fmt::Display) -> PhpException {
    PhpException::new(
        message(format_args!("Lindera error: {err}")),
        0,
        ce::exception(),
    )
}

/// Converts a displayable error into a PHP ValueError exception.
///
/// # Arguments
///
/// * `err` - Error implementing Display trait.
///
/// # Returns
///
/// A `PhpException` with ValueError class.
pub fn lindera_value_err(err: impl std::fmt::Display) -> PhpException {
    PhpException::new(message(err), 0, ce::value_error())
}

/// Converts a displayable error into a PHP TypeError exception.
///
/// # Arguments
///
/// * `err` - Error implementing Display trait.
///
/// # Returns
///
/// A `PhpException` with TypeError class.
pub fn lindera_type_err(err: impl std::fmt::Display) -> PhpException {
    PhpException::new(message(err), 0, ce::type_error())
}

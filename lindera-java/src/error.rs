//! The errors of the native methods, and how they reach Java: a
//! `dev.lindera.LinderaException` with the code of its kind and a message.
//!
//! The codes are those of the statuses of the C API (`LINDERA_STATUS_*`), so
//! that a kind has one number in every binding, and `PANIC` for a panic that
//! a native method caught. `LinderaException.Kind` of the Java library maps
//! them back.

use std::any::Any;
use std::fmt;
use std::sync::OnceLock;

use jni::errors::ErrorPolicy;
use jni::objects::{Global, JClass, JValue};
use jni::{Env, jni_sig};
use lindera_binding::{CoreError, ErrorKind};

/// The code of a kind of failure, as `LinderaException.Kind` reads it.
pub(crate) mod code {
    pub(crate) const INVALID_ARGUMENT: i32 = 1;
    pub(crate) const DICTIONARY: i32 = 2;
    pub(crate) const BUILD: i32 = 3;
    pub(crate) const IO: i32 = 4;
    pub(crate) const PARSE: i32 = 5;
    pub(crate) const VALIDATION: i32 = 6;
    pub(crate) const RUNTIME: i32 = 7;
    pub(crate) const PANIC: i32 = 8;
}

/// The code of a kind of `lindera-binding`.
pub(crate) fn code_of(kind: ErrorKind) -> i32 {
    match kind {
        ErrorKind::InvalidArgument => code::INVALID_ARGUMENT,
        ErrorKind::Dictionary => code::DICTIONARY,
        ErrorKind::Build => code::BUILD,
        ErrorKind::Io => code::IO,
        ErrorKind::Parse => code::PARSE,
        ErrorKind::Validation => code::VALIDATION,
        ErrorKind::Runtime => code::RUNTIME,
    }
}

/// What a native method fails with: a failure of Lindera, with its code and
/// message, or an error of JNI (which may have left a Java exception
/// pending, such as an `OutOfMemoryError`).
#[derive(Debug)]
pub(crate) enum NativeError {
    Lindera { code: i32, message: String },
    Jni(jni::errors::Error),
}

impl NativeError {
    /// A failure of a kind, with its message.
    pub(crate) fn new(code: i32, message: impl Into<String>) -> Self {
        NativeError::Lindera {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for NativeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NativeError::Lindera { message, .. } => f.write_str(message),
            NativeError::Jni(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for NativeError {}

impl From<jni::errors::Error> for NativeError {
    fn from(e: jni::errors::Error) -> Self {
        NativeError::Jni(e)
    }
}

impl From<CoreError> for NativeError {
    fn from(e: CoreError) -> Self {
        NativeError::new(code_of(e.kind()), e.message().to_string())
    }
}

/// The result of a native method.
pub(crate) type NativeResult<T> = Result<T, NativeError>;

/// `dev.lindera.LinderaException`, found by `JNI_OnLoad` with the class
/// loader that loaded the library: a thread of an application server may
/// have another loader as its context loader.
static EXCEPTION: OnceLock<Global<JClass<'static>>> = OnceLock::new();

/// Keeps the class of the exception for the life of the library.
pub(crate) fn set_exception_class(class: Global<JClass<'static>>) {
    // A second load of the library (another class loader) keeps the first.
    let _ = EXCEPTION.set(class);
}

/// Throws a `LinderaException` of a code with a message.
fn throw(env: &mut Env<'_>, code: i32, message: &str) -> jni::errors::Result<()> {
    let class = EXCEPTION
        .get()
        .ok_or(jni::errors::Error::NullPtr("LinderaException"))?;
    let message = env.new_string(message)?;
    let exception = env.new_object(
        class,
        jni_sig!("(ILjava/lang/String;)V"),
        &[JValue::Int(code), JValue::from(&message)],
    )?;
    let throwable = env.cast_local::<jni::objects::JThrowable>(exception)?;
    env.throw(throwable)
}

/// The message of a panic: its payload when it is text, as `panic!` makes it
/// (`&str` for a literal, `String` for a formatted message).
pub(crate) fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        format!("Rust panic: {message}")
    } else if let Some(message) = payload.downcast_ref::<String>() {
        format!("Rust panic: {message}")
    } else {
        "Rust panic: (no message)".to_string()
    }
}

/// The error policy of every native method: a failure is thrown as a
/// `LinderaException`, unless a Java exception is pending already (which
/// stays, as it says more: an `OutOfMemoryError`, for one), and a panic is a
/// `LinderaException` of the kind `PANIC`. The native method then returns
/// the default value of its type (null, 0, false), which Java never reads
/// since the exception is pending.
#[derive(Debug, Default)]
pub(crate) struct ThrowLinderaException;

impl<T: Default> ErrorPolicy<T, NativeError> for ThrowLinderaException {
    type Captures<'unowned_env_local: 'native_method, 'native_method> = ();

    fn on_error<'unowned_env_local: 'native_method, 'native_method>(
        env: &mut Env<'unowned_env_local>,
        _captures: &mut (),
        err: NativeError,
    ) -> jni::errors::Result<T> {
        if !env.exception_check() {
            match err {
                NativeError::Lindera { code, message } => throw(env, code, &message)?,
                NativeError::Jni(e) => throw(env, code::RUNTIME, &e.to_string())?,
            }
        }
        Ok(T::default())
    }

    fn on_panic<'unowned_env_local: 'native_method, 'native_method>(
        env: &mut Env<'unowned_env_local>,
        _captures: &mut (),
        payload: Box<dyn Any + Send + 'static>,
    ) -> jni::errors::Result<T> {
        if !env.exception_check() {
            throw(env, code::PANIC, &panic_message(payload.as_ref()))?;
        }
        Ok(T::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_the_code_of_its_status_of_the_c_api() {
        let kinds = [
            (ErrorKind::InvalidArgument, 1),
            (ErrorKind::Dictionary, 2),
            (ErrorKind::Build, 3),
            (ErrorKind::Io, 4),
            (ErrorKind::Parse, 5),
            (ErrorKind::Validation, 6),
            (ErrorKind::Runtime, 7),
        ];
        for (kind, expected) in kinds {
            assert_eq!(code_of(kind), expected, "{kind:?}");
        }
    }

    #[test]
    fn the_message_of_a_panic_is_its_text() {
        let literal: Box<dyn Any + Send> = Box::new("a literal");
        assert_eq!(panic_message(literal.as_ref()), "Rust panic: a literal");
        let formatted: Box<dyn Any + Send> = Box::new(format!("formatted {}", 1));
        assert_eq!(panic_message(formatted.as_ref()), "Rust panic: formatted 1");
        let other: Box<dyn Any + Send> = Box::new(42_u8);
        assert_eq!(panic_message(other.as_ref()), "Rust panic: (no message)");
    }

    #[test]
    fn a_failure_of_lindera_keeps_its_kind_and_message() {
        let error = CoreError::new(ErrorKind::Io, "no such file");
        match NativeError::from(error) {
            NativeError::Lindera { code, message } => {
                assert_eq!(code, code::IO);
                assert_eq!(message, "no such file");
            }
            other => panic!("{other:?}"),
        }
    }
}

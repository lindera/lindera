//! Texts from Java: the Java library encodes a string to UTF-8 (refusing a
//! lone surrogate, which has no UTF-8) and passes the bytes, which are read
//! here as a `str` (JNI's own strings are modified UTF-8, which a lone
//! surrogate passes through).

use jni::Env;
use jni::objects::JByteArray;

use crate::error::{NativeError, NativeResult, code};

/// The bytes of a `byte[]` of UTF-8, as a `String`.
pub(crate) fn utf8(env: &Env<'_>, bytes: &JByteArray<'_>, what: &str) -> NativeResult<String> {
    if bytes.is_null() {
        return Err(NativeError::new(
            code::INVALID_ARGUMENT,
            format!("{what} is null"),
        ));
    }
    let bytes = env.convert_byte_array(bytes)?;
    String::from_utf8(bytes)
        .map_err(|e| NativeError::new(code::INVALID_ARGUMENT, format!("{what} is not UTF-8: {e}")))
}

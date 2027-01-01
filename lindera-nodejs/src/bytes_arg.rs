//! Reading the contents of files a program gives to the functions that load
//! a dictionary from memory (#1748).
//!
//! napi-rs would convert an object to a `HashMap` too, but its error for a
//! content of a wrong type does not name the file, it refuses an
//! `ArrayBuffer` where it takes a `Uint8Array`, and it reads the properties
//! an object inherits.

use napi::bindgen_prelude::{ArrayBuffer, FromNapiValue, TypedArray, TypedArrayType};
use napi::{Error, JsValue, Status, Unknown, ValueType, sys};

use crate::js;
use crate::util::wrong_type;

/// What the argument `files` must be, for its errors.
const FILES: &str = "files must be an object with the content of each file by its name";

/// The argument `files` of `loadDictionaryFromBytes`: the name of each file
/// with a copy of its content.
pub struct FilesArg(pub Vec<(String, Vec<u8>)>);

impl FromNapiValue for FilesArg {
    /// Reads an object whose own enumerable properties are the files.
    ///
    /// # Arguments
    ///
    /// * `env` - The environment of the current call.
    /// * `napi_val` - The JS value to read.
    ///
    /// # Returns
    ///
    /// The files, or the exception a getter of the object threw. Otherwise
    /// an error with code `ObjectExpected` for a value that is not an object,
    /// and with code `InvalidArg` for
    ///
    /// * a content that is not bytes, with the name of the file
    /// * an object without properties, as a `Map` and a `Promise` are: the
    ///   files it may hold would be reported as missing
    /// * a typed array, such as the content of one file, whose every element
    ///   would be read as a file
    unsafe fn from_napi_value(env: sys::napi_env, napi_val: sys::napi_value) -> napi::Result<Self> {
        // SAFETY: napi-rs calls this with the environment and a value handle
        // of the current call, and every other handle is made in its scope.
        unsafe {
            let value = Unknown::from_napi_value(env, napi_val)?;
            let found = value.get_type()?;
            if found != ValueType::Object {
                return Err(wrong_type(Status::ObjectExpected, FILES, found));
            }
            if value.is_typedarray()? {
                return Err(invalid(format!("{FILES}, got a typed array")));
            }
            let names = js::own_names(env, napi_val)?;
            let len = js::length(env, names)?;
            if len == 0 {
                return Err(invalid(format!(
                    "{FILES}, got an object without properties"
                )));
            }
            let mut files = Vec::with_capacity(len as usize);
            for index in 0..len {
                let name = js::element(env, names, index)?;
                let content = Unknown::from_napi_value(env, js::property(env, napi_val, name)?)?;
                let name = String::from_napi_value(env, name)?;
                let content = copy_bytes(&format!("files[{name:?}]"), &content)?;
                files.push((name, content));
            }
            Ok(Self(files))
        }
    }
}

/// Copies the bytes of an argument.
///
/// The copy is made at once: any JavaScript that runs later, such as the
/// getter of the next file, can change the bytes or detach their buffer.
///
/// # Arguments
///
/// * `name` - The argument as JS callers write it, such as `csv`.
/// * `value` - Its value.
///
/// # Returns
///
/// The bytes of a `Uint8Array`, such as a `Buffer`, or of an `ArrayBuffer`,
/// or an `InvalidArg` error that names the argument for any other value and
/// for one whose bytes went to another thread (a detached buffer).
pub fn copy_bytes(name: &str, value: &Unknown) -> napi::Result<Vec<u8>> {
    let (env, raw) = (value.value().env, value.value().value);
    // SAFETY: the handles are those of the current call, as `value` is, and
    // each is read as what it was checked to be.
    let (bytes, detached) = unsafe {
        if value.is_typedarray()? {
            let array = TypedArray::from_napi_value(env, raw)?;
            let bytes = (array.typed_array_type == TypedArrayType::Uint8)
                .then(|| array.arraybuffer.to_vec());
            (
                bytes,
                js::is_detached(env, js::typed_array_buffer(env, raw)?)?,
            )
        } else if value.is_arraybuffer()? {
            let bytes = ArrayBuffer::from_napi_value(env, raw)?.to_vec();
            (Some(bytes), js::is_detached(env, raw)?)
        } else {
            (None, false)
        }
    };
    let expected = format!("{name} must be a Uint8Array or an ArrayBuffer");
    match bytes {
        // It reads as an empty one, which the library takes for some files.
        Some(_) if detached => Err(invalid(format!("{expected}, got one that is detached"))),
        Some(bytes) => Ok(bytes),
        None => Err(wrong_type(Status::InvalidArg, &expected, value.get_type()?)),
    }
}

/// An error for a wrong argument, with code `InvalidArg`.
fn invalid(message: String) -> Error {
    Error::new(Status::InvalidArg, message)
}

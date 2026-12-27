//! Conversion of arguments from JS values: integers, strings, and the
//! instances of the classes of this crate.
//!
//! wasm-bindgen's generated JS converts a number passed to a `usize`, `u32`
//! or `i32` parameter with `>>> 0`, `>> 0` or ToInt32, which wrap modulo 2^32
//! and turn `NaN`, `Infinity` and fractions into other integers before Rust
//! sees them, and a BigInt passed to an `i64` parameter modulo 2^64
//! (lindera/lindera#1209). Integer parameters are therefore declared as `f64`,
//! which holds every JS number exactly, or as a `JsValue` for a BigInt, and
//! converted here. The checks themselves are
//! [`lindera_binding::argument`]'s, so the messages read as in the other
//! bindings.
//!
//! An argument that takes an instance of a class or something else is
//! declared as a `JsValue` too, and read by [`copy_of`]: wasm-bindgen destroys
//! the object of an instance taken by value (#1238).

use lindera_binding::argument::{
    IntegerArgument, integer_argument_from_f64, integer_argument_message,
};
use wasm_bindgen::convert::TryFromJsValue;
use wasm_bindgen::prelude::*;

/// A class whose instance an argument takes in place of a name.
pub trait NamedArgument: TryFromJsValue {
    /// What the argument must be, for its error.
    const EXPECTED: &'static str;
}

/// An argument that is a name, or an instance of `T` made before: the type
/// of a filter or a filter, the URI of a dictionary or a dictionary.
pub enum NameOr<T> {
    /// The name.
    Name(String),
    /// A copy of the object, which shares its payload.
    Object(T),
}

impl<T: NamedArgument> NameOr<T> {
    /// Reads a string or an instance of `T`, which stays usable.
    ///
    /// # Arguments
    ///
    /// * `value` - The argument.
    ///
    /// # Returns
    ///
    /// The name or a copy of the object, or an error for another value and
    /// for an object that was freed.
    pub fn from_js(value: &JsValue) -> Result<Self, JsValue> {
        if let Some(name) = value.as_string() {
            return Ok(Self::Name(name));
        }
        copy_of(value)?
            .map(Self::Object)
            .ok_or_else(|| wrong_type(T::EXPECTED, value))
    }
}

/// Copies the instance of a class of this crate that a JS value is, and
/// leaves the object usable (#1238).
///
/// wasm-bindgen reads an instance out of a `JsValue` by destroying its
/// object. So the value is passed to the static method `__copyOf` of its
/// class through the JS glue, and only the copy is taken. `__copyOf` is found
/// through the value's `constructor`, as no instance of some classes can be
/// created cheaply to reach the class from.
///
/// # Arguments
///
/// * `value` - The value.
///
/// # Returns
///
/// The copy, `None` for a value that is not a `T`, or what the glue throws
/// for an object that was freed.
pub fn copy_of<T: TryFromJsValue>(value: &JsValue) -> Result<Option<T>, JsValue> {
    // `Reflect.get` throws for a value that is not an object, and for one
    // whose `constructor` is not.
    let copy_of = js_sys::Reflect::get(value, &"constructor".into())
        .and_then(|class| js_sys::Reflect::get(&class, &"__copyOf".into()))
        .ok()
        .and_then(|copy_of| copy_of.dyn_into::<js_sys::Function>().ok());
    let Some(copy_of) = copy_of else {
        return Ok(None);
    };
    let copy = copy_of.call1(&JsValue::UNDEFINED, value)?;
    // The copy of an instance of another class, such as a `Mode`, is not one.
    Ok(T::try_from_js_value(copy).ok())
}

/// The error for an argument of a wrong type, thrown as a string like the
/// other errors of this crate.
///
/// # Arguments
///
/// * `expected` - What the argument must be, such as `kind must be a string`.
/// * `value` - The value it has.
///
/// # Returns
///
/// The error, which says both.
pub fn wrong_type(expected: &str, value: &JsValue) -> JsValue {
    let found = if value.is_null() {
        "null".to_string()
    } else {
        value.js_typeof().as_string().unwrap_or_default()
    };
    JsValue::from_str(&format!("{expected}, got {found}"))
}

/// Whether a value is an object of a class of JS itself, such as a `Map` or
/// a `Uint8Array`, also one made in another realm (an iframe, a `node:vm`
/// context), which `instanceof` does not recognize.
///
/// # Arguments
///
/// * `value` - The value.
/// * `name` - The name of the class.
///
/// # Returns
///
/// Whether the value has that name as its `Symbol.toStringTag`.
#[cfg(feature = "dependency")]
pub fn is_builtin(value: &JsValue, name: &str) -> bool {
    // `Reflect.get` throws for a value that is not an object.
    js_sys::Reflect::get(value, &js_sys::Symbol::to_string_tag())
        .is_ok_and(|tag| tag.as_string().as_deref() == Some(name))
}

/// Reads an argument that is a string.
///
/// The glue of a `&str` parameter takes another value for an empty string in
/// a release build.
///
/// # Arguments
///
/// * `name` - The parameter's name as JS callers write it.
/// * `value` - The value passed.
///
/// # Returns
///
/// The string, or an error for another value.
pub fn string_arg(name: &str, value: &JsValue) -> Result<String, JsValue> {
    value
        .as_string()
        .ok_or_else(|| wrong_type(&format!("{name} must be a string"), value))
}

/// Converts a JS number passed as an integer argument to the type the core
/// stores it as.
///
/// # Arguments
///
/// * `name` - The parameter's name as JS callers write it.
/// * `value` - The number passed.
///
/// # Returns
///
/// The value as `T`, or the error message, thrown as a string like the other
/// errors of this crate, when the number is not an integer `T` can hold.
pub fn integer_arg<T: IntegerArgument>(name: &str, value: f64) -> Result<T, JsValue> {
    integer_argument_from_f64(name, value).map_err(|message| JsValue::from_str(&message))
}

/// Converts an optional JS number with [`integer_arg`].
///
/// # Arguments
///
/// * `name` - The parameter's name as JS callers write it.
/// * `value` - The number passed, or `None` for `null` or `undefined`.
///
/// # Returns
///
/// `None` for `None`, the value as `T` otherwise, or the error of
/// [`integer_arg`].
pub fn optional_integer_arg<T: IntegerArgument>(
    name: &str,
    value: Option<f64>,
) -> Result<Option<T>, JsValue> {
    value.map(|value| integer_arg(name, value)).transpose()
}

/// Converts an optional BigInt passed as an `i64` argument.
///
/// # Arguments
///
/// * `name` - The parameter's name as JS callers write it.
/// * `value` - The value passed; `null` and `undefined` mean none.
///
/// # Returns
///
/// `None` for `null` or `undefined`, the value as an `i64` for a BigInt in
/// its range, or a thrown string for any other value.
pub fn optional_i64_from_bigint(
    name: &str,
    value: Option<JsValue>,
) -> Result<Option<i64>, JsValue> {
    let Some(value) = value.filter(|value| !value.is_null() && !value.is_undefined()) else {
        return Ok(None);
    };
    let Some(bigint) = value.dyn_ref::<js_sys::BigInt>() else {
        return Err(JsValue::from_str(&format!("{name} must be a BigInt")));
    };
    i64::try_from(value.clone()).map(Some).map_err(|_| {
        let shown = bigint.to_string(10).map(String::from).unwrap_or_default();
        JsValue::from_str(&integer_argument_message::<i64>(name, shown))
    })
}

#[cfg(test)]
mod tests {
    #[cfg(target_arch = "wasm32")]
    use super::*;

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test;

    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_integer_arg_rejects_numbers_that_do_not_fit() {
        assert_eq!(
            integer_arg::<usize>("n", 4294967295.0).unwrap(),
            u32::MAX as usize
        );
        let error = integer_arg::<usize>("n", 4294967296.0).unwrap_err();
        assert_eq!(
            error.as_string().unwrap(),
            "n must be an integer between 0 and 4294967295, got 4294967296"
        );
        assert!(integer_arg::<usize>("n", -1.0).is_err());
        assert!(integer_arg::<usize>("n", 1.5).is_err());
        assert!(integer_arg::<usize>("n", f64::NAN).is_err());
    }

    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn test_optional_i64_from_bigint() {
        let bigint =
            |text: &str| JsValue::from(js_sys::BigInt::new(&JsValue::from_str(text)).unwrap());
        assert_eq!(optional_i64_from_bigint("x", None).unwrap(), None);
        assert_eq!(
            optional_i64_from_bigint("x", Some(JsValue::NULL)).unwrap(),
            None
        );
        assert_eq!(
            optional_i64_from_bigint("x", Some(bigint("-9223372036854775808"))).unwrap(),
            Some(i64::MIN)
        );
        assert_eq!(
            optional_i64_from_bigint("costThreshold", Some(bigint("18446744073709551616")))
                .unwrap_err()
                .as_string()
                .unwrap(),
            "costThreshold must be an integer between -9223372036854775808 and \
             9223372036854775807, got 18446744073709551616"
        );
        assert!(optional_i64_from_bigint("x", Some(bigint("-9223372036854775809"))).is_err());
        assert_eq!(
            optional_i64_from_bigint("x", Some(JsValue::from_f64(5.0)))
                .unwrap_err()
                .as_string()
                .unwrap(),
            "x must be a BigInt"
        );
    }
}

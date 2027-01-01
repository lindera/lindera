//! Utility functions for Ruby-Rust data conversion.
//!
//! This module provides helper functions for converting between Ruby objects
//! and Rust data structures, particularly for working with JSON-like data,
//! for checking integer arguments against the range of their setting, and for
//! reading the contents of files that a program passes as Strings.

use std::fmt;

use lindera_binding::argument::{
    IntegerArgument, MAX_ARGUMENT_DEPTH, argument_too_deep_message, integer_argument_message,
};
use magnus::prelude::*;
use magnus::typed_data::Obj;
use magnus::{Error, Integer, RArray, RHash, RString, Ruby, TryConvert, TypedData, Value};

/// An argument that is a name, or an object of `T` made before: the type of
/// a filter or a filter, the path of a dictionary or a dictionary.
pub enum NameOr<T: TypedData> {
    /// The name.
    Name(String),
    /// The object.
    Object(Obj<T>),
}

impl<T: TypedData> TryConvert for NameOr<T> {
    /// Takes a String, an object of `T`, or an object that has `to_str`, as
    /// an argument that is only a String does.
    ///
    /// # Arguments
    ///
    /// * `value` - The Ruby argument.
    ///
    /// # Returns
    ///
    /// The name or the object, or a `TypeError` that names both types.
    fn try_convert(value: Value) -> Result<Self, Error> {
        let ruby = Ruby::get_with(value);
        if value.is_kind_of(ruby.class_string()) {
            return String::try_convert(value).map(Self::Name);
        }
        if let Ok(object) = Obj::<T>::try_convert(value) {
            return Ok(Self::Object(object));
        }
        if value.respond_to("to_str", false)? {
            return String::try_convert(value).map(Self::Name);
        }
        // SAFETY: the names are copied before Ruby runs again.
        let message = unsafe {
            format!(
                "expected a String or a {}, got {}",
                T::class(&ruby).name(),
                value.classname()
            )
        };
        Err(Error::new(ruby.exception_type_error(), message))
    }
}

/// Copies the bytes of an argument that is a String, such as the content of a
/// file.
///
/// The encoding of the String says nothing about its bytes here: what
/// `File.binread` returns is tagged as binary, and a String of another source
/// can have the tag of any encoding.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `what` - What the argument is, for the message of the error.
/// * `value` - A String, or an object that has `to_str`.
///
/// # Returns
///
/// The bytes, a `TypeError` that says what has the wrong type, or the error
/// that `to_str` raises.
pub fn bytes_arg(ruby: &Ruby, what: fmt::Arguments<'_>, value: Value) -> Result<Vec<u8>, Error> {
    if !value.is_kind_of(ruby.class_string()) && !value.respond_to("to_str", false)? {
        // SAFETY: the name of the class is copied before Ruby runs again.
        let message = unsafe { format!("{what} must be a String, got {}", value.classname()) };
        return Err(Error::new(ruby.exception_type_error(), message));
    }
    let string = RString::try_convert(value)?;
    // SAFETY: the bytes are copied before Ruby runs again, so that it can
    // neither change nor free them while they are read.
    Ok(unsafe { string.as_slice() }.to_vec())
}

/// Converts the optional arguments of a filter into a JSON value.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `args` - The hash, or `None` for no arguments.
///
/// # Returns
///
/// A JSON object, or the errors of [`rb_hash_to_json`].
pub fn filter_args(ruby: &Ruby, args: Option<RHash>) -> Result<serde_json::Value, Error> {
    match args {
        Some(hash) => rb_hash_to_json(ruby, hash),
        None => Ok(serde_json::Value::Object(serde_json::Map::new())),
    }
}

/// Refuses the arguments given next to a filter object, which already has
/// its own.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `args` - The arguments given.
///
/// # Returns
///
/// `Ok(())` without arguments, or an `ArgumentError`.
pub fn no_filter_args(ruby: &Ruby, args: Option<RHash>) -> Result<(), Error> {
    match args {
        Some(_) => Err(Error::new(
            ruby.exception_arg_error(),
            "args cannot be given with a filter object, which has its own",
        )),
        None => Ok(()),
    }
}

/// Converts an `Integer` argument to the type the core stores it as.
///
/// A function that declared the core's type (`i16`, `usize`, ...) would have
/// magnus convert the argument, but magnus's `RangeError` names only the Rust
/// type (``fixnum too big to convert into `i16` ``), not the parameter or the
/// range (lindera/lindera#1216). Such a function takes an `Integer` instead,
/// which magnus converts as it does for the core's type (calling `to_int` on
/// any other value), and checks the range with this.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `name` - The parameter's name, as the documentation names it.
/// * `value` - The value passed, of any size.
///
/// # Returns
///
/// The value as `T`, or a `RangeError` with the message of
/// [`integer_argument_message`] when `T` cannot hold the value.
pub fn integer_arg<T: IntegerArgument>(
    ruby: &Ruby,
    name: &str,
    value: Integer,
) -> Result<T, Error> {
    // An Integer beyond `i128` is outside every implementing type's range.
    value
        .to_i128()
        .ok()
        .and_then(|wide| T::try_from(wide).ok())
        .ok_or_else(|| {
            Error::new(
                ruby.exception_range_error(),
                integer_argument_message::<T>(name, value),
            )
        })
}

/// Converts an optional `Integer` argument with [`integer_arg`].
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `name` - The parameter's name, as the documentation names it.
/// * `value` - The value passed, `None` for `nil`.
///
/// # Returns
///
/// `None` for `nil`, the value as `T` otherwise, or the `RangeError` of
/// [`integer_arg`].
pub fn optional_integer_arg<T: IntegerArgument>(
    ruby: &Ruby,
    name: &str,
    value: Option<Integer>,
) -> Result<Option<T>, Error> {
    value
        .map(|value| integer_arg(ruby, name, value))
        .transpose()
}

/// Converts a Ruby value to a serde_json::Value.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `value` - Ruby value to convert.
///
/// # Returns
///
/// A `serde_json::Value` representing the Ruby value.
///
/// # Errors
///
/// Returns a `TypeError` if the Ruby value type is not supported, or if it
/// is a non-finite `Float` (NaN or Infinity), which JSON cannot represent,
/// and an `ArgumentError` if it nests arrays and hashes more than
/// [`MAX_ARGUMENT_DEPTH`] levels deep (as one that contains itself does).
pub fn rb_value_to_json(ruby: &Ruby, value: Value) -> Result<serde_json::Value, Error> {
    value_at_depth(ruby, value, 0)
}

/// Converts a Ruby value that sits inside `depth` arrays and hashes.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `value` - Ruby value to convert.
/// * `depth` - The number of arrays and hashes around `value`.
///
/// # Returns
///
/// A `serde_json::Value` representing the Ruby value, or the errors of
/// [`rb_value_to_json`].
fn value_at_depth(ruby: &Ruby, value: Value, depth: usize) -> Result<serde_json::Value, Error> {
    if value.is_nil() {
        Ok(serde_json::Value::Null)
    } else if value.is_kind_of(ruby.class_true_class())
        || value.is_kind_of(ruby.class_false_class())
    {
        let b: bool = TryConvert::try_convert(value).map_err(|e| {
            Error::new(
                ruby.exception_type_error(),
                format!("Failed to convert boolean: {e}"),
            )
        })?;
        Ok(serde_json::Value::Bool(b))
    } else if value.is_kind_of(ruby.class_integer()) {
        let i: i64 = TryConvert::try_convert(value).map_err(|e| {
            Error::new(
                ruby.exception_type_error(),
                format!("Failed to convert integer: {e}"),
            )
        })?;
        Ok(serde_json::Value::from(i))
    } else if value.is_kind_of(ruby.class_float()) {
        let f: f64 = TryConvert::try_convert(value).map_err(|e| {
            Error::new(
                ruby.exception_type_error(),
                format!("Failed to convert float: {e}"),
            )
        })?;
        // JSON has no NaN or Infinity; reject them rather than let them
        // silently turn into `null`, which callers read as "not set".
        serde_json::Number::from_f64(f)
            .map(serde_json::Value::Number)
            .ok_or_else(|| {
                Error::new(
                    ruby.exception_type_error(),
                    format!("Unsupported non-finite float: {f}"),
                )
            })
    } else if value.is_kind_of(ruby.class_string()) || value.is_kind_of(ruby.class_symbol()) {
        let s: String = TryConvert::try_convert(value).map_err(|e| {
            Error::new(
                ruby.exception_type_error(),
                format!("Failed to convert string: {e}"),
            )
        })?;
        Ok(serde_json::Value::String(s))
    } else if let Ok(arr) = RArray::try_convert(value) {
        array_at_depth(ruby, arr, depth)
    } else if let Ok(hash) = RHash::try_convert(value) {
        hash_at_depth(ruby, hash, depth)
    } else {
        Err(Error::new(
            ruby.exception_type_error(),
            format!("Unsupported Ruby object type: {}", unsafe {
                value.classname()
            }),
        ))
    }
}

/// Returns the depth of an array or hash that opens inside `depth` others.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `depth` - The number of arrays and hashes around the new one.
///
/// # Returns
///
/// The new depth, or an `ArgumentError` when it exceeds
/// [`MAX_ARGUMENT_DEPTH`].
fn container_depth(ruby: &Ruby, depth: usize) -> Result<usize, Error> {
    let depth = depth + 1;
    if depth > MAX_ARGUMENT_DEPTH {
        Err(Error::new(
            ruby.exception_arg_error(),
            argument_too_deep_message(),
        ))
    } else {
        Ok(depth)
    }
}

/// Converts a Ruby array that sits inside `depth` arrays and hashes.
///
/// The depth is counted here rather than in [`value_at_depth`] so that an
/// array obtained through `to_ary` counts too.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `array` - Ruby array to convert.
/// * `depth` - The number of arrays and hashes around `array`.
///
/// # Returns
///
/// A `serde_json::Value` representing the array, or the errors of
/// [`rb_value_to_json`].
fn array_at_depth(ruby: &Ruby, array: RArray, depth: usize) -> Result<serde_json::Value, Error> {
    let depth = container_depth(ruby, depth)?;
    let mut vec = Vec::new();
    for item in array.into_iter() {
        vec.push(value_at_depth(ruby, item, depth)?);
    }
    Ok(serde_json::Value::Array(vec))
}

/// Converts a Ruby hash to a serde_json::Value::Object.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `hash` - Ruby hash to convert.
///
/// # Returns
///
/// A `serde_json::Value` representing the hash, or the errors of
/// [`rb_value_to_json`]; the hash itself is the first level.
pub fn rb_hash_to_json(ruby: &Ruby, hash: RHash) -> Result<serde_json::Value, Error> {
    hash_at_depth(ruby, hash, 0)
}

/// Converts a Ruby hash that sits inside `depth` arrays and hashes.
///
/// The depth is counted here rather than in [`value_at_depth`] so that a
/// hash obtained through `to_hash` counts too.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `hash` - Ruby hash to convert.
/// * `depth` - The number of arrays and hashes around `hash`.
///
/// # Returns
///
/// A `serde_json::Value` representing the hash, or the errors of
/// [`rb_value_to_json`].
fn hash_at_depth(ruby: &Ruby, hash: RHash, depth: usize) -> Result<serde_json::Value, Error> {
    let depth = container_depth(ruby, depth)?;
    let mut map = serde_json::Map::new();
    hash.foreach(|key: String, value: Value| {
        let json_value = value_at_depth(ruby, value, depth)?;
        map.insert(key, json_value);
        Ok(magnus::r_hash::ForEach::Continue)
    })?;
    Ok(serde_json::Value::Object(map))
}

/// Converts a serde_json::Value to a Ruby value.
///
/// # Arguments
///
/// * `ruby` - Ruby runtime handle.
/// * `value` - JSON value to convert.
///
/// # Returns
///
/// A Ruby `Value` representing the JSON value.
pub fn json_to_rb_value(ruby: &Ruby, value: &serde_json::Value) -> Result<Value, Error> {
    match value {
        serde_json::Value::Null => Ok(ruby.qnil().as_value()),
        serde_json::Value::Bool(b) => Ok(if *b {
            ruby.qtrue().as_value()
        } else {
            ruby.qfalse().as_value()
        }),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(ruby.integer_from_i64(i).as_value())
            } else if let Some(f) = n.as_f64() {
                Ok(ruby.float_from_f64(f).as_value())
            } else {
                Err(Error::new(
                    ruby.exception_type_error(),
                    "Unsupported number type",
                ))
            }
        }
        serde_json::Value::String(s) => Ok(ruby.str_new(s).as_value()),
        serde_json::Value::Array(arr) => {
            let rb_arr = ruby.ary_new_capa(arr.len());
            for item in arr {
                rb_arr.push(json_to_rb_value(ruby, item)?)?;
            }
            Ok(rb_arr.as_value())
        }
        serde_json::Value::Object(obj) => {
            let rb_hash = ruby.hash_new();
            for (key, val) in obj {
                rb_hash.aset(ruby.str_new(key), json_to_rb_value(ruby, val)?)?;
            }
            Ok(rb_hash.as_value())
        }
    }
}

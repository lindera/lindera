//! Utility functions for PHP-Rust data conversion.
//!
//! This module provides helper functions for converting between PHP Zval objects
//! and Rust data structures, particularly for working with JSON-like data,
//! [`files_arg`], which reads the contents of files by their names,
//! [`int_arg`], which checks an `int` argument's range, and [`NameOr`], an
//! argument that is a name or an object.

use ext_php_rs::class::PhpClass;
use ext_php_rs::convert::FromZval;
use ext_php_rs::error::Error;
use ext_php_rs::prelude::*;
use ext_php_rs::types::array::ArrayKey;
use ext_php_rs::types::{ZendHashTable, Zval};
use lindera_binding::argument::{
    IntegerArgument, MAX_ARGUMENT_DEPTH, argument_too_deep_message, integer_argument,
};
use serde_json::{Map, Value};

use crate::error::{lindera_type_err, lindera_value_err};

/// Why a PHP value could not be converted to JSON.
#[derive(Debug)]
pub enum ConvertError {
    /// The value, or something inside it, has no JSON form: an object, a
    /// non-finite float, and so on.
    Unsupported(&'static str),
    /// The value nests arrays more than [`MAX_ARGUMENT_DEPTH`] levels deep.
    TooDeep,
}

impl From<ConvertError> for PhpException {
    /// Throws an unsupported value as a plain `Exception`, as the converter
    /// always has, and a value that nests too deeply as a `ValueError`.
    ///
    /// # Arguments
    ///
    /// * `error` - The conversion error.
    ///
    /// # Returns
    ///
    /// The exception to throw.
    fn from(error: ConvertError) -> Self {
        match error {
            ConvertError::Unsupported(message) => PhpException::from(message),
            ConvertError::TooDeep => lindera_value_err(argument_too_deep_message()),
        }
    }
}

/// Converts a PHP Zval to a serde_json::Value.
///
/// # Arguments
///
/// * `zval` - PHP Zval to convert.
///
/// # Returns
///
/// A `serde_json::Value` representing the PHP value.
///
/// # Errors
///
/// Returns [`ConvertError::Unsupported`] if the PHP value type is not
/// supported, or [`ConvertError::TooDeep`] if it nests arrays more than
/// [`MAX_ARGUMENT_DEPTH`] levels deep.
pub fn zval_to_value(zval: &Zval) -> Result<Value, ConvertError> {
    value_at_depth(zval, 0)
}

/// Converts a PHP Zval that sits inside `depth` arrays.
///
/// # Arguments
///
/// * `zval` - PHP Zval to convert.
/// * `depth` - The number of arrays around `zval`.
///
/// # Returns
///
/// A `serde_json::Value` representing the PHP value, or the errors of
/// [`zval_to_value`].
fn value_at_depth(zval: &Zval, depth: usize) -> Result<Value, ConvertError> {
    // A loop by reference (`foreach ($tags as &$tag)`) leaves a reference in
    // the array.
    let zval = zval.dereference();
    if zval.is_null() {
        Ok(Value::Null)
    } else if zval.is_bool() {
        let b = bool::from_zval(zval).ok_or(ConvertError::Unsupported("failed to convert bool"))?;
        Ok(Value::Bool(b))
    } else if zval.is_long() {
        let i = i64::from_zval(zval).ok_or(ConvertError::Unsupported("failed to convert int"))?;
        Ok(Value::Number(serde_json::Number::from(i)))
    } else if zval.is_double() {
        let f = f64::from_zval(zval).ok_or(ConvertError::Unsupported("failed to convert float"))?;
        serde_json::Number::from_f64(f)
            .map(Value::Number)
            .ok_or(ConvertError::Unsupported("Invalid float value"))
    } else if zval.is_string() {
        let s =
            String::from_zval(zval).ok_or(ConvertError::Unsupported("failed to convert string"))?;
        Ok(Value::String(s))
    } else if zval.is_array() {
        let ht = zval
            .array()
            .ok_or(ConvertError::Unsupported("failed to get array"))?;
        hashtable_to_value(ht, depth)
    } else {
        Err(ConvertError::Unsupported("Unsupported PHP value type"))
    }
}

/// Converts a PHP ZendHashTable that sits inside `depth` arrays.
///
/// Detects whether the hashtable is a sequential array or an associative array
/// and converts accordingly.
///
/// # Arguments
///
/// * `ht` - PHP ZendHashTable to convert.
/// * `depth` - The number of arrays around `ht`.
///
/// # Returns
///
/// A `serde_json::Value` (Array or Object), or the errors of
/// [`zval_to_value`].
fn hashtable_to_value(ht: &ZendHashTable, depth: usize) -> Result<Value, ConvertError> {
    let depth = depth + 1;
    if depth > MAX_ARGUMENT_DEPTH {
        return Err(ConvertError::TooDeep);
    }

    // Check if it's a sequential array (all numeric keys starting from 0)
    let is_sequential = ht
        .iter()
        .enumerate()
        .all(|(i, (key, _))| matches!(key, ArrayKey::Long(idx) if usize::try_from(idx) == Ok(i)));

    if is_sequential {
        list_to_value(ht, depth)
    } else {
        let mut map = Map::new();
        for (key, val) in ht.iter() {
            let key_str = match key {
                ArrayKey::String(s) => s,
                ArrayKey::Str(s) => s.to_string(),
                ArrayKey::Long(i) => i.to_string(),
                ArrayKey::ZendString(s) => s
                    .as_str()
                    .map_err(|_| ConvertError::Unsupported("failed to convert zend string key"))?
                    .to_string(),
            };
            map.insert(key_str, value_at_depth(val, depth)?);
        }
        Ok(Value::Object(map))
    }
}

/// Converts the values of a PHP ZendHashTable into a JSON list, in the order of
/// a `foreach`. The keys are left out.
///
/// # Arguments
///
/// * `ht` - PHP ZendHashTable to convert.
/// * `depth` - The number of arrays around the values, `ht` included.
///
/// # Returns
///
/// A `serde_json::Value::Array`, or the errors of [`zval_to_value`].
fn list_to_value(ht: &ZendHashTable, depth: usize) -> Result<Value, ConvertError> {
    ht.iter()
        .map(|(_, val)| value_at_depth(val, depth))
        .collect::<Result<Vec<_>, _>>()
        .map(Value::Array)
}

/// Converts the optional arguments of a filter object into a JSON value.
///
/// # Arguments
///
/// * `args` - The array, or `None` for no arguments.
///
/// # Returns
///
/// The JSON value, a `TypeError` for something inside the array that has no
/// JSON form, or a `ValueError` for an array that nests too deeply.
pub fn filter_args(args: Option<&ZendHashTable>) -> PhpResult<Value> {
    match args {
        Some(args) => array_arg("args", args),
        None => Ok(Value::Object(Map::new())),
    }
}

/// Converts the configuration of a tokenizer into a JSON value.
///
/// PHP has one kind of array for a list and for an associative array, so the key
/// tells which is meant. `[]` is an empty associative array for the
/// configuration and its `segmenter`. An array of filters whose keys are
/// integers is a list also when they have gaps, as those of `array_filter` and
/// `unset` have: the builder would drop the filters of what is not a list.
///
/// # Arguments
///
/// * `config` - The array.
///
/// # Returns
///
/// The JSON value, or the errors of [`filter_args`]. A list that is not empty
/// stays one, which the builder refuses.
pub fn config_arg(config: &ZendHashTable) -> PhpResult<Value> {
    let mut value = array_arg("config", config)?;
    empty_list_to_map(&mut value);
    if let Some(segmenter) = value.get_mut("segmenter") {
        empty_list_to_map(segmenter);
    }
    for key in ["character_filters", "token_filters"] {
        let filters = config.get(key).and_then(|zval| zval.dereference().array());
        if let Some(filters) = filters
            && filters
                .iter()
                .all(|(key, _)| matches!(key, ArrayKey::Long(_)))
        {
            // In the configuration and in the list: two arrays are around it.
            value[key] = list_to_value(filters, 2).map_err(|err| array_err("config", err))?;
        }
    }
    Ok(value)
}

/// Makes an empty JSON list an empty JSON object.
///
/// # Arguments
///
/// * `value` - The value, which is left as it is when it is something else.
fn empty_list_to_map(value: &mut Value) {
    if value.as_array().is_some_and(Vec::is_empty) {
        *value = Value::Object(Map::new());
    }
}

/// Converts an array that is an argument of a method into a JSON value.
///
/// # Arguments
///
/// * `name` - The name of the argument, for the errors.
/// * `array` - The array.
///
/// # Returns
///
/// The JSON value, a `TypeError` for something inside the array that has no
/// JSON form, or a `ValueError` for an array that nests too deeply.
fn array_arg(name: &str, array: &ZendHashTable) -> PhpResult<Value> {
    hashtable_to_value(array, 0).map_err(|error| array_err(name, error))
}

/// Makes the exception for an array that has no JSON form.
///
/// # Arguments
///
/// * `name` - The name of the argument.
/// * `error` - What was wrong with the array.
///
/// # Returns
///
/// A `TypeError` for something inside the array that has no JSON form, or a
/// `ValueError` for an array that nests too deeply.
fn array_err(name: &str, error: ConvertError) -> PhpException {
    match error {
        ConvertError::Unsupported(_) => lindera_type_err(format!(
            "{name} must hold only null, booleans, integers, finite floats, strings and arrays"
        )),
        ConvertError::TooDeep => error.into(),
    }
}

/// Copies the contents of files out of an array that has them by their names.
///
/// # Arguments
///
/// * `files` - The array. PHP makes a key that is a decimal integer, such as
///   `'2026'`, an `int`, so such a key is a name too.
///
/// # Returns
///
/// The name of each file with its content, or a `TypeError` that names the
/// file for a content that is not a string.
pub fn files_arg(files: &ZendHashTable) -> PhpResult<Vec<(String, Vec<u8>)>> {
    files
        .iter()
        .map(|(name, content)| {
            let name = match name {
                ArrayKey::String(name) => name,
                ArrayKey::Str(name) => name.to_string(),
                ArrayKey::Long(name) => name.to_string(),
                // Not in UTF-8. The names of the files of a dictionary are
                // ASCII, so this is another file.
                ArrayKey::ZendString(name) => String::from_utf8_lossy(name.as_bytes()).into_owned(),
            };
            match content.binary_slice::<u8>() {
                Some(content) => Ok((name, content.to_vec())),
                None => Err(lindera_type_err(format!(
                    "files[{name:?}] must be a string, got {}",
                    type_name(content)
                ))),
            }
        })
        .collect()
}

/// Names the type of a value in an error message, as `get_debug_type()`
/// does.
///
/// The name of an anonymous class ends at its NUL byte: the path of the
/// file that declares the class follows.
///
/// # Arguments
///
/// * `value` - The value.
///
/// # Returns
///
/// The name of the type, or of the class of an object.
pub fn type_name(value: &Zval) -> String {
    let value = value.dereference();
    if let Some(object) = value.object() {
        let name = object
            .get_class_name()
            .unwrap_or_else(|_| "object".to_string());
        return name.split('\0').next().unwrap_or_default().to_string();
    }
    let name = if value.is_null() {
        "null"
    } else if value.is_bool() {
        "bool"
    } else if value.is_long() {
        "int"
    } else if value.is_double() {
        "float"
    } else if value.is_string() {
        "string"
    } else if value.is_array() {
        "array"
    } else {
        "resource"
    };
    name.to_string()
}

/// An argument that is a name, or an object of `T` made before: the type of
/// a filter or a filter, the path of a dictionary or a dictionary.
///
/// The methods take such an argument as a raw value, which PHP sees as
/// `mixed`: ext-php-rs cannot declare a union of `string` and a class.
pub enum NameOr<'a, T> {
    /// The name.
    Name(&'a str),
    /// The object.
    Object(ClassRef<'a, T>),
}

impl<'a, T: PhpClass> NameOr<'a, T> {
    /// Reads the argument.
    ///
    /// # Arguments
    ///
    /// * `value` - The PHP argument.
    ///
    /// # Returns
    ///
    /// The name or the object, or a `TypeError` that names both types.
    pub fn from_argument(value: &'a Zval) -> PhpResult<Self> {
        if value.is_string() {
            return value
                .str()
                .map(Self::Name)
                .ok_or_else(|| lindera_type_err("expected a string in UTF-8"));
        }
        value.try_extract().map(Self::Object).map_err(|error| {
            if matches!(error, Error::Borrow(_)) {
                return error.into();
            }
            lindera_type_err(format!(
                "expected a string or a {}, got {}",
                T::CLASS_NAME,
                type_name(value)
            ))
        })
    }
}

/// Converts an `int` argument to the type the core stores it as.
///
/// ext-php-rs reads a PHP `int` as an `i64`, and the core keeps most integer
/// settings in a narrower type, into which an `as` cast would wrap a value
/// that does not fit (lindera/lindera#1209).
///
/// # Arguments
///
/// * `name` - The parameter's name as PHP callers write it, without the `$`.
/// * `value` - The value passed.
///
/// # Returns
///
/// The value as `T`, or a `ValueError` that names the parameter and the
/// range of `T` when `T` cannot hold the value.
pub fn int_arg<T: IntegerArgument>(name: &str, value: i64) -> PhpResult<T> {
    integer_argument(name, value).map_err(lindera_value_err)
}

/// Converts an optional `int` argument with [`int_arg`].
///
/// # Arguments
///
/// * `name` - The parameter's name as PHP callers write it, without the `$`.
/// * `value` - The argument: `null`, omitted, or an `int`.
///
/// # Returns
///
/// `None` for `null` or an omitted argument, the value as `T` otherwise, or
/// the `ValueError` of [`int_arg`].
pub fn nullable_int_arg<T: IntegerArgument>(
    name: &str,
    value: Option<i64>,
) -> PhpResult<Option<T>> {
    optional_int(name, value).map_err(lindera_value_err)
}

/// Converts an optional `int` argument to the type the core stores it as,
/// without building a PHP exception.
///
/// A constructor checks its arguments with this in a function that Rust
/// tests can call: building a PHP exception links symbols that only the PHP
/// runtime provides, which the test binary does not have.
///
/// # Arguments
///
/// * `name` - The parameter's name as PHP callers write it, without the `$`.
/// * `value` - The argument's value, `None` for `null` or an omitted
///   argument.
///
/// # Returns
///
/// `None` for `None`, the value as `T` otherwise, or the message of
/// [`integer_argument`] when `T` cannot hold the value.
pub fn optional_int<T: IntegerArgument>(
    name: &str,
    value: Option<i64>,
) -> Result<Option<T>, String> {
    value.map(|value| integer_argument(name, value)).transpose()
}

//! Reading the tokens a program gives to a token filter (#1701).
//!
//! The objects are of the type `TokenInit` (`crate::token`): those of a
//! tokenizer, or made by the program. They are read with Node-API directly
//! instead of the conversion napi-rs derives, so that a field that is
//! missing or has a wrong type is an error that names the token and the
//! field, a number out of range is refused instead of wrapped (#1209), and
//! the property names are made once per call.

use lindera_binding::argument::IntegerArgument;
use lindera_binding::{DependencyView, TokenView, parse_role};
use napi::bindgen_prelude::FromNapiValue;
use napi::{Error, Status, ValueType, sys, type_of};

use crate::js;
use crate::util::{integer_arg, wrong_type};

/// The argument `tokens` of `TokenFilter.apply`.
pub struct TokensArg(pub Vec<TokenView>);

/// The tokens room is made for before they are read: the length of an array
/// is what the program says, also for one without elements.
const CAPACITY: usize = 8_192;

/// The fields of a token, in the order of `TokenInit`.
const TOKEN_FIELDS: [&str; 9] = [
    "surface",
    "byteStart",
    "byteEnd",
    "position",
    "positionLength",
    "wordId",
    "isUnknown",
    "details",
    "dependency",
];

/// The fields of the dependency of a token, in the order of
/// `TokenDependency`.
const DEPENDENCY_FIELDS: [&str; 5] = ["sentence", "bunsetsu", "head", "role", "score"];

impl FromNapiValue for TokensArg {
    /// Reads an array of token objects.
    ///
    /// # Arguments
    ///
    /// * `env` - The environment of the current call.
    /// * `napi_val` - The JS value to read.
    ///
    /// # Returns
    ///
    /// The tokens, an error that says where a value is wrong, or the exception
    /// a getter of an object threw. The code of the error is the type
    /// expected, such as `NumberExpected`, or `InvalidArg` for a value of the
    /// right type that is refused.
    unsafe fn from_napi_value(env: sys::napi_env, napi_val: sys::napi_value) -> napi::Result<Self> {
        // SAFETY: napi-rs calls this with the environment and a value handle
        // of the current call; the names are made in its scope, and every
        // other handle is used in the scope it was made in.
        unsafe {
            let Some(len) = js::array_length(env, napi_val)? else {
                return Err(wrong_type(
                    Status::ArrayExpected,
                    "tokens must be an array",
                    type_of!(env, napi_val)?,
                ));
            };
            let token_fields = names(env, TOKEN_FIELDS)?;
            let dependency_fields = names(env, DEPENDENCY_FIELDS)?;
            let mut strings = Strings::default();
            let mut tokens = Vec::with_capacity((len as usize).min(CAPACITY));
            for index in 0..len {
                let _scope = js::Scope::open(env)?;
                let object = js::element(env, napi_val, index)?;
                let token = Fields::read(env, object, &token_fields, &TOKEN_FIELDS)
                    .and_then(|fields| read_token(&fields, &dependency_fields, &mut strings))
                    .map_err(|err| under(&format!("tokens[{index}]"), err))?;
                tokens.push(token);
            }
            Ok(Self(tokens))
        }
    }
}

/// Reads a token.
///
/// # Arguments
///
/// * `fields` - The fields of its object.
/// * `dependency_fields` - The names of the fields of a dependency.
/// * `strings` - Room for the strings of a token, used again for each.
///
/// # Returns
///
/// The token, or an error that starts with the name of a field.
///
/// # Safety
///
/// Every handle must belong to the current call.
unsafe fn read_token(
    fields: &Fields<9>,
    dependency_fields: &[sys::napi_value; 5],
    strings: &mut Strings,
) -> napi::Result<TokenView> {
    let [
        surface,
        byte_start,
        byte_end,
        position,
        position_length,
        word_id,
        is_unknown,
        details,
        dependency,
    ] = [0, 1, 2, 3, 4, 5, 6, 7, 8];
    // SAFETY: the caller guarantees the handles.
    unsafe {
        strings.clear();
        fields.string(surface, strings)?;
        fields.strings_or_none(details, strings)?;
        let mut parts = strings.iter()?;
        let mut view = TokenView::from_strings(parts.next().unwrap_or_default(), parts);
        // The offsets and positions of the tokens the methods return are
        // `u32`, so they are here.
        view.byte_start = fields.integer::<u32>(byte_start, None)? as usize;
        view.byte_end = fields.integer::<u32>(byte_end, None)? as usize;
        view.position = fields.integer::<u32>(position, None)? as usize;
        view.position_length = fields.integer::<u32>(position_length, Some(1))? as usize;
        view.word_id = fields.integer(word_id, Some(0))?;
        view.is_unknown = fields.boolean(is_unknown, false)?;
        if fields.type_of(dependency)? != ValueType::Undefined {
            let object = fields.values[dependency];
            view.dependency = Some(
                Fields::read(fields.env, object, dependency_fields, &DEPENDENCY_FIELDS)
                    .and_then(|fields| read_dependency(&fields, strings))
                    .map_err(|err| under(TOKEN_FIELDS[dependency], err))?,
            );
        }
        Ok(view)
    }
}

/// Reads the dependency of a token.
///
/// # Arguments
///
/// * `fields` - The fields of its object.
/// * `strings` - Room for its string.
///
/// # Returns
///
/// The dependency, or an error that starts with the name of a field.
///
/// # Safety
///
/// As [`read_token`].
unsafe fn read_dependency(
    fields: &Fields<5>,
    strings: &mut Strings,
) -> napi::Result<DependencyView> {
    let [sentence, bunsetsu, head, role, score] = [0, 1, 2, 3, 4];
    // SAFETY: the caller guarantees the handles.
    unsafe {
        strings.clear();
        fields.string(role, strings)?;
        let role = strings.iter()?.next().unwrap_or_default();
        Ok(DependencyView {
            sentence: fields.integer(sentence, None)?,
            bunsetsu: fields.integer(bunsetsu, None)?,
            head: match fields.type_of(head)? {
                ValueType::Null => None,
                ValueType::Number => Some(fields.integer(head, None)?),
                found => {
                    let expected = "head must be a number or null";
                    return Err(wrong_type(Status::NumberExpected, expected, found));
                }
            },
            role: parse_role(role).map_err(|err| invalid(err.to_string()))?,
            score: match js::number(fields.env, fields.values[score])? {
                Some(score) => score,
                None => return Err(fields.wrong(score, Status::NumberExpected)?),
            },
        })
    }
}

/// The strings of a token, one after the other: its surface and its details.
#[derive(Default)]
struct Strings {
    /// Their characters, in UTF-8.
    bytes: Vec<u8>,
    /// Where each ends.
    ends: Vec<usize>,
}

impl Strings {
    /// Removes the strings and keeps the room.
    fn clear(&mut self) {
        self.bytes.clear();
        self.ends.clear();
    }

    /// Appends a value.
    ///
    /// # Returns
    ///
    /// Whether it is a string: another value is not appended.
    ///
    /// # Safety
    ///
    /// As [`js::push_string`].
    unsafe fn push(&mut self, env: sys::napi_env, value: sys::napi_value) -> napi::Result<bool> {
        // SAFETY: the caller guarantees the handles.
        let is_string = unsafe { js::push_string(env, value, &mut self.bytes)? };
        if is_string {
            self.ends.push(self.bytes.len());
        }
        Ok(is_string)
    }

    /// The strings, in the order they were appended.
    fn iter(&self) -> napi::Result<impl Iterator<Item = &str>> {
        let text = std::str::from_utf8(&self.bytes).map_err(|err| invalid(err.to_string()))?;
        let starts = std::iter::once(0).chain(self.ends.iter().copied());
        Ok(starts
            .zip(&self.ends)
            .map(move |(start, end)| &text[start..*end]))
    }
}

/// The values of the fields of an object, read once each.
///
/// The type of a value is only asked for where reading it fails.
struct Fields<'n, const N: usize> {
    /// The environment of the call.
    env: sys::napi_env,
    /// The names of the fields, for the errors.
    names: &'n [&'static str; N],
    /// Their values: `undefined` for a field the object does not have.
    values: [sys::napi_value; N],
}

impl<'n, const N: usize> Fields<'n, N> {
    /// Reads the fields of `object`.
    ///
    /// # Arguments
    ///
    /// * `env` - The environment of the current call.
    /// * `object` - The object.
    /// * `keys` - The names of the fields, as JavaScript strings.
    /// * `names` - The same names, for the errors.
    ///
    /// # Returns
    ///
    /// The fields, or an error for a value that is not an object.
    ///
    /// # Safety
    ///
    /// As [`read_token`].
    unsafe fn read(
        env: sys::napi_env,
        object: sys::napi_value,
        keys: &[sys::napi_value; N],
        names: &'n [&'static str; N],
    ) -> napi::Result<Self> {
        let found = type_of!(env, object)?;
        if found != ValueType::Object {
            return Err(wrong_type(
                Status::ObjectExpected,
                "must be an object",
                found,
            ));
        }
        let mut values = [std::ptr::null_mut(); N];
        for (value, key) in values.iter_mut().zip(keys) {
            // SAFETY: the caller guarantees the handles.
            *value = unsafe { js::property(env, object, *key)? };
        }
        Ok(Self { env, names, values })
    }

    /// The type of the value of a field.
    ///
    /// # Safety
    ///
    /// As [`read_token`].
    unsafe fn type_of(&self, field: usize) -> napi::Result<ValueType> {
        type_of!(self.env, self.values[field])
    }

    /// The error for a field that is not of the type `status` names.
    ///
    /// # Safety
    ///
    /// As [`read_token`].
    unsafe fn wrong(&self, field: usize, status: Status) -> napi::Result<Error> {
        // SAFETY: the caller guarantees the handles.
        let found = unsafe { self.type_of(field)? };
        let expected = match status {
            Status::ArrayExpected => "an array",
            Status::BooleanExpected => "a boolean",
            Status::NumberExpected => "a number",
            _ => "a string",
        };
        let expected = format!("{} must be {expected}", self.names[field]);
        Ok(wrong_type(status, &expected, found))
    }

    /// Appends the value of a field that is a string.
    ///
    /// # Safety
    ///
    /// As [`read_token`].
    unsafe fn string(&self, field: usize, strings: &mut Strings) -> napi::Result<()> {
        // SAFETY: the caller guarantees the handles.
        unsafe {
            if strings.push(self.env, self.values[field])? {
                return Ok(());
            }
            Err(self.wrong(field, Status::StringExpected)?)
        }
    }

    /// Appends the strings of a field that is an array of them, or none
    /// where it is left out.
    ///
    /// # Safety
    ///
    /// As [`read_token`].
    unsafe fn strings_or_none(&self, field: usize, strings: &mut Strings) -> napi::Result<()> {
        // SAFETY: the caller guarantees the handles.
        unsafe {
            let Some(len) = js::array_length(self.env, self.values[field])? else {
                if self.type_of(field)? == ValueType::Undefined {
                    return Ok(());
                }
                return Err(self.wrong(field, Status::ArrayExpected)?);
            };
            for index in 0..len {
                let element = js::element(self.env, self.values[field], index)?;
                if !strings.push(self.env, element)? {
                    let expected = format!("{}[{index}] must be a string", self.names[field]);
                    let found = type_of!(self.env, element)?;
                    return Err(wrong_type(Status::StringExpected, &expected, found));
                }
            }
            Ok(())
        }
    }

    /// The value of a field that is an integer `T` holds, or `default` where
    /// it can be left out and is.
    ///
    /// # Safety
    ///
    /// As [`read_token`].
    unsafe fn integer<T: IntegerArgument>(
        &self,
        field: usize,
        default: Option<T>,
    ) -> napi::Result<T> {
        // SAFETY: the caller guarantees the handles.
        unsafe {
            if let Some(number) = js::number(self.env, self.values[field])? {
                return integer_arg(self.names[field], number);
            }
            match default {
                Some(default) if self.type_of(field)? == ValueType::Undefined => Ok(default),
                _ => Err(self.wrong(field, Status::NumberExpected)?),
            }
        }
    }

    /// The value of a field that is a boolean, or `default` where it is left
    /// out.
    ///
    /// # Safety
    ///
    /// As [`read_token`].
    unsafe fn boolean(&self, field: usize, default: bool) -> napi::Result<bool> {
        // SAFETY: the caller guarantees the handles.
        unsafe {
            match self.type_of(field)? {
                ValueType::Boolean => bool::from_napi_value(self.env, self.values[field]),
                ValueType::Undefined => Ok(default),
                _ => Err(self.wrong(field, Status::BooleanExpected)?),
            }
        }
    }
}

/// The property names `fields`, as JavaScript strings.
///
/// # Safety
///
/// `env` must be the environment of the current call.
unsafe fn names<const N: usize>(
    env: sys::napi_env,
    fields: [&str; N],
) -> napi::Result<[sys::napi_value; N]> {
    let mut names = [std::ptr::null_mut(); N];
    for (name, field) in names.iter_mut().zip(fields) {
        // SAFETY: the caller guarantees `env`.
        *name = unsafe { js::string(env, field)? };
    }
    Ok(names)
}

/// An error for a wrong argument, with code `InvalidArg`.
fn invalid(message: String) -> Error {
    Error::new(Status::InvalidArg, message)
}

/// Puts where a wrong value is before the message of its error, which starts
/// with the name of a field or with `must`. The exception of a getter stays
/// as it is: napi-rs throws one that is pending instead of the error.
///
/// # Arguments
///
/// * `path` - The token or the field the value is in.
/// * `err` - The error.
///
/// # Returns
///
/// The error.
fn under(path: &str, mut err: Error) -> Error {
    let separator = if err.reason.starts_with("must ") {
        " "
    } else {
        "."
    };
    err.reason = format!("{path}{separator}{}", err.reason);
    err
}

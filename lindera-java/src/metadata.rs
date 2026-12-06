//! `dev.lindera.Metadata`: the metadata of a dictionary, which the building
//! of dictionaries and the loading of user dictionaries read. A metadata is
//! mutable: the Java library takes a lock around its calls.
//!
//! The fields are read and set by their number: 0 to 2 for the strings (the
//! name, the encoding, the default field value), and [`INT_FIELDS`] for the
//! numbers and the flags (0 or 1).

use jni::Env;
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jboolean, jint, jlong};
use lindera::dictionary::Metadata;
use lindera_binding::{CoreError, CoreMetadata, CoreSchema, ErrorKind};

use crate::error::{NativeError, NativeResult, code};
use crate::handle::{borrow, borrow_mut, free, into_handle};
use crate::text::utf8;

/// The numbers of a metadata, by their number in Java.
pub(crate) const INT_FIELDS: [&str; 5] = [
    "default word cost",
    "default left context id",
    "default right context id",
    "flexible csv",
    "skip invalid cost or id",
];

/// The metadata at an address.
///
/// # Safety
///
/// `handle` is the address of a live metadata.
pub(crate) unsafe fn metadata<'a>(handle: jlong) -> NativeResult<&'a CoreMetadata> {
    // SAFETY: by the contract of this function.
    unsafe { borrow::<CoreMetadata>(handle, "metadata") }
}

/// The metadata at an address, mutably.
///
/// # Safety
///
/// `handle` is the address of a live metadata that no other call holds.
unsafe fn metadata_mut<'a>(handle: jlong) -> NativeResult<&'a mut CoreMetadata> {
    // SAFETY: by the contract of this function.
    unsafe { borrow_mut::<CoreMetadata>(handle, "metadata") }
}

fn unknown_field(field: jint) -> NativeError {
    NativeError::new(
        code::INVALID_ARGUMENT,
        format!("no field {field} of a metadata"),
    )
}

/// `Native.metadataNew()`: the default metadata.
pub(crate) fn metadata_new<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jlong> {
    Ok(into_handle(CoreMetadata::create_default()))
}

/// `Native.metadataLoad(byte[])`: the metadata of a JSON file, as a
/// dictionary has it in `metadata.json`.
pub(crate) fn metadata_load<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    path: JByteArray<'local>,
) -> NativeResult<jlong> {
    let path = utf8(env, &path, "path")?;
    let json = std::fs::read_to_string(&path).map_err(|err| {
        CoreError::new(
            ErrorKind::Io,
            format!("Failed to load metadata from '{path}': {err}"),
        )
    })?;
    let metadata: Metadata = serde_json::from_str(&json).map_err(|err| {
        CoreError::new(
            ErrorKind::Parse,
            format!("Failed to load metadata from '{path}': {err}"),
        )
    })?;
    Ok(into_handle(CoreMetadata::from(metadata)))
}

/// `Native.metadataFree(long)`.
pub(crate) fn metadata_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library frees a metadata once, after its calls.
    unsafe { free::<CoreMetadata>(handle) };
    Ok(())
}

/// `Native.metadataString(long, int)`: a string of the metadata.
pub(crate) fn metadata_string<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    field: jint,
) -> NativeResult<JString<'local>> {
    // SAFETY: the Java library passes the address of a live metadata.
    let metadata = unsafe { metadata(handle) }?;
    let value = match field {
        0 => &metadata.name,
        1 => &metadata.encoding,
        2 => &metadata.default_field_value,
        _ => return Err(unknown_field(field)),
    };
    Ok(env.new_string(value)?)
}

/// `Native.metadataSetString(long, int, byte[])`.
pub(crate) fn metadata_set_string<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    field: jint,
    value: JByteArray<'local>,
) -> NativeResult<()> {
    let value = utf8(env, &value, "value")?;
    // SAFETY: the Java library holds the lock of the metadata.
    let metadata = unsafe { metadata_mut(handle) }?;
    match field {
        0 => metadata.name = value,
        1 => metadata.encoding = value,
        2 => metadata.default_field_value = value,
        _ => return Err(unknown_field(field)),
    }
    Ok(())
}

/// `Native.metadataInt(long, int)`: a number of the metadata (a flag is 0
/// or 1).
pub(crate) fn metadata_int<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    field: jint,
) -> NativeResult<jint> {
    // SAFETY: the Java library passes the address of a live metadata.
    let metadata = unsafe { metadata(handle) }?;
    Ok(match field {
        0 => i32::from(metadata.default_word_cost),
        1 => i32::from(metadata.default_left_context_id),
        2 => i32::from(metadata.default_right_context_id),
        3 => i32::from(metadata.flexible_csv),
        4 => i32::from(metadata.skip_invalid_cost_or_id),
        _ => return Err(unknown_field(field)),
    })
}

/// `Native.metadataSetInt(long, int, int)`: a number of the metadata, which
/// must fit the field.
pub(crate) fn metadata_set_int<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    field: jint,
    value: jint,
) -> NativeResult<()> {
    let out_of_range = || {
        let name = usize::try_from(field)
            .ok()
            .and_then(|index| INT_FIELDS.get(index))
            .copied()
            .unwrap_or("field");
        NativeError::new(
            code::INVALID_ARGUMENT,
            format!("the {name} {value} is out of range"),
        )
    };
    // SAFETY: the Java library holds the lock of the metadata.
    let metadata = unsafe { metadata_mut(handle) }?;
    match field {
        0 => metadata.default_word_cost = i16::try_from(value).map_err(|_| out_of_range())?,
        1 => metadata.default_left_context_id = u16::try_from(value).map_err(|_| out_of_range())?,
        2 => {
            metadata.default_right_context_id = u16::try_from(value).map_err(|_| out_of_range())?
        }
        3 => metadata.flexible_csv = value != 0,
        4 => metadata.skip_invalid_cost_or_id = value != 0,
        _ => return Err(unknown_field(field)),
    }
    Ok(())
}

/// `Native.metadataSpacePenaltyJson(long)`: the space penalty of the
/// metadata as JSON, or null for none.
pub(crate) fn metadata_space_penalty_json<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<JString<'local>> {
    // SAFETY: the Java library passes the address of a live metadata.
    let metadata = unsafe { metadata(handle) }?;
    match metadata.space_penalty_json() {
        Some(json) => Ok(env.new_string(json)?),
        None => Ok(JString::default()),
    }
}

/// `Native.metadataSchema(long, boolean)`: a copy of the schema of the
/// dictionary, or of the user dictionary.
pub(crate) fn metadata_schema<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    user: jboolean,
) -> NativeResult<jlong> {
    // SAFETY: the Java library passes the address of a live metadata.
    let metadata = unsafe { metadata(handle) }?;
    let schema = if user {
        metadata.user_dictionary_schema.clone()
    } else {
        metadata.dictionary_schema.clone()
    };
    Ok(into_handle(schema))
}

/// `Native.metadataSetSchema(long, boolean, long)`: the schema of the
/// dictionary, or of the user dictionary, as a copy of a schema.
pub(crate) fn metadata_set_schema<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    user: jboolean,
    schema: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a live schema.
    let schema = unsafe { borrow::<CoreSchema>(schema, "schema") }?.clone();
    // SAFETY: the Java library holds the lock of the metadata.
    let metadata = unsafe { metadata_mut(handle) }?;
    if user {
        metadata.user_dictionary_schema = schema;
    } else {
        metadata.dictionary_schema = schema;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_of_the_fields_follow_their_numbers() {
        assert_eq!(INT_FIELDS[2], "default right context id");
        assert_eq!(unknown_field(9).to_string(), "no field 9 of a metadata");
    }
}

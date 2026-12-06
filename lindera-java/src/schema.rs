//! `dev.lindera.Schema`: the fields of the records of a dictionary. A schema
//! does not change; Java reads it, and gives a new one to a metadata.
//!
//! The lists of strings cross JNI as one `byte[]` ([`strings`]) to Java,
//! and as one array of UTF-8 and the ends of the strings from Java
//! ([`crate::tokenizer::texts_arg`]).

use jni::Env;
use jni::objects::{JByteArray, JClass, JIntArray, JString};
use jni::sys::{jint, jlong};
use lindera_binding::{CoreFieldType, CoreSchema};

use crate::error::{NativeError, NativeResult, code};
use crate::handle::{borrow, free, into_handle};
use crate::text::utf8;
use crate::tokenizer::{split, texts_arg};

/// A list of strings: the number, then each as its length and its UTF-8.
pub(crate) fn strings(list: &[String]) -> NativeResult<Vec<u8>> {
    let mut bytes = Vec::with_capacity(4 + list.iter().map(|s| 4 + s.len()).sum::<usize>());
    let length = |value: usize| {
        i32::try_from(value)
            .map_err(|_| NativeError::new(code::RUNTIME, "a list is too large for Java"))
    };
    bytes.extend_from_slice(&length(list.len())?.to_le_bytes());
    for text in list {
        bytes.extend_from_slice(&length(text.len())?.to_le_bytes());
        bytes.extend_from_slice(text.as_bytes());
    }
    Ok(bytes)
}

/// The strings Java gives as one array and their ends.
pub(crate) fn strings_arg(
    env: &Env<'_>,
    bytes: &JByteArray<'_>,
    ends: &JIntArray<'_>,
) -> NativeResult<Vec<String>> {
    let (all, ends) = texts_arg(env, bytes, ends)?;
    Ok(split(&all, &ends).into_iter().map(str::to_string).collect())
}

/// The code of a type of field: the ordinal of `dev.lindera.FieldType`.
fn type_code(field_type: CoreFieldType) -> u8 {
    match field_type {
        CoreFieldType::Surface => 0,
        CoreFieldType::LeftContextId => 1,
        CoreFieldType::RightContextId => 2,
        CoreFieldType::Cost => 3,
        CoreFieldType::Custom => 4,
    }
}

/// The schema at an address.
///
/// # Safety
///
/// `handle` is the address of a live schema.
unsafe fn schema<'a>(handle: jlong) -> NativeResult<&'a CoreSchema> {
    // SAFETY: by the contract of this function.
    unsafe { borrow::<CoreSchema>(handle, "schema") }
}

/// `Native.schemaNew(byte[], int[])`: a schema of fields.
pub(crate) fn schema_new<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    fields: JByteArray<'local>,
    ends: JIntArray<'local>,
) -> NativeResult<jlong> {
    Ok(into_handle(CoreSchema::new(strings_arg(
        env, &fields, &ends,
    )?)))
}

/// `Native.schemaDefault()`: the schema of the dictionaries of Lindera.
pub(crate) fn schema_default<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jlong> {
    Ok(into_handle(CoreSchema::create_default()))
}

/// `Native.schemaFree(long)`.
pub(crate) fn schema_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library frees a schema once, after its calls.
    unsafe { free::<CoreSchema>(handle) };
    Ok(())
}

/// `Native.schemaFields(long, boolean)`: the fields, or the custom fields
/// alone, as a list of strings ([`strings`]).
pub(crate) fn schema_fields<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    custom: jni::sys::jboolean,
) -> NativeResult<JByteArray<'local>> {
    // SAFETY: the Java library passes the address of a live schema.
    let schema = unsafe { schema(handle) }?;
    let fields = if custom {
        schema.get_custom_fields()
    } else {
        schema.fields()
    };
    Ok(env.byte_array_from_slice(&strings(fields)?)?)
}

/// `Native.schemaFieldIndex(long, byte[])`: the index of a field, or -1.
pub(crate) fn schema_field_index<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    name: JByteArray<'local>,
) -> NativeResult<jint> {
    let name = utf8(env, &name, "name")?;
    // SAFETY: the Java library passes the address of a live schema.
    let schema = unsafe { schema(handle) }?;
    Ok(schema
        .get_field_index(&name)
        .and_then(|index| i32::try_from(index).ok())
        .unwrap_or(-1))
}

/// `Native.schemaFieldName(long, int)`: the name of the field at an index,
/// or null.
pub(crate) fn schema_field_name<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    index: jint,
) -> NativeResult<JString<'local>> {
    // SAFETY: the Java library passes the address of a live schema.
    let schema = unsafe { schema(handle) }?;
    let name = usize::try_from(index)
        .ok()
        .and_then(|index| schema.get_field_name(index));
    match name {
        Some(name) => Ok(env.new_string(name)?),
        None => Ok(JString::default()),
    }
}

/// `Native.schemaField(long, byte[])`: the definition of a field, or null:
/// `i32 index, u8 type, then the name and the description as a list of
/// strings`, without the description when it has none.
pub(crate) fn schema_field<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    name: JByteArray<'local>,
) -> NativeResult<JByteArray<'local>> {
    let name = utf8(env, &name, "name")?;
    // SAFETY: the Java library passes the address of a live schema.
    let schema = unsafe { schema(handle) }?;
    let Some(field) = schema.get_field_by_name(&name) else {
        return Ok(JByteArray::default());
    };
    let index = i32::try_from(field.index)
        .map_err(|_| NativeError::new(code::RUNTIME, "the index of a field is too large"))?;
    let mut bytes = index.to_le_bytes().to_vec();
    bytes.push(type_code(field.field_type));
    let mut texts = vec![field.name];
    texts.extend(field.description);
    bytes.extend(strings(&texts)?);
    Ok(env.byte_array_from_slice(&bytes)?)
}

/// `Native.schemaValidateRecord(long, byte[], int[])`: fails when a record
/// does not fit the schema.
pub(crate) fn schema_validate_record<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    record: JByteArray<'local>,
    ends: JIntArray<'local>,
) -> NativeResult<()> {
    let record = strings_arg(env, &record, &ends)?;
    // SAFETY: the Java library passes the address of a live schema.
    unsafe { schema(handle) }?.validate_record(&record)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_of_strings_in_the_format() {
        let bytes = strings(&["表層".to_string(), String::new()]).unwrap();
        let mut expected = 2i32.to_le_bytes().to_vec();
        expected.extend(6i32.to_le_bytes());
        expected.extend("表層".as_bytes());
        expected.extend(0i32.to_le_bytes());
        assert_eq!(bytes, expected);
    }

    #[test]
    fn each_type_of_field_has_the_ordinal_of_java() {
        let types = [
            CoreFieldType::Surface,
            CoreFieldType::LeftContextId,
            CoreFieldType::RightContextId,
            CoreFieldType::Cost,
            CoreFieldType::Custom,
        ];
        let codes: Vec<u8> = types.into_iter().map(type_code).collect();
        assert_eq!(codes, vec![0, 1, 2, 3, 4]);
    }
}

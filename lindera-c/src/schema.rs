//! The schema of a dictionary: the names of the fields of its entries, in
//! the order of the columns of its CSV.

use std::ffi::c_char;

use lindera_binding::{CoreError, CoreFieldDefinition, CoreFieldType, CoreResult, CoreSchema};

use crate::error::{LinderaError, LinderaStatus};
use crate::string::{LinderaStr, LinderaStrs, strs_arg, text_arg};

/// What a field of a schema holds: one of the `LINDERA_FIELD_TYPE_*`
/// constants.
pub type LinderaFieldType = u32;

/// The surface of the word: the first field.
pub const LINDERA_FIELD_TYPE_SURFACE: LinderaFieldType = 0;
/// The left context ID: the second field.
pub const LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID: LinderaFieldType = 1;
/// The right context ID: the third field.
pub const LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID: LinderaFieldType = 2;
/// The cost of the word: the fourth field.
pub const LINDERA_FIELD_TYPE_COST: LinderaFieldType = 3;
/// A field of the dictionary's own (a part of speech, a reading): every
/// field after the fourth.
pub const LINDERA_FIELD_TYPE_CUSTOM: LinderaFieldType = 4;

/// The schema of a dictionary: the names of its fields, in their order.
/// `lindera_schema_new` and `lindera_schema_default` make one, the metadata
/// gives copies of its two (`lindera_metadata_dictionary_schema`), and
/// `lindera_schema_free` frees it. A schema does not change once it is made.
pub struct LinderaSchema {
    /// The schema of lindera.
    inner: CoreSchema,
    /// The names of the fields as the strings the library lends. They point
    /// into the names of `inner`.
    fields: Vec<LinderaStr>,
}

// SAFETY: the pointers of `fields` point into the names `inner` owns, which
// are on the heap and are never changed or freed before the schema is, so
// they stay valid wherever the schema is moved, and nothing is written
// through them.
unsafe impl Send for LinderaSchema {}
// SAFETY: as above; a shared schema is only read.
unsafe impl Sync for LinderaSchema {}

impl LinderaSchema {
    /// Wraps a schema of lindera.
    ///
    /// # Arguments
    ///
    /// * `inner` - The schema.
    ///
    /// # Returns
    ///
    /// The handle, with the strings that lend the names of the fields.
    pub(crate) fn new(inner: CoreSchema) -> Self {
        let fields = inner
            .fields()
            .iter()
            .map(|name| LinderaStr::borrow(name))
            .collect();
        Self { inner, fields }
    }

    /// The schema of lindera this handle holds.
    pub(crate) fn inner(&self) -> &CoreSchema {
        &self.inner
    }

    /// The names of the fields after the four every schema starts with.
    ///
    /// # Returns
    ///
    /// The end of the names, as long as the custom fields of the schema of
    /// lindera are.
    fn custom_fields(&self) -> &[LinderaStr] {
        let custom = self.inner.get_custom_fields().len();
        &self.fields[self.fields.len() - custom..]
    }
}

/// The definition of one field of a schema: its index, its name, what it
/// holds and a description. `lindera_schema_field_by_name` and
/// `lindera_field_definition_new` make one and
/// `lindera_field_definition_free` frees it.
pub struct LinderaFieldDefinition {
    /// The definition of lindera-binding.
    inner: CoreFieldDefinition,
}

/// The constant of a field type.
///
/// # Arguments
///
/// * `field_type` - The field type.
///
/// # Returns
///
/// One of the `LINDERA_FIELD_TYPE_*` constants.
fn field_type_value(field_type: CoreFieldType) -> LinderaFieldType {
    match field_type {
        CoreFieldType::Surface => LINDERA_FIELD_TYPE_SURFACE,
        CoreFieldType::LeftContextId => LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID,
        CoreFieldType::RightContextId => LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID,
        CoreFieldType::Cost => LINDERA_FIELD_TYPE_COST,
        CoreFieldType::Custom => LINDERA_FIELD_TYPE_CUSTOM,
    }
}

/// The field type of a constant.
///
/// # Arguments
///
/// * `value` - A value a caller passed.
///
/// # Returns
///
/// The field type, or `None` for a value that is none of the
/// `LINDERA_FIELD_TYPE_*` constants.
fn field_type_of(value: LinderaFieldType) -> Option<CoreFieldType> {
    match value {
        LINDERA_FIELD_TYPE_SURFACE => Some(CoreFieldType::Surface),
        LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID => Some(CoreFieldType::LeftContextId),
        LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID => Some(CoreFieldType::RightContextId),
        LINDERA_FIELD_TYPE_COST => Some(CoreFieldType::Cost),
        LINDERA_FIELD_TYPE_CUSTOM => Some(CoreFieldType::Custom),
        _ => None,
    }
}

/// The name of a field type, as text that ends with a NUL.
///
/// # Arguments
///
/// * `value` - A value a caller passed.
///
/// # Returns
///
/// The name `CoreFieldType::as_str` gives, with a NUL, or `"unknown\0"` for
/// a value that is no field type.
fn field_type_name(value: LinderaFieldType) -> &'static str {
    match field_type_of(value) {
        Some(CoreFieldType::Surface) => "surface\0",
        Some(CoreFieldType::LeftContextId) => "left_context_id\0",
        Some(CoreFieldType::RightContextId) => "right_context_id\0",
        Some(CoreFieldType::Cost) => "cost\0",
        Some(CoreFieldType::Custom) => "custom\0",
        None => "unknown\0",
    }
}

/// Borrows the schema behind a pointer.
///
/// # Arguments
///
/// * `schema` - The pointer a caller passed.
///
/// # Returns
///
/// The schema, or an invalid-argument error for null.
///
/// # Safety
///
/// `schema` is null or a schema that was not freed.
pub(crate) unsafe fn schema_ref<'a>(schema: *const LinderaSchema) -> CoreResult<&'a LinderaSchema> {
    // SAFETY: by the contract of this function.
    unsafe { schema.as_ref() }.ok_or_else(|| CoreError::invalid_argument("schema is null"))
}

/// Makes a schema from the names of its fields, and stores it in `out`.
///
/// `fields` is an array of `fields_len` strings, each UTF-8: the names, in
/// the order of the columns. The first four fields of a schema are the
/// surface, the left context ID, the right context ID and the cost, whatever
/// their names; the others are the fields of the dictionary's own. The
/// schema copies the names.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null, when
/// `fields` is null with a `fields_len` that is not 0, or when a name is
/// not UTF-8.
///
/// # Safety
///
/// `fields` is null with a `fields_len` of 0, or points to `fields_len`
/// strings, each of which is null with a length of 0 or points to that many
/// readable bytes. `out` and `error` are null or pointers the function may
/// write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_schema_new(
    fields: *const LinderaStr,
    fields_len: usize,
    out: *mut *mut LinderaSchema,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let fields = unsafe { strs_arg("fields", fields, fields_len) }?;
        let schema = CoreSchema::new(fields.into_iter().map(String::from).collect());
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(LinderaSchema::new(schema))) };
        Ok(())
    })
}

/// Makes the default schema, of 13 fields: `surface`, `left_context_id`,
/// `right_context_id`, `cost`, `major_pos`, `pos_detail_1`, `pos_detail_2`,
/// `pos_detail_3`, `conjugation_type`, `conjugation_form`, `base_form`,
/// `reading` and `pronunciation`. Null when the library panics.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_schema_default() -> *mut LinderaSchema {
    guard_or!(std::ptr::null_mut(), {
        Box::into_raw(Box::new(LinderaSchema::new(CoreSchema::create_default())))
    })
}

/// Frees a schema. Null does nothing. A metadata that was given the schema
/// has a copy of it.
///
/// # Safety
///
/// `schema` is null or a schema a function of this library gave, which was
/// not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_schema_free(schema: *mut LinderaSchema) {
    guard_or!((), {
        if !schema.is_null() {
            // SAFETY: by the contract of this function, `schema` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(schema) });
        }
    })
}

/// The number of fields of a schema. 0 for null.
///
/// # Safety
///
/// `schema` is null or a schema that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_schema_field_count(schema: *const LinderaSchema) -> usize {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { schema.as_ref() }.map_or(0, |schema| schema.inner.field_count())
    })
}

/// The names of the fields of a schema, in their order. They are valid
/// until the schema is freed. No strings for null.
///
/// # Safety
///
/// `schema` is null or a schema that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_schema_fields(schema: *const LinderaSchema) -> LinderaStrs {
    guard_or!(LinderaStrs::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { schema.as_ref() }.map_or(LinderaStrs::NONE, |schema| {
            LinderaStrs::borrow(&schema.fields)
        })
    })
}

/// The names of the fields of a schema after the first four (the surface,
/// the two context IDs and the cost), in their order: the fields a token
/// gives as its details. They are valid until the schema is freed. No
/// strings for null and for a schema of four fields or fewer.
///
/// # Safety
///
/// `schema` is null or a schema that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_schema_custom_fields(schema: *const LinderaSchema) -> LinderaStrs {
    guard_or!(LinderaStrs::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { schema.as_ref() }.map_or(LinderaStrs::NONE, |schema| {
            LinderaStrs::borrow(schema.custom_fields())
        })
    })
}

/// Looks for a field by its name, and stores its index in `out_index`.
///
/// `name` is `name_len` bytes of UTF-8. Returns `true` when the schema has
/// the field, and `false`, with `out_index` as it was, when it has none,
/// when `schema` is null, or when `name` is not UTF-8. `out_index` may be
/// null, to only ask whether the field is there.
///
/// # Safety
///
/// `schema` is null or a schema that was not freed. `name` is null with a
/// `name_len` of 0, or points to `name_len` readable bytes. `out_index` is
/// null or a pointer the function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_schema_field_index(
    schema: *const LinderaSchema,
    name: *const u8,
    name_len: usize,
    out_index: *mut usize,
) -> bool {
    guard_or!(false, {
        // SAFETY: by the contract of this function.
        let index = unsafe { schema.as_ref() }.and_then(|schema| {
            // SAFETY: by the contract of this function.
            let name = unsafe { text_arg("name", name, name_len) }.ok()?;
            schema.inner.get_field_index(name)
        });
        match index {
            Some(index) => {
                if !out_index.is_null() {
                    // SAFETY: `out_index` is not null and, by the contract of
                    // this function, may be written through.
                    unsafe { *out_index = index };
                }
                true
            }
            None => false,
        }
    })
}

/// The name of the field at an index. It is valid until the schema is
/// freed. No string for null and for an index the schema does not have.
///
/// # Safety
///
/// `schema` is null or a schema that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_schema_field_name(
    schema: *const LinderaSchema,
    index: usize,
) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { schema.as_ref() }
            .and_then(|schema| schema.fields.get(index).copied())
            .unwrap_or(LinderaStr::NONE)
    })
}

/// The definition of the field of a name: its index and what it holds (the
/// first four fields are the surface, the context IDs and the cost, the
/// others are custom). It has no description. The caller frees it with
/// `lindera_field_definition_free`.
///
/// `name` is `name_len` bytes of UTF-8. Null when the schema has no such
/// field, when `schema` is null, or when `name` is not UTF-8.
///
/// # Safety
///
/// `schema` is null or a schema that was not freed. `name` is null with a
/// `name_len` of 0, or points to `name_len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_schema_field_by_name(
    schema: *const LinderaSchema,
    name: *const u8,
    name_len: usize,
) -> *mut LinderaFieldDefinition {
    guard_or!(std::ptr::null_mut(), {
        // SAFETY: by the contract of this function.
        let definition = unsafe { schema.as_ref() }.and_then(|schema| {
            // SAFETY: by the contract of this function.
            let name = unsafe { text_arg("name", name, name_len) }.ok()?;
            schema.inner.get_field_by_name(name)
        });
        match definition {
            Some(inner) => Box::into_raw(Box::new(LinderaFieldDefinition { inner })),
            None => std::ptr::null_mut(),
        }
    })
}

/// Checks the values of one entry (a row of a CSV) against a schema.
///
/// `record` is an array of `record_len` strings, each UTF-8: the values, in
/// the order of the fields. Fails with `LINDERA_STATUS_VALIDATION` when the
/// record has fewer values than the schema has fields, or when a value of a
/// field of the schema is empty (blank, for the context IDs and the cost),
/// with the field in the message. Values after the fields of the schema are
/// not checked.
///
/// # Safety
///
/// `schema` is null or a schema that was not freed. `record` is null with a
/// `record_len` of 0, or points to `record_len` strings, each of which is
/// null with a length of 0 or points to that many readable bytes. `error`
/// is null or a pointer the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_schema_validate_record(
    schema: *const LinderaSchema,
    record: *const LinderaStr,
    record_len: usize,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let schema = unsafe { schema_ref(schema) }?;
        // SAFETY: by the contract of this function.
        let record = unsafe { strs_arg("record", record, record_len) }?;
        let record: Vec<String> = record.into_iter().map(String::from).collect();
        schema.inner.validate_record(&record)
    })
}

/// Makes the definition of a field, and stores it in `out`.
///
/// `name` is `name_len` bytes of UTF-8. `field_type` is one of the
/// `LINDERA_FIELD_TYPE_*` constants. `description` is `description_len`
/// bytes of UTF-8, or null for a definition without a description.
///
/// Fails with `LINDERA_STATUS_INVALID_ARGUMENT` when `out` is null, when
/// `name` or `description` is not UTF-8, or when `field_type` is none of the
/// constants.
///
/// # Safety
///
/// `name` is null with a `name_len` of 0, or points to `name_len` readable
/// bytes, and `description` likewise with `description_len`. `out` and
/// `error` are null or pointers the function may write a pointer through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_field_definition_new(
    index: usize,
    name: *const u8,
    name_len: usize,
    field_type: LinderaFieldType,
    description: *const u8,
    description_len: usize,
    out: *mut *mut LinderaFieldDefinition,
    error: *mut *mut LinderaError,
) -> LinderaStatus {
    guard_status!(error, {
        if out.is_null() {
            return Err(CoreError::invalid_argument("out is null"));
        }
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        let field_type = field_type_of(field_type).ok_or_else(|| {
            CoreError::invalid_argument(format!("field_type is no field type: {field_type}"))
        })?;
        // SAFETY: by the contract of this function.
        let text = unsafe { text_arg("description", description, description_len) }?;
        let inner = CoreFieldDefinition {
            index,
            name: name.to_string(),
            field_type,
            description: (!description.is_null()).then(|| text.to_string()),
        };
        // SAFETY: `out` is not null and, by the contract of this function,
        // may be written through.
        unsafe { *out = Box::into_raw(Box::new(LinderaFieldDefinition { inner })) };
        Ok(())
    })
}

/// Frees the definition of a field. Null does nothing.
///
/// # Safety
///
/// `field_definition` is null or a definition a function of this library
/// gave, which was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_field_definition_free(
    field_definition: *mut LinderaFieldDefinition,
) {
    guard_or!((), {
        if !field_definition.is_null() {
            // SAFETY: by the contract of this function, `field_definition`
            // came from `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(field_definition) });
        }
    })
}

/// The index of a field in its schema, from 0. 0 for null.
///
/// # Safety
///
/// `field_definition` is null or a definition that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_field_definition_index(
    field_definition: *const LinderaFieldDefinition,
) -> usize {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { field_definition.as_ref() }.map_or(0, |definition| definition.inner.index)
    })
}

/// The name of a field. It is valid until the definition is freed. No
/// string for null.
///
/// # Safety
///
/// `field_definition` is null or a definition that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_field_definition_name(
    field_definition: *const LinderaFieldDefinition,
) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { field_definition.as_ref() }.map_or(LinderaStr::NONE, |definition| {
            LinderaStr::borrow(&definition.inner.name)
        })
    })
}

/// What a field holds: one of the `LINDERA_FIELD_TYPE_*` constants.
/// `LINDERA_FIELD_TYPE_SURFACE`, which is 0, for null.
///
/// # Safety
///
/// `field_definition` is null or a definition that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_field_definition_field_type(
    field_definition: *const LinderaFieldDefinition,
) -> LinderaFieldType {
    guard_or!(LINDERA_FIELD_TYPE_SURFACE, {
        // SAFETY: by the contract of this function.
        unsafe { field_definition.as_ref() }.map_or(LINDERA_FIELD_TYPE_SURFACE, |definition| {
            field_type_value(definition.inner.field_type)
        })
    })
}

/// The description of a field. It is valid until the definition is freed.
/// No string for null and for a definition without a description, as those
/// a schema gives are.
///
/// # Safety
///
/// `field_definition` is null or a definition that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_field_definition_description(
    field_definition: *const LinderaFieldDefinition,
) -> LinderaStr {
    guard_or!(LinderaStr::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { field_definition.as_ref() }
            .and_then(|definition| definition.inner.description.as_deref())
            .map_or(LinderaStr::NONE, LinderaStr::borrow)
    })
}

/// The name of a field type, in lower case (`"surface"`,
/// `"left_context_id"`, `"right_context_id"`, `"cost"`, `"custom"`), or
/// `"unknown"` for a value that is no field type. The text ends with a NUL
/// and is static.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_field_type_name(field_type: LinderaFieldType) -> *const c_char {
    guard_or!(std::ptr::null(), {
        field_type_name(field_type).as_ptr().cast()
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;

    use super::*;
    use crate::error::{
        LINDERA_STATUS_INVALID_ARGUMENT, LINDERA_STATUS_OK, LINDERA_STATUS_VALIDATION,
    };
    use crate::test_support::{lend, outcome, text, texts};

    /// Makes a schema from names; the status, the message of the error and
    /// the schema (null on a failure).
    fn schema_of(names: &[&str]) -> (LinderaStatus, String, *mut LinderaSchema) {
        let fields: Vec<LinderaStr> = names.iter().map(|name| lend(name)).collect();
        let mut schema = std::ptr::null_mut();
        // SAFETY: the array and its strings are live during the call.
        let (status, message) = outcome(|error| unsafe {
            lindera_schema_new(fields.as_ptr(), fields.len(), &mut schema, error)
        });
        (status, message, schema)
    }

    /// The index of a field by its name, if the schema has it.
    fn index_of(schema: *const LinderaSchema, name: &[u8]) -> Option<usize> {
        // What the function must leave as it is when it finds nothing.
        let mut index = usize::MAX;
        // SAFETY: `schema` is null or live; the pointer and the length are
        // those of `name`.
        let found =
            unsafe { lindera_schema_field_index(schema, name.as_ptr(), name.len(), &mut index) };
        if found {
            Some(index)
        } else {
            assert_eq!(index, usize::MAX, "the index was written without a field");
            None
        }
    }

    /// The definition of a field by its name; null when there is none.
    fn definition_of(schema: *const LinderaSchema, name: &[u8]) -> *mut LinderaFieldDefinition {
        // SAFETY: `schema` is null or live; the pointer and the length are
        // those of `name`.
        unsafe { lindera_schema_field_by_name(schema, name.as_ptr(), name.len()) }
    }

    /// Checks a record; the status and the message of the error.
    fn validate(schema: *const LinderaSchema, values: &[&str]) -> (LinderaStatus, String) {
        let record: Vec<LinderaStr> = values.iter().map(|value| lend(value)).collect();
        // SAFETY: `schema` is null or live, and the array and its strings
        // are live during the call.
        outcome(|error| unsafe {
            lindera_schema_validate_record(schema, record.as_ptr(), record.len(), error)
        })
    }

    #[test]
    fn the_default_schema_has_the_fields_of_lindera() {
        let schema = lindera_schema_default();
        assert!(!schema.is_null());
        let default = CoreSchema::create_default();
        // SAFETY: the schema is live and freed once; null is allowed.
        unsafe {
            assert_eq!(lindera_schema_field_count(schema), 13);
            let fields = lindera_schema_fields(schema);
            assert_eq!(texts(fields), default.fields());
            assert_eq!(texts(fields)[5], "pos_detail_1");

            let custom = lindera_schema_custom_fields(schema);
            assert_eq!(texts(custom), default.get_custom_fields());
            assert_eq!(custom.len, 9);
            // The custom fields are the end of the fields, not a copy.
            assert_eq!(custom.ptr, fields.ptr.add(4));

            lindera_schema_free(schema);
            lindera_schema_free(std::ptr::null_mut());
        }
    }

    #[test]
    fn a_schema_is_made_from_its_names_and_copies_them() {
        let names = [
            String::from("surface"),
            String::from("left_context_id"),
            String::from("right_context_id"),
            String::from("cost"),
            String::from("pos"),
            String::from("読み"),
        ];
        let borrowed: Vec<&str> = names.iter().map(String::as_str).collect();
        let (status, message, schema) = schema_of(&borrowed);
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        // The schema has its own copy of the names.
        drop(names);

        // SAFETY: the schema is live and freed once.
        unsafe {
            assert_eq!(lindera_schema_field_count(schema), 6);
            assert_eq!(
                texts(lindera_schema_fields(schema)),
                [
                    "surface",
                    "left_context_id",
                    "right_context_id",
                    "cost",
                    "pos",
                    "読み"
                ]
            );
            assert_eq!(texts(lindera_schema_custom_fields(schema)), ["pos", "読み"]);

            assert_eq!(text(lindera_schema_field_name(schema, 0)), "surface");
            assert_eq!(text(lindera_schema_field_name(schema, 5)), "読み");
            assert!(lindera_schema_field_name(schema, 6).ptr.is_null());
            assert_eq!(lindera_schema_field_name(schema, 6).len, 0);

            assert_eq!(index_of(schema, b"surface"), Some(0));
            assert_eq!(index_of(schema, "読み".as_bytes()), Some(5));
            assert_eq!(index_of(schema, b"reading"), None);
            // A name that is not UTF-8 is the name of no field.
            assert_eq!(index_of(schema, &[0xe8, 0xaa]), None);
            // A caller that only asks whether the field is there.
            let name = b"pos";
            assert!(lindera_schema_field_index(
                schema,
                name.as_ptr(),
                name.len(),
                std::ptr::null_mut()
            ));

            lindera_schema_free(schema);
        }
    }

    #[test]
    fn a_schema_of_four_fields_or_fewer_has_no_custom_fields() {
        for names in [
            &["surface", "left_context_id", "right_context_id", "cost"][..],
            &["surface", "reading", "pronunciation"][..],
        ] {
            let (status, message, schema) = schema_of(names);
            assert_eq!(status, LINDERA_STATUS_OK, "{message}");
            // SAFETY: the schema is live and freed once.
            unsafe {
                assert_eq!(texts(lindera_schema_fields(schema)), names);
                let custom = lindera_schema_custom_fields(schema);
                assert!(custom.ptr.is_null(), "{names:?}");
                assert_eq!(custom.len, 0, "{names:?}");
                lindera_schema_free(schema);
            }
        }

        // No field at all: the array may be null.
        let mut schema = std::ptr::null_mut();
        // SAFETY: a null array of no string is not read.
        let (status, message) =
            outcome(|error| unsafe { lindera_schema_new(std::ptr::null(), 0, &mut schema, error) });
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        // SAFETY: the schema is live and freed once.
        unsafe {
            assert_eq!(lindera_schema_field_count(schema), 0);
            let fields = lindera_schema_fields(schema);
            assert!(fields.ptr.is_null());
            assert_eq!(fields.len, 0);
            lindera_schema_free(schema);
        }
    }

    #[test]
    fn schema_new_refuses_null_and_names_that_are_not_utf8() {
        let fields = [lend("surface")];
        // SAFETY: the array is live; a null `out` is refused.
        let (status, message) = outcome(|error| unsafe {
            lindera_schema_new(fields.as_ptr(), fields.len(), std::ptr::null_mut(), error)
        });
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert_eq!(message, "out is null");

        let mut schema = std::ptr::null_mut();
        // SAFETY: a null array is refused before it is read.
        let (status, message) =
            outcome(|error| unsafe { lindera_schema_new(std::ptr::null(), 2, &mut schema, error) });
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert_eq!(message, "fields is null with a length of 2");
        assert!(schema.is_null());

        let not_utf8 = [0xe8u8, 0xaa];
        let fields = [
            lend("surface"),
            LinderaStr {
                ptr: not_utf8.as_ptr(),
                len: not_utf8.len(),
            },
        ];
        // SAFETY: the array and its strings are live during the call.
        let (status, message) = outcome(|error| unsafe {
            lindera_schema_new(fields.as_ptr(), fields.len(), &mut schema, error)
        });
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert!(
            message.starts_with("fields[1] is not valid UTF-8"),
            "{message}"
        );
        assert!(schema.is_null());
    }

    #[test]
    fn a_schema_gives_the_definition_of_a_field_by_its_name() {
        let schema = lindera_schema_default();
        let expected = [
            ("surface", 0, LINDERA_FIELD_TYPE_SURFACE),
            ("left_context_id", 1, LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID),
            ("right_context_id", 2, LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID),
            ("cost", 3, LINDERA_FIELD_TYPE_COST),
            ("major_pos", 4, LINDERA_FIELD_TYPE_CUSTOM),
            ("reading", 11, LINDERA_FIELD_TYPE_CUSTOM),
        ];
        let mut wrong = Vec::new();
        for (name, index, field_type) in expected {
            let definition = definition_of(schema, name.as_bytes());
            assert!(!definition.is_null(), "{name}");
            // SAFETY: the definition is live and freed once.
            unsafe {
                let read = (
                    text(lindera_field_definition_name(definition)),
                    lindera_field_definition_index(definition),
                    lindera_field_definition_field_type(definition),
                );
                if read != (name, index, field_type) {
                    wrong.push(format!("{name}: {read:?}"));
                }
                // A schema gives no description.
                assert!(
                    lindera_field_definition_description(definition)
                        .ptr
                        .is_null()
                );
                lindera_field_definition_free(definition);
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");

        assert!(definition_of(schema, b"no_such_field").is_null());
        assert!(definition_of(schema, &[0xe8, 0xaa]).is_null());
        assert!(definition_of(std::ptr::null(), b"surface").is_null());
        // SAFETY: the schema is live and freed once.
        unsafe { lindera_schema_free(schema) };
    }

    #[test]
    fn a_definition_is_made_with_its_values() {
        /// Makes a definition; the status, the message of the error and the
        /// definition (null on a failure).
        fn new(
            name: &[u8],
            field_type: LinderaFieldType,
            description: Option<&str>,
        ) -> (LinderaStatus, String, *mut LinderaFieldDefinition) {
            let mut definition = std::ptr::null_mut();
            let (description, description_len) = match description {
                Some(description) => (description.as_ptr(), description.len()),
                None => (std::ptr::null(), 0),
            };
            // SAFETY: the pointers and the lengths are those of live texts.
            let (status, message) = outcome(|error| unsafe {
                lindera_field_definition_new(
                    7,
                    name.as_ptr(),
                    name.len(),
                    field_type,
                    description,
                    description_len,
                    &mut definition,
                    error,
                )
            });
            (status, message, definition)
        }

        let (status, message, definition) = new(
            "品詞".as_bytes(),
            LINDERA_FIELD_TYPE_CUSTOM,
            Some("the part of speech"),
        );
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        // SAFETY: the definition is live and freed once; null is allowed.
        unsafe {
            assert_eq!(lindera_field_definition_index(definition), 7);
            assert_eq!(text(lindera_field_definition_name(definition)), "品詞");
            assert_eq!(
                lindera_field_definition_field_type(definition),
                LINDERA_FIELD_TYPE_CUSTOM
            );
            assert_eq!(
                text(lindera_field_definition_description(definition)),
                "the part of speech"
            );
            lindera_field_definition_free(definition);
            lindera_field_definition_free(std::ptr::null_mut());
        }

        // A null description is no description; an empty one is a
        // description that is empty.
        let (status, message, without) = new(b"cost", LINDERA_FIELD_TYPE_COST, None);
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        let (status, message, empty) = new(b"cost", LINDERA_FIELD_TYPE_COST, Some(""));
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");
        // SAFETY: the definitions are live and freed once.
        unsafe {
            assert_eq!(
                lindera_field_definition_field_type(without),
                LINDERA_FIELD_TYPE_COST
            );
            assert!(lindera_field_definition_description(without).ptr.is_null());
            let description = lindera_field_definition_description(empty);
            assert!(!description.ptr.is_null());
            assert_eq!(description.len, 0);
            lindera_field_definition_free(without);
            lindera_field_definition_free(empty);
        }

        let (status, message, definition) = new(b"pos", 5, None);
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert_eq!(message, "field_type is no field type: 5");
        assert!(definition.is_null());

        let (status, message, definition) = new(&[0xe8, 0xaa], LINDERA_FIELD_TYPE_CUSTOM, None);
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert!(message.starts_with("name is not valid UTF-8"), "{message}");
        assert!(definition.is_null());

        let name = b"pos";
        // SAFETY: the name is live; a null `out` is refused.
        let (status, message) = outcome(|error| unsafe {
            lindera_field_definition_new(
                0,
                name.as_ptr(),
                name.len(),
                LINDERA_FIELD_TYPE_CUSTOM,
                std::ptr::null(),
                0,
                std::ptr::null_mut(),
                error,
            )
        });
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert_eq!(message, "out is null");
    }

    #[test]
    fn the_readers_give_nothing_for_null() {
        let schema: *const LinderaSchema = std::ptr::null();
        let definition: *const LinderaFieldDefinition = std::ptr::null();
        // SAFETY: null is allowed by every reader.
        unsafe {
            assert_eq!(lindera_schema_field_count(schema), 0);
            assert!(lindera_schema_fields(schema).ptr.is_null());
            assert_eq!(lindera_schema_fields(schema).len, 0);
            assert!(lindera_schema_custom_fields(schema).ptr.is_null());
            assert!(lindera_schema_field_name(schema, 0).ptr.is_null());
            assert_eq!(index_of(schema, b"surface"), None);

            assert_eq!(lindera_field_definition_index(definition), 0);
            assert!(lindera_field_definition_name(definition).ptr.is_null());
            assert_eq!(
                lindera_field_definition_field_type(definition),
                LINDERA_FIELD_TYPE_SURFACE
            );
            assert!(
                lindera_field_definition_description(definition)
                    .ptr
                    .is_null()
            );
        }
    }

    #[test]
    fn the_field_types_have_the_names_of_lindera_binding() {
        /// The name the function gives for a value.
        fn name(value: LinderaFieldType) -> &'static str {
            // SAFETY: the text is static and ends with a NUL.
            unsafe { CStr::from_ptr(lindera_field_type_name(value)) }
                .to_str()
                .unwrap()
        }

        let constants = [
            (LINDERA_FIELD_TYPE_SURFACE, CoreFieldType::Surface),
            (
                LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID,
                CoreFieldType::LeftContextId,
            ),
            (
                LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID,
                CoreFieldType::RightContextId,
            ),
            (LINDERA_FIELD_TYPE_COST, CoreFieldType::Cost),
            (LINDERA_FIELD_TYPE_CUSTOM, CoreFieldType::Custom),
        ];
        for (index, (value, field_type)) in constants.into_iter().enumerate() {
            // The constants are the indexes 0 to 4: a part of the interface.
            assert_eq!(value as usize, index);
            assert_eq!(field_type_of(value), Some(field_type));
            assert_eq!(field_type_value(field_type), value);
            assert_eq!(name(value), field_type.as_str());
        }
        assert_eq!(field_type_of(5), None);
        assert_eq!(name(5), "unknown");
        assert_eq!(name(u32::MAX), "unknown");
    }

    #[test]
    fn a_record_is_checked_against_the_schema() {
        let (status, message, schema) = schema_of(&[
            "surface",
            "left_context_id",
            "right_context_id",
            "cost",
            "reading",
        ]);
        assert_eq!(status, LINDERA_STATUS_OK, "{message}");

        assert_eq!(
            validate(schema, &["東京", "1", "2", "3", "トウキョウ"]),
            (LINDERA_STATUS_OK, String::new())
        );
        // The values after the fields of the schema are not checked.
        assert_eq!(
            validate(schema, &["東京", "1", "2", "3", "トウキョウ", ""]).0,
            LINDERA_STATUS_OK
        );
        assert_eq!(
            validate(schema, &["東京", "1"]),
            (
                LINDERA_STATUS_VALIDATION,
                String::from("CSV row has 2 fields but schema requires 5 fields")
            )
        );
        assert_eq!(
            validate(schema, &["東京", "1", "2", "3", ""]),
            (
                LINDERA_STATUS_VALIDATION,
                String::from("Field reading is missing or empty")
            )
        );
        // A number may not be blank.
        assert_eq!(
            validate(schema, &["東京", "1", "2", "  ", "トウキョウ"]),
            (
                LINDERA_STATUS_VALIDATION,
                String::from("Field cost is missing or empty")
            )
        );

        assert_eq!(
            validate(std::ptr::null(), &["東京"]),
            (
                LINDERA_STATUS_INVALID_ARGUMENT,
                String::from("schema is null")
            )
        );
        // SAFETY: a null record is refused before it is read.
        let (status, message) = outcome(|error| unsafe {
            lindera_schema_validate_record(schema, std::ptr::null(), 3, error)
        });
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert_eq!(message, "record is null with a length of 3");

        let not_utf8 = [0xe6u8, 0x9d];
        let record = [LinderaStr {
            ptr: not_utf8.as_ptr(),
            len: not_utf8.len(),
        }];
        // SAFETY: the schema, the array and its string are live.
        let (status, message) = outcome(|error| unsafe {
            lindera_schema_validate_record(schema, record.as_ptr(), record.len(), error)
        });
        assert_eq!(status, LINDERA_STATUS_INVALID_ARGUMENT);
        assert!(
            message.starts_with("record[0] is not valid UTF-8"),
            "{message}"
        );

        // SAFETY: the schema is live and freed once.
        unsafe { lindera_schema_free(schema) };
    }

    #[test]
    fn a_wrapped_schema_lends_the_names_of_its_own() {
        // A handle that is moved after it is made still lends its names:
        // they point into the names the schema owns, not into the handle.
        let made = LinderaSchema::new(CoreSchema::new(vec![
            String::from("surface"),
            String::from("reading"),
        ]));
        let moved = Box::new(made);
        assert_eq!(
            texts(LinderaStrs::borrow(&moved.fields)),
            ["surface", "reading"]
        );
        assert_eq!(moved.fields[1].ptr, moved.inner().fields()[1].as_ptr());
    }

    #[test]
    fn the_handles_cross_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<LinderaSchema>();
        assert_send_sync::<LinderaFieldDefinition>();
    }
}
